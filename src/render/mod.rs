pub mod font;

use crate::input::InputManager;
use crate::net::{NetBridge, QrMatrix};
use crate::sim::abilities::AbilityId;
use crate::sim::arena::{NodeKind, ARENA_H, ARENA_W};
use crate::sim::ecs::NpcRole;
use crate::sim::events::GreaterEventKind;
use crate::sim::pipes::PipeMode;
use crate::sim::{GameSim, MatchPhase, PLAYER_COLORS, PLAYER_NAMES};
use font::MinimalFont;
use rand::Rng;
use sdl3::pixels::{Color, PixelFormat};
use sdl3::render::{BlendMode, Canvas, FPoint, FRect, Texture, TextureCreator};
use sdl3::surface::Surface;
use sdl3::video::{Window, WindowContext};

// ── Solarpunk Palette ─────────────────────────────────────────────────────────
const SKY_DEEP: (u8, u8, u8) = (58, 123, 213); // #3A7BD5 Clean Sky Blue
const SKY_SOFT: (u8, u8, u8) = (136, 190, 230); // #88BEE6 Soft Sky
const CLOUD_CREAM: (u8, u8, u8) = (235, 221, 186); // #EBDDBA Cloud Cream / Warm Ochre
const CLOUD_BRIGHT: (u8, u8, u8) = (251, 247, 236); // #FBF7EC Sunlit Cloud White
const LIMESTONE: (u8, u8, u8) = (247, 242, 228); // #F7F2E4 Arched Limestone
const LEAF_SOLAR: (u8, u8, u8) = (123, 198, 122); // #7BC67A Solar Leaf Green
const LEAF_LIVING: (u8, u8, u8) = (45, 138, 78); // #2D8A4E Living Green
const OCHRE_PATH: (u8, u8, u8) = (193, 140, 53); // #C18C35 Warm Ochre
const EARTH_INK: (u8, u8, u8) = (55, 77, 50); // #374D32 Earth Shadow Ink
const RIVER_BLUE: (u8, u8, u8) = (58, 123, 213); // #3A7BD5 Cerulean River
const RIVER_SHIMMER: (u8, u8, u8) = (168, 216, 240); // #A8D8F0 Water Shimmer
const SUN_GOLD: (u8, u8, u8) = (247, 201, 72); // #F7C948 Sun Gold
const SUNSET_ORANGE: (u8, u8, u8) = (252, 140, 59); // #FC8C3B Sunset Orange
const TERRACOTTA: (u8, u8, u8) = (217, 107, 67); // #D96B43 Restless Ember

pub struct SpriteAssets {
    pub weavers: Texture,
    pub units: Texture,
    pub structures: Texture,
    pub warden: Texture,
}

impl SpriteAssets {
    pub fn load(tc: &TextureCreator<WindowContext>) -> Result<Self, String> {
        Ok(Self {
            weavers: load_png_texture(tc, "assets/sprites/weavers.png")?,
            units: load_png_texture(tc, "assets/sprites/units.png")?,
            structures: load_png_texture(tc, "assets/sprites/structures.png")?,
            warden: load_png_texture(tc, "assets/sprites/warden.png")?,
        })
    }
}

fn load_png_texture(tc: &TextureCreator<WindowContext>, path: &str) -> Result<Texture, String> {
    let img = image::open(path)
        .map_err(|e| format!("Failed to open {}: {}", path, e))?
        .to_rgba8();
    let (w, h) = img.dimensions();
    let mut raw = img.into_raw();
    let surf = Surface::from_data(&mut raw, w, h, w * 4, PixelFormat::RGBA32)
        .map_err(|e| format!("Surface error {}: {}", path, e))?;
    let mut tex = tc
        .create_texture_from_surface(&surf)
        .map_err(|e| format!("Texture error {}: {}", path, e))?;
    tex.set_blend_mode(BlendMode::Blend);
    Ok(tex)
}

pub struct Renderer {
    pub sprites: SpriteAssets,
    pub font: MinimalFont,
    pub time: f32,
    pub show_qr_overlay: bool,
}

impl Renderer {
    pub fn new(tc: &TextureCreator<WindowContext>) -> Result<Self, String> {
        Ok(Self {
            sprites: SpriteAssets::load(tc)?,
            font: MinimalFont::load()?,
            time: 0.0,
            show_qr_overlay: false,
        })
    }

    pub fn render(
        &mut self,
        canvas: &mut Canvas<Window>,
        sim: &GameSim,
        input: &InputManager,
        net: &NetBridge,
        dt: f32,
    ) {
        self.time += dt;
        canvas.set_blend_mode(BlendMode::Blend);

        match sim.phase {
            MatchPhase::Lobby => self.render_lobby(canvas, sim, input, net),
            MatchPhase::Playing => self.render_arena(canvas, sim, net),
            MatchPhase::GameOver => {
                self.render_arena(canvas, sim, net);
                self.render_gameover_overlay(canvas, sim);
            }
        }
    }

