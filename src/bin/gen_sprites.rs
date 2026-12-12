use image::{Rgba, RgbaImage};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::fs;
use std::path::Path;

// ============================================================================
// Solarpunk & Pastoral Fantasy Palette
// ============================================================================
const CLOUD_WHITE: Rgba<u8> = Rgba([0xF7, 0xF2, 0xE4, 255]); // #F7F2E4
const LIMESTONE: Rgba<u8> = Rgba([0xEB, 0xDD, 0xBA, 255]); // #EBDDBA
const LIMESTONE_SHADE: Rgba<u8> = Rgba([0xD1, 0xC1, 0x9B, 255]);
const LEAF_GREEN: Rgba<u8> = Rgba([0x7B, 0xC6, 0x7A, 255]); // #7BC67A
const LIVING_GREEN: Rgba<u8> = Rgba([0x2D, 0x8A, 0x4E, 255]); // #2D8A4E
const FOREST_INK: Rgba<u8> = Rgba([0x1B, 0x5E, 0x20, 255]); // #1B5E20
const EARTH_INK: Rgba<u8> = Rgba([0x37, 0x4D, 0x32, 255]); // #374D32
const SUN_GOLD: Rgba<u8> = Rgba([0xF7, 0xC9, 0x48, 255]); // #F7C948
const PALE_GOLD: Rgba<u8> = Rgba([0xFF, 0xF0, 0xB8, 255]);
const WARM_OCHRE: Rgba<u8> = Rgba([0xC1, 0x8C, 0x35, 255]); // #C18C35
const SKY_BLUE: Rgba<u8> = Rgba([0x3A, 0x7B, 0xD5, 255]); // #3A7BD5
const SKY_LIGHT: Rgba<u8> = Rgba([0x96, 0xD2, 0xF5, 255]);
const SLATE_TEAL: Rgba<u8> = Rgba([0x4A, 0x7C, 0x8C, 255]); // #4A7C8C
const SLATE_TEAL_HI: Rgba<u8> = Rgba([0x72, 0xA4, 0xB4, 255]);
const SLATE_TEAL_DK: Rgba<u8> = Rgba([0x33, 0x5A, 0x67, 255]);
const TERRACOTTA: Rgba<u8> = Rgba([0xCA, 0x58, 0x15, 255]); // #CA5815
const SUNSET_ORANGE: Rgba<u8> = Rgba([0xFC, 0x8C, 0x3B, 255]); // #FC8C3B

fn with_alpha(c: Rgba<u8>, a: u8) -> Rgba<u8> {
    Rgba([c[0], c[1], c[2], a])
}

// ============================================================================
// Drawing Primitives (Ligne-Claire Vector Helpers)
// ============================================================================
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
        let out_c = (sc * sa + dc * da * (1.0 - sa)) / out_a;
        dst[i] = (out_c.clamp(0.0, 1.0) * 255.0) as u8;
    }
    dst[3] = (out_a.clamp(0.0, 1.0) * 255.0) as u8;
}

fn fill_ellipse(img: &mut RgbaImage, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgba<u8>) {
    if rx <= 0.0 || ry <= 0.0 {
        return;
    }
    let min_x = (cx - rx - 1.0).floor() as i32;
    let max_x = (cx + rx + 1.0).ceil() as i32;
    let min_y = (cy - ry - 1.0).floor() as i32;
    let max_y = (cy + ry + 1.0).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = (x as f32 + 0.5 - cx) / rx;
            let dy = (y as f32 + 0.5 - cy) / ry;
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

fn fill_radial_glow(img: &mut RgbaImage, cx: f32, cy: f32, r: f32, c: Rgba<u8>) {
    let min_x = (cx - r).floor() as i32;
    let max_x = (cx + r).ceil() as i32;
    let min_y = (cy - r).floor() as i32;
    let max_y = (cy + r).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < r {
                let t = 1.0 - dist / r;
                let a = (t * t * c[3] as f32) as u8;
                blend_pixel(img, x, y, Rgba([c[0], c[1], c[2], a]));
            }
        }
    }
}

fn fill_rect(img: &mut RgbaImage, x0: f32, y0: f32, w: f32, h: f32, c: Rgba<u8>) {
    let min_x = x0.floor() as i32;
    let max_x = (x0 + w).ceil() as i32;
    let min_y = y0.floor() as i32;
    let max_y = (y0 + h).ceil() as i32;
    for y in min_y..max_y {
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            if px >= x0 && px <= x0 + w && py >= y0 && py <= y0 + h {
                blend_pixel(img, x, y, c);
            }
        }
    }
}

fn draw_line_thick(
    img: &mut RgbaImage,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    radius: f32,
    c: Rgba<u8>,
) {
    let steps = ((x1 - x0).hypot(y1 - y0) * 2.5).max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = x0 + (x1 - x0) * t;
        let y = y0 + (y1 - y0) * t;
        fill_ellipse(img, x, y, radius, radius, c);
    }
}

fn draw_bezier_thick(
    img: &mut RgbaImage,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    r_start: f32,
    r_end: f32,
    c: Rgba<u8>,
) {
    let est = (p1.0 - p0.0).hypot(p1.1 - p0.1) + (p2.0 - p1.0).hypot(p2.1 - p1.1);
    let steps = (est * 2.5).max(12.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let u = 1.0 - t;
        let x = u * u * p0.0 + 2.0 * u * t * p1.0 + t * t * p2.0;
        let y = u * u * p0.1 + 2.0 * u * t * p1.1 + t * t * p2.1;
        let r = r_start + (r_end - r_start) * t;
        fill_ellipse(img, x, y, r, r, c);
    }
}

fn draw_arc_thick(
    img: &mut RgbaImage,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    start_a: f32,
    end_a: f32,
    radius: f32,
    c: Rgba<u8>,
) {
    let span = (end_a - start_a).abs();
    let steps = (span * rx.max(ry) * 2.5).max(16.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = start_a + (end_a - start_a) * t;
        let x = cx + a.cos() * rx;
        let y = cy + a.sin() * ry;
        fill_ellipse(img, x, y, radius, radius, c);
    }
}

fn fill_polygon_tri(
    img: &mut RgbaImage,
    ax: f32,
    ay: f32,
    bx: f32,
    by: f32,
    cx: f32,
    cy: f32,
    col: Rgba<u8>,
) {
    let min_x = ax.min(bx).min(cx).floor() as i32;
    let max_x = ax.max(bx).max(cx).ceil() as i32;
    let min_y = ay.min(by).min(cy).floor() as i32;
    let max_y = ay.max(by).max(cy).ceil() as i32;
    let area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay);
    if area.abs() < 0.001 {
        return;
    }
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let w0 = ((bx - ax) * (py - ay) - (px - ax) * (by - ay)) / area;
            let w1 = ((cx - bx) * (py - by) - (px - bx) * (cy - by)) / area;
            let w2 = ((ax - cx) * (py - cy) - (px - cx) * (ay - cy)) / area;
            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                blend_pixel(img, x, y, col);
            }
        }
    }
}

fn fill_quad(
    img: &mut RgbaImage,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    col: Rgba<u8>,
) {
    fill_polygon_tri(img, p0.0, p0.1, p1.0, p1.1, p2.0, p2.1, col);
    fill_polygon_tri(img, p0.0, p0.1, p2.0, p2.1, p3.0, p3.1, col);
}

fn fill_diamond(img: &mut RgbaImage, cx: f32, cy: f32, rx: f32, ry: f32, col: Rgba<u8>) {
    fill_quad(
        img,
        (cx, cy - ry),
        (cx + rx, cy),
        (cx, cy + ry),
        (cx - rx, cy),
        col,
    );
}

fn fill_arch(
    img: &mut RgbaImage,
    cx: f32,
    base_y: f32,
    half_w: f32,
    straight_h: f32,
    col: Rgba<u8>,
) {
    let arch_cy = base_y - straight_h;
    fill_rect(img, cx - half_w, arch_cy, half_w * 2.0, straight_h, col);
    fill_ellipse(img, cx, arch_cy, half_w, half_w, col);
}

