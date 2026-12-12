use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_SRC_DIR: &str =
    "/home/luigi/.gemini/antigravity-cli/brain/8eccd530-7d53-47ee-a0c7-43f331a0754f";

fn find_by_prefix(dir: &Path, prefix: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut matches: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with(prefix) && (n.ends_with(".jpg") || n.ends_with(".png")))
                .unwrap_or(false)
        })
        .collect();
    matches.sort();
    matches.pop()
}

/// Remove flat chroma-key green (#00FF00) background with smooth anti-aliased edges
/// and multi-pass green despill so dark ink outlines have zero green halo.
fn chroma_key_green(src: &RgbaImage, strict_despill: bool) -> RgbaImage {
    let (w, h) = src.dimensions();
    let mut out = src.clone();

    // Pass 1: Chroma-key alpha extraction
    for y in 0..h {
        for x in 0..w {
            let p = out.get_pixel_mut(x, y);
            let r = p[0] as f32 / 255.0;
            let g = p[1] as f32 / 255.0;
            let b = p[2] as f32 / 255.0;
            let rb_max = r.max(b);
            let g_excess = g - rb_max;

            if g_excess > 0.32 && g > 0.42 {
                *p = Rgba([0, 0, 0, 0]);
            } else if g_excess > 0.14 && g > 0.25 {
                let t = ((g_excess - 0.14) / (0.32 - 0.14)).clamp(0.0, 1.0);
                let alpha = (1.0 - t).powf(1.3);
                // Despill green from semi-transparent edge pixel
                let new_g = g.min(rb_max * 0.96);
                *p = Rgba([
                    (r.clamp(0.0, 1.0) * 255.0) as u8,
                    (new_g.clamp(0.0, 1.0) * 255.0) as u8,
                    (b.clamp(0.0, 1.0) * 255.0) as u8,
                    (alpha * 255.0) as u8,
                ]);
            } else if strict_despill && g_excess > 0.04 && g > 0.20 {
                // Despill subtle green reflections inside translucent wings / cyan glows
                let new_g = rb_max + g_excess * 0.25;
                p[1] = (new_g.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }

    // Pass 2: Edge despill for pixels within 2px of transparency
    let snapshot = out.clone();
    for y in 0..h {
        for x in 0..w {
            let p = out.get_pixel_mut(x, y);
            if p[3] == 0 {
                continue;
            }
            let mut near_transparent = false;
            'outer: for dy in -2_i32..=2 {
                for dx in -2_i32..=2 {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                        if snapshot.get_pixel(nx as u32, ny as u32)[3] < 40 {
                            near_transparent = true;
                            break 'outer;
                        }
                    }
                }
            }
            if near_transparent {
                let r = p[0] as f32;
                let g = p[1] as f32;
                let b = p[2] as f32;
                let rb_max = r.max(b);
                if g > rb_max {
                    p[1] = (rb_max * 0.94) as u8;
                }
                // Slight alpha feather if still strongly greenish
                if (g - rb_max) > 25.0 && p[3] < 220 {
                    p[3] = (p[3] as f32 * 0.65) as u8;
                }
            }
        }
    }

    out
}

/// Tightly crop to non-transparent bounding box.
fn autocrop(img: &RgbaImage) -> RgbaImage {
    let (w, h) = img.dimensions();
    let (mut min_x, mut min_y) = (w, h);
    let (mut max_x, mut max_y) = (0_u32, 0_u32);
    for y in 0..h {
        for x in 0..w {
            if img.get_pixel(x, y)[3] > 24 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if min_x > max_x || min_y > max_y {
        return img.clone();
    }
    let cw = max_x - min_x + 1;
    let ch = max_y - min_y + 1;
    imageops::crop_imm(img, min_x, min_y, cw, ch).to_image()
}

/// Fit cropped sprite into a square/rectangular frame with padding and optional offset/scale.
fn fit_into_frame(
    cropped: &RgbaImage,
    frame_w: u32,
    frame_h: u32,
    pad: u32,
    scale_x: f32,
    scale_y: f32,
    offset_x: i32,
    offset_y: i32,
) -> RgbaImage {
    let mut frame = RgbaImage::new(frame_w, frame_h);
    let max_w = (frame_w.saturating_sub(pad * 2)) as f32;
    let max_h = (frame_h.saturating_sub(pad * 2)) as f32;
    let (cw, ch) = cropped.dimensions();
    let base_scale = (max_w / cw as f32).min(max_h / ch as f32);
    let tw = ((cw as f32 * base_scale * scale_x).round() as u32).clamp(1, frame_w);
    let th = ((ch as f32 * base_scale * scale_y).round() as u32).clamp(1, frame_h);
    let resized = imageops::resize(cropped, tw, th, FilterType::Lanczos3);

    let x0 = ((frame_w as i32 - tw as i32) / 2) + offset_x;
    let y0 = ((frame_h as i32 - th as i32) / 2) + offset_y;
    imageops::overlay(&mut frame, &resized, x0 as i64, y0 as i64);
    frame
}

fn load_keyed_cropped(path: &Path, strict_despill: bool) -> RgbaImage {
    let img = image::open(path)
        .unwrap_or_else(|e| panic!("Failed to open {}: {}", path.display(), e))
        .to_rgba8();
    let keyed = chroma_key_green(&img, strict_despill);
    autocrop(&keyed)
}

fn blend_pixel(img: &mut RgbaImage, x: i32, y: i32, c: Rgba<u8>) {
    if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 || c[3] == 0 {
        return;
    }
    let dst = img.get_pixel_mut(x as u32, y as u32);
    let sa = c[3] as f32 / 255.0;
    let da = dst[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0001 {
        return;
    }
    for i in 0..3 {
        let sc = c[i] as f32 / 255.0;
        let dc = dst[i] as f32 / 255.0;
        dst[i] = (((sc * sa + dc * da * (1.0 - sa)) / out_a).clamp(0.0, 1.0) * 255.0) as u8;
    }
    dst[3] = (out_a.clamp(0.0, 1.0) * 255.0) as u8;
}

fn fill_poly(img: &mut RgbaImage, pts: &[(f32, f32)], col: Rgba<u8>) {
    if pts.len() < 3 {
        return;
    }
    let min_x = pts.iter().map(|p| p.0).fold(f32::INFINITY, f32::min).floor() as i32;
    let max_x = pts.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max).ceil() as i32;
    let min_y = pts.iter().map(|p| p.1).fold(f32::INFINITY, f32::min).floor() as i32;
    let max_y = pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let mut inside = false;
            let mut j = pts.len() - 1;
            for i in 0..pts.len() {
                let (xi, yi) = pts[i];
                let (xj, yj) = pts[j];
                if ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi) + xi) {
                    inside = !inside;
                }
                j = i;
            }
            if inside {
                blend_pixel(img, x, y, col);
            }
        }
    }
}