    // ── Solarpunk Lobby ───────────────────────────────────────────────────────
    fn render_lobby(
        &mut self,
        canvas: &mut Canvas<Window>,
        sim: &GameSim,
        input: &InputManager,
        net: &NetBridge,
    ) {
        // Sunlit Sky Blue -> Soft Sky -> Cloud Cream vertical gradient
        draw_vertical_gradient(canvas, 0.0, 0.0, ARENA_W, 380.0, SKY_SOFT, LIMESTONE, 32);
        canvas.set_draw_color(rgb(LIMESTONE));
        let _ = canvas.fill_rect(FRect::new(0.0, 380.0, ARENA_W, ARENA_H - 380.0));

        // Drifting cumulus clouds along the upper sky
        self.draw_clouds(canvas, 0.0, 0.0, 0.75);
        self.draw_birds(canvas, 0.0, 0.0);

        // Subtle botanical hairline frame
        canvas.set_draw_color(rgba(EARTH_INK, 50));
        let _ = canvas.draw_rect(FRect::new(36.0, 32.0, ARENA_W - 72.0, ARENA_H - 64.0));
        canvas.set_draw_color(rgba(OCHRE_PATH, 75));
        let _ = canvas.draw_line(
            FPoint::new(ARENA_W * 0.5 - 240.0, 148.0),
            FPoint::new(ARENA_W * 0.5 + 240.0, 148.0),
        );

        self.font.draw_display_centered(
            canvas,
            "CHRONAGON",
            ARENA_W * 0.5,
            56.0,
            66.0,
            14.0,
            rgb(EARTH_INK),
            false,
        );
        self.font.draw_text_centered(
            canvas,
            "PIPE TIME  ·  CULTIVATE IN SECRET  ·  WEATHER THE SEASONS",
            ARENA_W * 0.5,
            162.0,
            19.0,
            rgba(EARTH_INK, 200),
            false,
        );
        self.font.draw_text_centered(
            canvas,
            &input.evdev_status,
            ARENA_W * 0.5,
            194.0,
            16.0,
            rgb(LEAF_LIVING),
            false,
        );

        // 4 Clean Solarpunk Player Join Cards
        let card_w = 396.0;
        let card_h = 540.0;
        let gap = 38.0;
        let start_x = (ARENA_W - (card_w * 4.0 + gap * 3.0)) * 0.5;
        let y0 = 238.0;

        for i in 0..4 {
            let x = start_x + i as f32 * (card_w + gap);
            let p = &sim.players[i];
            let col = PLAYER_COLORS[i];

            // Soft paper card fill
            canvas.set_draw_color(if p.active {
                rgba(CLOUD_BRIGHT, 245)
            } else {
                rgba(LIMESTONE, 185)
            });
            let _ = canvas.fill_rect(FRect::new(x, y0, card_w, card_h));

            // Delicate top accent rule + hairline border
            canvas.set_draw_color(if p.active {
                Color::RGB(col[0], col[1], col[2])
            } else {
                rgba(EARTH_INK, 60)
            });
            let _ = canvas.fill_rect(FRect::new(x, y0, card_w, 4.0));
            canvas.set_draw_color(if p.active {
                rgba(EARTH_INK, 85)
            } else {
                rgba(EARTH_INK, 38)
            });
            let _ = canvas.draw_rect(FRect::new(x, y0, card_w, card_h));

            self.font.draw_display_centered(
                canvas,
                &format!("P{}  {}", i + 1, PLAYER_NAMES[i]),
                x + card_w * 0.5,
                y0 + 22.0,
                26.0,
                3.0,
                if p.active {
                    Color::RGB(col[0], col[1], col[2])
                } else {
                    rgba(EARTH_INK, 120)
                },
                false,
            );

            let status = if p.active {
                "Active  ·  press 1–4"
            } else {
                "Resting  ·  press 1–4"
            };
            self.font.draw_text_centered(
                canvas,
                status,
                x + card_w * 0.5,
                y0 + 58.0,
                16.0,
                if p.active {
                    rgb(LEAF_LIVING)
                } else {
                    rgba(EARTH_INK, 115)
                },
                false,
            );

            // Scannable QR Code (Earth Shadow modules on Cloud Bright paper)
            let qr = &net.qr_codes[i];
            draw_qr(canvas, qr, x + (card_w - 224.0) * 0.5, y0 + 98.0, 224.0);

            let phone_lbl = if p.phone_connected {
                "Companion Paired"
            } else {
                "Scan for Phone or 2nd Laptop"
            };
            self.font.draw_text_centered(
                canvas,
                phone_lbl,
                x + card_w * 0.5,
                y0 + 340.0,
                17.0,
                if p.phone_connected {
                    rgb(LEAF_LIVING)
                } else {
                    rgb(OCHRE_PATH)
                },
                false,
            );

            self.font.draw_text_centered(
                canvas,
                &qr.url,
                x + card_w * 0.5,
                y0 + 370.0,
                14.0,
                rgba(EARTH_INK, 150),
                false,
            );

            // Keyboard hint
            let kb_hint = if !input.split_mode {
                input
                    .evdev_slots
                    .get(i)
                    .map(|s| format!("KB: {}", s.name.chars().take(20).collect::<String>()))
                    .unwrap_or_else(|| "No USB keyboard detected".into())
            } else if i == 0 {
                "WASD · Space / R / Q / E / C".into()
            } else if i == 1 {
                "Arrows · Enter / . / N / M / RShift".into()
            } else {
                "Connect USB KB or Phone".into()
            };
            self.font.draw_text_centered(
                canvas,
                &kb_hint,
                x + card_w * 0.5,
                y0 + 412.0,
                15.0,
                rgba(EARTH_INK, 180),
                false,
            );

            // Preview Weaver sprite
            let frame = ((self.time * 4.0) as i32 % 4) as f32;
            let src = FRect::new(frame * 64.0, 0.0, 64.0, 64.0);
            let dst = FRect::new(x + card_w * 0.5 - 30.0, y0 + 454.0, 60.0, 60.0);
            let _ = canvas.copy(&self.sprites.weavers, Some(src), Some(dst));
        }

        // Minimalist bottom guidance & start call
        self.font.draw_text_centered(
            canvas,
            "Link Pipe [Space/Enter]  ·  Dispatch [R/.]  ·  Pipe Mode [Q/N]  ·  Unit [E/M]  ·  Consumable [C/RShift]",
            ARENA_W * 0.5,
            822.0,
            17.0,
            rgba(EARTH_INK, 185),
            false,
        );
        self.font.draw_text_centered(
            canvas,
            "F2 Toggle Split/Multi-KB   ·   F1 Phone QR in Match   ·   1–4 Toggle Polities",
            ARENA_W * 0.5,
            856.0,
            15.0,
            rgba(EARTH_INK, 140),
            false,
        );

        let pulse = (self.time * 2.6).sin() * 0.5 + 0.5;
        let cta_col = lerp_color(EARTH_INK, LEAF_LIVING, pulse * 0.75);
        self.font.draw_display_centered(
            canvas,
            "PRESS ENTER OR SPACE TO BEGIN",
            ARENA_W * 0.5,
            926.0,
            28.0,
            6.0,
            cta_col,
            false,
        );
    }