fn draw_moss_cluster(img: &mut RgbaImage, cx: f32, cy: f32, scale: f32) {
    fill_ellipse(img, cx, cy, 4.4 * scale, 2.8 * scale, EARTH_INK);
    fill_ellipse(img, cx - 2.6 * scale, cy + 0.8 * scale, 3.0 * scale, 2.1 * scale, EARTH_INK);
    fill_ellipse(img, cx + 2.8 * scale, cy + 0.7 * scale, 3.0 * scale, 2.2 * scale, EARTH_INK);

    fill_ellipse(img, cx, cy, 3.4 * scale, 2.0 * scale, LIVING_GREEN);
    fill_ellipse(img, cx - 2.4 * scale, cy + 0.7 * scale, 2.2 * scale, 1.4 * scale, LIVING_GREEN);
    fill_ellipse(img, cx + 2.5 * scale, cy + 0.6 * scale, 2.2 * scale, 1.5 * scale, LIVING_GREEN);

    fill_ellipse(img, cx - 0.5 * scale, cy - 0.5 * scale, 2.2 * scale, 1.2 * scale, LEAF_GREEN);
    fill_ellipse(img, cx + 2.0 * scale, cy - 0.1 * scale, 1.4 * scale, 0.9 * scale, LEAF_GREEN);
}

// ============================================================================
// 1. Weavers (256x64 — 4 frames of 64x64)
// Cloaked pastoral/solarpunk travelers with neutral-ivory/warm-linen cloaks
// (so runtime set_color_mod tints them cleanly per player!), soft sun-hood /
// ivory mask, crisp #374D32 ink outlines, slender brass-and-solar-crystal staff.
// ============================================================================
fn draw_weaver_frame(img: &mut RgbaImage, ox: f32, oy: f32, frame: usize) {
    let bob = match frame {
        0 => 0.0,
        1 => -1.8,
        2 => 0.0,
        _ => 1.2,
    };
    let cloak_sway = match frame {
        0 => 0.0,
        1 => 2.2,
        2 => 0.0,
        _ => -2.2,
    };
    let step = match frame {
        0 => 0.0,
        1 => 2.0,
        2 => 0.0,
        _ => -2.0,
    };

    // Soft pastoral ground shadow
    fill_ellipse(img, ox + 32.0, oy + 57.5, 14.5, 4.0, with_alpha(EARTH_INK, 85));

    // Gentle sunlit aura
    fill_radial_glow(
        img,
        ox + 32.0,
        oy + 31.0 + bob,
        25.0,
        with_alpha(PALE_GOLD, 48),
    );

    // Slender brass-and-solar-crystal staff slung diagonally behind traveler
    let staff_x0 = ox + 13.0 - cloak_sway * 0.25;
    let staff_y0 = oy + 51.0 + bob;
    let staff_x1 = ox + 50.0 + cloak_sway * 0.25;
    let staff_y1 = oy + 12.0 + bob;
    draw_line_thick(img, staff_x0, staff_y0, staff_x1, staff_y1, 2.2, EARTH_INK);
    draw_line_thick(img, staff_x0, staff_y0, staff_x1, staff_y1, 1.15, WARM_OCHRE);
    draw_line_thick(
        img,
        staff_x0 + 4.0,
        staff_y0 - 4.0,
        staff_x1 - 3.0,
        staff_y1 + 3.0,
        0.55,
        SUN_GOLD,
    );

    // Brass finial cradle & glowing solar crystal at staff tip
    fill_radial_glow(img, staff_x1 + 1.5, staff_y1 - 1.5, 9.0, with_alpha(SUN_GOLD, 110));
    draw_arc_thick(
        img,
        staff_x1 + 0.5,
        staff_y1 - 0.5,
        4.6,
        4.6,
        0.4,
        3.6,
        1.5,
        EARTH_INK,
    );
    draw_arc_thick(
        img,
        staff_x1 + 0.5,
        staff_y1 - 0.5,
        4.6,
        4.6,
        0.5,
        3.5,
        0.8,
        SUN_GOLD,
    );
    fill_diamond(img, staff_x1 + 2.0, staff_y1 - 2.0, 4.0, 5.2, EARTH_INK);
    fill_diamond(img, staff_x1 + 2.0, staff_y1 - 2.0, 2.6, 3.6, SUN_GOLD);
    fill_diamond(img, staff_x1 + 1.7, staff_y1 - 2.3, 1.3, 1.9, CLOUD_WHITE);

    // Traveler boots beneath cloak
    draw_line_thick(
        img,
        ox + 28.0,
        oy + 49.0 + bob,
        ox + 26.5 + step,
        oy + 56.0,
        2.1,
        EARTH_INK,
    );
    draw_line_thick(
        img,
        ox + 36.0,
        oy + 49.0 + bob,
        ox + 37.5 - step,
        oy + 56.0,
        2.1,
        EARTH_INK,
    );
    fill_ellipse(img, ox + 26.5 + step, oy + 56.2, 2.8, 1.7, EARTH_INK);
    fill_ellipse(img, ox + 37.5 - step, oy + 56.2, 2.8, 1.7, EARTH_INK);

    // Flowing neutral-ivory / warm-linen cloak (tints cleanly with runtime set_color_mod)
    let hem_y = oy + 52.5 + bob;
    let hem_l = ox + 13.0 + cloak_sway;
    let hem_r = ox + 51.0 + cloak_sway;

    // Cloak outer silhouette in EARTH_INK (#374D32)
    fill_quad(
        img,
        (ox + 23.0, oy + 23.0 + bob),
        (ox + 41.0, oy + 23.0 + bob),
        (hem_r + 1.5, hem_y + 1.5),
        (hem_l - 1.5, hem_y + 1.5),
        EARTH_INK,
    );
    fill_ellipse(img, ox + 32.0 + cloak_sway * 0.85, hem_y + 0.8, 19.8, 3.6, EARTH_INK);

    // Shaded linen inner cloak
    fill_quad(
        img,
        (ox + 24.5, oy + 24.5 + bob),
        (ox + 39.5, oy + 24.5 + bob),
        (hem_r - 0.8, hem_y),
        (hem_l + 0.8, hem_y),
        LIMESTONE_SHADE,
    );
    fill_ellipse(img, ox + 32.0 + cloak_sway * 0.85, hem_y - 0.2, 18.0, 2.8, LIMESTONE_SHADE);

    // Warm limestone mid-cloak fold
    fill_quad(
        img,
        (ox + 25.5, oy + 25.0 + bob),
        (ox + 38.0, oy + 25.0 + bob),
        (ox + 46.5 + cloak_sway * 0.8, hem_y - 0.5),
        (ox + 16.5 + cloak_sway * 0.8, hem_y - 0.5),
        LIMESTONE,
    );

    // Sunlit cloud-white front drapery fold
    fill_polygon_tri(
        img,
        ox + 31.0,
        oy + 25.5 + bob,
        ox + 20.5 + cloak_sway * 0.55,
        hem_y - 1.0,
        ox + 37.5 + cloak_sway * 0.55,
        hem_y - 1.0,
        CLOUD_WHITE,
    );

    // Crisp ligne-claire vertical fold crease
    draw_line_thick(
        img,
        ox + 36.5,
        oy + 31.0 + bob,
        ox + 41.5 + cloak_sway * 0.7,
        hem_y - 1.5,
        0.75,
        with_alpha(EARTH_INK, 140),
    );
    // Warm subtle hem trim
    draw_line_thick(
        img,
        hem_l + 2.5,
        hem_y - 1.8,
        hem_r - 2.5,
        hem_y - 1.8,
        0.9,
        with_alpha(SUN_GOLD, 165),
    );

    // Draped traveler shoulder mantle / cowl
    fill_ellipse(img, ox + 32.0, oy + 28.0 + bob, 13.0, 6.2, EARTH_INK);
    fill_ellipse(img, ox + 32.0, oy + 27.6 + bob, 11.4, 4.9, LIMESTONE);
    fill_ellipse(img, ox + 30.5, oy + 26.8 + bob, 9.2, 3.6, CLOUD_WHITE);
    // Small brass cloak clasp
    fill_ellipse(img, ox + 32.0, oy + 28.5 + bob, 2.3, 2.3, EARTH_INK);
    fill_ellipse(img, ox + 32.0, oy + 28.5 + bob, 1.3, 1.3, SUN_GOLD);

    // Soft sun-hood (pointed pastoral hood in warm ivory/linen)
    fill_polygon_tri(
        img,
        ox + 32.0,
        oy + 4.5 + bob,
        ox + 17.5,
        oy + 23.0 + bob,
        ox + 46.5,
        oy + 23.0 + bob,
        EARTH_INK,
    );
    fill_ellipse(img, ox + 32.0, oy + 20.5 + bob, 13.8, 11.2, EARTH_INK);

    fill_polygon_tri(
        img,
        ox + 32.0,
        oy + 7.2 + bob,
        ox + 19.5,
        oy + 22.0 + bob,
        ox + 44.5,
        oy + 22.0 + bob,
        LIMESTONE,
    );
    fill_ellipse(img, ox + 32.0, oy + 20.2 + bob, 12.1, 9.5, LIMESTONE);
    // Sunlit left hood highlight
    fill_polygon_tri(
        img,
        ox + 31.8,
        oy + 7.6 + bob,
        ox + 20.5,
        oy + 21.0 + bob,
        ox + 33.5,
        oy + 21.0 + bob,
        CLOUD_WHITE,
    );
    fill_ellipse(img, ox + 29.8, oy + 19.0 + bob, 9.0, 7.6, CLOUD_WHITE);

    // Hood interior shadow framing the ivory mask
    fill_ellipse(img, ox + 32.0, oy + 21.8 + bob, 9.6, 7.4, EARTH_INK);

    // Smooth pastoral ivory mask
    fill_ellipse(img, ox + 32.0, oy + 21.8 + bob, 8.2, 6.2, LIMESTONE);
    fill_ellipse(img, ox + 31.0, oy + 20.9 + bob, 7.0, 5.0, CLOUD_WHITE);

    // Gentle expressive dark-forest eyes + sunlit glint
    fill_ellipse(img, ox + 28.5, oy + 22.0 + bob, 1.8, 2.5, EARTH_INK);
    fill_ellipse(img, ox + 35.5, oy + 22.0 + bob, 1.8, 2.5, EARTH_INK);
    fill_ellipse(img, ox + 28.2, oy + 21.1 + bob, 0.65, 0.65, PALE_GOLD);
    fill_ellipse(img, ox + 35.2, oy + 21.1 + bob, 0.65, 0.65, PALE_GOLD);
}

