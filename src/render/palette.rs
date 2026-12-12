use crate::net::QrMatrix;
use sdl3::pixels::Color;
use sdl3::render::{Canvas, FPoint, FRect};
use sdl3::video::Window;

// ── Solarpunk Palette ─────────────────────────────────────────────────────────
pub const SKY_DEEP: (u8, u8, u8) = (58, 123, 213); // #3A7BD5 Clean Sky Blue
pub const SKY_SOFT: (u8, u8, u8) = (136, 190, 230); // #88BEE6 Soft Sky
pub const CLOUD_CREAM: (u8, u8, u8) = (235, 221, 186); // #EBDDBA Cloud Cream / Warm Ochre
pub const CLOUD_BRIGHT: (u8, u8, u8) = (251, 247, 236); // #FBF7EC Sunlit Cloud White
pub const LIMESTONE: (u8, u8, u8) = (247, 242, 228); // #F7F2E4 Arched Limestone
pub const LEAF_SOLAR: (u8, u8, u8) = (123, 198, 122); // #7BC67A Solar Leaf Green
pub const LEAF_LIVING: (u8, u8, u8) = (45, 138, 78); // #2D8A4E Living Green
pub const OCHRE_PATH: (u8, u8, u8) = (193, 140, 53); // #C18C35 Warm Ochre
pub const EARTH_INK: (u8, u8, u8) = (55, 77, 50); // #374D32 Earth Shadow Ink
pub const RIVER_BLUE: (u8, u8, u8) = (58, 123, 213); // #3A7BD5 Cerulean River
pub const RIVER_SHIMMER: (u8, u8, u8) = (168, 216, 240); // #A8D8F0 Water Shimmer
pub const SUN_GOLD: (u8, u8, u8) = (247, 201, 72); // #F7C948 Sun Gold
pub const SUNSET_ORANGE: (u8, u8, u8) = (252, 140, 59); // #FC8C3B Sunset Orange
pub const TERRACOTTA: (u8, u8, u8) = (217, 107, 67); // #D96B43 Restless Ember

pub fn rgb(c: (u8, u8, u8)) -> Color {
    Color::RGB(c.0, c.1, c.2)
}

pub fn rgba(c: (u8, u8, u8), a: u8) -> Color {
    Color::RGBA(c.0, c.1, c.2, a)
}

pub fn lerp_color(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::RGB(
        (a.0 as f32 + (b.0 as f32 - a.0 as f32) * t) as u8,
        (a.1 as f32 + (b.1 as f32 - a.1 as f32) * t) as u8,
        (a.2 as f32 + (b.2 as f32 - a.2 as f32) * t) as u8,
    )
}

pub fn draw_vertical_gradient(
    canvas: &mut Canvas<Window>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    top: (u8, u8, u8),
    bottom: (u8, u8, u8),
    steps: usize,
) {
    let steps = steps.max(1);
    let band_h = h / steps as f32;
    for i in 0..steps {
        let t = i as f32 / (steps - 1).max(1) as f32;
        canvas.set_draw_color(lerp_color(top, bottom, t));
        let _ = canvas.fill_rect(FRect::new(x, y + i as f32 * band_h, w, band_h + 1.0));
    }
}

pub fn draw_qr(canvas: &mut Canvas<Window>, qr: &QrMatrix, x: f32, y: f32, size: f32) {
    let pad = 10.0;
    canvas.set_draw_color(rgb(CLOUD_BRIGHT));
    let _ = canvas.fill_rect(FRect::new(x, y, size, size));
    canvas.set_draw_color(rgba(EARTH_INK, 60));
    let _ = canvas.draw_rect(FRect::new(x, y, size, size));

    let inner = size - pad * 2.0;
    let cell = inner / qr.width as f32;
    canvas.set_draw_color(rgb(EARTH_INK));
    for r in 0..qr.width {
        for c in 0..qr.width {
            if qr.modules[r * qr.width + c] {
                let _ = canvas.fill_rect(FRect::new(
                    x + pad + c as f32 * cell,
                    y + pad + r as f32 * cell,
                    cell + 0.4,
                    cell + 0.4,
                ));
            }
        }
    }
}

pub fn draw_ring(canvas: &mut Canvas<Window>, cx: f32, cy: f32, r: f32, color: Color) {
    canvas.set_draw_color(color);
    let segs = 32;
    let mut prev = FPoint::new(cx + r, cy);
    for i in 1..=segs {
        let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let cur = FPoint::new(cx + a.cos() * r, cy + a.sin() * r);
        let _ = canvas.draw_line(prev, cur);
        prev = cur;
    }
}

pub fn draw_arc(
    canvas: &mut Canvas<Window>,
    cx: f32,
    cy: f32,
    r: f32,
    start_angle: f32,
    end_angle: f32,
    color: Color,
) {
    let span = end_angle - start_angle;
    if span.abs() < 0.01 {
        return;
    }
    canvas.set_draw_color(color);
    let segs = 28;
    let mut prev = FPoint::new(cx + start_angle.cos() * r, cy + start_angle.sin() * r);
    for i in 1..=segs {
        let a = start_angle + span * (i as f32 / segs as f32);
        let cur = FPoint::new(cx + a.cos() * r, cy + a.sin() * r);
        let _ = canvas.draw_line(prev, cur);
        prev = cur;
    }
}

pub fn day_sky_palette(day_t: f32) -> ((u8, u8, u8), (u8, u8, u8), (u8, u8, u8), f32) {
    let keys: &[((u8, u8, u8), (u8, u8, u8), (u8, u8, u8), f32)] = &[
        ((106, 138, 186), (238, 178, 138), (252, 224, 184), 0.12), // Dawn
        (SKY_DEEP, SKY_SOFT, CLOUD_CREAM, 0.0),                     // Daylight
        ((82, 92, 148), (226, 138, 102), (246, 198, 146), 0.35),   // Dusk
        ((16, 24, 56), (32, 46, 88), (54, 72, 114), 1.0),          // Night
    ];
    let scaled = (day_t.rem_euclid(1.0)) * 4.0;
    let i0 = (scaled.floor() as usize) % 4;
    let i1 = (i0 + 1) % 4;
    let u = scaled.fract();
    let lerp3 = |a: (u8, u8, u8), b: (u8, u8, u8)| {
        (
            (a.0 as f32 + (b.0 as f32 - a.0 as f32) * u) as u8,
            (a.1 as f32 + (b.1 as f32 - a.1 as f32) * u) as u8,
            (a.2 as f32 + (b.2 as f32 - a.2 as f32) * u) as u8,
        )
    };
    let k0 = keys[i0];
    let k1 = keys[i1];
    (
        lerp3(k0.0, k1.0),
        lerp3(k0.1, k1.1),
        lerp3(k0.2, k1.2),
        k0.3 + (k1.3 - k0.3) * u,
    )
}

pub fn draw_filled_circle(canvas: &mut Canvas<Window>, cx: f32, cy: f32, r: f32, color: Color) {
    if r <= 0.5 || color.a == 0 {
        return;
    }
    canvas.set_draw_color(color);
    let ri = r.ceil() as i32;
    let r2 = r * r;
    for dy in -ri..=ri {
        let fy = dy as f32;
        let dx2 = r2 - fy * fy;
        if dx2 > 0.0 {
            let dx = dx2.sqrt();
            let _ = canvas.fill_rect(FRect::new(cx - dx, cy + fy, dx * 2.0, 1.2));
        }
    }
}