    // ── Solarpunk Sunlit Pastoral Arena ───────────────────────────────────────
    fn render_arena(&mut self, canvas: &mut Canvas<Window>, sim: &GameSim, net: &NetBridge) {
        let mut rng = rand::rng();
        let (sx, sy) = if sim.screen_shake > 0.2 {
            (
                rng.random_range(-sim.screen_shake..sim.screen_shake),
                rng.random_range(-sim.screen_shake..sim.screen_shake),
            )
        } else {
            (0.0, 0.0)
        };

        // 1. Dynamic Daylight <-> Night Sky Band (Dawn -> Daylight -> Dusk -> Night)
        let day_t = sim.epoch.day_cycle_t(); // 0.0 Dawn, 0.25 Day, 0.5 Dusk, 0.75 Night
        let (sky_top, sky_mid, sky_bot, nightness) = day_sky_palette(day_t);
        draw_vertical_gradient(canvas, 0.0, 0.0, ARENA_W, 110.0, sky_top, sky_mid, 18);
        draw_vertical_gradient(canvas, 0.0, 110.0, ARENA_W, 75.0, sky_mid, sky_bot, 14);

        // Twinkling stars in the sky at Dusk/Night
        if nightness > 0.15 {
            for s in 0..32 {
                let fs = s as f32;
                let stx = 40.0 + ((fs * 197.3) % (ARENA_W - 80.0));
                let sty = 12.0 + ((fs * 37.9) % 108.0);
                let tw = (self.time * 2.1 + fs * 1.3).sin() * 0.5 + 0.5;
                let sa = (nightness * (95.0 + tw * 145.0)) as u8;
                canvas.set_draw_color(Color::RGBA(250, 246, 224, sa));
                let _ = canvas.fill_rect(FRect::new(stx, sty, 2.5, 2.5));
            }
        }

        // Sun arcing across Dawn -> Daylight -> Dusk, or Pale Moon rising at Night!
        if day_t < 0.68 {
            let sun_u = (day_t / 0.68).clamp(0.0, 1.0);
            let sun_x = 180.0 + sun_u * (ARENA_W - 360.0) + sx * 0.2;
            let sun_y = 124.0 - (sun_u * std::f32::consts::PI).sin() * 82.0 + sy * 0.2;
            for &(r, a) in &[(130.0, 18u8), (85.0, 34), (48.0, 68), (24.0, 150)] {
                draw_filled_circle(canvas, sun_x, sun_y, r, rgba(SUN_GOLD, a));
            }
        } else {
            let moon_u = ((day_t - 0.68) / 0.32).clamp(0.0, 1.0);
            let moon_x = 340.0 + moon_u * (ARENA_W - 680.0) + sx * 0.2;
            let moon_y = 112.0 - (moon_u * std::f32::consts::PI).sin() * 68.0 + sy * 0.2;
            for &(r, a) in &[(85.0, 16u8), (48.0, 38), (24.0, 165)] {
                draw_filled_circle(canvas, moon_x, moon_y, r, Color::RGBA(232, 240, 255, a));
            }
        }

        // Drifting painterly cumulus clouds in sky band
        self.draw_clouds(canvas, sx * 0.25, sy * 0.25, 1.0 - nightness * 0.55);

        // Distant sunlit rolling green ridges along the horizon
        self.draw_rolling_ridges(canvas, sx * 0.4, sy * 0.4);

        // 2. Sunlit Pastoral Meadow Floor
        draw_vertical_gradient(
            canvas,
            0.0,
            148.0,
            ARENA_W,
            ARENA_H - 148.0,
            LEAF_SOLAR,
            (92, 168, 102),
            24,
        );

        // Soft sunlit meadow terrace inside playable bounds
        canvas.set_draw_color(rgba(CLOUD_CREAM, 34));
        let _ = canvas.fill_rect(FRect::new(90.0 + sx, 136.0 + sy, 1740.0, 845.0));

        // Gentle meadow grass tufts & sunlit wildflowers (deterministic)
        self.draw_meadow_flora(canvas, sx, sy);

        // Harvestable Ancient Trees & Stone Outcrops (regrow naturally with time!)
        self.draw_resource_spots(canvas, sim, sx, sy);

        // Warm sunlit ochre/cream meadow footpaths connecting the Loom & cardinal approaches
        self.draw_meadow_paths(canvas, sx, sy);

        // 3. Twin Cerulean Rivers (x = 560..670 and x = 1250..1360)
        self.draw_cerulean_rivers(canvas, sx, sy);

        // Central Loom sunlit limestone courtyard & botanical rings
        draw_filled_circle(canvas, 960.0 + sx, 550.0 + sy, 124.0, rgba(LIMESTONE, 85));
        draw_ring(canvas, 960.0 + sx, 550.0 + sy, 235.0, rgba(OCHRE_PATH, 85));
        draw_ring(canvas, 960.0 + sx, 550.0 + sy, 124.0, rgba(EARTH_INK, 75));
        draw_ring(canvas, 960.0 + sx, 550.0 + sy, 116.0, rgba(SUN_GOLD, 120));

        // 4. Arched Limestone Sluice-Bridges (zero text labels!)
        for b in &sim.arena.bridges {
            self.draw_limestone_bridge(canvas, b.x + sx, b.y + sy, b.w, b.h, b.anim);
        }

        // 5. Moss-and-Stone Portcullis Arches for Iron Gates (zero text labels!)
        for g in &sim.arena.gates {
            self.draw_portcullis_gate(canvas, g.x + sx, g.y + sy, g.w, g.h, g.anim);
        }

        // 6. Greater Event World-Space Solarpunk Visuals
        if let Some(ev) = &sim.greater_event {
            let progress_frac = if ev.target > 0.0 {
                (ev.progress / ev.target).clamp(0.0, 1.0)
            } else {
                0.0
            };
            match ev.kind {
                GreaterEventKind::AbyssalBreach => {
                    // Swirling cerulean-and-cream mist rings + luminous golden-teal tethers to 4 pylons
                    let pulse = (self.time * 3.4).sin() * 0.5 + 0.5;
                    draw_filled_circle(
                        canvas,
                        960.0 + sx,
                        550.0 + sy,
                        90.0 + pulse * 32.0,
                        rgba(RIVER_SHIMMER, 36),
                    );
                    draw_ring(
                        canvas,
                        960.0 + sx,
                        550.0 + sy,
                        84.0 + pulse * 38.0,
                        rgba(SKY_DEEP, 155),
                    );
                    draw_ring(
                        canvas,
                        960.0 + sx,
                        550.0 + sy,
                        116.0 - pulse * 18.0,
                        rgba(CLOUD_BRIGHT, 165),
                    );
                    for pylon_id in 12..=15 {
                        let pn = &sim.arena.nodes[pylon_id];
                        canvas.set_draw_color(rgba(SKY_DEEP, 125));
                        let _ = canvas.draw_line(
                            FPoint::new(960.0 + sx, 550.0 + sy),
                            FPoint::new(pn.x + sx, pn.y + sy),
                        );
                        canvas.set_draw_color(rgba(SUN_GOLD, 95));
                        let _ = canvas.draw_line(
                            FPoint::new(960.0 + sx, 551.5 + sy),
                            FPoint::new(pn.x + sx, pn.y + 1.5 + sy),
                        );
                    }
                }
                GreaterEventKind::PendulumStall => {
                    // Hanging golden motes & concentric sunlit brass rings around the Loom
                    draw_ring(canvas, 960.0 + sx, 550.0 + sy, 158.0, rgba(SUN_GOLD, 165));
                    draw_ring(canvas, 960.0 + sx, 550.0 + sy, 138.0, rgba(CLOUD_BRIGHT, 140));
                    for k in 0..12 {
                        let a = self.time * 0.45 + k as f32 * (std::f32::consts::TAU / 12.0);
                        let bob = (self.time * 2.2 + k as f32).sin() * 8.0;
                        let mx = 960.0 + sx + a.cos() * 148.0;
                        let my = 550.0 + sy + a.sin() * 148.0 + bob;
                        draw_filled_circle(canvas, mx, my, 4.5, rgba(SUN_GOLD, 210));
                        draw_filled_circle(canvas, mx, my, 2.0, rgba(CLOUD_BRIGHT, 240));
                    }
                }
                GreaterEventKind::GildedWarden => {
                    // Serene ivory/gold ground aura around the Warden
                    let wx = ev.warden_x + sx;
                    let wy = ev.warden_y + sy;
                    draw_filled_circle(canvas, wx, wy, 72.0, rgba(LIMESTONE, 48));
                    draw_ring(canvas, wx, wy, 72.0, rgba(SUN_GOLD, 160));
                    draw_arc(
                        canvas,
                        wx,
                        wy,
                        80.0,
                        -std::f32::consts::FRAC_PI_2,
                        -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * (1.0 - progress_frac),
                        rgba(OCHRE_PATH, 210),
                    );
                }
                GreaterEventKind::HighTide => {
                    self.render_high_tide_fx(canvas, sx, sy, progress_frac);
                }
                GreaterEventKind::GoldenGust => {
                    self.render_golden_gust_fx(canvas, sx, sy, progress_frac);
                }
                GreaterEventKind::BelfryOmen => {
                    self.render_belfry_omen_fx(canvas, sx, sy, progress_frac);
                }
            }
        }

        // 7. Temporal Pipes (curved luminous silk conduits)
        for pipe in &sim.pipes {
            let from = &sim.arena.nodes[pipe.from_node];
            let to = &sim.arena.nodes[pipe.to_node];
            let base = if pipe.gilded {
                [SUN_GOLD.0, SUN_GOLD.1, SUN_GOLD.2]
            } else {
                PLAYER_COLORS[pipe.owner]
            };
            let mx = (from.x + to.x) * 0.5;
            let my = (from.y + to.y) * 0.5 - 32.0;

            let steps = 18;
            let mut prev = FPoint::new(from.x + sx, from.y + sy);
            for s in 1..=steps {
                let t = s as f32 / steps as f32;
                let inv = 1.0 - t;
                let px = inv * inv * from.x + 2.0 * inv * t * mx + t * t * to.x + sx;
                let py = inv * inv * from.y + 2.0 * inv * t * my + t * t * to.y + sy;
                let cur = FPoint::new(px, py);
                // Soft Earth Shadow under-stroke for crisp contrast against bright meadow
                canvas.set_draw_color(rgba(EARTH_INK, 75));
                let _ = canvas.draw_line(
                    FPoint::new(prev.x, prev.y + 2.0),
                    FPoint::new(cur.x, cur.y + 2.0),
                );
                canvas.set_draw_color(Color::RGBA(base[0], base[1], base[2], 215));
                let _ = canvas.draw_line(prev, cur);
                canvas.set_draw_color(rgba(CLOUD_BRIGHT, 125));
                let _ = canvas.draw_line(
                    FPoint::new(prev.x, prev.y - 1.0),
                    FPoint::new(cur.x, cur.y - 1.0),
                );
                prev = cur;
            }

            // Flowing silk bead showing direction
            let flow_speed = if pipe.haste_timer > 0.0 { 1.4 } else { 0.55 };
            let t = (self.time * flow_speed + pipe.id as f32 * 0.37) % 1.0;
            let inv = 1.0 - t;
            let bx = inv * inv * from.x + 2.0 * inv * t * mx + t * t * to.x + sx;
            let by = inv * inv * from.y + 2.0 * inv * t * my + t * t * to.y + sy;
            draw_filled_circle(canvas, bx, by, 4.0, rgb(CLOUD_BRIGHT));

            // Whisper-tiny mode glyph at midpoint
            let badge = match pipe.mode {
                PipeMode::Live => "+0",
                PipeMode::EchoOne => "+1",
                PipeMode::EchoTwo => "+2",
                PipeMode::CycleLoop => "∞",
            };
            self.font.draw_text_centered(
                canvas,
                badge,
                mx + sx,
                my + sy - 16.0,
                13.0,
                rgba(EARTH_INK, 185),
                false,
            );
        }

        // Temporal Cocoons waiting for future beats
        for c in &sim.cocoons {
            if let Some(pipe) = sim.pipes.iter().find(|p| p.id == c.pipe_id) {
                let n = &sim.arena.nodes[pipe.from_node];
                let pulse = (self.time * 5.0).sin() * 4.0;
                draw_ring(canvas, n.x + sx, n.y + sy, 31.0 + pulse, rgba(CLOUD_BRIGHT, 210));
                draw_ring(canvas, n.x + sx, n.y + sy, 33.0 + pulse, rgba(SKY_DEEP, 160));
            }
        }

        // 8. Arena Nodes (structures.png sprites + proximity-only whisper names)
        for node in &sim.arena.nodes {
            let tile_idx = match node.kind {
                NodeKind::Foundry => 0,
                NodeKind::BellShrine => 1,
                NodeKind::BridgeValve => 2,
                NodeKind::GateLock => 3,
                NodeKind::AnchorPylon => 4,
                NodeKind::CentralLoom => 5,
            };
            let nx = node.x + sx;
            let ny = node.y + sy;

            // Soft limestone plinth shadow
            draw_filled_circle(canvas, nx, ny + 6.0, 30.0, rgba(EARTH_INK, 38));

            if let Some(owner) = node.owner {
                let oc = PLAYER_COLORS[owner];
                draw_ring(canvas, nx, ny, 38.0, Color::RGBA(oc[0], oc[1], oc[2], 215));
                draw_ring(canvas, nx, ny, 40.0, rgba(CLOUD_BRIGHT, 110));
            }
            if node.pulse_glow > 0.05 {
                draw_ring(
                    canvas,
                    nx,
                    ny,
                    42.0 + (1.0 - node.pulse_glow) * 20.0,
                    rgba(SUN_GOLD, (node.pulse_glow * 220.0) as u8),
                );
            }

            let src = FRect::new((tile_idx * 64) as f32, 0.0, 64.0, 64.0);
            let dst = FRect::new(nx - 32.0, ny - 32.0, 64.0, 64.0);
            let _ = canvas.copy(&self.sprites.structures, Some(src), Some(dst));

            // Proximity-only subtle node name (shown only when a Weaver is within 130px)
            let nearest_dist = sim
                .players
                .iter()
                .filter(|p| p.active && !p.civic.collapsed)
                .map(|p| (p.x - node.x).hypot(p.y - node.y))
                .fold(f32::INFINITY, f32::min);
            if nearest_dist < 130.0 {
                let proximity = (1.0 - nearest_dist / 130.0).clamp(0.0, 1.0);
                let alpha = (proximity * 165.0) as u8;
                self.font.draw_text_centered(
                    canvas,
                    &node.name,
                    nx,
                    ny + 36.0,
                    14.0,
                    rgba(EARTH_INK, alpha),
                    false,
                );
            }
        }

        // 9. Active hecs::World ECS NPCs (Harvesters, Couriers, Iron-Golems, Pulse-Sparks, Sky-Lanterns)
        for npc in sim.render_npcs() {
            let oc = PLAYER_COLORS[npc.owner.min(3)];
            let ux = npc.x + sx;
            let uy = npc.y + sy;
            let frame = ((npc.phase as usize) % 4) as f32;

            draw_filled_circle(canvas, ux, uy + 6.0, 12.0, rgba(EARTH_INK, 35));
            if npc.rioting {
                draw_ring(canvas, ux, uy, 17.0, rgba(SUNSET_ORANGE, 220));
            } else if npc.rallied {
                draw_ring(canvas, ux, uy, 16.0, rgba(SKY_DEEP, 200));
            } else {
                draw_ring(canvas, ux, uy, 14.0, Color::RGBA(oc[0], oc[1], oc[2], 165));
            }

            match npc.role {
                NpcRole::Harvester => {
                    self.sprites.weavers.set_color_mod(
                        ((oc[0] as u16 + 255) / 2) as u8,
                        ((oc[1] as u16 + 255) / 2) as u8,
                        ((oc[2] as u16 + 255) / 2) as u8,
                    );
                    let src = FRect::new(frame * 64.0, 0.0, 64.0, 64.0);
                    let dst = FRect::new(ux - 18.0, uy - 22.0, 36.0, 36.0);
                    let _ = canvas.copy(&self.sprites.weavers, Some(src), Some(dst));
                    self.sprites.weavers.set_color_mod(255, 255, 255);

                    if npc.carrying_silk > 0.1 {
                        draw_filled_circle(canvas, ux, uy - 22.0, 4.5, rgba(SUN_GOLD, 240));
                    }
                }
                _ => {
                    let row = match npc.role {
                        NpcRole::Courier => 0.0,
                        NpcRole::IronGolem => 1.0,
                        NpcRole::PulseSpark => 2.0,
                        NpcRole::SkyLantern => 3.0,
                        NpcRole::Harvester => 0.0,
                    };
                    let src = FRect::new(frame * 48.0, row * 48.0, 48.0, 48.0);
                    let dst = FRect::new(ux - 22.0, uy - 22.0, 44.0, 44.0);
                    let _ = canvas.copy(&self.sprites.units, Some(src), Some(dst));
                }
            }
        }

        // 10. Gilded Warden Sprite (serene, no loud text)
        if let Some(ev) = &sim.greater_event {
            if ev.kind == GreaterEventKind::GildedWarden {
                let wf = ((self.time * 3.0) as usize % 2) as f32;
                let wx = ev.warden_x + sx;
                let wy = ev.warden_y + sy;
                let src = FRect::new(wf * 128.0, 0.0, 128.0, 128.0);
                let dst = FRect::new(wx - 64.0, wy - 64.0, 128.0, 128.0);
                let _ = canvas.copy(&self.sprites.warden, Some(src), Some(dst));
            }
        }

        // 11. Weaver Player Avatars + Diegetic World Cues (Riot, Low Stability, Ascension Near)
        let weaver_frame = ((self.time * 6.0) as usize % 4) as f32;
        for p in &sim.players {
            if !p.active || p.civic.collapsed {
                continue;
            }
            let px = p.x + sx;
            let py = p.y + sy;
            let col = PLAYER_COLORS[p.id];

            // Preview line if currently linking a pipe
            if let Some(from_id) = p.linking_from {
                let fn_node = &sim.arena.nodes[from_id];
                canvas.set_draw_color(Color::RGBA(col[0], col[1], col[2], 200));
                let _ = canvas.draw_line(
                    FPoint::new(fn_node.x + sx, fn_node.y + sy),
                    FPoint::new(px, py),
                );
            }

            // Diegetic Cue: Ascension Near (composite_score >= 75.0) — radiant Sun Gold halo
            if p.civic.composite_score() >= 75.0 {
                let glow = (self.time * 3.2).sin() * 0.5 + 0.5;
                draw_filled_circle(canvas, px, py - 4.0, 42.0 + glow * 8.0, rgba(SUN_GOLD, 34));
                draw_ring(canvas, px, py - 4.0, 40.0 + glow * 6.0, rgba(SUN_GOLD, 185));
                draw_ring(canvas, px, py - 4.0, 48.0 + glow * 4.0, rgba(CLOUD_BRIGHT, 130));
            }

            // Diegetic Cue: Low Stability (STB < 20) — flickering pale ground halo
            if p.civic.stability < 20.0 {
                let flick = ((self.time * 11.0).sin() * 0.5 + 0.5).powf(2.0);
                let a = (50.0 + flick * 140.0) as u8;
                draw_ring(canvas, px, py + 14.0, 28.0 + flick * 5.0, rgba(LIMESTONE, a));
                draw_ring(canvas, px, py + 14.0, 34.0, rgba(EARTH_INK, a / 2));
            }

            // Diegetic Cue: Civic Riot (DEM < 25) — restless Terracotta/Sunset-Orange embers & trembling aura
            if p.civic.in_riot {
                let tremble_x = (self.time * 29.0 + p.id as f32).sin() * 2.5;
                let tremble_y = (self.time * 23.0 + p.id as f32).cos() * 2.5;
                let r_pulse = (self.time * 10.0).sin() * 4.0;
                draw_ring(
                    canvas,
                    px + tremble_x,
                    py + tremble_y,
                    35.0 + r_pulse,
                    rgba(SUNSET_ORANGE, 220),
                );
                draw_ring(
                    canvas,
                    px - tremble_x,
                    py - tremble_y,
                    41.0 - r_pulse * 0.5,
                    rgba(TERRACOTTA, 165),
                );
                for k in 0..5 {
                    let a = self.time * 4.2 + k as f32 * (std::f32::consts::TAU / 5.0);
                    let dist = 32.0 + (self.time * 6.0 + k as f32 * 1.7).sin() * 7.0;
                    let ex = px + a.cos() * dist;
                    let ey = py + a.sin() * dist * 0.72 - 6.0;
                    draw_filled_circle(
                        canvas,
                        ex,
                        ey,
                        3.0,
                        if k % 2 == 0 {
                            rgba(SUNSET_ORANGE, 225)
                        } else {
                            rgba(TERRACOTTA, 210)
                        },
                    );
                }
            }

            // Continuous Visual Upgrade: Iron Bastion warm brass ring
            if p.abilities.has(AbilityId::IronBastion) {
                draw_ring(canvas, px, py, 37.0, rgba(OCHRE_PATH, 215));
            }
            // Continuous Visual Upgrade: Twin-Weave Loom sunlit halo
            if p.abilities.has(AbilityId::TwinWeaveLoom) {
                draw_ring(canvas, px, py - 8.0, 44.0, rgba(SUN_GOLD, 165));
            }
            // Continuous Visual Upgrade: Civic Lanterns orbiting around Weaver
            if p.abilities.has(AbilityId::CivicLanterns) {
                for k in 0..3 {
                    let a = self.time * 2.2 + k as f32 * (std::f32::consts::TAU / 3.0);
                    let lx = px + a.cos() * 44.0;
                    let ly = py + a.sin() * 28.0;
                    draw_filled_circle(canvas, lx, ly, 5.0, rgba(SUN_GOLD, 185));
                    draw_filled_circle(canvas, lx, ly, 2.5, rgb(CLOUD_BRIGHT));
                }
            }

            // Soft ground shadow + player identity ring
            draw_filled_circle(canvas, px, py + 19.0, 19.0, rgba(EARTH_INK, 42));
            draw_ring(canvas, px, py + 18.0, 22.0, Color::RGBA(col[0], col[1], col[2], 235));

            // Weaver sprite
            self.sprites.weavers.set_color_mod(
                ((col[0] as u16 + 255) / 2) as u8,
                ((col[1] as u16 + 255) / 2) as u8,
                ((col[2] as u16 + 255) / 2) as u8,
            );
            let src = FRect::new(weaver_frame * 64.0, 0.0, 64.0, 64.0);
            let dst = FRect::new(px - 32.0, py - 38.0, 64.0, 64.0);
            let _ = canvas.copy(&self.sprites.weavers, Some(src), Some(dst));
            self.sprites.weavers.set_color_mod(255, 255, 255);

            // Whisper-quiet diegetic mode cue beneath Weaver (no box)
            let mode_str = format!(
                "{} · {}",
                p.selected_pipe_mode.label(),
                p.selected_unit.label()
            );
            self.font.draw_text_centered(
                canvas,
                &mode_str,
                px,
                py + 29.0,
                12.5,
                rgba(EARTH_INK, 155),
                false,
            );
        }

        // 12. Particles & Subtle Floating Texts
        for pt in &sim.particles {
            let a = ((pt.life / pt.max_life).clamp(0.0, 1.0) * 235.0) as u8;
            canvas.set_draw_color(Color::RGBA(pt.color[0], pt.color[1], pt.color[2], a));
            let _ = canvas.fill_rect(FRect::new(
                pt.x + sx - pt.size * 0.5,
                pt.y + sy - pt.size * 0.5,
                pt.size,
                pt.size,
            ));
        }
        for ft in &sim.floating_texts {
            let a = ((ft.life / 1.8).clamp(0.0, 1.0) * 215.0) as u8;
            self.font.draw_text_centered(
                canvas,
                &ft.text,
                ft.x + sx,
                ft.y + sy,
                16.0,
                Color::RGBA(ft.color[0], ft.color[1], ft.color[2], a),
                true,
            );
        }

        // 13. Ambient Gliding Flocks of Silhouetted Birds
        self.draw_birds(canvas, sx * 0.3, sy * 0.3);

        // 14. Epoch Atmospheric Lighting Wash (smoothly shifts across Dawn / Zenith / Dusk / Eclipse)
        self.draw_epoch_atmosphere(canvas, sim);

        // 15. Radical Minimalist GUI (Zero bars, zero boxes — corner numerals + whisper Epoch word)
        self.render_minimal_hud(canvas, sim);

        // 16. Optional F1 QR Overlay mid-match
        if self.show_qr_overlay {
            self.render_qr_overlay(canvas, net);
        }
    }