// ============================================================================
// 2. Units (192x192 — 4 rows x 4 frames of 48x48)
// Row 0: Courier    — Swift cloaked gliding messenger with wind-trail
// Row 1: IronGolem  — Moss-covered limestone & brass sentinel golem
// Row 2: PulseSpark — Radiant Sun Gold & Sky Blue solar wisp orb
// Row 3: SkyLantern — Warm paper & gold floating festival lantern
// ============================================================================
fn generate_units_sheet() -> RgbaImage {
    let mut img = RgbaImage::new(48 * 4, 48 * 4);

    for f in 0..4 {
        let ox = (f * 48) as f32;
        let phase = (f as f32 / 4.0) * TAU;
        let bob = phase.sin() * 2.2;

        // --------------------------------------------------------------------
        // Row 0: Courier — Swift cloaked gliding messenger with wind-trail
        // --------------------------------------------------------------------
        {
            let oy = 0.0;
            let trail_wave = phase.cos() * 2.5;

            // Soft sky-breeze glow
            fill_radial_glow(
                &mut img,
                ox + 25.0,
                oy + 24.0 + bob,
                18.0,
                with_alpha(SKY_LIGHT, 75),
            );

            // Sweeping wind-trail ribbons behind messenger
            draw_bezier_thick(
                &mut img,
                (ox + 22.0, oy + 21.0 + bob),
                (ox + 13.0, oy + 17.0 + trail_wave),
                (ox + 5.0, oy + 22.0 - trail_wave * 0.6),
                2.0,
                0.5,
                with_alpha(SKY_LIGHT, 210),
            );
            draw_bezier_thick(
                &mut img,
                (ox + 22.0, oy + 28.0 + bob),
                (ox + 14.0, oy + 32.0 - trail_wave),
                (ox + 6.5, oy + 29.0 + trail_wave * 0.5),
                1.8,
                0.45,
                with_alpha(CLOUD_WHITE, 215),
            );

            // Flowing gliding cloak silhouette (angled forward)
            fill_polygon_tri(
                &mut img,
                ox + 33.0,
                oy + 17.5 + bob,
                ox + 10.0,
                oy + 29.0 + bob + trail_wave * 0.4,
                ox + 33.5,
                oy + 34.0 + bob,
                EARTH_INK,
            );
            fill_polygon_tri(
                &mut img,
                ox + 31.8,
                oy + 19.2 + bob,
                ox + 13.5,
                oy + 28.5 + bob + trail_wave * 0.4,
                ox + 32.0,
                oy + 32.2 + bob,
                LIMESTONE,
            );
            fill_polygon_tri(
                &mut img,
                ox + 31.5,
                oy + 19.5 + bob,
                ox + 17.5,
                oy + 26.5 + bob + trail_wave * 0.3,
                ox + 31.5,
                oy + 29.5 + bob,
                CLOUD_WHITE,
            );

            // Slate-teal travel mantle across shoulders
            fill_polygon_tri(
                &mut img,
                ox + 32.5,
                oy + 18.0 + bob,
                ox + 19.5,
                oy + 24.5 + bob,
                ox + 33.0,
                oy + 25.5 + bob,
                SLATE_TEAL,
            );

            // Sunlit traveler hood & ivory face
            fill_ellipse(&mut img, ox + 31.5, oy + 18.5 + bob, 7.6, 7.2, EARTH_INK);
            fill_ellipse(&mut img, ox + 31.5, oy + 18.2 + bob, 6.1, 5.7, CLOUD_WHITE);
            fill_ellipse(&mut img, ox + 33.5, oy + 19.0 + bob, 4.0, 3.8, LIMESTONE);
            // Eye
            fill_ellipse(&mut img, ox + 34.2, oy + 18.8 + bob, 1.1, 1.5, EARTH_INK);

            // Golden message satchel / sun-scroll carried underneath
            fill_ellipse(&mut img, ox + 27.5, oy + 32.5 + bob, 5.2, 3.4, EARTH_INK);
            fill_ellipse(&mut img, ox + 27.5, oy + 32.5 + bob, 3.9, 2.3, SUN_GOLD);
            fill_ellipse(&mut img, ox + 27.0, oy + 31.8 + bob, 2.0, 1.1, PALE_GOLD);
        }

        // --------------------------------------------------------------------
        // Row 1: IronGolem — Moss-covered limestone & brass sentinel golem
        // --------------------------------------------------------------------
        {
            let oy = 48.0;
            let stomp = if f % 2 == 0 { 0.0 } else { -1.8 };
            let l_step = match f {
                1 => -2.0,
                3 => 1.5,
                _ => 0.0,
            };
            let r_step = -l_step;

            // Ground shadow
            fill_ellipse(&mut img, ox + 24.0, oy + 42.5, 14.5, 3.8, with_alpha(EARTH_INK, 95));

            // Sturdy stone-and-brass legs
            draw_line_thick(
                &mut img,
                ox + 18.0,
                oy + 33.0 + stomp,
                ox + 17.5,
                oy + 41.5 + l_step,
                3.4,
                EARTH_INK,
            );
            draw_line_thick(
                &mut img,
                ox + 18.0,
                oy + 33.0 + stomp,
                ox + 17.5,
                oy + 41.5 + l_step,
                2.0,
                LIMESTONE_SHADE,
            );
            draw_line_thick(
                &mut img,
                ox + 30.0,
                oy + 33.0 + stomp,
                ox + 30.5,
                oy + 41.5 + r_step,
                3.4,
                EARTH_INK,
            );
            draw_line_thick(
                &mut img,
                ox + 30.0,
                oy + 33.0 + stomp,
                ox + 30.5,
                oy + 41.5 + r_step,
                2.0,
                LIMESTONE_SHADE,
            );

            // Brass sentinel shoulder pauldrons
            fill_ellipse(&mut img, ox + 11.5, oy + 23.0 + stomp, 5.8, 7.2, EARTH_INK);
            fill_ellipse(&mut img, ox + 11.5, oy + 23.0 + stomp, 4.4, 5.7, WARM_OCHRE);
            fill_ellipse(&mut img, ox + 10.8, oy + 21.0 + stomp, 2.5, 3.0, SUN_GOLD);

            fill_ellipse(&mut img, ox + 36.5, oy + 23.0 + stomp, 5.8, 7.2, EARTH_INK);
            fill_ellipse(&mut img, ox + 36.5, oy + 23.0 + stomp, 4.4, 5.7, WARM_OCHRE);
            fill_ellipse(&mut img, ox + 35.8, oy + 21.0 + stomp, 2.5, 3.0, SUN_GOLD);

            // Carved rounded limestone torso
            fill_ellipse(&mut img, ox + 24.0, oy + 23.5 + stomp, 13.8, 14.2, EARTH_INK);
            fill_ellipse(&mut img, ox + 24.0, oy + 23.5 + stomp, 12.1, 12.5, LIMESTONE_SHADE);
            fill_ellipse(&mut img, ox + 23.0, oy + 22.0 + stomp, 10.5, 10.8, LIMESTONE);
            fill_ellipse(&mut img, ox + 21.2, oy + 19.5 + stomp, 6.2, 6.5, CLOUD_WHITE);

            // Brass waist belt & chest emblem
            fill_rect(&mut img, ox + 13.0, oy + 29.0 + stomp, 22.0, 4.0, EARTH_INK);
            fill_rect(&mut img, ox + 14.0, oy + 29.8 + stomp, 20.0, 2.4, SUN_GOLD);

            // Glowing solar sentinel visor
            fill_ellipse(&mut img, ox + 24.0, oy + 22.5 + stomp, 6.8, 2.8, EARTH_INK);
            fill_ellipse(&mut img, ox + 24.0, oy + 22.5 + stomp, 5.2, 1.7, SUN_GOLD);
            fill_ellipse(&mut img, ox + 24.0, oy + 22.3 + stomp, 2.6, 0.9, PALE_GOLD);

            // Lush moss cap draped over crown & right shoulder
            draw_moss_cluster(&mut img, ox + 24.0, oy + 11.2 + stomp, 1.35);
            draw_moss_cluster(&mut img, ox + 34.0, oy + 16.5 + stomp, 0.95);
        }

        // --------------------------------------------------------------------
        // Row 2: PulseSpark — Radiant Sun Gold & Sky Blue solar wisp orb
        // --------------------------------------------------------------------
        {
            let oy = 96.0;
            let pulse = 1.0 + 0.14 * phase.sin();

            // Outer Sky Blue radiance
            fill_radial_glow(
                &mut img,
                ox + 24.0,
                oy + 24.0,
                21.0 * pulse,
                with_alpha(SKY_BLUE, 135),
            );
            fill_radial_glow(
                &mut img,
                ox + 24.0,
                oy + 24.0,
                14.5 * pulse,
                with_alpha(SKY_LIGHT, 175),
            );

            // Delicate rotating solar-blue orbital arc
            draw_arc_thick(
                &mut img,
                ox + 24.0,
                oy + 24.0,
                13.0,
                13.0,
                phase,
                phase + PI * 1.15,
                1.2,
                with_alpha(SKY_LIGHT, 220),
            );
            draw_arc_thick(
                &mut img,
                ox + 24.0,
                oy + 24.0,
                13.0,
                13.0,
                phase + PI,
                phase + PI * 1.8,
                1.1,
                with_alpha(SUN_GOLD, 210),
            );

            // Two orbiting spark motes
            let m1x = ox + 24.0 + phase.cos() * 13.0;
            let m1y = oy + 24.0 + phase.sin() * 13.0;
            let m2x = ox + 24.0 + (phase + PI).cos() * 13.0;
            let m2y = oy + 24.0 + (phase + PI).sin() * 13.0;
            fill_ellipse(&mut img, m1x, m1y, 2.6, 2.6, SUN_GOLD);
            fill_ellipse(&mut img, m1x, m1y, 1.2, 1.2, CLOUD_WHITE);
            fill_ellipse(&mut img, m2x, m2y, 2.4, 2.4, SKY_LIGHT);
            fill_ellipse(&mut img, m2x, m2y, 1.1, 1.1, CLOUD_WHITE);

            // Inner Sun Gold starburst diamond
            fill_diamond(&mut img, ox + 24.0, oy + 24.0, 11.5 * pulse, 4.2 * pulse, SUN_GOLD);
            fill_diamond(&mut img, ox + 24.0, oy + 24.0, 4.2 * pulse, 11.5 * pulse, SUN_GOLD);
            fill_ellipse(&mut img, ox + 24.0, oy + 24.0, 7.2 * pulse, 7.2 * pulse, SUN_GOLD);
            fill_ellipse(&mut img, ox + 24.0, oy + 24.0, 4.8 * pulse, 4.8 * pulse, PALE_GOLD);
            fill_ellipse(&mut img, ox + 24.0, oy + 24.0, 2.6 * pulse, 2.6 * pulse, CLOUD_WHITE);
        }

        // --------------------------------------------------------------------
        // Row 3: SkyLantern — Warm paper & gold floating festival lantern
        // --------------------------------------------------------------------
        {
            let oy = 144.0;
            let flicker = 1.0 + 0.08 * (phase * 2.0).sin();

            // Warm golden festival glow
            fill_radial_glow(
                &mut img,
                ox + 24.0,
                oy + 20.5 + bob,
                21.0 * flicker,
                with_alpha(SUN_GOLD, 125),
            );

            // Hanging brass cradle & silk tassel
            draw_line_thick(
                &mut img,
                ox + 20.0,
                oy + 31.0 + bob,
                ox + 21.0,
                oy + 37.5 + bob,
                1.0,
                EARTH_INK,
            );
            draw_line_thick(
                &mut img,
                ox + 28.0,
                oy + 31.0 + bob,
                ox + 27.0,
                oy + 37.5 + bob,
                1.0,
                EARTH_INK,
            );
            fill_ellipse(&mut img, ox + 24.0, oy + 38.0 + bob, 4.8, 2.8, EARTH_INK);
            fill_ellipse(&mut img, ox + 24.0, oy + 38.0 + bob, 3.6, 1.8, WARM_OCHRE);
            draw_line_thick(
                &mut img,
                ox + 24.0,
                oy + 40.0 + bob,
                ox + 24.0 + phase.cos() * 1.5,
                oy + 44.5 + bob,
                1.1,
                TERRACOTTA,
            );

            // Paper lantern body (warm sunlit cream, gold, sunset orange)
            fill_ellipse(&mut img, ox + 24.0, oy + 19.5 + bob, 13.4, 14.0, EARTH_INK);
            fill_ellipse(&mut img, ox + 24.0, oy + 19.5 + bob, 11.7, 12.3, TERRACOTTA);
            fill_ellipse(&mut img, ox + 24.0, oy + 18.8 + bob, 10.6, 11.4, SUNSET_ORANGE);
            fill_ellipse(&mut img, ox + 24.0, oy + 18.5 + bob, 8.2, 10.6, SUN_GOLD);
            fill_ellipse(
                &mut img,
                ox + 24.0,
                oy + 18.2 + bob,
                4.8 * flicker,
                8.2 * flicker,
                PALE_GOLD,
            );
            fill_ellipse(
                &mut img,
                ox + 24.0,
                oy + 18.5 + bob,
                2.5 * flicker,
                4.8 * flicker,
                CLOUD_WHITE,
            );

            // Delicate curved paper ribs
            draw_arc_thick(
                &mut img,
                ox + 24.0,
                oy + 19.5 + bob,
                6.2,
                11.8,
                -FRAC_PI_2 + 0.2,
                FRAC_PI_2 - 0.2,
                0.65,
                with_alpha(EARTH_INK, 145),
            );
            draw_arc_thick(
                &mut img,
                ox + 24.0,
                oy + 19.5 + bob,
                6.2,
                11.8,
                FRAC_PI_2 + 0.2,
                PI + FRAC_PI_2 - 0.2,
                0.65,
                with_alpha(EARTH_INK, 145),
            );

            // Top & bottom brass rims
            fill_rect(&mut img, ox + 17.5, oy + 5.5 + bob, 13.0, 3.2, EARTH_INK);
            fill_rect(&mut img, ox + 18.5, oy + 6.3 + bob, 11.0, 1.7, SUN_GOLD);
            fill_rect(&mut img, ox + 18.0, oy + 30.8 + bob, 12.0, 3.0, EARTH_INK);
            fill_rect(&mut img, ox + 19.0, oy + 31.5 + bob, 10.0, 1.6, WARM_OCHRE);
        }
    }
    img
}

