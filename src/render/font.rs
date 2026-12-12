use fontdue::{Font, FontSettings, Metrics};
use sdl3::pixels::{Color, PixelFormat};
use sdl3::render::{BlendMode, Canvas, FRect, Texture, TextureCreator};
use sdl3::surface::Surface;
use sdl3::video::{Window, WindowContext};
use std::collections::HashMap;
use std::fs;

/// Earth Shadow (#374D32) used for subtle legibility shadows over sunlit sky.
pub const EARTH_SHADOW_RGB: (u8, u8, u8) = (55, 77, 50);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontFace {
    /// Wide, airy geometric display face (Syne / Serif-Light fallback).
    Display,
    /// Clean, minimalist UI face (Manrope-Light / Sans-Light fallback).
    Ui,
}

struct CachedGlyph {
    texture: Option<Texture>,
    metrics: Metrics,
}

pub struct MinimalFont {
    display: Font,
    ui: Font,
    cache: HashMap<(FontFace, char, u16), CachedGlyph>,
}

const DISPLAY_CANDIDATES: &[&str] = &[
    "assets/fonts/Syne-Regular.ttf",
    "/usr/share/fonts/noto/NotoSerif-Light.ttf",
    "/usr/share/fonts/noto/NotoSans-Light.ttf",
    "/usr/share/fonts/inter/InterVariable.ttf",
    "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
];

const UI_CANDIDATES: &[&str] = &[
    "assets/fonts/Manrope-Light.ttf",
    "/usr/share/fonts/noto/NotoSans-Light.ttf",
    "/usr/share/fonts/inter/InterVariable.ttf",
    "/usr/share/fonts/Adwaita/AdwaitaSans-Regular.ttf",
    "/usr/share/fonts/noto/NotoSerif-Light.ttf",
];

fn load_first_font(candidates: &[&str], label: &str) -> Result<Font, String> {
    let mut errors = Vec::new();
    for path in candidates {
        match fs::read(path) {
            Ok(bytes) => match Font::from_bytes(bytes, FontSettings::default()) {
                Ok(font) => return Ok(font),
                Err(e) => errors.push(format!("{}: parse error {}", path, e)),
            },
            Err(e) => errors.push(format!("{}: {}", path, e)),
        }
    }
    Err(format!(
        "Failed to load {} font from any candidate:\n  {}",
        label,
        errors.join("\n  ")
    ))
}

impl MinimalFont {
    pub fn load() -> Result<Self, String> {
        let display = load_first_font(DISPLAY_CANDIDATES, "Display")?;
        let ui = load_first_font(UI_CANDIDATES, "Ui")?;
        Ok(Self {
            display,
            ui,
            cache: HashMap::with_capacity(512),
        })
    }

    fn face_font(&self, face: FontFace) -> &Font {
        match face {
            FontFace::Display => &self.display,
            FontFace::Ui => &self.ui,
        }
    }

    fn size_key(size_px: f32) -> u16 {
        size_px.round().clamp(8.0, 256.0) as u16
    }