    // ── Solarpunk Scenery Helpers ─────────────────────────────────────────────
    fn draw_clouds(&self, canvas: &mut Canvas<Window>, ox: f32, oy: f32, opacity_scale: f32) {
        let clouds: &[(f32, f32, f32, f32)] = &[
            (180.0, 56.0, 1.15, 7.0),
            (610.0, 42.0, 0.92, 5.2),
            (1080.0, 62.0, 1.25, 6.4),
            (1560.0, 48.0, 1.05, 8.1),
            (1840.0, 72.0, 0.85, 5.8),
        ];
        for &(base_x, y, scale, speed) in clouds {
            let x = ((base_x + self.time * speed) % (ARENA_W + 320.0)) - 160.0 + ox;
            let cy = y + oy;
            let a_under = (150.0 * opacity_scale) as u8;
            let a_top = (225.0 * opacity_scale) as u8;

            // Warm Cloud Cream undersides
            draw_filled_circle(canvas, x - 34.0 * scale, cy + 9.0 * scale, 24.0 * scale, rgba(CLOUD_CREAM, a_under));
            draw_filled_circle(canvas, x + 2.0 * scale, cy + 12.0 * scale, 30.0 * scale, rgba(CLOUD_CREAM, a_under));
            draw_filled_circle(canvas, x + 38.0 * scale, cy + 8.0 * scale, 22.0 * scale, rgba(CLOUD_CREAM, a_under));

            // Bright sunlit cumulus puffs
            draw_filled_circle(canvas, x - 38.0 * scale, cy + 2.0 * scale, 22.0 * scale, rgba(CLOUD_BRIGHT, a_top));
            draw_filled_circle(canvas, x - 10.0 * scale, cy - 8.0 * scale, 28.0 * scale, rgba(CLOUD_BRIGHT, a_top));
            draw_filled_circle(canvas, x + 20.0 * scale, cy - 4.0 * scale, 25.0 * scale, rgba(CLOUD_BRIGHT, a_top));
            draw_filled_circle(canvas, x + 44.0 * scale, cy + 4.0 * scale, 18.0 * scale, rgba(CLOUD_BRIGHT, a_top));
        }
    }