fn fill_ellipse(img: &mut RgbaImage, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgba<u8>) {
    let min_x = (cx - rx - 1.0).floor() as i32;
    let max_x = (cx + rx + 1.0).ceil() as i32;
    let min_y = (cy - ry - 1.0).floor() as i32;
    let max_y = (cy + ry + 1.0).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = (x as f32 - cx) / rx;
            let dy = (y as f32 - cy) / ry;
            let d = dx * dx + dy * dy;
            if d <= 1.0 {
                let edge = ((1.0 - d) * 6.0).clamp(0.0, 1.0);
                let mut col = c;
                col[3] = (c[3] as f32 * edge) as u8;
                blend_pixel(img, x, y, col);
            }
        }
    }
}

/// High-res (256x256) Silksong-style Anchor-Pylon fallback matching the Bell-Shrine & Loom palette
/// (used if struct_anchor_pylon wasn't generated due to model quota).
fn render_anchor_pylon_hi_res() -> RgbaImage {
    let mut img = RgbaImage::new(256, 256);
    let ink = Rgba([18, 14, 24, 255]);
    let stone_dk = Rgba([58, 54, 70, 255]);
    let stone_mid = Rgba([96, 90, 112, 255]);
    let stone_hi = Rgba([138, 130, 156, 255]);
    let ivory_dk = Rgba([184, 172, 152, 255]);
    let ivory_mid = Rgba([224, 214, 194, 255]);
    let ivory_hi = Rgba([246, 240, 224, 255]);
    let brass_dk = Rgba([132, 92, 42, 255]);
    let brass_hi = Rgba([218, 174, 88, 255]);
    let crystal_dk = Rgba([112, 48, 196, 255]);
    let crystal_mid = Rgba([176, 102, 255, 255]);
    let crystal_hi = Rgba([234, 206, 255, 255]);

    // Stepped gothic obsidian base (outline + 2 tiers)
    fill_poly(&mut img, &[(44.0, 238.0), (212.0, 238.0), (202.0, 214.0), (54.0, 214.0)], ink);
    fill_poly(&mut img, &[(50.0, 234.0), (206.0, 234.0), (198.0, 218.0), (58.0, 218.0)], stone_dk);
    fill_poly(&mut img, &[(58.0, 222.0), (198.0, 222.0), (194.0, 218.0), (62.0, 218.0)], stone_hi);

    fill_poly(&mut img, &[(62.0, 216.0), (194.0, 216.0), (182.0, 194.0), (74.0, 194.0)], ink);
    fill_poly(&mut img, &[(68.0, 212.0), (188.0, 212.0), (178.0, 198.0), (78.0, 198.0)], stone_mid);

    // Tall faceted carved ivory obelisk body (ink outline)
    fill_poly(
        &mut img,
        &[(128.0, 14.0), (166.0, 72.0), (174.0, 198.0), (82.0, 198.0), (90.0, 72.0)],
        ink,
    );
    // Left sunlit ivory facet
    fill_poly(
        &mut img,
        &[(128.0, 22.0), (128.0, 194.0), (88.0, 194.0), (96.0, 74.0)],
        ivory_mid,
    );
    fill_poly(
        &mut img,
        &[(128.0, 26.0), (112.0, 76.0), (106.0, 192.0), (92.0, 192.0), (98.0, 75.0)],
        ivory_hi,
    );
    // Right shaded ivory facet
    fill_poly(
        &mut img,
        &[(128.0, 22.0), (160.0, 74.0), (168.0, 194.0), (128.0, 194.0)],
        ivory_dk,
    );

    // Dark wrought-iron & brass horizontal collar bands
    for &(y0, y1, half_w) in &[(72.0, 84.0, 38.0), (166.0, 180.0, 44.0)] {
        fill_poly(
            &mut img,
            &[
                (128.0 - half_w - 4.0, y0 - 3.0),
                (128.0 + half_w + 4.0, y0 - 3.0),
                (128.0 + half_w + 4.0, y1 + 3.0),
                (128.0 - half_w - 4.0, y1 + 3.0),
            ],
            ink,
        );
        fill_poly(
            &mut img,
            &[
                (128.0 - half_w, y0),
                (128.0 + half_w, y0),
                (128.0 + half_w, y1),
                (128.0 - half_w, y1),
            ],
            brass_dk,
        );
        fill_poly(
            &mut img,
            &[
                (128.0 - half_w + 2.0, y0 + 2.0),
                (128.0 + half_w - 2.0, y0 + 2.0),
                (128.0 + half_w - 2.0, y0 + 6.0),
                (128.0 - half_w + 2.0, y0 + 6.0),
            ],
            brass_hi,
        );
    }

    // Pointed gothic alcove housing the amethyst crystal
    fill_poly(
        &mut img,
        &[
            (128.0, 86.0),
            (150.0, 114.0),
            (148.0, 162.0),
            (108.0, 162.0),
            (106.0, 114.0),
        ],
        ink,
    );
    fill_poly(
        &mut img,
        &[
            (128.0, 92.0),
            (145.0, 116.0),
            (143.0, 158.0),
            (113.0, 158.0),
            (111.0, 116.0),
        ],
        stone_dk,
    );

    // Faceted glowing amethyst-violet crystal
    fill_poly(
        &mut img,
        &[(128.0, 96.0), (144.0, 126.0), (128.0, 156.0), (112.0, 126.0)],
        ink,
    );
    fill_poly(
        &mut img,
        &[(128.0, 100.0), (141.0, 126.0), (128.0, 152.0), (115.0, 126.0)],
        crystal_dk,
    );
    fill_poly(
        &mut img,
        &[(128.0, 102.0), (128.0, 150.0), (116.0, 126.0)],
        crystal_mid,
    );
    fill_poly(
        &mut img,
        &[(128.0, 106.0), (134.0, 122.0), (128.0, 134.0), (121.0, 122.0)],
        crystal_hi,
    );
    fill_ellipse(&mut img, 125.0, 118.0, 3.5, 5.5, Rgba([255, 250, 255, 230]));

    // Brass finial ornament at spire tip
    fill_ellipse(&mut img, 128.0, 62.0, 8.0, 8.0, ink);
    fill_ellipse(&mut img, 128.0, 62.0, 5.5, 5.5, brass_hi);

    img
}

