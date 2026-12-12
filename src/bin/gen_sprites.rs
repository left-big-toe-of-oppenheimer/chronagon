use image::{Rgba, RgbaImage};
use std::fs;
use std::path::Path;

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

fn fill_ellipse(
    img: &mut RgbaImage,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    c: Rgba<u8>,
) {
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

fn fill_radial_glow(img: &mut RgbaImage, cx: f32, cy: f32, r: f32, c: Rgba<u8>) {
    let min_x = (cx - r).floor() as i32;
    let max_x = (cx + r).ceil() as i32;
    let min_y = (cy - r).floor() as i32;
    let max_y = (cy + r).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < r {
                let t = 1.0 - dist / r;
                let a = (t * t * c[3] as f32) as u8;
                blend_pixel(img, x, y, Rgba([c[0], c[1], c[2], a]));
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
    let steps = ((x1 - x0).hypot(y1 - y0) * 2.0).max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = x0 + (x1 - x0) * t;
        let y = y0 + (y1 - y0) * t;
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

/// Draw a Silksong-inspired cloaked ivory-masked Weaver (64x64 frame)
fn draw_weaver_frame(img: &mut RgbaImage, ox: f32, oy: f32, frame: usize) {
    let bob = match frame {
        0 => 0.0,
        1 => -2.0,
        2 => 0.0,
        _ => 1.5,
    };
    let cloak_sway = match frame {
        0 => 0.0,
        1 => 2.5,
        2 => 0.0,
        _ => -2.5,
    };

    let ink = Rgba([16, 12, 22, 255]);
    let cloak_dark = Rgba([168, 38, 60, 255]);
    let cloak_mid = Rgba([218, 58, 78, 255]);
    let cloak_hi = Rgba([248, 122, 132, 255]);
    let ivory = Rgba([244, 238, 224, 255]);
    let ivory_shade = Rgba([206, 196, 178, 255]);
    let needle_col = Rgba([225, 232, 245, 255]);

    // Ground shadow
    fill_ellipse(img, ox + 32.0, oy + 57.0, 15.0, 4.5, Rgba([0, 0, 0, 120]));

    // Subtle silk aura
    fill_radial_glow(img, ox + 32.0, oy + 32.0 + bob, 26.0, Rgba([255, 210, 170, 42]));

    // Needle/Spindle spear slung diagonally across back
    draw_line_thick(
        img,
        ox + 12.0,
        oy + 50.0 + bob,
        ox + 53.0,
        oy + 12.0 + bob,
        2.3,
        ink,
    );
    draw_line_thick(
        img,
        ox + 13.0,
        oy + 49.0 + bob,
        ox + 52.0,
        oy + 13.0 + bob,
        1.2,
        needle_col,
    );
    // Needle eye ring
    fill_ellipse(img, ox + 13.0, oy + 49.0 + bob, 3.8, 3.8, ink);
    fill_ellipse(img, ox + 13.0, oy + 49.0 + bob, 2.2, 2.2, needle_col);
    fill_ellipse(img, ox + 13.0, oy + 49.0 + bob, 1.0, 1.0, ink);

    // Cloak silhouette (outline)
    fill_polygon_tri(
        img,
        ox + 32.0,
        oy + 22.0 + bob,
        ox + 11.0 + cloak_sway,
        oy + 54.0 + bob,
        ox + 53.0 + cloak_sway,
        oy + 54.0 + bob,
        ink,
    );
    // Cloak body
    fill_polygon_tri(
        img,
        ox + 32.0,
        oy + 24.0 + bob,
        ox + 14.0 + cloak_sway,
        oy + 52.0 + bob,
        ox + 50.0 + cloak_sway,
        oy + 52.0 + bob,
        cloak_dark,
    );
    // Mid fold
    fill_polygon_tri(
        img,
        ox + 32.0,
        oy + 25.0 + bob,
        ox + 19.0 + cloak_sway * 0.7,
        oy + 51.0 + bob,
        ox + 44.0 + cloak_sway * 0.7,
        oy + 51.0 + bob,
        cloak_mid,
    );
    // Highlight fold
    fill_polygon_tri(
        img,
        ox + 32.0,
        oy + 26.0 + bob,
        ox + 26.0 + cloak_sway * 0.4,
        oy + 49.0 + bob,
        ox + 35.0 + cloak_sway * 0.4,
        oy + 49.0 + bob,
        cloak_hi,
    );

    // Slender dark legs
    draw_line_thick(img, ox + 28.0, oy + 50.0 + bob, ox + 26.0, oy + 56.0, 1.6, ink);
    draw_line_thick(img, ox + 36.0, oy + 50.0 + bob, ox + 38.0, oy + 56.0, 1.6, ink);

    // Horned Ivory Mask (Silksong-esque twin sweeping horns)
    // Left horn outline & fill
    fill_polygon_tri(
        img,
        ox + 21.0,
        oy + 22.0 + bob,
        ox + 14.0,
        oy + 5.0 + bob,
        ox + 29.0,
        oy + 17.0 + bob,
        ink,
    );
    fill_polygon_tri(
        img,
        ox + 22.5,
        oy + 21.0 + bob,
        ox + 16.5,
        oy + 8.0 + bob,
        ox + 28.0,
        oy + 18.0 + bob,
        ivory,
    );
    // Right horn outline & fill
    fill_polygon_tri(
        img,
        ox + 43.0,
        oy + 22.0 + bob,
        ox + 50.0,
        oy + 5.0 + bob,
        ox + 35.0,
        oy + 17.0 + bob,
        ink,
    );
    fill_polygon_tri(
        img,
        ox + 41.5,
        oy + 21.0 + bob,
        ox + 47.5,
        oy + 8.0 + bob,
        ox + 36.0,
        oy + 18.0 + bob,
        ivory,
    );

    // Head mask oval
    fill_ellipse(img, ox + 32.0, oy + 22.0 + bob, 12.5, 10.0, ink);
    fill_ellipse(img, ox + 32.0, oy + 22.0 + bob, 10.6, 8.2, ivory_shade);
    fill_ellipse(img, ox + 31.0, oy + 20.8 + bob, 9.2, 6.8, ivory);

    // Expressive hollow dark eyes
    fill_ellipse(img, ox + 27.5, oy + 22.5 + bob, 2.4, 3.6, ink);
    fill_ellipse(img, ox + 36.5, oy + 22.5 + bob, 2.4, 3.6, ink);
    // Subtle luminous pupil glint
    fill_ellipse(img, ox + 27.5, oy + 21.3 + bob, 0.8, 0.8, Rgba([255, 245, 210, 200]));
    fill_ellipse(img, ox + 36.5, oy + 21.3 + bob, 0.8, 0.8, Rgba([255, 245, 210, 200]));
}

/// Draw units sprite sheet (4 rows x 4 frames of 48x48):
/// Row 0: Silk-Courier (swift winged ivory beetle-spirit)
/// Row 1: Iron-Golem (heavy brass clockwork automaton)
/// Row 2: Pulse-Spark (radiant temporal silk orb)
/// Row 3: Sky-Lantern (floating ornate firework balloon)
fn generate_units_sheet() -> RgbaImage {
    let mut img = RgbaImage::new(48 * 4, 48 * 4);
    let ink = Rgba([16, 12, 22, 255]);
    let ivory = Rgba([244, 238, 224, 255]);
    let brass = Rgba([206, 158, 72, 255]);
    let brass_hi = Rgba([246, 210, 128, 255]);
    let brass_dk = Rgba([128, 88, 36, 255]);

    for f in 0..4 {
        let ox = (f * 48) as f32;
        let phase = (f as f32 / 4.0) * std::f32::consts::TAU;
        let bob = phase.sin() * 2.5;

        // Row 0: Silk-Courier
        {
            let oy = 0.0;
            fill_radial_glow(&mut img, ox + 24.0, oy + 24.0 + bob, 18.0, Rgba([255, 230, 165, 80]));
            let wing_y = phase.cos() * 4.0;
            // Gossamer wings
            fill_ellipse(&mut img, ox + 14.0, oy + 19.0 + wing_y, 9.0, 4.5, Rgba([235, 245, 255, 190]));
            fill_ellipse(&mut img, ox + 34.0, oy + 19.0 + wing_y, 9.0, 4.5, Rgba([235, 245, 255, 190]));
            // Shell & mask
            fill_ellipse(&mut img, ox + 24.0, oy + 25.0 + bob, 10.5, 9.5, ink);
            fill_ellipse(&mut img, ox + 24.0, oy + 25.0 + bob, 8.6, 7.6, ivory);
            fill_ellipse(&mut img, ox + 21.0, oy + 24.0 + bob, 1.8, 2.4, ink);
            fill_ellipse(&mut img, ox + 27.0, oy + 24.0 + bob, 1.8, 2.4, ink);
            // Glowing spool carried underneath
            fill_ellipse(&mut img, ox + 24.0, oy + 34.0 + bob, 5.0, 3.5, Rgba([255, 200, 90, 255]));
        }

        // Row 1: Iron-Golem (heavy bell-shaped brass construct)
        {
            let oy = 48.0;
            let stomp = if f % 2 == 0 { 0.0 } else { -2.0 };
            fill_ellipse(&mut img, ox + 24.0, oy + 42.0, 14.0, 4.0, Rgba([0, 0, 0, 130]));
            // Legs
            draw_line_thick(&mut img, ox + 18.0, oy + 35.0, ox + 17.0, oy + 42.0 + stomp, 3.0, ink);
            draw_line_thick(&mut img, ox + 30.0, oy + 35.0, ox + 31.0, oy + 42.0 - stomp, 3.0, ink);
            // Bell body
            fill_ellipse(&mut img, ox + 24.0, oy + 24.0 + stomp, 15.0, 15.0, ink);
            fill_ellipse(&mut img, ox + 24.0, oy + 24.0 + stomp, 13.0, 13.0, brass_dk);
            fill_ellipse(&mut img, ox + 24.0, oy + 22.0 + stomp, 11.0, 10.5, brass);
            fill_ellipse(&mut img, ox + 21.0, oy + 18.0 + stomp, 5.0, 4.0, brass_hi);
            // Glowing furnace visor
            fill_ellipse(&mut img, ox + 24.0, oy + 25.0 + stomp, 7.0, 2.5, ink);
            fill_ellipse(&mut img, ox + 24.0, oy + 25.0 + stomp, 5.5, 1.6, Rgba([255, 195, 70, 255]));
        }

        // Row 2: Pulse-Spark (radiant temporal orb)
        {
            let oy = 96.0;
            let pulse = 1.0 + 0.18 * phase.sin();
            fill_radial_glow(&mut img, ox + 24.0, oy + 24.0, 21.0 * pulse, Rgba([120, 225, 255, 160]));
            fill_radial_glow(&mut img, ox + 24.0, oy + 24.0, 13.0 * pulse, Rgba([255, 240, 180, 220]));
            fill_ellipse(&mut img, ox + 24.0, oy + 24.0, 6.5 * pulse, 6.5 * pulse, Rgba([255, 255, 255, 255]));
        }

        // Row 3: Sky-Lantern (floating ornate firework balloon)
        {
            let oy = 144.0;
            fill_radial_glow(&mut img, ox + 24.0, oy + 21.0 + bob, 20.0, Rgba([255, 140, 65, 140]));
            // Lantern envelope
            fill_ellipse(&mut img, ox + 24.0, oy + 19.0 + bob, 13.5, 14.5, ink);
            fill_ellipse(&mut img, ox + 24.0, oy + 19.0 + bob, 11.5, 12.5, Rgba([235, 92, 58, 255]));
            fill_ellipse(&mut img, ox + 24.0, oy + 18.0 + bob, 7.5, 11.0, Rgba([255, 182, 78, 255]));
            fill_ellipse(&mut img, ox + 24.0, oy + 17.0 + bob, 3.5, 8.0, Rgba([255, 244, 185, 255]));
            // Ribbing lines
            draw_line_thick(&mut img, ox + 24.0, oy + 7.0 + bob, ox + 24.0, oy + 31.0 + bob, 0.9, ink);
            // Hanging firework basket
            draw_line_thick(&mut img, ox + 20.0, oy + 31.0 + bob, ox + 21.0, oy + 38.0 + bob, 1.0, brass);
            draw_line_thick(&mut img, ox + 28.0, oy + 31.0 + bob, ox + 27.0, oy + 38.0 + bob, 1.0, brass);
            fill_ellipse(&mut img, ox + 24.0, oy + 39.0 + bob, 5.0, 3.5, ink);
            fill_ellipse(&mut img, ox + 24.0, oy + 39.0 + bob, 3.8, 2.4, brass_hi);
        }
    }
    img
}

/// Draw structures sheet (6 tiles of 64x64):
/// 0: Foundry, 1: Bell-Shrine, 2: Bridge-Valve, 3: Gate-Lock, 4: Anchor-Pylon, 5: Central-Loom
fn generate_structures_sheet() -> RgbaImage {
    let mut img = RgbaImage::new(64 * 6, 64);
    let ink = Rgba([16, 12, 22, 255]);
    let stone = Rgba([72, 68, 86, 255]);
    let stone_hi = Rgba([116, 110, 134, 255]);
    let brass = Rgba([206, 158, 72, 255]);
    let brass_hi = Rgba([248, 214, 135, 255]);
    let ivory = Rgba([238, 232, 216, 255]);

    // 0: Foundry (warm glowing forge-wheel)
    {
        let ox = 0.0;
        fill_radial_glow(&mut img, ox + 32.0, 32.0, 29.0, Rgba([255, 145, 55, 95]));
        fill_ellipse(&mut img, ox + 32.0, 34.0, 24.0, 22.0, ink);
        fill_ellipse(&mut img, ox + 32.0, 34.0, 21.0, 19.0, stone);
        fill_ellipse(&mut img, ox + 32.0, 32.0, 14.0, 14.0, brass);
        fill_ellipse(&mut img, ox + 32.0, 32.0, 8.0, 8.0, Rgba([255, 185, 70, 255]));
    }
    // 1: Bell-Shrine (tall gothic bell arch)
    {
        let ox = 64.0;
        fill_radial_glow(&mut img, ox + 32.0, 30.0, 28.0, Rgba([240, 220, 145, 90]));
        fill_polygon_tri(&mut img, ox + 32.0, 4.0, ox + 10.0, 56.0, ox + 54.0, 56.0, ink);
        fill_polygon_tri(&mut img, ox + 32.0, 9.0, ox + 14.0, 53.0, ox + 50.0, 53.0, stone_hi);
        fill_ellipse(&mut img, ox + 32.0, 34.0, 11.0, 14.0, ink);
        fill_ellipse(&mut img, ox + 32.0, 35.0, 8.5, 11.5, brass_hi);
        fill_ellipse(&mut img, ox + 32.0, 46.0, 3.5, 3.5, ivory);
    }
    // 2: Bridge-Valve (clockwork gear wheel)
    {
        let ox = 128.0;
        fill_radial_glow(&mut img, ox + 32.0, 32.0, 26.0, Rgba([110, 210, 255, 85]));
        fill_ellipse(&mut img, ox + 32.0, 32.0, 22.0, 22.0, ink);
        fill_ellipse(&mut img, ox + 32.0, 32.0, 19.0, 19.0, brass);
        fill_ellipse(&mut img, ox + 32.0, 32.0, 12.0, 12.0, ink);
        for i in 0..4 {
            let a = i as f32 * std::f32::consts::FRAC_PI_2;
            draw_line_thick(
                &mut img,
                ox + 32.0 - a.cos() * 17.0,
                32.0 - a.sin() * 17.0,
                ox + 32.0 + a.cos() * 17.0,
                32.0 + a.sin() * 17.0,
                2.5,
                brass_hi,
            );
        }
        fill_ellipse(&mut img, ox + 32.0, 32.0, 5.5, 5.5, Rgba([125, 230, 255, 255]));
    }
    // 3: Gate-Lock (iron crest emblem)
    {
        let ox = 192.0;
        fill_radial_glow(&mut img, ox + 32.0, 32.0, 26.0, Rgba([225, 110, 130, 85]));
        fill_ellipse(&mut img, ox + 32.0, 32.0, 21.0, 21.0, ink);
        fill_ellipse(&mut img, ox + 32.0, 32.0, 18.0, 18.0, stone_hi);
        for x in [-9.0, 0.0, 9.0] {
            draw_line_thick(&mut img, ox + 32.0 + x, 17.0, ox + 32.0 + x, 47.0, 2.2, ink);
        }
        fill_ellipse(&mut img, ox + 32.0, 32.0, 5.5, 5.5, Rgba([245, 120, 130, 255]));
    }
    // 4: Anchor-Pylon (tall glowing obelisk)
    {
        let ox = 256.0;
        fill_radial_glow(&mut img, ox + 32.0, 30.0, 30.0, Rgba([160, 120, 255, 115]));
        fill_polygon_tri(&mut img, ox + 32.0, 6.0, ox + 18.0, 54.0, ox + 46.0, 54.0, ink);
        fill_polygon_tri(&mut img, ox + 32.0, 11.0, ox + 22.0, 51.0, ox + 42.0, 51.0, ivory);
        fill_ellipse(&mut img, ox + 32.0, 28.0, 5.5, 9.0, Rgba([185, 135, 255, 255]));
    }
    // 5: Central-Loom (grand gilded clockwork sanctum)
    {
        let ox = 320.0;
        fill_radial_glow(&mut img, ox + 32.0, 32.0, 31.0, Rgba([255, 215, 120, 130]));
        fill_ellipse(&mut img, ox + 32.0, 32.0, 28.0, 28.0, ink);
        fill_ellipse(&mut img, ox + 32.0, 32.0, 25.0, 25.0, brass);
        fill_ellipse(&mut img, ox + 32.0, 32.0, 19.0, 19.0, ink);
        fill_ellipse(&mut img, ox + 32.0, 32.0, 15.0, 15.0, stone_hi);
        fill_ellipse(&mut img, ox + 32.0, 32.0, 8.0, 8.0, brass_hi);
        fill_ellipse(&mut img, ox + 32.0, 32.0, 4.0, 4.0, Rgba([255, 250, 220, 255]));
    }

    img
}

/// Draw Gilded Clockwork Warden boss (2 frames of 128x128)
fn generate_warden_sheet() -> RgbaImage {
    let mut img = RgbaImage::new(256, 128);
    let ink = Rgba([14, 10, 20, 255]);
    let brass = Rgba([206, 156, 68, 255]);
    let brass_hi = Rgba([250, 220, 140, 255]);
    let ivory = Rgba([244, 238, 224, 255]);
    let crimson = Rgba([235, 62, 82, 255]);

    for f in 0..2 {
        let ox = (f * 128) as f32;
        let shift = if f == 0 { 0.0 } else { -4.0 };
        fill_radial_glow(&mut img, ox + 64.0, 64.0 + shift, 58.0, Rgba([240, 80, 95, 95]));

        // Spidery brass clockwork legs
        for side in [-1.0_f32, 1.0] {
            for i in 0..3 {
                let y_off = 52.0 + i as f32 * 14.0;
                let knee_x = ox + 64.0 + side * (42.0 + i as f32 * 4.0);
                let knee_y = y_off - 14.0 + shift;
                let foot_x = ox + 64.0 + side * (54.0 + i as f32 * 2.0);
                let foot_y = y_off + 18.0 - shift * 0.5;
                draw_line_thick(&mut img, ox + 64.0 + side * 20.0, y_off, knee_x, knee_y, 4.2, ink);
                draw_line_thick(&mut img, knee_x, knee_y, foot_x, foot_y, 3.6, ink);
                draw_line_thick(&mut img, ox + 64.0 + side * 20.0, y_off, knee_x, knee_y, 2.2, brass);
                draw_line_thick(&mut img, knee_x, knee_y, foot_x, foot_y, 1.8, brass_hi);
            }
        }

        // Main armored carapace
        fill_ellipse(&mut img, ox + 64.0, 64.0 + shift, 34.0, 38.0, ink);
        fill_ellipse(&mut img, ox + 64.0, 64.0 + shift, 30.0, 34.0, brass);
        fill_ellipse(&mut img, ox + 64.0, 58.0 + shift, 23.0, 24.0, brass_hi);

        // Grand horned ivory boss mask
        fill_polygon_tri(&mut img, ox + 46.0, 44.0 + shift, ox + 30.0, 12.0 + shift, ox + 58.0, 36.0 + shift, ink);
        fill_polygon_tri(&mut img, ox + 48.0, 42.0 + shift, ox + 35.0, 18.0 + shift, ox + 56.0, 37.0 + shift, ivory);
        fill_polygon_tri(&mut img, ox + 82.0, 44.0 + shift, ox + 98.0, 12.0 + shift, ox + 70.0, 36.0 + shift, ink);
        fill_polygon_tri(&mut img, ox + 80.0, 42.0 + shift, ox + 93.0, 18.0 + shift, ox + 72.0, 37.0 + shift, ivory);

        fill_ellipse(&mut img, ox + 64.0, 50.0 + shift, 22.0, 17.0, ink);
        fill_ellipse(&mut img, ox + 64.0, 50.0 + shift, 19.0, 14.0, ivory);

        // Glowing crimson eyes
        fill_ellipse(&mut img, ox + 55.0, 50.0 + shift, 4.2, 6.2, ink);
        fill_ellipse(&mut img, ox + 73.0, 50.0 + shift, 4.2, 6.2, ink);
        fill_ellipse(&mut img, ox + 55.0, 50.0 + shift, 2.4, 3.8, crimson);
        fill_ellipse(&mut img, ox + 73.0, 50.0 + shift, 2.4, 3.8, crimson);

        // Core pendulum crystal
        fill_ellipse(&mut img, ox + 64.0, 78.0 + shift, 11.0, 11.0, ink);
        fill_ellipse(&mut img, ox + 64.0, 78.0 + shift, 8.0, 8.0, crimson);
        fill_ellipse(&mut img, ox + 64.0, 76.0 + shift, 3.5, 3.5, Rgba([255, 225, 190, 255]));
    }
    img
}

fn main() {
    let out_dir = Path::new("assets/sprites");
    fs::create_dir_all(out_dir).expect("create assets/sprites");

    // 1. Weavers (4 frames x 64x64)
    let mut weavers = RgbaImage::new(64 * 4, 64);
    for f in 0..4 {
        draw_weaver_frame(&mut weavers, (f * 64) as f32, 0.0, f);
    }
    weavers
        .save(out_dir.join("weavers.png"))
        .expect("save weavers.png");

    // 2. Units (4x4 grid of 48x48)
    let units = generate_units_sheet();
    units
        .save(out_dir.join("units.png"))
        .expect("save units.png");

    // 3. Structures (6 tiles of 64x64)
    let structures = generate_structures_sheet();
    structures
        .save(out_dir.join("structures.png"))
        .expect("save structures.png");

    // 4. Warden boss (2 frames of 128x128)
    let warden = generate_warden_sheet();
    warden
        .save(out_dir.join("warden.png"))
        .expect("save warden.png");

    // 5. Manifest JSON so custom art can be swapped or expanded cleanly
    let manifest = r#"{
  "weavers": { "file": "assets/sprites/weavers.png", "frame_w": 64, "frame_h": 64, "frames": 4 },
  "units": { "file": "assets/sprites/units.png", "frame_w": 48, "frame_h": 48, "cols": 4, "rows": 4 },
  "structures": { "file": "assets/sprites/structures.png", "frame_w": 64, "frame_h": 64, "cols": 6, "rows": 1 },
  "warden": { "file": "assets/sprites/warden.png", "frame_w": 128, "frame_h": 128, "frames": 2 }
}
"#;
    fs::write("assets/sprites.json", manifest).expect("write assets/sprites.json");
    println!("Generated Silksong-inspired 2D sprite sheets in assets/sprites/ and assets/sprites.json");
}