// ============================================================================
// 3. Structures (384x64 — 6 tiles of 64x64)
// 0: Foundry     — Sunlit limestone keep with slate-teal gabled roof & golden solar-glass window
// 1: BellShrine  — Open alabaster belfry arch with hanging warm bronze bell & ivy trim
// 2: BridgeValve — Carved limestone river-wheel pillar with Clean Sky Blue water glyph
// 3: GateLock    — Moss-draped stone arch post with Sun Gold sundial seal
// 4: AnchorPylon — Tall weathered ivory monolith with sky-blue etched rune
// 5: CentralLoom — Grand ivory-spired hilltop citadel with slate-teal spires & golden sun-ring
// ============================================================================
fn generate_structures_sheet() -> RgbaImage {
    let mut img = RgbaImage::new(64 * 6, 64);

    // ------------------------------------------------------------------------
    // Tile 0: Foundry — Sunlit limestone keep + slate-teal gabled roof + solar window
    // ------------------------------------------------------------------------
    {
        let ox = 0.0;
        fill_radial_glow(&mut img, ox + 32.0, 33.0, 29.0, with_alpha(SUN_GOLD, 85));

        // Base grassy stone plinth
        fill_ellipse(&mut img, ox + 32.0, 56.0, 24.0, 5.0, with_alpha(EARTH_INK, 90));
        fill_rect(&mut img, ox + 11.0, 51.0, 42.0, 6.0, EARTH_INK);
        fill_rect(&mut img, ox + 12.5, 52.2, 39.0, 3.6, LIMESTONE_SHADE);

        // Limestone keep walls (lit left, shaded right)
        fill_rect(&mut img, ox + 14.0, 26.0, 36.0, 27.0, EARTH_INK);
        fill_rect(&mut img, ox + 15.8, 27.5, 32.4, 24.2, LIMESTONE);
        fill_rect(&mut img, ox + 15.8, 27.5, 18.0, 24.2, CLOUD_WHITE);
        // Side stone buttresses
        fill_rect(&mut img, ox + 11.5, 34.0, 5.5, 19.0, EARTH_INK);
        fill_rect(&mut img, ox + 12.8, 35.3, 3.2, 16.5, CLOUD_WHITE);
        fill_rect(&mut img, ox + 47.0, 34.0, 5.5, 19.0, EARTH_INK);
        fill_rect(&mut img, ox + 48.0, 35.3, 3.2, 16.5, LIMESTONE_SHADE);

        // Slate-teal gabled roof
        fill_polygon_tri(&mut img, ox + 32.0, 7.0, ox + 8.0, 29.5, ox + 56.0, 29.5, EARTH_INK);
        fill_polygon_tri(&mut img, ox + 32.0, 10.0, ox + 11.5, 28.0, ox + 52.5, 28.0, SLATE_TEAL);
        fill_polygon_tri(&mut img, ox + 32.0, 10.0, ox + 11.5, 28.0, ox + 32.0, 28.0, SLATE_TEAL_HI);
        // Golden solar roof finial
        draw_line_thick(&mut img, ox + 32.0, 4.0, ox + 32.0, 10.5, 1.4, EARTH_INK);
        fill_ellipse(&mut img, ox + 32.0, 5.0, 2.4, 2.4, SUN_GOLD);

        // Tall arched golden solar-glass window
        fill_arch(&mut img, ox + 32.0, 50.0, 8.2, 11.0, EARTH_INK);
        fill_arch(&mut img, ox + 32.0, 49.0, 6.6, 10.0, SUN_GOLD);
        fill_arch(&mut img, ox + 32.0, 47.5, 4.2, 7.5, PALE_GOLD);
        // Window mullions
        draw_line_thick(&mut img, ox + 32.0, 32.5, ox + 32.0, 49.0, 0.8, EARTH_INK);
        draw_line_thick(&mut img, ox + 25.5, 40.5, ox + 38.5, 40.5, 0.8, EARTH_INK);

        // Pastoral ivy touches at corners
        draw_moss_cluster(&mut img, ox + 15.0, 52.0, 0.95);
        draw_moss_cluster(&mut img, ox + 49.0, 52.0, 0.95);
    }

    // ------------------------------------------------------------------------
    // Tile 1: BellShrine — Open alabaster belfry arch + hanging bronze bell + ivy
    // ------------------------------------------------------------------------
    {
        let ox = 64.0;
        fill_radial_glow(&mut img, ox + 32.0, 32.0, 28.0, with_alpha(PALE_GOLD, 85));

        // Ground shadow & stepped alabaster plinth
        fill_ellipse(&mut img, ox + 32.0, 57.0, 22.0, 4.5, with_alpha(EARTH_INK, 85));
        fill_rect(&mut img, ox + 12.0, 51.0, 40.0, 6.5, EARTH_INK);
        fill_rect(&mut img, ox + 13.5, 52.3, 37.0, 4.0, LIMESTONE);
        fill_rect(&mut img, ox + 15.0, 47.0, 34.0, 5.5, EARTH_INK);
        fill_rect(&mut img, ox + 16.5, 48.2, 31.0, 3.2, CLOUD_WHITE);

        // Belfry outer arch structure
        fill_arch(&mut img, ox + 32.0, 48.0, 17.5, 22.0, EARTH_INK);
        fill_arch(&mut img, ox + 32.0, 47.0, 15.5, 21.0, LIMESTONE);
        fill_arch(&mut img, ox + 30.5, 47.0, 13.8, 21.0, CLOUD_WHITE);

        // Open belfry interior (clear sky/pastel backdrop inside the arch)
        fill_arch(&mut img, ox + 32.0, 47.5, 10.6, 18.5, EARTH_INK);
        fill_arch(&mut img, ox + 32.0, 47.0, 9.2, 17.5, with_alpha(SKY_LIGHT, 210));

        // Small slate-teal cap roof atop the belfry
        fill_polygon_tri(&mut img, ox + 32.0, 4.5, ox + 17.5, 15.5, ox + 46.5, 15.5, EARTH_INK);
        fill_polygon_tri(&mut img, ox + 32.0, 7.0, ox + 20.5, 14.2, ox + 43.5, 14.2, SLATE_TEAL);
        fill_polygon_tri(&mut img, ox + 32.0, 7.0, ox + 20.5, 14.2, ox + 32.0, 14.2, SLATE_TEAL_HI);
        fill_ellipse(&mut img, ox + 32.0, 5.0, 2.0, 2.0, SUN_GOLD);

        // Hanging warm bronze bell inside arch
        draw_line_thick(&mut img, ox + 32.0, 20.0, ox + 32.0, 26.0, 1.3, EARTH_INK);
        fill_polygon_tri(&mut img, ox + 32.0, 23.0, ox + 22.5, 40.5, ox + 41.5, 40.5, EARTH_INK);
        fill_ellipse(&mut img, ox + 32.0, 29.0, 6.2, 6.2, EARTH_INK);
        fill_polygon_tri(&mut img, ox + 32.0, 25.0, ox + 24.5, 39.0, ox + 39.5, 39.0, WARM_OCHRE);
        fill_ellipse(&mut img, ox + 32.0, 29.2, 4.7, 4.7, WARM_OCHRE);
        fill_polygon_tri(&mut img, ox + 31.2, 26.0, ox + 26.5, 38.0, ox + 33.0, 38.0, SUN_GOLD);
        // Ivory bell clapper
        fill_ellipse(&mut img, ox + 32.0, 41.2, 2.6, 2.6, EARTH_INK);
        fill_ellipse(&mut img, ox + 32.0, 41.2, 1.5, 1.5, CLOUD_WHITE);

        // Draped ivy trim along arch shoulders
        draw_moss_cluster(&mut img, ox + 19.5, 18.0, 1.0);
        draw_moss_cluster(&mut img, ox + 44.5, 18.5, 0.95);
        draw_moss_cluster(&mut img, ox + 16.5, 25.5, 0.75);
    }

    // ------------------------------------------------------------------------
    // Tile 2: BridgeValve — Carved limestone river-wheel pillar + Sky Blue water glyph
    // ------------------------------------------------------------------------
    {
        let ox = 128.0;
        fill_radial_glow(&mut img, ox + 32.0, 32.0, 28.0, with_alpha(SKY_BLUE, 95));

        // Gentle water ripple base
        fill_ellipse(&mut img, ox + 32.0, 55.5, 23.5, 5.2, with_alpha(SKY_BLUE, 150));
        draw_arc_thick(&mut img, ox + 32.0, 55.5, 19.0, 3.5, 0.2, PI - 0.2, 1.0, SKY_LIGHT);

        // Carved limestone pillar pedestal
        fill_rect(&mut img, ox + 20.0, 38.0, 24.0, 18.0, EARTH_INK);
        fill_rect(&mut img, ox + 21.8, 39.5, 20.4, 15.2, LIMESTONE);
        fill_rect(&mut img, ox + 21.8, 39.5, 11.0, 15.2, CLOUD_WHITE);

        // Outer limestone wheel rim
        fill_ellipse(&mut img, ox + 32.0, 29.0, 21.5, 21.5, EARTH_INK);
        fill_ellipse(&mut img, ox + 32.0, 29.0, 19.2, 19.2, LIMESTONE);
        fill_ellipse(&mut img, ox + 30.8, 27.8, 17.2, 17.2, CLOUD_WHITE);

        // Brass river-wheel ring & 8 paddles/spokes
        fill_ellipse(&mut img, ox + 32.0, 29.0, 15.5, 15.5, EARTH_INK);
        fill_ellipse(&mut img, ox + 32.0, 29.0, 13.6, 13.6, SLATE_TEAL_DK);
        for i in 0..4 {
            let a = i as f32 * FRAC_PI_2 + 0.39;
            draw_line_thick(
                &mut img,
                ox + 32.0 - a.cos() * 14.5,
                29.0 - a.sin() * 14.5,
                ox + 32.0 + a.cos() * 14.5,
                29.0 + a.sin() * 14.5,
                2.0,
                EARTH_INK,
            );
            draw_line_thick(
                &mut img,
                ox + 32.0 - a.cos() * 14.0,
                29.0 - a.sin() * 14.0,
                ox + 32.0 + a.cos() * 14.0,
                29.0 + a.sin() * 14.0,
                1.1,
                SUN_GOLD,
            );
        }

        // Clean Sky Blue water glyph centerpiece
        fill_ellipse(&mut img, ox + 32.0, 29.0, 8.8, 8.8, EARTH_INK);
        fill_ellipse(&mut img, ox + 32.0, 29.0, 7.2, 7.2, SKY_BLUE);
        // Water-drop / wave glyph inside
        fill_polygon_tri(&mut img, ox + 32.0, 23.0, ox + 28.0, 30.5, ox + 36.0, 30.5, SKY_LIGHT);
        fill_ellipse(&mut img, ox + 32.0, 30.8, 4.0, 3.6, SKY_LIGHT);
        fill_ellipse(&mut img, ox + 31.0, 29.8, 1.5, 1.5, CLOUD_WHITE);
    }

    // ------------------------------------------------------------------------
    // Tile 3: GateLock — Moss-draped stone arch post + Sun Gold sundial seal
    // ------------------------------------------------------------------------
    {
        let ox = 192.0;
        fill_radial_glow(&mut img, ox + 32.0, 32.0, 27.0, with_alpha(SUN_GOLD, 85));

        // Ground shadow
        fill_ellipse(&mut img, ox + 32.0, 56.5, 22.0, 4.5, with_alpha(EARTH_INK, 90));

        // Carved stone arch post
        fill_arch(&mut img, ox + 32.0, 54.0, 19.5, 25.0, EARTH_INK);
        fill_arch(&mut img, ox + 32.0, 52.5, 17.5, 24.0, LIMESTONE_SHADE);
        fill_arch(&mut img, ox + 30.8, 52.5, 16.0, 24.0, LIMESTONE);
        fill_arch(&mut img, ox + 29.5, 51.5, 12.0, 22.0, CLOUD_WHITE);

        // Recessed stone panel lines
        draw_line_thick(&mut img, ox + 15.0, 49.0, ox + 49.0, 49.0, 1.0, with_alpha(EARTH_INK, 140));

        // Prominent Sun Gold sundial seal at center
        fill_ellipse(&mut img, ox + 32.0, 33.5, 13.8, 13.8, EARTH_INK);
        fill_ellipse(&mut img, ox + 32.0, 33.5, 12.0, 12.0, WARM_OCHRE);
        fill_ellipse(&mut img, ox + 32.0, 33.5, 10.2, 10.2, SUN_GOLD);
        fill_ellipse(&mut img, ox + 31.2, 32.7, 7.6, 7.6, PALE_GOLD);

        // Sundial radial hour ticks
        for i in 0..8 {
            let a = i as f32 * (TAU / 8.0);
            draw_line_thick(
                &mut img,
                ox + 32.0 + a.cos() * 6.5,
                33.5 + a.sin() * 6.5,
                ox + 32.0 + a.cos() * 10.4,
                33.5 + a.sin() * 10.4,
                0.85,
                EARTH_INK,
            );
        }
        // Sundial gnomon pointer
        fill_polygon_tri(&mut img, ox + 32.0, 24.5, ox + 29.5, 34.5, ox + 34.5, 34.5, EARTH_INK);
        fill_polygon_tri(&mut img, ox + 32.0, 26.5, ox + 30.8, 33.8, ox + 33.2, 33.8, TERRACOTTA);
        fill_ellipse(&mut img, ox + 32.0, 33.5, 2.2, 2.2, EARTH_INK);
        fill_ellipse(&mut img, ox + 32.0, 33.5, 1.1, 1.1, CLOUD_WHITE);

        // Lush moss draped over arch crown & flanks
        draw_moss_cluster(&mut img, ox + 32.0, 12.0, 1.45);
        draw_moss_cluster(&mut img, ox + 20.0, 16.5, 1.1);
        draw_moss_cluster(&mut img, ox + 44.5, 17.5, 1.0);
        draw_moss_cluster(&mut img, ox + 16.0, 52.0, 0.9);
        draw_moss_cluster(&mut img, ox + 48.0, 52.0, 0.9);
    }

    // ------------------------------------------------------------------------
    // Tile 4: AnchorPylon — Tall weathered ivory monolith + sky-blue etched rune
    // ------------------------------------------------------------------------
    {
        let ox = 256.0;
        fill_radial_glow(&mut img, ox + 32.0, 31.0, 30.0, with_alpha(SKY_BLUE, 105));

        // Ground shadow & mossy base
        fill_ellipse(&mut img, ox + 32.0, 57.0, 19.0, 4.2, with_alpha(EARTH_INK, 90));
        fill_rect(&mut img, ox + 16.0, 51.0, 32.0, 6.0, EARTH_INK);
        fill_rect(&mut img, ox + 17.5, 52.2, 29.0, 3.6, LIMESTONE_SHADE);

        // Tapered weathered ivory monolith
        fill_quad(
            &mut img,
            (ox + 26.5, 11.0),
            (ox + 37.5, 11.0),
            (ox + 45.0, 52.5),
            (ox + 19.0, 52.5),
            EARTH_INK,
        );
        fill_polygon_tri(&mut img, ox + 32.0, 4.5, ox + 26.0, 12.0, ox + 38.0, 12.0, EARTH_INK);

        // Lit left facet & warm shaded right facet
        fill_quad(
            &mut img,
            (ox + 27.8, 12.2),
            (ox + 32.0, 12.2),
            (ox + 32.0, 51.0),
            (ox + 21.0, 51.0),
            CLOUD_WHITE,
        );
        fill_polygon_tri(&mut img, ox + 32.0, 6.8, ox + 27.6, 12.5, ox + 32.0, 12.5, CLOUD_WHITE);

        fill_quad(
            &mut img,
            (ox + 32.0, 12.2),
            (ox + 36.2, 12.2),
            (ox + 43.0, 51.0),
            (ox + 32.0, 51.0),
            LIMESTONE,
        );
        fill_polygon_tri(&mut img, ox + 32.0, 6.8, ox + 32.0, 12.5, ox + 36.4, 12.5, LIMESTONE);

        // Etched Clean Sky Blue vertical rune
        fill_radial_glow(&mut img, ox + 32.0, 30.0, 12.0, with_alpha(SKY_LIGHT, 120));
        fill_diamond(&mut img, ox + 32.0, 26.5, 6.2, 10.2, EARTH_INK);
        fill_diamond(&mut img, ox + 32.0, 26.5, 4.6, 8.2, SKY_BLUE);
        fill_diamond(&mut img, ox + 32.0, 26.5, 2.4, 4.6, SKY_LIGHT);
        draw_line_thick(&mut img, ox + 32.0, 36.0, ox + 32.0, 46.0, 1.4, SKY_BLUE);
        draw_line_thick(&mut img, ox + 28.0, 41.5, ox + 32.0, 38.0, 1.1, SKY_BLUE);
        draw_line_thick(&mut img, ox + 36.0, 41.5, ox + 32.0, 38.0, 1.1, SKY_BLUE);

        // Moss tufts around base
        draw_moss_cluster(&mut img, ox + 20.0, 52.0, 1.0);
        draw_moss_cluster(&mut img, ox + 44.0, 52.5, 0.9);
    }

    // ------------------------------------------------------------------------
    // Tile 5: CentralLoom — Grand ivory-spired hilltop citadel + slate-teal spires
    //         + golden sun-ring (inspired by Another Architecture.jpg & jpg(2))
    // ------------------------------------------------------------------------
    {
        let ox = 320.0;

        // Luminous golden-sun aura behind citadel
        fill_radial_glow(&mut img, ox + 32.0, 30.0, 31.0, with_alpha(SUN_GOLD, 115));

        // Golden Sun-Ring framing the grand spires
        draw_arc_thick(&mut img, ox + 32.0, 28.0, 23.5, 23.5, 0.0, TAU, 2.2, EARTH_INK);
        draw_arc_thick(&mut img, ox + 32.0, 28.0, 23.5, 23.5, 0.0, TAU, 1.35, SUN_GOLD);
        draw_arc_thick(&mut img, ox + 32.0, 28.0, 23.5, 23.5, -2.5, -0.6, 0.7, PALE_GOLD);

        // Verdant hilltop foundation
        fill_ellipse(&mut img, ox + 32.0, 54.0, 26.5, 8.5, EARTH_INK);
        fill_ellipse(&mut img, ox + 32.0, 54.0, 24.8, 7.0, LIVING_GREEN);
        fill_ellipse(&mut img, ox + 30.0, 52.2, 20.5, 5.2, LEAF_GREEN);

        // Lower ivory terrace wall
        fill_rect(&mut img, ox + 12.0, 43.0, 40.0, 11.0, EARTH_INK);
        fill_rect(&mut img, ox + 13.5, 44.3, 37.0, 8.4, LIMESTONE);
        fill_rect(&mut img, ox + 13.5, 44.3, 21.0, 8.4, CLOUD_WHITE);

        // Left flanking spire tower
        fill_rect(&mut img, ox + 15.0, 27.0, 11.0, 21.0, EARTH_INK);
        fill_rect(&mut img, ox + 16.3, 28.2, 8.4, 18.8, CLOUD_WHITE);
        fill_polygon_tri(&mut img, ox + 20.5, 13.0, ox + 13.5, 28.5, ox + 27.5, 28.5, EARTH_INK);
        fill_polygon_tri(&mut img, ox + 20.5, 15.8, ox + 15.2, 27.5, ox + 25.8, 27.5, SLATE_TEAL);
        fill_polygon_tri(&mut img, ox + 20.5, 15.8, ox + 15.2, 27.5, ox + 20.5, 27.5, SLATE_TEAL_HI);

        // Right flanking spire tower
        fill_rect(&mut img, ox + 38.0, 27.0, 11.0, 21.0, EARTH_INK);
        fill_rect(&mut img, ox + 39.3, 28.2, 8.4, 18.8, LIMESTONE);
        fill_polygon_tri(&mut img, ox + 43.5, 13.0, ox + 36.5, 28.5, ox + 50.5, 28.5, EARTH_INK);
        fill_polygon_tri(&mut img, ox + 43.5, 15.8, ox + 38.2, 27.5, ox + 48.8, 27.5, SLATE_TEAL);
        fill_polygon_tri(&mut img, ox + 43.5, 15.8, ox + 38.2, 27.5, ox + 43.5, 27.5, SLATE_TEAL_HI);

        // Grand central ivory cathedral tower
        fill_rect(&mut img, ox + 24.0, 20.0, 16.0, 32.0, EARTH_INK);
        fill_rect(&mut img, ox + 25.5, 21.4, 13.0, 29.4, LIMESTONE);
        fill_rect(&mut img, ox + 25.5, 21.4, 7.2, 29.4, CLOUD_WHITE);

        // Central tall slate-teal spire & golden needle
        fill_polygon_tri(&mut img, ox + 32.0, 3.0, ox + 22.5, 21.5, ox + 41.5, 21.5, EARTH_INK);
        fill_polygon_tri(&mut img, ox + 32.0, 6.2, ox + 24.5, 20.4, ox + 39.5, 20.4, SLATE_TEAL);
        fill_polygon_tri(&mut img, ox + 32.0, 6.2, ox + 24.5, 20.4, ox + 32.0, 20.4, SLATE_TEAL_HI);
        fill_ellipse(&mut img, ox + 32.0, 4.0, 2.0, 2.0, SUN_GOLD);

        // Arched golden cathedral window & rose window
        fill_arch(&mut img, ox + 32.0, 49.0, 4.4, 10.5, EARTH_INK);
        fill_arch(&mut img, ox + 32.0, 48.0, 3.2, 9.2, SUN_GOLD);
        fill_arch(&mut img, ox + 32.0, 47.0, 1.8, 6.5, PALE_GOLD);
        fill_ellipse(&mut img, ox + 32.0, 28.5, 3.5, 3.5, EARTH_INK);
        fill_ellipse(&mut img, ox + 32.0, 28.5, 2.3, 2.3, SUN_GOLD);
    }

    img
}