    fn draw_rolling_ridges(&self, canvas: &mut Canvas<Window>, ox: f32, oy: f32) {
        let step = 24.0;
        let mut x = -24.0;
        while x < ARENA_W + 24.0 {
            // Far sunlit sage-blue ridge
            let h1 = 128.0
                + (x * 0.0042).sin() * 18.0
                + (x * 0.0095 + 1.2).cos() * 9.0;
            canvas.set_draw_color(rgba((118, 178, 152), 185));
            let _ = canvas.fill_rect(FRect::new(x + ox, h1 + oy, step + 1.0, 175.0 - h1));

            // Mid Living Green ridge
            let h2 = 140.0
                + (x * 0.0055 + 2.4).sin() * 14.0
                + (x * 0.011).cos() * 7.0;
            canvas.set_draw_color(rgba(LEAF_LIVING, 190));
            let _ = canvas.fill_rect(FRect::new(x + ox, h2 + oy, step + 1.0, 175.0 - h2));

            x += step;
        }
    }

    fn draw_meadow_flora(&self, canvas: &mut Canvas<Window>, sx: f32, sy: f32) {
        for i in 0..42 {
            let fi = i as f32;
            let fx = 120.0 + ((fi * 173.3) % 1680.0);
            let fy = 175.0 + ((fi * 97.7) % 810.0);
            // Skip inside the twin rivers
            if (fx > 545.0 && fx < 685.0) || (fx > 1235.0 && fx < 1375.0) {
                continue;
            }
            let sway = (self.time * 1.8 + fi * 0.7).sin() * 2.2;
            canvas.set_draw_color(rgba(LEAF_LIVING, 110));
            let _ = canvas.draw_line(
                FPoint::new(fx + sx, fy + sy),
                FPoint::new(fx + sx + sway, fy + sy - 7.0),
            );
            if i % 3 == 0 {
                let col = if i % 6 == 0 { CLOUD_BRIGHT } else { SUN_GOLD };
                canvas.set_draw_color(rgba(col, 175));
                let _ = canvas.fill_rect(FRect::new(fx + sx + sway - 1.5, fy + sy - 9.0, 3.0, 3.0));
            }
        }
    }

