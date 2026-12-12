pub mod font;

use crate::input::InputManager;
use crate::net::{NetBridge, QrMatrix};
use crate::sim::abilities::AbilityId;
use crate::sim::arena::{NodeKind, ARENA_H, ARENA_W};
use crate::sim::ecs::NpcRole;
use crate::sim::events::GreaterEventKind;
use crate::sim::pipes::PipeMode;
use crate::sim::{GameSim, MatchPhase, PLAYER_COLORS, PLAYER_NAMES};
use font::{draw_text, draw_text_centered};
use rand::Rng;
use sdl3::pixels::{Color, PixelFormat};
use sdl3::render::{BlendMode, Canvas, FPoint, FRect, Texture, TextureCreator};
use sdl3::surface::Surface;
use sdl3::video::{Window, WindowContext};

pub struct SpriteSheet {
    pub tex: Texture,
    pub frame_w: f32,
    pub frame_h: f32,
}

impl SpriteSheet {
    pub fn load(
        tc: &TextureCreator<WindowContext>,
        path: &str,
        cols: u32,
        rows: u32,
    ) -> Result<Self, String> {
        let (tex, w, h) = load_png_texture(tc, path)?;
        Ok(Self {
            tex,
            frame_w: (w / cols.max(1)) as f32,
            frame_h: (h / rows.max(1)) as f32,
        })
    }