// ============================================================================
// 4. Warden (256x128 — 2 frames of 128x128)
// Serene yet awe-inspiring winged ivory-and-gold guardian spirit with flowing
// solar ribbons and emerald/gold halo.
// ============================================================================
fn generate_warden_sheet() -> RgbaImage {
    let mut img = RgbaImage::new(256, 128);

    for f in 0..2 {
        let ox = (f * 128) as f32;
        let shift = if f == 0 { 0.0 } else { -3.5 };
        let wing_lift = if f == 0 { 0.0 } else { -6.5 };
        let ribbon_wave = if f == 0 { 0.0 } else { 5.5 };

        // Radiant warm solar & emerald atmospheric aura
        fill_radial_glow(
            &mut img,
            ox + 64.0,
            58.0 + shift,
            58.0,
            with_alpha(SUN_GOLD, 85),
        );
        fill_radial_glow(
            &mut img,
            ox + 64.0,
            44.0 + shift,
            38.0,
            with_alpha(LEAF_GREEN, 75),
        );

        // --------------------------------------------------------------------
        // Emerald & Gold Halo behind the Guardian's crown
        // --------------------------------------------------------------------
        let halo_cx = ox + 64.0;
        let halo_cy = 39.0 + shift;

        // Golden outer sun-rays
        for i in 0..12 {
            let a = i as f32 * (TAU / 12.0) + if f == 0 { 0.0 } else { 0.12 };
            let r_in = 22.0;
            let r_out = if i % 2 == 0 { 29.5 } else { 26.0 };
            draw_line_thick(
                &mut img,
                halo_cx + a.cos() * r_in,
                halo_cy + a.sin() * r_in,
                halo_cx + a.cos() * r_out,
                halo_cy + a.sin() * r_out,
                1.9,
                EARTH_INK,
            );
            draw_line_thick(
                &mut img,
                halo_cx + a.cos() * r_in,
                halo_cy + a.sin() * r_in,
                halo_cx + a.cos() * r_out,
                halo_cy + a.sin() * r_out,
                1.0,
                SUN_GOLD,
            );
        }

        // Outer Gold Halo Ring
        draw_arc_thick(&mut img, halo_cx, halo_cy, 23.0, 23.0, 0.0, TAU, 3.0, EARTH_INK);
        draw_arc_thick(&mut img, halo_cx, halo_cy, 23.0, 23.0, 0.0, TAU, 1.8, SUN_GOLD);
        draw_arc_thick(&mut img, halo_cx, halo_cy, 23.0, 23.0, -2.4, -0.7, 0.8, PALE_GOLD);

        // Inner Emerald Ring
        draw_arc_thick(&mut img, halo_cx, halo_cy, 17.0, 17.0, 0.0, TAU, 2.4, FOREST_INK);
        draw_arc_thick(&mut img, halo_cx, halo_cy, 17.0, 17.0, 0.0, TAU, 1.3, LEAF_GREEN);

        // --------------------------------------------------------------------
        // Flowing Solar Ribbons curving out behind wings
        // --------------------------------------------------------------------
        for side in [-1.0_f32, 1.0] {
            let s0 = (ox + 64.0 + side * 14.0, 56.0 + shift);
            let s1 = (ox + 64.0 + side * 46.0, 74.0 + shift - ribbon_wave * side);
            let s2 = (ox + 64.0 + side * 34.0, 114.0 + shift + ribbon_wave * 0.5);
            draw_bezier_thick(&mut img, s0, s1, s2, 4.2, 1.6, EARTH_INK);
            draw_bezier_thick(&mut img, s0, s1, s2, 2.8, 0.9, SUN_GOLD);
            draw_bezier_thick(&mut img, s0, s1, s2, 1.3, 0.4, PALE_GOLD);

            let r0 = (ox + 64.0 + side * 18.0, 48.0 + shift);
            let r1 = (ox + 64.0 + side * 52.0, 34.0 + wing_lift * 0.5);
            let r2 = (ox + 64.0 + side * 58.0, 68.0 + shift + ribbon_wave);
            draw_bezier_thick(&mut img, r0, r1, r2, 3.2, 1.2, EARTH_INK);
            draw_bezier_thick(&mut img, r0, r1, r2, 1.9, 0.6, SUNSET_ORANGE);
        }

        // --------------------------------------------------------------------
        // Sweeping Ivory & Gold Feathered Wings (3 tiers per side)
        // --------------------------------------------------------------------
        for side in [-1.0_f32, 1.0] {
            // Upper primary wing plume
            let root = (ox + 64.0 + side * 14.0, 52.0 + shift);
            let tip1 = (ox + 64.0 + side * 59.0, 26.0 + shift + wing_lift);
            let mid1 = (ox + 64.0 + side * 44.0, 50.0 + shift + wing_lift * 0.4);
            fill_polygon_tri(&mut img, root.0, root.1, tip1.0, tip1.1, mid1.0, mid1.1, EARTH_INK);
            fill_polygon_tri(
                &mut img,
                root.0 + side * 2.0,
                root.1 + 1.0,
                tip1.0 - side * 4.5,
                tip1.1 + 3.5,
                mid1.0 - side * 2.5,
                mid1.1 - 2.0,
                CLOUD_WHITE,
            );
            // Gold feather leading edge
            draw_line_thick(
                &mut img,
                root.0 + side * 3.0,
                root.1 - 1.5,
                tip1.0 - side * 2.5,
                tip1.1 + 2.0,
                2.0,
                SUN_GOLD,
            );

            // Mid secondary wing plume
            let tip2 = (ox + 64.0 + side * 54.0, 52.0 + shift + wing_lift * 0.55);
            let mid2 = (ox + 64.0 + side * 36.0, 68.0 + shift + wing_lift * 0.2);
            fill_polygon_tri(&mut img, root.0, root.1 + 5.0, tip2.0, tip2.1, mid2.0, mid2.1, EARTH_INK);
            fill_polygon_tri(
                &mut img,
                root.0 + side * 2.0,
                root.1 + 6.0,
                tip2.0 - side * 4.0,
                tip2.1 + 1.0,
                mid2.0 - side * 2.0,
                mid2.1 - 2.0,
                LIMESTONE,
            );

            // Lower tertiary wing plume
            let tip3 = (ox + 64.0 + side * 44.0, 74.0 + shift + wing_lift * 0.25);
            let mid3 = (ox + 64.0 + side * 24.0, 82.0 + shift);
            fill_polygon_tri(&mut img, root.0, root.1 + 11.0, tip3.0, tip3.1, mid3.0, mid3.1, EARTH_INK);
            fill_polygon_tri(
                &mut img,
                root.0 + side * 2.0,
                root.1 + 12.0,
                tip3.0 - side * 3.5,
                tip3.1 - 0.5,
                mid3.0 - side * 1.5,
                mid3.1 - 2.0,
                CLOUD_WHITE,
            );
        }

        // --------------------------------------------------------------------
        // Serene Ivory & Gold Robed Guardian Form
        // --------------------------------------------------------------------
        // Flowing tapered alabaster robe
        fill_polygon_tri(
            &mut img,
            ox + 64.0,
            118.0 + shift,
            ox + 42.0,
            52.0 + shift,
            ox + 86.0,
            52.0 + shift,
            EARTH_INK,
        );
        fill_ellipse(&mut img, ox + 64.0, 56.0 + shift, 22.0, 14.0, EARTH_INK);

        fill_polygon_tri(
            &mut img,
            ox + 64.0,
            113.5 + shift,
            ox + 45.0,
            54.0 + shift,
            ox + 83.0,
            54.0 + shift,
            LIMESTONE,
        );
        fill_ellipse(&mut img, ox + 64.0, 56.0 + shift, 19.5, 11.8, LIMESTONE);

        // Sunlit ivory central drapery
        fill_polygon_tri(
            &mut img,
            ox + 64.0,
            110.0 + shift,
            ox + 51.0,
            54.0 + shift,
            ox + 77.0,
            54.0 + shift,
            CLOUD_WHITE,
        );

        // Ceremonial Slate-Teal & Sun Gold stole down the center
        fill_quad(
            &mut img,
            (ox + 58.0, 56.0 + shift),
            (ox + 70.0, 56.0 + shift),
            (ox + 67.5, 102.0 + shift),
            (ox + 60.5, 102.0 + shift),
            EARTH_INK,
        );
        fill_quad(
            &mut img,
            (ox + 59.6, 57.5 + shift),
            (ox + 68.4, 57.5 + shift),
            (ox + 66.2, 99.5 + shift),
            (ox + 61.8, 99.5 + shift),
            SLATE_TEAL,
        );
        draw_line_thick(
            &mut img,
            ox + 64.0,
            62.0 + shift,
            ox + 64.0,
            96.0 + shift,
            1.2,
            SUN_GOLD,
        );

        // Radiant Emerald & Gold Solar Heart Emblem on chest
        fill_diamond(&mut img, ox + 64.0, 68.0 + shift, 11.5, 11.5, EARTH_INK);
        fill_diamond(&mut img, ox + 64.0, 68.0 + shift, 9.2, 9.2, SUN_GOLD);
        fill_diamond(&mut img, ox + 64.0, 68.0 + shift, 5.8, 5.8, LIVING_GREEN);
        fill_diamond(&mut img, ox + 64.0, 67.2 + shift, 3.2, 3.2, LEAF_GREEN);
        fill_ellipse(&mut img, ox + 63.0, 66.5 + shift, 1.3, 1.3, CLOUD_WHITE);

        // Serene Sculpted Ivory Head & Gold-Leaf Crown
        // Sweeping golden crown horns/crest
        fill_polygon_tri(
            &mut img,
            ox + 52.0,
            38.0 + shift,
            ox + 45.0,
            20.0 + shift,
            ox + 59.0,
            32.0 + shift,
            EARTH_INK,
        );
        fill_polygon_tri(
            &mut img,
            ox + 53.2,
            36.8 + shift,
            ox + 47.8,
            23.5 + shift,
            ox + 58.0,
            32.5 + shift,
            SUN_GOLD,
        );
        fill_polygon_tri(
            &mut img,
            ox + 76.0,
            38.0 + shift,
            ox + 83.0,
            20.0 + shift,
            ox + 69.0,
            32.0 + shift,
            EARTH_INK,
        );
        fill_polygon_tri(
            &mut img,
            ox + 74.8,
            36.8 + shift,
            ox + 80.2,
            23.5 + shift,
            ox + 70.0,
            32.5 + shift,
            SUN_GOLD,
        );

        // Central ivory face mask
        fill_ellipse(&mut img, ox + 64.0, 41.0 + shift, 14.2, 13.5, EARTH_INK);
        fill_ellipse(&mut img, ox + 64.0, 41.0 + shift, 12.2, 11.5, LIMESTONE);
        fill_ellipse(&mut img, ox + 63.0, 39.8 + shift, 10.2, 9.4, CLOUD_WHITE);

        // Emerald brow jewel
        fill_diamond(&mut img, ox + 64.0, 33.5 + shift, 3.4, 4.4, EARTH_INK);
        fill_diamond(&mut img, ox + 64.0, 33.5 + shift, 2.1, 3.0, LEAF_GREEN);

        // Calm, luminous serene guardian eyes
        fill_ellipse(&mut img, ox + 58.2, 42.5 + shift, 3.1, 2.1, EARTH_INK);
        fill_ellipse(&mut img, ox + 69.8, 42.5 + shift, 3.1, 2.1, EARTH_INK);
        fill_ellipse(&mut img, ox + 58.2, 42.4 + shift, 1.8, 1.1, PALE_GOLD);
        fill_ellipse(&mut img, ox + 69.8, 42.4 + shift, 1.8, 1.1, PALE_GOLD);
    }
    img
}