    fn draw_meadow_paths(&self, canvas: &mut Canvas<Window>, sx: f32, sy: f32) {
        // Horizontal sunlit meadow walk through Central Loom & bridges
        canvas.set_draw_color(rgba(CLOUD_CREAM, 135));
        let _ = canvas.fill_rect(FRect::new(220.0 + sx, 526.0 + sy, 1480.0, 48.0));
        // Vertical sunlit walk through Central Loom & north/south gates
        let _ = canvas.fill_rect(FRect::new(936.0 + sx, 195.0 + sy, 48.0, 720.0));
        // North & south perimeter walks across river causeways
        canvas.set_draw_color(rgba(CLOUD_CREAM, 105));
        let _ = canvas.fill_rect(FRect::new(220.0 + sx, 206.0 + sy, 1480.0, 38.0));
        let _ = canvas.fill_rect(FRect::new(220.0 + sx, 856.0 + sy, 1480.0, 38.0));

        // Subtle warm ochre borders along the central crossroads
        canvas.set_draw_color(rgba(OCHRE_PATH, 70));
        let _ = canvas.draw_line(FPoint::new(220.0 + sx, 526.0 + sy), FPoint::new(1700.0 + sx, 526.0 + sy));
        let _ = canvas.draw_line(FPoint::new(220.0 + sx, 574.0 + sy), FPoint::new(1700.0 + sx, 574.0 + sy));
    }

    fn draw_cerulean_rivers(&self, canvas: &mut Canvas<Window>, sx: f32, sy: f32) {
        for rx in [560.0_f32, 1250.0] {
            // Sandy limestone riverbanks
            canvas.set_draw_color(rgba(CLOUD_CREAM, 185));
            let _ = canvas.fill_rect(FRect::new(rx - 8.0 + sx, 148.0 + sy, 126.0, ARENA_H - 148.0));

            // Deep cerulean water channel
            canvas.set_draw_color(rgb(RIVER_BLUE));
            let _ = canvas.fill_rect(FRect::new(rx + sx, 148.0 + sy, 110.0, ARENA_H - 148.0));

            // Soft inner river highlight band
            canvas.set_draw_color(rgba(SKY_SOFT, 85));
            let _ = canvas.fill_rect(FRect::new(rx + 18.0 + sx, 148.0 + sy, 74.0, ARENA_H - 148.0));

            // Animated horizontal shimmer ripples drifting gently south
            canvas.set_draw_color(rgba(RIVER_SHIMMER, 175));
            for k in 0..18 {
                let ry = 158.0 + ((k as f32 * 54.0 + self.time * 28.0) % (ARENA_H - 170.0));
                let phase = (self.time * 1.6 + k as f32 * 1.1).sin();
                let rw = 26.0 + (k % 3) as f32 * 10.0;
                let lx = rx + 16.0 + (phase * 0.5 + 0.5) * (78.0 - rw);
                let _ = canvas.fill_rect(FRect::new(lx + sx, ry + sy, rw, 2.5));
            }

            // Clean ink bank lines
            canvas.set_draw_color(rgba(EARTH_INK, 105));
            let _ = canvas.draw_line(FPoint::new(rx + sx, 148.0 + sy), FPoint::new(rx + sx, ARENA_H + sy));
            let _ = canvas.draw_line(
                FPoint::new(rx + 110.0 + sx, 148.0 + sy),
                FPoint::new(rx + 110.0 + sx, ARENA_H + sy),
            );

            // Walkable arched limestone north & south causeways
            for cy_walk in [180.0_f32, 830.0] {
                self.draw_limestone_bridge(canvas, rx + sx, cy_walk + sy, 110.0, 90.0, 1.0);
            }
        }
    }

    fn draw_limestone_bridge(
        &self,
        canvas: &mut Canvas<Window>,
        bx: f32,
        by: f32,
        bw: f32,
        bh: f32,
        anim: f32,
    ) {
        if anim > 0.05 {
            let w = bw * anim;
            let offset = (bw - w) * 0.5;
            let x = bx + offset;

            // Soft water shadow beneath bridge
            canvas.set_draw_color(rgba(EARTH_INK, 55));
            let _ = canvas.fill_rect(FRect::new(x, by + bh, w, 7.0));

            // Warm limestone span
            canvas.set_draw_color(rgb(LIMESTONE));
            let _ = canvas.fill_rect(FRect::new(x, by, w, bh));

            // Inner ochre walkway inlay
            canvas.set_draw_color(rgba(CLOUD_CREAM, 210));
            let _ = canvas.fill_rect(FRect::new(x + 4.0, by + 10.0, (w - 8.0).max(0.0), bh - 20.0));

            // Clean Earth Shadow ink parapet & decorative arch curves
            canvas.set_draw_color(rgb(EARTH_INK));
            let _ = canvas.draw_rect(FRect::new(x, by, w, bh));
            let _ = canvas.draw_line(FPoint::new(x, by + 8.0), FPoint::new(x + w, by + 8.0));
            let _ = canvas.draw_line(
                FPoint::new(x, by + bh - 8.0),
                FPoint::new(x + w, by + bh - 8.0),
            );
            // Subtle masonry arch curve across the span
            let segs = 12;
            let mut prev = FPoint::new(x, by + bh - 12.0);
            for s in 1..=segs {
                let t = s as f32 / segs as f32;
                let arch_y = by + bh - 12.0 - (t * std::f32::consts::PI).sin() * 14.0;
                let cur = FPoint::new(x + w * t, arch_y);
                canvas.set_draw_color(rgba(EARTH_INK, 120));
                let _ = canvas.draw_line(prev, cur);
                prev = cur;
            }
        } else {
            // Retracted bridge: gentle limestone abutment piers on riverbanks (no text)
            canvas.set_draw_color(rgba(LIMESTONE, 175));
            let _ = canvas.fill_rect(FRect::new(bx, by + 12.0, 9.0, bh - 24.0));
            let _ = canvas.fill_rect(FRect::new(bx + bw - 9.0, by + 12.0, 9.0, bh - 24.0));
            canvas.set_draw_color(rgba(EARTH_INK, 110));
            let _ = canvas.draw_rect(FRect::new(bx, by + 12.0, 9.0, bh - 24.0));
            let _ = canvas.draw_rect(FRect::new(bx + bw - 9.0, by + 12.0, 9.0, bh - 24.0));
        }
    }

    fn draw_portcullis_gate(
        &self,
        canvas: &mut Canvas<Window>,
        gx: f32,
        gy: f32,
        gw: f32,
        gh: f32,
        anim: f32,
    ) {
        let closed_amt = 1.0 - anim;

        // Moss-and-stone arch pillars flanking the gate
        for px in [gx - 12.0, gx + gw] {
            canvas.set_draw_color(rgb(LIMESTONE));
            let _ = canvas.fill_rect(FRect::new(px, gy - 4.0, 12.0, gh + 8.0));
            canvas.set_draw_color(rgba(LEAF_LIVING, 185));
            let _ = canvas.fill_rect(FRect::new(px + 2.0, gy - 4.0, 8.0, 9.0));
            canvas.set_draw_color(rgb(EARTH_INK));
            let _ = canvas.draw_rect(FRect::new(px, gy - 4.0, 12.0, gh + 8.0));
        }

        if closed_amt > 0.08 {
            let bar_w = gw * closed_amt;
            // Warm bronze-shadow backing
            canvas.set_draw_color(rgba(EARTH_INK, 165));
            let _ = canvas.fill_rect(FRect::new(gx, gy + 4.0, bar_w, gh - 8.0));
            // Vertical portcullis bars
            canvas.set_draw_color(rgb(OCHRE_PATH));
            let mut bx = gx + 8.0;
            while bx < gx + bar_w - 4.0 {
                let _ = canvas.fill_rect(FRect::new(bx, gy + 2.0, 4.0, gh - 4.0));
                bx += 14.0;
            }
            canvas.set_draw_color(rgb(EARTH_INK));
            let _ = canvas.draw_rect(FRect::new(gx, gy + 4.0, bar_w, gh - 8.0));
        } else {
            // Open archway threshold stones
            canvas.set_draw_color(rgba(LIMESTONE, 125));
            let _ = canvas.fill_rect(FRect::new(gx, gy + gh * 0.35, gw, gh * 0.3));
            canvas.set_draw_color(rgba(EARTH_INK, 65));
            let _ = canvas.draw_rect(FRect::new(gx, gy + gh * 0.35, gw, gh * 0.3));
        }
    }