    pub fn measure_text(&self, face: FontFace, text: &str, size_px: f32, tracking: f32) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let px = Self::size_key(size_px) as f32;
        let font = self.face_font(face);
        let mut width = 0.0;
        let mut count = 0usize;
        for ch in text.chars() {
            let m = font.metrics(ch, px);
            width += m.advance_width;
            count += 1;
        }
        if count > 1 {
            width += tracking * (count - 1) as f32;
        }
        width
    }

    fn get_or_rasterize(
        &mut self,
        tc: &TextureCreator<WindowContext>,
        face: FontFace,
        ch: char,
        size_key: u16,
    ) -> &mut CachedGlyph {
        let key = (face, ch, size_key);
        if !self.cache.contains_key(&key) {
            let px = size_key as f32;
            let (metrics, bitmap) = self.face_font(face).rasterize(ch, px);
            let texture = if metrics.width > 0 && metrics.height > 0 {
                let w = metrics.width as u32;
                let h = metrics.height as u32;
                let mut rgba = vec![255u8; (w * h * 4) as usize];
                for (i, &cov) in bitmap.iter().enumerate() {
                    rgba[i * 4 + 3] = cov;
                }
                Surface::from_data(&mut rgba, w, h, w * 4, PixelFormat::RGBA32)
                    .ok()
                    .and_then(|surf| tc.create_texture_from_surface(&surf).ok())
                    .map(|mut tex| {
                        tex.set_blend_mode(BlendMode::Blend);
                        tex
                    })
            } else {
                None
            };
            self.cache.insert(key, CachedGlyph { texture, metrics });
        }
        self.cache.get_mut(&key).expect("glyph just inserted")
    }

    fn draw_raw(
        &mut self,
        canvas: &mut Canvas<Window>,
        face: FontFace,
        text: &str,
        x: f32,
        y: f32,
        size_px: f32,
        tracking: f32,
        color: Color,
    ) {
        if text.is_empty() || color.a == 0 {
            return;
        }
        let size_key = Self::size_key(size_px);
        let px = size_key as f32;
        let ascent = self
            .face_font(face)
            .horizontal_line_metrics(px)
            .map(|m| m.ascent)
            .unwrap_or(px * 0.8);
        let baseline_y = y + ascent;
        let tc = canvas.texture_creator();

        let mut pen_x = x;
        for ch in text.chars() {
            let glyph = self.get_or_rasterize(&tc, face, ch, size_key);
            let m = glyph.metrics;
            if let Some(tex) = glyph.texture.as_mut() {
                tex.set_color_mod(color.r, color.g, color.b);
                tex.set_alpha_mod(color.a);
                let dst = FRect::new(
                    (pen_x + m.xmin as f32).round(),
                    (baseline_y - m.height as f32 - m.ymin as f32).round(),
                    m.width as f32,
                    m.height as f32,
                );
                let _ = canvas.copy(tex, None, Some(dst));
            }
            pen_x += m.advance_width + tracking;
        }
    }

    /// Clean minimalist UI text. Set `shadow = true` only over bright sunlit sky for crisp legibility.
    pub fn draw_text(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: &str,
        x: f32,
        y: f32,
        size_px: f32,
        color: Color,
        shadow: bool,
    ) {
        if shadow {
            let sa = ((color.a as f32) * 0.32) as u8;
            self.draw_raw(
                canvas,
                FontFace::Ui,
                text,
                x + 1.0,
                y + 1.5,
                size_px,
                0.4,
                Color::RGBA(EARTH_SHADOW_RGB.0, EARTH_SHADOW_RGB.1, EARTH_SHADOW_RGB.2, sa),
            );
        }
        self.draw_raw(canvas, FontFace::Ui, text, x, y, size_px, 0.4, color);
    }

    /// Centered minimalist UI text.
    pub fn draw_text_centered(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: &str,
        cx: f32,
        y: f32,
        size_px: f32,
        color: Color,
        shadow: bool,
    ) {
        let w = self.measure_text(FontFace::Ui, text, size_px, 0.4);
        self.draw_text(canvas, text, cx - w * 0.5, y, size_px, color, shadow);
    }

    /// Centered airy Display typography (Syne) with generous letter-spacing.
    pub fn draw_display_centered(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: &str,
        cx: f32,
        y: f32,
        size_px: f32,
        tracking: f32,
        color: Color,
        shadow: bool,
    ) {
        let w = self.measure_text(FontFace::Display, text, size_px, tracking);
        let x = cx - w * 0.5;
        if shadow {
            let sa = ((color.a as f32) * 0.28) as u8;
            self.draw_raw(
                canvas,
                FontFace::Display,
                text,
                x + 1.5,
                y + 2.0,
                size_px,
                tracking,
                Color::RGBA(EARTH_SHADOW_RGB.0, EARTH_SHADOW_RGB.1, EARTH_SHADOW_RGB.2, sa),
            );
        }
        self.draw_raw(canvas, FontFace::Display, text, x, y, size_px, tracking, color);
    }
}