    pub fn frame_rect(&self, col: usize, row: usize) -> FRect {
        FRect::new(
            col as f32 * self.frame_w,
            row as f32 * self.frame_h,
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
        Ok(Self {
            weavers: SpriteSheet::load(tc, "assets/sprites/weavers.png", 4, 1)?,
            units: SpriteSheet::load(tc, "assets/sprites/units.png", 4, 4)?,
            structures: SpriteSheet::load(tc, "assets/sprites/structures.png", 6, 1)?,
            warden: SpriteSheet::load(tc, "assets/sprites/warden.png", 2, 1)?,
        })
    }
}

fn load_png_texture(
    tc: &TextureCreator<WindowContext>,
    path: &str,
) -> Result<(Texture, u32, u32), String> {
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
    Ok((tex, w, h))
}

pub struct Renderer {
    pub sprites: SpriteAssets,
    pub time: f32,
    pub show_qr_overlay: bool,
}

impl Renderer {
    pub fn new(tc: &TextureCreator<WindowContext>) -> Result<Self, String> {
        Ok(Self {
            sprites: SpriteAssets::load(tc)?,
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

    fn render_lobby(
        &self,
        canvas: &mut Canvas<Window>,
        sim: &GameSim,
        input: &InputManager,
        net: &NetBridge,
    ) {
        // Deep obsidian gothic backdrop
        canvas.set_draw_color(Color::RGB(13, 10, 20));
        canvas.clear();

        // Decorative brass border frame
        canvas.set_draw_color(Color::RGBA(206, 158, 72, 110));
        let _ = canvas.draw_rect(FRect::new(28.0, 28.0, ARENA_W - 56.0, ARENA_H - 56.0));
        let _ = canvas.draw_rect(FRect::new(36.0, 36.0, ARENA_W - 72.0, ARENA_H - 72.0));

        draw_text_centered(
            canvas,
            "CHRONAGON",
            ARENA_W * 0.5,
            64.0,
            7.5,
            Color::RGB(238, 198, 106),
        );
        draw_text_centered(
            canvas,
            "CHRONOS + AGON  |  PIPE TIME, EXPAND IN SECRET, SURVIVE GREATER EVENTS",
            ARENA_W * 0.5,
            132.0,
            2.3,
            Color::RGB(186, 174, 204),
        );

        // Input mode status banner
        draw_text_centered(
            canvas,
            &input.evdev_status,
            ARENA_W * 0.5,
            174.0,
            2.2,
            Color::RGB(115, 225, 200),
        );

        // 4 Player Join Cards with scannable QR codes!
        let card_w = 400.0;
        let card_h = 540.0;
        let gap = 36.0;
        let start_x = (ARENA_W - (card_w * 4.0 + gap * 3.0)) * 0.5;
        let y0 = 225.0;

        for i in 0..4 {
            let x = start_x + i as f32 * (card_w + gap);
            let p = &sim.players[i];
            let col = PLAYER_COLORS[i];

            canvas.set_draw_color(if p.active {
                Color::RGBA(28, 22, 40, 240)
            } else {
                Color::RGBA(18, 15, 26, 200)
            });
            let _ = canvas.fill_rect(FRect::new(x, y0, card_w, card_h));

            canvas.set_draw_color(if p.active {
                Color::RGB(col[0], col[1], col[2])
            } else {
                Color::RGB(65, 58, 80)
            });
            let _ = canvas.draw_rect(FRect::new(x, y0, card_w, card_h));

            draw_text_centered(
                canvas,
                &format!("P{} - {}", i + 1, PLAYER_NAMES[i]),
                x + card_w * 0.5,
                y0 + 20.0,
                3.0,
                Color::RGB(col[0], col[1], col[2]),
            );

            let status = if p.active { "ACTIVE (PRESS 1-4)" } else { "INACTIVE (PRESS 1-4)" };
            draw_text_centered(
                canvas,
                status,
                x + card_w * 0.5,
                y0 + 58.0,
                1.8,
                if p.active { Color::RGB(130, 240, 185) } else { Color::RGB(120, 112, 138) },
            );

            // QR Code for this player's Phone Companion!
            let qr = &net.qr_codes[i];
            draw_qr(canvas, qr, x + (card_w - 230.0) * 0.5, y0 + 105.0, 230.0);

            let phone_lbl = if p.phone_connected {
                "PHONE / LAPTOP PAIRED!"
            } else {
                "SCAN QR OR OPEN ON 2ND LAPTOP"
            };
            draw_text_centered(
                canvas,
                phone_lbl,
                x + card_w * 0.5,
                y0 + 356.0,
                2.0,
                if p.phone_connected {
                    Color::RGB(110, 245, 195)
                } else {
                    Color::RGB(220, 196, 136)
                },
            );

            draw_text_centered(
                canvas,
                &qr.url,
                x + card_w * 0.5,
                y0 + 392.0,
                1.5,
                Color::RGB(150, 145, 172),
            );

            // Keyboard hint
            let kb_hint = if !input.split_mode {
                input
                    .evdev_slots
                    .get(i)
                    .map(|s| format!("KB: {}", &s.name.chars().take(18).collect::<String>()))
                    .unwrap_or_else(|| "NO EVDEV KB".into())
            } else if i == 0 {
                "KB: WASD + SPACE/R/Q/E/C".into()
            } else if i == 1 {
                "KB: ARROWS + ENT/./N/M/RSHF".into()
            } else {
                "PLUG USB KB OR PHONE".into()
            };
            draw_text_centered(
                canvas,
                &kb_hint,
                x + card_w * 0.5,
                y0 + 445.0,
                1.6,
                Color::RGB(190, 186, 210),
            );

            // Preview Weaver sprite
            let frame = (self.time * 4.0) as usize % 4;
            let src = self.sprites.weavers.frame_rect(frame, 0);
            let dst = FRect::new(x + card_w * 0.5 - 32.0, y0 + 470.0, 64.0, 64.0);
            let _ = canvas.copy(&self.sprites.weavers.tex, Some(src), Some(dst));
        }

        // Bottom controls & Start CTA
        draw_text_centered(
            canvas,
            "KEYS: MOVE + [LINK PIPE] + [DISPATCH UNIT] + [Q: PIPE MODE] + [E: UNIT] + [C/RSHIFT: THROW CONSUMABLE]",
            ARENA_W * 0.5,
            815.0,
            2.0,
            Color::RGB(190, 180, 210),
        );
        draw_text_centered(
            canvas,
            "F2: TOGGLE SPLIT/MULTI-KB  |  F1: SHOW QR IN MATCH  |  1-4: TOGGLE PLAYERS",
            ARENA_W * 0.5,
            855.0,
            1.9,
            Color::RGB(150, 145, 175),
        );

        let pulse = ((self.time * 3.2).sin() * 0.5 + 0.5) as f32;
        let btn_col = Color::RGB(
            (215.0 + 40.0 * pulse) as u8,
            (165.0 + 45.0 * pulse) as u8,
            (75.0 + 35.0 * pulse) as u8,
        );
        draw_text_centered(
            canvas,
            ">>> PRESS ENTER OR SPACE TO ENTER CHRONAGON <<<",
            ARENA_W * 0.5,
            930.0,
            3.2,
            btn_col,
        );
    }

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

        // 1. Deep cavern backdrop
        canvas.set_draw_color(Color::RGB(12, 10, 19));
        canvas.clear();

        // Carved stone arena floor slab
        canvas.set_draw_color(Color::RGB(23, 19, 34));
        let _ = canvas.fill_rect(FRect::new(90.0 + sx, 130.0 + sy, 1740.0, 845.0));

        // Subtle gothic stone sector grid lines
        canvas.set_draw_color(Color::RGBA(68, 56, 88, 70));
        for gx in (150..1800).step_by(120) {
            let _ = canvas.draw_line(
                FPoint::new(gx as f32 + sx, 130.0 + sy),
                FPoint::new(gx as f32 + sx, 975.0 + sy),
            );
        }
        for gy in (180..960).step_by(110) {
            let _ = canvas.draw_line(
                FPoint::new(90.0 + sx, gy as f32 + sy),
                FPoint::new(1830.0 + sx, gy as f32 + sy),
            );
        }

        // Abyssal chasm channels underneath the 2 Sluice-Bridges
        canvas.set_draw_color(Color::RGB(7, 5, 12));
        let _ = canvas.fill_rect(FRect::new(560.0 + sx, 130.0 + sy, 110.0, 845.0));
        let _ = canvas.fill_rect(FRect::new(1250.0 + sx, 130.0 + sy, 110.0, 845.0));
        // Walkable stone causeways north/south across chasms (so bridges are strategic shortcuts!)
        canvas.set_draw_color(Color::RGB(32, 27, 46));
        for cx_chasm in [560.0_f32, 1250.0] {
            let _ = canvas.fill_rect(FRect::new(cx_chasm + sx, 180.0 + sy, 110.0, 90.0));
            let _ = canvas.fill_rect(FRect::new(cx_chasm + sx, 830.0 + sy, 110.0, 90.0));
        }

        // Central Loom ornate stone circle
        draw_ring(canvas, 960.0 + sx, 550.0 + sy, 235.0, Color::RGBA(206, 158, 72, 65));
        draw_ring(canvas, 960.0 + sx, 550.0 + sy, 115.0, Color::RGBA(206, 158, 72, 110));

        // 2. Dynamic Sluice-Bridges
        for b in &sim.arena.bridges {
            let bx = b.x + sx;
            let by = b.y + sy;
            if b.anim > 0.05 {
                let w = b.w * b.anim;
                let offset = (b.w - w) * 0.5;
                canvas.set_draw_color(Color::RGB(118, 92, 52));
                let _ = canvas.fill_rect(FRect::new(bx + offset, by, w, b.h));
                canvas.set_draw_color(Color::RGB(218, 174, 88));
                let _ = canvas.draw_rect(FRect::new(bx + offset, by, w, b.h));
            } else {
                draw_text_centered(canvas, "CHASM", bx + b.w * 0.5, by + b.h * 0.5 - 6.0, 1.8, Color::RGB(120, 70, 90));
            }
        }

        // 3. Dynamic Iron Gates
        for g in &sim.arena.gates {
            let gx = g.x + sx;
            let gy = g.y + sy;
            let closed_amt = 1.0 - g.anim;
            if closed_amt > 0.08 {
                let bar_w = g.w * closed_amt;
                canvas.set_draw_color(Color::RGB(92, 44, 58));
                let _ = canvas.fill_rect(FRect::new(gx, gy, bar_w, g.h));
                canvas.set_draw_color(Color::RGB(235, 110, 128));
                let _ = canvas.draw_rect(FRect::new(gx, gy, bar_w, g.h));
                draw_text_centered(canvas, "SEALED", gx + bar_w * 0.5, gy + 10.0, 1.5, Color::RGB(255, 190, 195));
            } else {
                canvas.set_draw_color(Color::RGBA(120, 210, 180, 90));
                let _ = canvas.draw_rect(FRect::new(gx, gy, g.w, g.h));
            }
        }

        // 4. Greater Event Arena Visuals (Abyssal Breach tendrils / Pendulum Stasis)
        if let Some(ev) = &sim.greater_event {
            match ev.kind {
                GreaterEventKind::AbyssalBreach => {
                    let pulse = ((self.time * 4.5).sin() * 0.5 + 0.5) as f32;
                    draw_ring(
                        canvas,
                        960.0 + sx,
                        550.0 + sy,
                        80.0 + pulse * 45.0,
                        Color::RGBA(185, 75, 255, 170),
                    );
                    for pylon_id in 12..=15 {
                        let pn = &sim.arena.nodes[pylon_id];
                        canvas.set_draw_color(Color::RGBA(175, 80, 255, 150));
                        let _ = canvas.draw_line(
                            FPoint::new(960.0 + sx, 550.0 + sy),
                            FPoint::new(pn.x + sx, pn.y + sy),
                        );
                    }
                }
                GreaterEventKind::PendulumStall => {
                    draw_ring(canvas, 960.0 + sx, 550.0 + sy, 155.0, Color::RGBA(110, 210, 255, 180));
                }
                GreaterEventKind::GildedWarden => {}
            }
        }

        // 5. Temporal Pipes (curved luminous silk conduits!)
        for pipe in &sim.pipes {
            let from = &sim.arena.nodes[pipe.from_node];
            let to = &sim.arena.nodes[pipe.to_node];
            let base = if pipe.gilded {
                [248, 212, 98]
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
                canvas.set_draw_color(Color::RGBA(base[0], base[1], base[2], 195));
                let _ = canvas.draw_line(prev, cur);
                canvas.set_draw_color(Color::RGBA(base[0], base[1], base[2], 95));
                let _ = canvas.draw_line(
                    FPoint::new(prev.x, prev.y + 1.5),
                    FPoint::new(cur.x, cur.y + 1.5),
                );
                prev = cur;
            }

            // Flowing silk bead showing direction & mode
            let flow_speed = if pipe.haste_timer > 0.0 { 1.4 } else { 0.55 };
            let t = (self.time * flow_speed + pipe.id as f32 * 0.37) % 1.0;
            let inv = 1.0 - t;
            let bx = inv * inv * from.x + 2.0 * inv * t * mx + t * t * to.x + sx;
            let by = inv * inv * from.y + 2.0 * inv * t * my + t * t * to.y + sy;
            canvas.set_draw_color(Color::RGB(255, 250, 225));
            let _ = canvas.fill_rect(FRect::new(bx - 3.0, by - 3.0, 6.0, 6.0));

            // Pipe mode badge at midpoint
            let badge = match pipe.mode {
                PipeMode::Live => "+0",
                PipeMode::EchoOne => "+1",
                PipeMode::EchoTwo => "+2",
                PipeMode::CycleLoop => "LP",
            };
            draw_text_centered(
                canvas,
                badge,
                mx + sx,
                my + sy - 10.0,
                1.4,
                Color::RGBA(base[0], base[1], base[2], 210),
            );
        }

        // Temporal Cocoons waiting for future beats!
        for c in &sim.cocoons {
            if let Some(pipe) = sim.pipes.iter().find(|p| p.id == c.pipe_id) {
                let n = &sim.arena.nodes[pipe.from_node];
                let pulse = ((self.time * 6.0).sin() * 4.0) as f32;
                draw_ring(
                    canvas,
                    n.x + sx,
                    n.y + sy,
                    30.0 + pulse,
                    Color::RGBA(130, 230, 255, 190),
                );
            }
        }

        // 6. Arena Nodes (structures.png sprites!)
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

            if let Some(owner) = node.owner {
                let oc = PLAYER_COLORS[owner];
                draw_ring(canvas, nx, ny, 38.0, Color::RGBA(oc[0], oc[1], oc[2], 210));
            }
            if node.pulse_glow > 0.05 {
                draw_ring(
                    canvas,
                    nx,
                    ny,
                    42.0 + (1.0 - node.pulse_glow) * 20.0,
                    Color::RGBA(255, 235, 160, (node.pulse_glow * 220.0) as u8),
                );
            }

            let src = self.sprites.structures.frame_rect(tile_idx, 0);
            let size = if node.kind == NodeKind::CentralLoom { 84.0 } else { 68.0 };
            let dst = FRect::new(nx - size * 0.5, ny - size * 0.5, size, size);
            let _ = canvas.copy(&self.sprites.structures.tex, Some(src), Some(dst));

            draw_text_centered(
                canvas,
                &node.name,
                nx,
                ny + 35.0,
                1.25,
                Color::RGBA(198, 190, 214, 190),
            );
        }

        // 7. All hecs::World ECS NPCs (Harvesters, Couriers, Iron-Golems, Pulse-Sparks, Sky-Lanterns)
        for npc in sim.render_npcs() {
            let oc = PLAYER_COLORS[npc.owner.min(3)];
            let ux = npc.x + sx;
            let uy = npc.y + sy;
            let frame = (npc.phase as usize) % 4;

            if npc.rioting {
                draw_ring(canvas, ux, uy, 17.0, Color::RGBA(255, 50, 68, 220));
            } else if npc.rallied {
                draw_ring(canvas, ux, uy, 16.0, Color::RGBA(130, 235, 255, 195));
            } else {
                draw_ring(canvas, ux, uy, 14.0, Color::RGBA(oc[0], oc[1], oc[2], 130));
            }

            match npc.role {
                NpcRole::Harvester => {
                    // Compact autonomous Harvester Weaver NPC!
                    self.sprites.weavers.tex.set_color_mod(
                        ((oc[0] as u16 + 255) / 2) as u8,
                        ((oc[1] as u16 + 255) / 2) as u8,
                        ((oc[2] as u16 + 255) / 2) as u8,
                    );
                    let src = self.sprites.weavers.frame_rect(frame, 0);
                    let dst = FRect::new(ux - 22.0, uy - 26.0, 44.0, 44.0);
                    let _ = canvas.copy(&self.sprites.weavers.tex, Some(src), Some(dst));
                    self.sprites.weavers.tex.set_color_mod(255, 255, 255);

                    // Visible glowing Silk bundle when carrying harvested resources!
                    if npc.carrying_silk > 0.1 {
                        canvas.set_draw_color(Color::RGB(255, 226, 115));
                        let _ = canvas.fill_rect(FRect::new(ux - 4.0, uy - 28.0, 8.0, 8.0));
                    }
                }
                _ => {
                    let row = match npc.role {
                        NpcRole::Courier => 0,
                        NpcRole::IronGolem => 1,
                        NpcRole::PulseSpark => 2,
                        NpcRole::SkyLantern => 3,
                        NpcRole::Harvester => 0,
                    };
                    let src = self.sprites.units.frame_rect(frame, row);
                    let dst = FRect::new(ux - 24.0, uy - 24.0, 48.0, 48.0);
                    let _ = canvas.copy(&self.sprites.units.tex, Some(src), Some(dst));
                }
            }
        }

        // 8. Gilded Warden Boss Sprite (if active!)
        if let Some(ev) = &sim.greater_event {
            if ev.kind == GreaterEventKind::GildedWarden {
                let wf = (self.time * 3.0) as usize % 2;
                let wx = ev.warden_x + sx;
                let wy = ev.warden_y + sy;
                let src = self.sprites.warden.frame_rect(wf, 0);
                let dst = FRect::new(wx - 68.0, wy - 68.0, 136.0, 136.0);
                let _ = canvas.copy(&self.sprites.warden.tex, Some(src), Some(dst));
                draw_text_centered(
                    canvas,
                    &format!("GILDED WARDEN {:.0}%", (1.0 - ev.progress / ev.target) * 100.0),
                    wx,
                    wy - 76.0,
                    1.8,
                    Color::RGB(255, 115, 125),
                );
            }
        }

        // 9. Tactical Keyboard Command Cursors + Home Foundry Visual Upgrades + Civic Riot Effects!
        for p in &sim.players {
            if !p.active || p.civic.collapsed {
                continue;
            }
            let px = p.x + sx;
            let py = p.y + sy;
            let col = PLAYER_COLORS[p.id];
            let home = &sim.arena.nodes[p.id];
            let (hx, hy) = (home.x + sx, home.y + sy);

            // Continuous Visual Upgrades rendered live on Home Foundry!
            if p.abilities.has(AbilityId::IronBastion) {
                draw_ring(canvas, hx, hy, 48.0, Color::RGBA(235, 195, 95, 220));
            }
            if p.abilities.has(AbilityId::TwinWeaveLoom) {
                draw_ring(canvas, hx, hy, 56.0, Color::RGBA(255, 235, 145, 155));
            }
            if p.abilities.has(AbilityId::CivicLanterns) {
                for k in 0..3 {
                    let a = self.time * 2.2 + k as f32 * (std::f32::consts::TAU / 3.0);
                    let lx = hx + a.cos() * 52.0;
                    let ly = hy + a.sin() * 38.0;
                    canvas.set_draw_color(Color::RGB(255, 240, 175));
                    let _ = canvas.fill_rect(FRect::new(lx - 4.0, ly - 4.0, 8.0, 8.0));
                }
            }

            // Preview line if currently linking a pipe!
            if let Some(from_id) = p.linking_from {
                let fn_node = &sim.arena.nodes[from_id];
                canvas.set_draw_color(Color::RGBA(col[0], col[1], col[2], 210));
                let _ = canvas.draw_line(
                    FPoint::new(fn_node.x + sx, fn_node.y + sy),
                    FPoint::new(px, py),
                );
            }

            // Expanding Rally Pulse Ring when player orders nearby NPC swarm!
            if p.rally_pulse > 0.02 {
                let rr = 28.0 + (1.0 - p.rally_pulse) * 140.0;
                draw_ring(
                    canvas,
                    px,
                    py,
                    rr,
                    Color::RGBA(col[0], col[1], col[2], (p.rally_pulse * 220.0) as u8),
                );
            }

            // Civic Riot Visuals (DEM < 25)!
            if p.civic.in_riot {
                let r_pulse = ((self.time * 12.0).sin() * 5.0) as f32;
                draw_ring(canvas, px, py, 30.0 + r_pulse, Color::RGBA(255, 45, 65, 235));
                draw_text_centered(canvas, "RIOT!", px, py - 42.0, 1.9, Color::RGB(255, 70, 82));
            }

            // Sleek Tactical Command Reticle (zero-mouse keyboard commander cursor!)
            draw_ring(canvas, px, py, 22.0, Color::RGBA(col[0], col[1], col[2], 235));
            draw_ring(canvas, px, py, 10.0, Color::RGBA(255, 248, 226, 210));
            canvas.set_draw_color(Color::RGB(col[0], col[1], col[2]));
            let _ = canvas.draw_line(FPoint::new(px - 28.0, py), FPoint::new(px - 12.0, py));
            let _ = canvas.draw_line(FPoint::new(px + 12.0, py), FPoint::new(px + 28.0, py));
            let _ = canvas.draw_line(FPoint::new(px, py - 28.0), FPoint::new(px, py - 12.0));
            let _ = canvas.draw_line(FPoint::new(px, py + 12.0), FPoint::new(px, py + 28.0));

            // Compact command mode tag
            draw_text_centered(
                canvas,
                &format!("P{} {} {}", p.id + 1, p.selected_pipe_mode.label(), p.selected_unit.label()),
                px,
                py + 30.0,
                1.35,
                Color::RGB(col[0], col[1], col[2]),
            );
        }

        // 10. Particles & Floating Texts
        for pt in &sim.particles {
            let a = ((pt.life / pt.max_life).clamp(0.0, 1.0) * 255.0) as u8;
            canvas.set_draw_color(Color::RGBA(pt.color[0], pt.color[1], pt.color[2], a));
            let _ = canvas.fill_rect(FRect::new(
                pt.x + sx - pt.size * 0.5,
                pt.y + sy - pt.size * 0.5,
                pt.size,
                pt.size,
            ));
        }
        for ft in &sim.floating_texts {
            let a = ((ft.life / 1.8).clamp(0.0, 1.0) * 255.0) as u8;
            draw_text_centered(
                canvas,
                &ft.text,
                ft.x + sx,
                ft.y + sy,
                1.8,
                Color::RGBA(ft.color[0], ft.color[1], ft.color[2], a),
            );
        }

        // 11. Top HUD: Epoch Wheel + Greater Event Banner + 4 Civic Index Cards
        self.render_hud(canvas, sim);

        // 12. Optional F1 QR Overlay mid-match
        if self.show_qr_overlay {
            self.render_qr_overlay(canvas, net);
        }
    }

    fn render_hud(&self, canvas: &mut Canvas<Window>, sim: &GameSim) {
        // Top translucent bar
        canvas.set_draw_color(Color::RGBA(14, 11, 22, 230));
        let _ = canvas.fill_rect(FRect::new(0.0, 0.0, ARENA_W, 118.0));
        canvas.set_draw_color(Color::RGBA(206, 158, 72, 130));
        let _ = canvas.draw_line(FPoint::new(0.0, 118.0), FPoint::new(ARENA_W, 118.0));

        // Center Epoch Wheel Panel
        let cx = ARENA_W * 0.5;
        let remain = (sim.max_match_time - sim.match_time).max(0.0) as u32;
        draw_text_centered(
            canvas,
            &format!(
                "CHRONAGON  |  {} (BEAT {})  |  {:02}:{:02}",
                sim.epoch.phase_name(),
                sim.epoch.beat_index,
                remain / 60,
                remain % 60
            ),
            cx,
            12.0,
            2.2,
            Color::RGB(242, 206, 118),
        );

        // 4-Beat Epoch progress segments
        let seg_w = 105.0;
        let seg_gap = 10.0;
        let total_w = seg_w * 4.0 + seg_gap * 3.0;
        let bx0 = cx - total_w * 0.5;
        let phase = sim.epoch.phase();
        let frac = sim.epoch.beat_fraction();
        let names = ["DAWN", "ZENITH", "DUSK", "ECLIPSE"];
        for i in 0..4 {
            let x = bx0 + i as f32 * (seg_w + seg_gap);
            canvas.set_draw_color(Color::RGB(32, 26, 46));
            let _ = canvas.fill_rect(FRect::new(x, 42.0, seg_w, 20.0));
            if i == phase {
                canvas.set_draw_color(Color::RGB(238, 188, 86));
                let _ = canvas.fill_rect(FRect::new(x, 42.0, seg_w * frac, 20.0));
            }
            canvas.set_draw_color(if i == phase {
                Color::RGB(255, 232, 155)
            } else {
                Color::RGB(82, 70, 102)
            });
            let _ = canvas.draw_rect(FRect::new(x, 42.0, seg_w, 20.0));
            draw_text_centered(canvas, names[i], x + seg_w * 0.5, 47.0, 1.35, Color::RGB(242, 236, 224));
        }

        // Greater Event Banner (or countdown)
        if let Some(ev) = &sim.greater_event {
            canvas.set_draw_color(Color::RGBA(155, 34, 58, 225));
            let _ = canvas.fill_rect(FRect::new(cx - 340.0, 70.0, 680.0, 42.0));
            canvas.set_draw_color(Color::RGB(255, 115, 130));
            let _ = canvas.draw_rect(FRect::new(cx - 340.0, 70.0, 680.0, 42.0));
            draw_text_centered(
                canvas,
                &format!(
                    "{}  ({:.0}S)  [{:.0}/{:.0}]",
                    ev.kind.title(),
                    ev.time_left,
                    ev.progress,
                    ev.target
                ),
                cx,
                76.0,
                1.65,
                Color::RGB(255, 235, 225),
            );
            draw_text_centered(
                canvas,
                ev.kind.objective_hint(),
                cx,
                96.0,
                1.25,
                Color::RGB(255, 205, 165),
            );
        } else {
            draw_text_centered(
                canvas,
                &format!("NEXT GREATER EVENT IN {:.0}S  |  F1: PHONE QR CODES", sim.next_event_timer.max(0.0)),
                cx,
                82.0,
                1.6,
                Color::RGB(162, 154, 186),
            );
        }

        // 4 Player Civic Index HUD Cards (2 on left of top bar, 2 on right of top bar)
        let positions = [(16.0, 8.0), (312.0, 8.0), (1320.0, 8.0), (1616.0, 8.0)];
        for i in 0..4 {
            let p = &sim.players[i];
            if !p.active {
                continue;
            }
            let (x, y) = positions[i];
            let col = PLAYER_COLORS[i];
            canvas.set_draw_color(if p.civic.in_riot {
                Color::RGBA(72, 18, 26, 235)
            } else {
                Color::RGBA(24, 19, 36, 230)
            });
            let _ = canvas.fill_rect(FRect::new(x, y, 286.0, 102.0));
            canvas.set_draw_color(Color::RGB(col[0], col[1], col[2]));
            let _ = canvas.draw_rect(FRect::new(x, y, 286.0, 102.0));

            let phone_dot = if p.phone_connected { "PH" } else { "--" };
            draw_text(
                canvas,
                &format!(
                    "P{} {} [{}] S:{:.0} IDX:{:.0}",
                    i + 1,
                    &PLAYER_NAMES[i][..4],
                    phone_dot,
                    p.silk,
                    p.civic.composite_score()
                ),
                x + 8.0,
                y + 7.0,
                1.5,
                Color::RGB(col[0], col[1], col[2]),
            );

            // 4 Compact Index Bars: DEM, HDI, GCI, STB
            let stats = [
                ("DEM", p.civic.democracy, if p.civic.in_riot { Color::RGB(255, 65, 80) } else { Color::RGB(76, 214, 168) }),
                ("HDI", p.civic.hdi, Color::RGB(238, 192, 84)),
                ("GCI", p.civic.good_realm, Color::RGB(110, 200, 255)),
                ("STB", p.civic.stability, Color::RGB(192, 138, 255)),
            ];
            for (k, (lbl, val, bar_col)) in stats.iter().enumerate() {
                let row_y = y + 27.0 + k as f32 * 14.0;
                draw_text(canvas, lbl, x + 8.0, row_y, 1.3, Color::RGB(190, 184, 208));
                canvas.set_draw_color(Color::RGB(38, 32, 54));
                let _ = canvas.fill_rect(FRect::new(x + 48.0, row_y + 1.0, 130.0, 8.0));
                canvas.set_draw_color(*bar_col);
                let _ = canvas.fill_rect(FRect::new(x + 48.0, row_y + 1.0, 1.3 * val.clamp(0.0, 100.0), 8.0));
                // Critical line tick for DEM at 25% and STB at 15%
                if k == 0 {
                    canvas.set_draw_color(Color::RGB(255, 65, 80));
                    let _ = canvas.fill_rect(FRect::new(
                        x + 48.0 + 1.3 * crate::sim::civic::CRITICAL_DEMOCRACY_LINE,
                        row_y - 1.0,
                        2.0,
                        12.0,
                    ));
                } else if k == 3 {
                    canvas.set_draw_color(Color::RGB(255, 65, 80));
                    let _ = canvas.fill_rect(FRect::new(
                        x + 48.0 + 1.3 * crate::sim::civic::CRITICAL_STABILITY_LINE,
                        row_y - 1.0,
                        2.0,
                        12.0,
                    ));
                }
                draw_text(
                    canvas,
                    &format!("{:.0}", val),
                    x + 184.0,
                    row_y,
                    1.3,
                    Color::RGB(232, 226, 240),
                );
            }

            // Consumable Throw Slot & live ECS NPC count indicator
            let cons = p
                .abilities
                .consumables
                .first()
                .map(|c| format!("C:{:?}({})", c, p.abilities.consumables.len()))
                .unwrap_or_else(|| "C:NONE".into());
            draw_text(
                canvas,
                &format!("{}  NPC:{}", cons, p.npc_count),
                x + 8.0,
                y + 86.0,
                1.35,
                Color::RGB(255, 215, 125),
            );
        }

        // Bottom strip hint
        canvas.set_draw_color(Color::RGBA(14, 11, 22, 220));
        let _ = canvas.fill_rect(FRect::new(0.0, 1044.0, ARENA_W, 36.0));
        draw_text_centered(
            canvas,
            "SPACE/ENT: LINK PIPE OR RALLY NPCs  |  R/.: DEPLOY/MARCH NPC  |  Q/N: PIPE  |  E/M: ROLE  |  C/RSHIFT: THROW  |  F1: QR",
            ARENA_W * 0.5,
            1055.0,
            1.6,
            Color::RGB(178, 170, 200),
        );
    }

    fn render_qr_overlay(&self, canvas: &mut Canvas<Window>, net: &NetBridge) {
        canvas.set_draw_color(Color::RGBA(8, 6, 14, 220));
        let _ = canvas.fill_rect(FRect::new(140.0, 190.0, ARENA_W - 280.0, 680.0));
        canvas.set_draw_color(Color::RGB(224, 180, 88));
        let _ = canvas.draw_rect(FRect::new(140.0, 190.0, ARENA_W - 280.0, 680.0));

        draw_text_centered(
            canvas,
            "SCAN QR CODE ON PHONE FOR PRIVATE ABILITY TREE & STOCKPILES (F1 TO CLOSE)",
            ARENA_W * 0.5,
            225.0,
            2.4,
            Color::RGB(242, 206, 118),
        );

        let gap = 45.0;
        let size = 280.0;
        let x0 = (ARENA_W - (size * 4.0 + gap * 3.0)) * 0.5;
        for i in 0..4 {
            let x = x0 + i as f32 * (size + gap);
            let col = PLAYER_COLORS[i];
            draw_text_centered(
                canvas,
                &format!("P{} {}", i + 1, PLAYER_NAMES[i]),
                x + size * 0.5,
                290.0,
                2.5,
                Color::RGB(col[0], col[1], col[2]),
            );
            draw_qr(canvas, &net.qr_codes[i], x, 330.0, size);
            draw_text_centered(
                canvas,
                &net.qr_codes[i].url,
                x + size * 0.5,
                635.0,
                1.45,
                Color::RGB(190, 185, 210),
            );
        }
    }

    fn render_gameover_overlay(&self, canvas: &mut Canvas<Window>, sim: &GameSim) {
        canvas.set_draw_color(Color::RGBA(10, 7, 16, 215));
        let _ = canvas.fill_rect(FRect::new(260.0, 210.0, ARENA_W - 520.0, 620.0));
        canvas.set_draw_color(Color::RGB(238, 194, 96));
        let _ = canvas.draw_rect(FRect::new(260.0, 210.0, ARENA_W - 520.0, 620.0));

        draw_text_centered(canvas, "CHRONAGON CONCLUDED", ARENA_W * 0.5, 255.0, 4.5, Color::RGB(246, 208, 110));
        draw_text_centered(canvas, &sim.win_reason, ARENA_W * 0.5, 325.0, 2.3, Color::RGB(130, 245, 195));

        for (idx, p) in sim.players.iter().filter(|p| p.active).enumerate() {
            let y = 395.0 + idx as f32 * 64.0;
            let col = PLAYER_COLORS[p.id];
            let line = format!(
                "P{} {:<8} | SCORE: {:5.1} | DEM:{:3.0}  HDI:{:3.0}  GCI:{:3.0}  STB:{:3.0}  {}",
                p.id + 1,
                PLAYER_NAMES[p.id],
                p.civic.composite_score(),
                p.civic.democracy,
                p.civic.hdi,
                p.civic.good_realm,
                p.civic.stability,
                if p.civic.collapsed { "[COLLAPSED]" } else { "" }
            );
            draw_text_centered(canvas, &line, ARENA_W * 0.5, y, 2.1, Color::RGB(col[0], col[1], col[2]));
        }

        draw_text_centered(
            canvas,
            "PRESS ENTER OR SPACE TO RETURN TO LOBBY",
            ARENA_W * 0.5,
            745.0,
            2.6,
            Color::RGB(242, 232, 208),
        );
    }
}

fn draw_qr(canvas: &mut Canvas<Window>, qr: &QrMatrix, x: f32, y: f32, size: f32) {
    let pad = 10.0;
    canvas.set_draw_color(Color::RGB(246, 242, 232));
    let _ = canvas.fill_rect(FRect::new(x, y, size, size));

    let inner = size - pad * 2.0;
    let cell = inner / qr.width as f32;
    canvas.set_draw_color(Color::RGB(14, 10, 20));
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