    fn draw_birds(&self, canvas: &mut Canvas<Window>, ox: f32, oy: f32) {
        let flocks: &[(f32, f32, f32, usize)] = &[
            (120.0, 78.0, 34.0, 4),
            (940.0, 114.0, 26.0, 3),
            (1480.0, 66.0, 30.0, 4),
        ];
        canvas.set_draw_color(rgba(EARTH_INK, 165));
        for (fi, &(start_x, base_y, speed, count)) in flocks.iter().enumerate() {
            let lead_x = ((start_x + self.time * speed) % (ARENA_W + 240.0)) - 120.0 + ox;
            let lead_y = base_y + (self.time * 0.8 + fi as f32).sin() * 10.0 + oy;
            for b in 0..count {
                let fb = b as f32;
                let bx = lead_x - fb * 17.0;
                let by = lead_y + (if b % 2 == 0 { -1.0 } else { 1.0 }) * fb * 5.5;
                let flap = (self.time * 6.5 + fi as f32 * 2.1 + fb * 0.9).sin() * 4.5;
                let _ = canvas.draw_line(
                    FPoint::new(bx - 6.0, by - flap),
                    FPoint::new(bx, by),
                );
                let _ = canvas.draw_line(
                    FPoint::new(bx, by),
                    FPoint::new(bx + 6.0, by - flap),
                );
            }
        }
    }

    fn draw_resource_spots(&self, canvas: &mut Canvas<Window>, sim: &GameSim, sx: f32, sy: f32) {
        use crate::sim::arena::ResourceKind;
        for r in &sim.arena.resources {
            let rx = r.x + sx;
            let ry = r.y + sy;
            let fullness = (r.amount / r.max_amount).clamp(0.18, 1.0);
            match r.kind {
                ResourceKind::Tree => {
                    let sway = (self.time * 1.4 + r.id as f32 * 0.9).sin() * 2.0 * fullness;
                    // Ground shadow
                    draw_filled_circle(canvas, rx + 3.0, ry + 8.0, 17.0 * fullness, rgba(EARTH_INK, 48));
                    // Trunk
                    canvas.set_draw_color(Color::RGB(108, 76, 56));
                    let _ = canvas.fill_rect(FRect::new(rx - 3.5, ry - 4.0, 7.0, 14.0));
                    // Layered painterly canopy scaling with regrowth
                    let cr = 18.0 * fullness;
                    draw_filled_circle(canvas, rx - 6.0 + sway, ry - 10.0, cr * 0.85, rgba(LEAF_LIVING, 235));
                    draw_filled_circle(canvas, rx + 6.0 + sway, ry - 9.0, cr * 0.82, rgba((68, 148, 86), 230));
                    draw_filled_circle(canvas, rx + sway, ry - 16.0, cr * 0.92, rgba(LEAF_SOLAR, 235));
                    draw_filled_circle(canvas, rx - 3.0 + sway, ry - 20.0, cr * 0.45, rgba(SUN_GOLD, 90));
                }
                ResourceKind::Stone => {
                    let sr = 15.0 * fullness;
                    draw_filled_circle(canvas, rx + 2.0, ry + 6.0, sr * 1.05, rgba(EARTH_INK, 50));
                    draw_filled_circle(canvas, rx - 6.0, ry + 1.0, sr * 0.78, rgb((148, 150, 158)));
                    draw_filled_circle(canvas, rx + 5.0, ry + 2.0, sr * 0.72, rgb((128, 132, 140)));
                    draw_filled_circle(canvas, rx, ry - 4.0, sr * 0.85, rgb(LIMESTONE));
                    draw_filled_circle(canvas, rx - 3.0, ry - 7.0, sr * 0.38, rgba(CLOUD_BRIGHT, 165));
                }
            }
        }
    }

    fn draw_epoch_atmosphere(&self, canvas: &mut Canvas<Window>, sim: &GameSim) {
        let tints: [(u8, u8, u8, f32); 4] = [
            (255, 198, 128, 28.0), // Dawn warm sunrise
            (255, 252, 240, 4.0),  // Daylight crisp sun
            (242, 138, 82, 46.0),  // Dusk golden-orange sunset
            (18, 28, 66, 124.0),   // Night serene deep indigo
        ];
        let p0 = sim.epoch.phase() % 4;
        let p1 = (p0 + 1) % 4;
        let frac = sim.epoch.beat_fraction();
        let blend = ((frac - 0.65) / 0.35).clamp(0.0, 1.0);
        let c0 = tints[p0];
        let c1 = tints[p1];
        let r = (c0.0 as f32 + (c1.0 as f32 - c0.0 as f32) * blend) as u8;
        let g = (c0.1 as f32 + (c1.1 as f32 - c0.1 as f32) * blend) as u8;
        let b = (c0.2 as f32 + (c1.2 as f32 - c0.2 as f32) * blend) as u8;
        let a = (c0.3 + (c1.3 - c0.3) * blend) as u8;
        canvas.set_draw_color(Color::RGBA(r, g, b, a));
        let _ = canvas.fill_rect(FRect::new(0.0, 0.0, ARENA_W, ARENA_H));

        // Nighttime warm lantern pools around Foundries & Shrines + drifting fireflies!
        let night_amt = ((a as f32 - 48.0) / 76.0).clamp(0.0, 1.0);
        if night_amt > 0.05 {
            for node in &sim.arena.nodes {
                if matches!(
                    node.kind,
                    NodeKind::Foundry | NodeKind::BellShrine | NodeKind::CentralLoom
                ) {
                    draw_filled_circle(
                        canvas,
                        node.x,
                        node.y,
                        68.0,
                        Color::RGBA(255, 212, 120, (night_amt * 42.0) as u8),
                    );
                }
            }
            for f in 0..24 {
                let ff = f as f32;
                let fx = 120.0 + ((ff * 183.7 + self.time * 12.0) % 1680.0);
                let fy = 180.0 + ((ff * 119.3) % 760.0) + (self.time * 1.6 + ff).sin() * 14.0;
                let glow = (self.time * 3.0 + ff * 1.7).sin() * 0.5 + 0.5;
                let fa = (night_amt * (80.0 + glow * 155.0)) as u8;
                draw_filled_circle(canvas, fx, fy, 4.5, Color::RGBA(255, 232, 130, fa / 3));
                draw_filled_circle(canvas, fx, fy, 1.8, Color::RGBA(255, 248, 185, fa));
            }
        }
    }

    // ── Greater Event Solarpunk FX ────────────────────────────────────────────
    fn render_high_tide_fx(
        &self,
        canvas: &mut Canvas<Window>,
        sx: f32,
        sy: f32,
        progress_frac: f32,
    ) {
        let swell = 14.0 + (self.time * 2.4).sin() * 6.0 + (1.0 - progress_frac) * 16.0;
        for rx in [560.0_f32, 1250.0] {
            canvas.set_draw_color(rgba(RIVER_SHIMMER, 75));
            let _ = canvas.fill_rect(FRect::new(rx - swell + sx, 148.0 + sy, swell, ARENA_H - 148.0));
            let _ = canvas.fill_rect(FRect::new(rx + 110.0 + sx, 148.0 + sy, swell, ARENA_H - 148.0));
        }
    }

    fn render_golden_gust_fx(
        &self,
        canvas: &mut Canvas<Window>,
        sx: f32,
        sy: f32,
        progress_frac: f32,
    ) {
        let intensity = 0.55 + (1.0 - progress_frac) * 0.45;
        canvas.set_draw_color(rgba(SUN_GOLD, (150.0 * intensity) as u8));
        for k in 0..16 {
            let fk = k as f32;
            let gx = ((fk * 165.0 + self.time * 280.0) % (ARENA_W + 240.0)) - 120.0 + sx;
            let gy = 180.0 + (fk * 53.0) % 780.0 + (self.time * 3.0 + fk).sin() * 14.0 + sy;
            let _ = canvas.draw_line(FPoint::new(gx, gy), FPoint::new(gx + 54.0, gy - 6.0));
        }
    }

    fn render_belfry_omen_fx(
        &self,
        canvas: &mut Canvas<Window>,
        sx: f32,
        sy: f32,
        progress_frac: f32,
    ) {
        let pulse = (self.time * 2.2) % 1.0;
        let r = 60.0 + pulse * 260.0;
        let a = ((1.0 - pulse) * (165.0 - progress_frac * 55.0)).max(0.0) as u8;
        draw_ring(canvas, 960.0 + sx, 550.0 + sy, r, rgba(CLOUD_BRIGHT, a));
        draw_ring(canvas, 960.0 + sx, 550.0 + sy, r + 4.0, rgba(SUN_GOLD, a));
    }

