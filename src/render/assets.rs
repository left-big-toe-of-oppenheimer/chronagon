use sdl3::pixels::PixelFormat;
use sdl3::render::{BlendMode, FRect, Texture, TextureCreator};
use sdl3::surface::Surface;
use sdl3::video::WindowContext;
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
struct SheetManifestEntry {
    file: String,
    #[serde(default)]
    cols: Option<u32>,
    #[serde(default)]
    rows: Option<u32>,
    #[serde(default)]
    frames: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct SpriteManifest {
    weavers: SheetManifestEntry,
    units: SheetManifestEntry,
    structures: SheetManifestEntry,
    warden: SheetManifestEntry,
}

pub struct SpriteSheet {
    pub texture: Texture,
    pub frame_w: f32,
    pub frame_h: f32,
    pub cols: u32,
    pub rows: u32,
}

impl SpriteSheet {
    pub fn frame_rect(&self, col: u32, row: u32) -> FRect {
        let c = col % self.cols.max(1);
        let r = row % self.rows.max(1);
        FRect::new(
            c as f32 * self.frame_w,
            r as f32 * self.frame_h,
            self.frame_w,
            self.frame_h,
        )
    }
}

pub struct SpriteAssets {
    pub weavers: SpriteSheet,
    pub units: SpriteSheet,
    pub structures: SpriteSheet,
    pub warden: SpriteSheet,
}

impl SpriteAssets {
    pub fn load(tc: &TextureCreator<WindowContext>) -> Result<Self, String> {
        let manifest_txt = fs::read_to_string("assets/sprites.json")
            .map_err(|e| format!("Failed to read assets/sprites.json: {}", e))?;
        let manifest: SpriteManifest = serde_json::from_str(&manifest_txt)
            .map_err(|e| format!("Failed to parse assets/sprites.json: {}", e))?;

        Ok(Self {
            weavers: load_sheet(tc, &manifest.weavers)?,
            units: load_sheet(tc, &manifest.units)?,
            structures: load_sheet(tc, &manifest.structures)?,
            warden: load_sheet(tc, &manifest.warden)?,
        })
    }
}

fn load_sheet(
    tc: &TextureCreator<WindowContext>,
    entry: &SheetManifestEntry,
) -> Result<SpriteSheet, String> {
    let img = image::open(&entry.file)
        .map_err(|e| format!("Failed to open {}: {}", entry.file, e))?
        .to_rgba8();
    let (w, h) = img.dimensions();
    let mut raw = img.into_raw();
    let surf = Surface::from_data(&mut raw, w, h, w * 4, PixelFormat::RGBA32)
        .map_err(|e| format!("Surface error {}: {}", entry.file, e))?;
    let mut texture = tc
        .create_texture_from_surface(&surf)
        .map_err(|e| format!("Texture error {}: {}", entry.file, e))?;
    texture.set_blend_mode(BlendMode::Blend);

    let cols = entry.cols.or(entry.frames).unwrap_or(1).max(1);
    let rows = entry.rows.unwrap_or(1).max(1);
    let frame_w = w as f32 / cols as f32;
    let frame_h = h as f32 / rows as f32;

    Ok(SpriteSheet {
        texture,
        frame_w,
        frame_h,
        cols,
        rows,
    })
}