fn main() {
    let out_dir = Path::new("assets/sprites");
    fs::create_dir_all(out_dir).expect("create assets/sprites");

    // 1. Weavers (4 frames x 64x64 => 256x64)
    let mut weavers = RgbaImage::new(64 * 4, 64);
    for f in 0..4 {
        draw_weaver_frame(&mut weavers, (f * 64) as f32, 0.0, f);
    }
    weavers
        .save(out_dir.join("weavers.png"))
        .expect("save weavers.png");

    // 2. Units (4x4 grid of 48x48 => 192x192)
    let units = generate_units_sheet();
    units
        .save(out_dir.join("units.png"))
        .expect("save units.png");

    // 3. Structures (6 tiles of 64x64 => 384x64)
    let structures = generate_structures_sheet();
    structures
        .save(out_dir.join("structures.png"))
        .expect("save structures.png");

    // 4. Warden boss (2 frames of 128x128 => 256x128)
    let warden = generate_warden_sheet();
    warden
        .save(out_dir.join("warden.png"))
        .expect("save warden.png");

    // 5. Manifest JSON (preserve exact dimensions, frame counts, and tile layout)
    let manifest = r#"{
  "weavers": { "file": "assets/sprites/weavers.png", "frame_w": 64, "frame_h": 64, "frames": 4 },
  "units": { "file": "assets/sprites/units.png", "frame_w": 48, "frame_h": 48, "cols": 4, "rows": 4 },
  "structures": { "file": "assets/sprites/structures.png", "frame_w": 64, "frame_h": 64, "cols": 6, "rows": 1 },
  "warden": { "file": "assets/sprites/warden.png", "frame_w": 128, "frame_h": 128, "frames": 2 }
}
"#;
    fs::write("assets/sprites.json", manifest).expect("write assets/sprites.json");
    println!("Generated Solarpunk pastoral fantasy 2D sprite sheets in assets/sprites/ and assets/sprites.json");
}