    // ── Radical Zero-Bar Minimalist HUD ───────────────────────────────────────
    fn render_minimal_hud(&mut self, canvas: &mut Canvas<Window>, sim: &GameSim) {
        // 1. Single thin, widely-spaced Syne Day & Time-of-Day at top-center
        let spaced_epoch = format!(
            "DAY {}  ·  {}",
            sim.epoch.day_number(),
            match sim.epoch.phase() % 4 {
                0 => "D A W N",
                1 => "D A Y L I G H T",
                2 => "D U S K",
                _ => "N I G H T",
            }
        );
        let beat_frac = sim.epoch.beat_fraction();
        // Gently brightens on beat transitions and fades to whisper-quiet opacity
        let fade = if beat_frac < 0.22 {
            1.0 - (beat_frac / 0.22) * 0.45
        } else {
            0.55 - ((beat_frac - 0.22) / 0.78) * 0.14
        };
        let epoch_alpha = (fade.clamp(0.38, 1.0) * 230.0) as u8;
        self.font.draw_display_centered(
            canvas,
            &spaced_epoch,
            ARENA_W * 0.5,
            22.0,
            24.0,
            5.0,
            rgba(CLOUD_BRIGHT, epoch_alpha),
            true,
        );

        // 2. Whisper-quiet unboxed corner marks (colored dot + minimalist score numeral + tiny phone dot)
        let corners = [
            (32.0_f32, 24.0_f32, true),                // P1 top-left
            (ARENA_W - 104.0, 24.0, true),             // P2 top-right
            (32.0, ARENA_H - 46.0, false),             // P3 bottom-left
            (ARENA_W - 104.0, ARENA_H - 46.0, false),  // P4 bottom-right
        ];
        for i in 0..4 {
            let p = &sim.players[i];
            if !p.active {
                continue;
            }
            let (cx, cy, over_sky) = corners[i];
            let col = PLAYER_COLORS[i];
            let dot_alpha = if p.civic.collapsed { 75 } else { 235 };

            // Tiny unboxed player color dot
            draw_filled_circle(
                canvas,
                cx + 8.0,
                cy + 13.0,
                6.0,
                Color::RGBA(col[0], col[1], col[2], dot_alpha),
            );
            draw_ring(canvas, cx + 8.0, cy + 13.0, 6.5, rgba(CLOUD_BRIGHT, 140));

            // Minimalist score numeral
            let score_txt = if p.civic.collapsed {
                "—".to_string()
            } else {
                format!("{:.0}", p.civic.composite_score())
            };
            let text_col = if over_sky {
                rgba(CLOUD_BRIGHT, 230)
            } else {
                rgba(EARTH_INK, 225)
            };
            self.font
                .draw_text(canvas, &score_txt, cx + 22.0, cy, 22.0, text_col, over_sky);

            // Tiny phone-connected indicator dot
            if p.phone_connected {
                draw_filled_circle(canvas, cx + 62.0, cy + 13.0, 3.0, rgba(SUN_GOLD, 225));
            }
        }
    }

    // ── Solarpunk F1 QR Overlay ───────────────────────────────────────────────
    fn render_qr_overlay(&mut self, canvas: &mut Canvas<Window>, net: &NetBridge) {
        canvas.set_draw_color(rgba(LIMESTONE, 240));
        let _ = canvas.fill_rect(FRect::new(140.0, 190.0, ARENA_W - 280.0, 660.0));
        canvas.set_draw_color(rgba(EARTH_INK, 120));
        let _ = canvas.draw_rect(FRect::new(140.0, 190.0, ARENA_W - 280.0, 660.0));

        self.font.draw_display_centered(
            canvas,
            "COMPANION LOOM",
            ARENA_W * 0.5,
            222.0,
            30.0,
            6.0,
            rgb(EARTH_INK),
            false,
        );
        self.font.draw_text_centered(
            canvas,
            "Scan to open your private ability tree & stockpiles   ·   F1 to close",
            ARENA_W * 0.5,
            266.0,
            17.0,
            rgba(EARTH_INK, 175),
            false,
        );

        let gap = 44.0;
        let size = 272.0;
        let x0 = (ARENA_W - (size * 4.0 + gap * 3.0)) * 0.5;
        for i in 0..4 {
            let x = x0 + i as f32 * (size + gap);
            let col = PLAYER_COLORS[i];
            self.font.draw_display_centered(
                canvas,
                &format!("P{}  {}", i + 1, PLAYER_NAMES[i]),
                x + size * 0.5,
                318.0,
                22.0,
                3.0,
                Color::RGB(col[0], col[1], col[2]),
                false,
            );
            draw_qr(canvas, &net.qr_codes[i], x, 356.0, size);
            self.font.draw_text_centered(
                canvas,
                &net.qr_codes[i].url,
                x + size * 0.5,
                644.0,
                14.0,
                rgba(EARTH_INK, 165),
                false,
            );
        }
    }

    // ── Solarpunk GameOver Screen ─────────────────────────────────────────────
    fn render_gameover_overlay(&mut self, canvas: &mut Canvas<Window>, sim: &GameSim) {
        // Sunlit translucent Cloud Cream veil
        canvas.set_draw_color(rgba(LIMESTONE, 236));
        let _ = canvas.fill_rect(FRect::new(260.0, 185.0, ARENA_W - 520.0, 680.0));
        canvas.set_draw_color(rgba(EARTH_INK, 95));
        let _ = canvas.draw_rect(FRect::new(260.0, 185.0, ARENA_W - 520.0, 680.0));
        canvas.set_draw_color(rgba(OCHRE_PATH, 110));
        let _ = canvas.draw_line(
            FPoint::new(ARENA_W * 0.5 - 220.0, 326.0),
            FPoint::new(ARENA_W * 0.5 + 220.0, 326.0),
        );

        self.font.draw_display_centered(
            canvas,
            "CHRONAGON CONCLUDED",
            ARENA_W * 0.5,
            234.0,
            44.0,
            8.0,
            rgb(EARTH_INK),
            false,
        );
        self.font.draw_text_centered(
            canvas,
            &sim.win_reason,
            ARENA_W * 0.5,
            346.0,
            22.0,
            rgb(LEAF_LIVING),
            false,
        );

        for (idx, p) in sim.players.iter().filter(|p| p.active).enumerate() {
            let y = 418.0 + idx as f32 * 64.0;
            let col = PLAYER_COLORS[p.id];
            draw_filled_circle(
                canvas,
                430.0,
                y + 14.0,
                6.5,
                Color::RGB(col[0], col[1], col[2]),
            );
            let line = format!(
                "P{}  {:<10}   {:5.1}   ·   DEM {:3.0}   HDI {:3.0}   GCI {:3.0}   STB {:3.0}  {}",
                p.id + 1,
                PLAYER_NAMES[p.id],
                p.civic.composite_score(),
                p.civic.democracy,
                p.civic.hdi,
                p.civic.good_realm,
                p.civic.stability,
                if p.civic.collapsed { "· collapsed" } else { "" }
            );
            self.font.draw_text(
                canvas,
                &line,
                454.0,
                y,
                21.0,
                rgb(EARTH_INK),
                false,
            );
        }

        self.font.draw_display_centered(
            canvas,
            "PRESS ENTER OR SPACE TO RETURN",
            ARENA_W * 0.5,
            772.0,
            22.0,
            5.0,
            rgb(OCHRE_PATH),
            false,
        );
    }
}

// ── Primitive Helpers ─────────────────────────────────────────────────────────

fn rgb(c: (u8, u8, u8)) -> Color {
    Color::RGB(c.0, c.1, c.2)
}

fn rgba(c: (u8, u8, u8), a: u8) -> Color {
    Color::RGBA(c.0, c.1, c.2, a)
}

fn lerp_color(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::RGB(
        (a.0 as f32 + (b.0 as f32 - a.0 as f32) * t) as u8,
        (a.1 as f32 + (b.1 as f32 - a.1 as f32) * t) as u8,
        (a.2 as f32 + (b.2 as f32 - a.2 as f32) * t) as u8,
    )
}

fn draw_vertical_gradient(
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

fn draw_qr(canvas: &mut Canvas<Window>, qr: &QrMatrix, x: f32, y: f32, size: f32) {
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

fn draw_ring(canvas: &mut Canvas<Window>, cx: f32, cy: f32, r: f32, color: Color) {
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

fn draw_arc(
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

fn day_sky_palette(day_t: f32) -> ((u8, u8, u8), (u8, u8, u8), (u8, u8, u8), f32) {
    // 4 keyframes: 0.0 Dawn, 0.25 Daylight, 0.50 Dusk, 0.75 Night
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

fn draw_filled_circle(canvas: &mut Canvas<Window>, cx: f32, cy: f32, r: f32, color: Color) {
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