fn main() {
    let src_dir_str = std::env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_SRC_DIR.to_string());
    let src_dir = Path::new(&src_dir_str);
    let out_dir = Path::new("assets/sprites");
    fs::create_dir_all(out_dir).expect("create assets/sprites");

    // 1. WEAVERS (4 frames x 256x256 -> 1024x256)
    let weaver_path = find_by_prefix(src_dir, "weaver_").expect("weaver image not found");
    println!("Packing Weaver from {}", weaver_path.display());
    let weaver_crop = load_keyed_cropped(&weaver_path, false);
    let mut weavers_sheet = RgbaImage::new(256 * 4, 256);
    let weaver_anim = [
        (1.00_f32, 1.00_f32, 0_i32, 0_i32),
        (0.985, 1.02, 2, -5),
        (1.00, 1.00, 0, 0),
        (1.015, 0.985, -2, 3),
    ];
    for (f, &(sx, sy, ox, oy)) in weaver_anim.iter().enumerate() {
        let frame = fit_into_frame(&weaver_crop, 256, 256, 12, sx, sy, ox, oy);
        imageops::overlay(&mut weavers_sheet, &frame, (f as u32 * 256) as i64, 0);
    }
    weavers_sheet
        .save(out_dir.join("weavers.png"))
        .expect("save weavers.png");

    // 2. UNITS (4 cols x 4 rows of 128x128 -> 512x512)
    let mut units_sheet = RgbaImage::new(128 * 4, 128 * 4);
    let unit_specs: [(&str, bool, [(f32, f32, i32, i32); 4]); 4] = [
        // Row 0: Silk-Courier (buoyant winged flutter)
        (
            "unit_courier_",
            true,
            [
                (1.00, 1.00, 0, 0),
                (1.03, 0.97, 0, -4),
                (1.00, 1.00, 0, 0),
                (0.97, 1.03, 0, 4),
            ],
        ),
        // Row 1: Iron-Golem (heavy rhythmic stomp)
        (
            "unit_golem_",
            false,
            [
                (1.00, 1.00, 0, 2),
                (0.98, 1.03, -2, -3),
                (1.00, 1.00, 0, 2),
                (1.02, 0.98, 2, -2),
            ],
        ),
        // Row 2: Pulse-Spark (radiant scale pulse)
        (
            "unit_spark_",
            true,
            [
                (0.96, 0.96, 0, 0),
                (1.03, 1.03, 0, -2),
                (1.06, 1.06, 0, 0),
                (1.01, 1.01, 0, 2),
            ],
        ),
        // Row 3: Sky-Lantern (gentle bob & sway)
        (
            "unit_lantern_",
            false,
            [
                (1.00, 1.00, 0, 0),
                (0.99, 1.01, 2, -4),
                (1.00, 1.00, 0, 0),
                (1.01, 0.99, -2, 3),
            ],
        ),
    ];

    for (row, (prefix, strict, anim)) in unit_specs.iter().enumerate() {
        let path = find_by_prefix(src_dir, prefix)
            .unwrap_or_else(|| panic!("unit image {} not found", prefix));
        println!("Packing Unit row {} from {}", row, path.display());
        let crop = load_keyed_cropped(&path, *strict);
        for (col, &(sx, sy, ox, oy)) in anim.iter().enumerate() {
            let frame = fit_into_frame(&crop, 128, 128, 8, sx, sy, ox, oy);
            imageops::overlay(
                &mut units_sheet,
                &frame,
                (col as u32 * 128) as i64,
                (row as u32 * 128) as i64,
            );
        }
    }
    units_sheet
        .save(out_dir.join("units.png"))
        .expect("save units.png");

    // 3. STRUCTURES (6 tiles of 256x256 -> 1536x256)
    let mut structures_sheet = RgbaImage::new(256 * 6, 256);
    let struct_prefixes = [
        "struct_foundry_",
        "struct_bell_shrine_",
        "struct_bridge_valve_",
        "struct_gate_lock_",
        "struct_anchor_pylon_",
        "struct_central_loom_",
    ];
    for (idx, prefix) in struct_prefixes.iter().enumerate() {
        let frame = if let Some(path) = find_by_prefix(src_dir, prefix) {
            println!("Packing Structure {} from {}", idx, path.display());
            let crop = load_keyed_cropped(&path, false);
            fit_into_frame(&crop, 256, 256, 10, 1.0, 1.0, 0, 0)
        } else {
            println!("Rendering high-res fallback for Structure {} ({})", idx, prefix);
            render_anchor_pylon_hi_res()
        };
        imageops::overlay(&mut structures_sheet, &frame, (idx as u32 * 256) as i64, 0);
    }
    structures_sheet
        .save(out_dir.join("structures.png"))
        .expect("save structures.png");

    // 4. WARDEN BOSS (2 frames of 256x256 -> 512x256)
    let warden_path = find_by_prefix(src_dir, "warden_fixed_")
        .or_else(|| find_by_prefix(src_dir, "warden_"))
        .expect("warden image not found");
    println!("Packing Warden from {}", warden_path.display());
    let warden_crop = load_keyed_cropped(&warden_path, false);
    let mut warden_sheet = RgbaImage::new(256 * 2, 256);
    let warden_anim = [(1.00_f32, 1.00_f32, 0_i32, 2_i32), (1.02, 0.985, 0, -6)];
    for (f, &(sx, sy, ox, oy)) in warden_anim.iter().enumerate() {
        let frame = fit_into_frame(&warden_crop, 256, 256, 8, sx, sy, ox, oy);
        imageops::overlay(&mut warden_sheet, &frame, (f as u32 * 256) as i64, 0);
    }
    warden_sheet
        .save(out_dir.join("warden.png"))
        .expect("save warden.png");

    // 5. Update manifest JSON
    let manifest = r#"{
  "weavers": { "file": "assets/sprites/weavers.png", "frame_w": 256, "frame_h": 256, "frames": 4 },
  "units": { "file": "assets/sprites/units.png", "frame_w": 128, "frame_h": 128, "cols": 4, "rows": 4 },
  "structures": { "file": "assets/sprites/structures.png", "frame_w": 256, "frame_h": 256, "cols": 6, "rows": 1 },
  "warden": { "file": "assets/sprites/warden.png", "frame_w": 256, "frame_h": 256, "frames": 2 }
}
"#;
    fs::write("assets/sprites.json", manifest).expect("write assets/sprites.json");
    println!("Done! Packed high-res transparent sprite sheets into assets/sprites/ and assets/sprites.json.");
}
