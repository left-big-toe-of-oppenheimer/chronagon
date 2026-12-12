use crate::render::palette::*;
use crate::render::Renderer;
use crate::sim::abilities::AbilityId;
use crate::sim::arena::NodeKind;
use crate::sim::events::GreaterEventKind;
use crate::sim::pipes::{PipeMode, UnitKind};
use crate::sim::{GameSim, PLAYER_COLORS};
use sdl3::pixels::Color;
use sdl3::render::{Canvas, FPoint, FRect};
use sdl3::video::Window;

impl Renderer {
    pub(crate) fn draw_pipes_and_cocoons(
        &mut self,
        canvas: &mut Canvas<Window>,
        sim: &GameSim,
        sx: f32,
        sy: f32,
    ) {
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

            let flow_speed = if pipe.haste_timer > 0.0 { 1.4 } else { 0.55 };
            let t = (self.time * flow_speed + pipe.id as f32 * 0.37) % 1.0;
            let inv = 1.0 - t;
            let bx = inv * inv * from.x + 2.0 * inv * t * mx + t * t * to.x + sx;
            let by = inv * inv * from.y + 2.0 * inv * t * my + t * t * to.y + sy;
            draw_filled_circle(canvas, bx, by, 4.0, rgb(CLOUD_BRIGHT));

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

        for c in &sim.cocoons {
            if let Some(pipe) = sim.pipes.iter().find(|p| p.id == c.pipe_id) {
                let n = &sim.arena.nodes[pipe.from_node];
                let pulse = (self.time * 5.0).sin() * 4.0;
                draw_ring(canvas, n.x + sx, n.y + sy, 31.0 + pulse, rgba(CLOUD_BRIGHT, 210));
                draw_ring(canvas, n.x + sx, n.y + sy, 33.0 + pulse, rgba(SKY_DEEP, 160));
            }
        }
    }

    pub(crate) fn draw_arena_nodes(
        &mut self,
        canvas: &mut Canvas<Window>,
        sim: &GameSim,
        sx: f32,
        sy: f32,
    ) {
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

            let src = self.sprites.structures.frame_rect(tile_idx, 0);
            let dst = FRect::new(nx - 32.0, ny - 32.0, 64.0, 64.0);
            let _ = canvas.copy(&self.sprites.structures.texture, Some(src), Some(dst));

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
    }

    pub(crate) fn draw_ecs_npcs_and_warden(
        &mut self,
        canvas: &mut Canvas<Window>,
        sim: &GameSim,
        sx: f32,
        sy: f32,
    ) {
        sim.fill_render_npcs(&mut self.npc_buf);
        for npc in &self.npc_buf {
            let oc = PLAYER_COLORS[npc.owner.min(3)];
            let ux = npc.x + sx;
            let uy = npc.y + sy;
            let frame = (npc.phase as u32) % 4;

            draw_filled_circle(canvas, ux, uy + 6.0, 12.0, rgba(EARTH_INK, 35));
            if npc.rioting {
                draw_ring(canvas, ux, uy, 17.0, rgba(SUNSET_ORANGE, 220));
            } else if npc.rallied {
                draw_ring(canvas, ux, uy, 16.0, rgba(SKY_DEEP, 200));
            } else {
                draw_ring(canvas, ux, uy, 14.0, Color::RGBA(oc[0], oc[1], oc[2], 165));
            }

            match npc.role {
                UnitKind::Harvester => {
                    self.sprites.weavers.texture.set_color_mod(
                        ((oc[0] as u16 + 255) / 2) as u8,
                        ((oc[1] as u16 + 255) / 2) as u8,
                        ((oc[2] as u16 + 255) / 2) as u8,
                    );
                    let src = self.sprites.weavers.frame_rect(frame, 0);
                    let dst = FRect::new(ux - 18.0, uy - 22.0, 36.0, 36.0);
                    let _ = canvas.copy(&self.sprites.weavers.texture, Some(src), Some(dst));
                    self.sprites.weavers.texture.set_color_mod(255, 255, 255);

                    if npc.carrying_silk > 0.1 {
                        draw_filled_circle(canvas, ux, uy - 22.0, 4.5, rgba(SUN_GOLD, 240));
                    }
                }
                _ => {
                    let row = match npc.role {
                        UnitKind::Courier => 0,
                        UnitKind::IronGolem => 1,
                        UnitKind::PulseSpark => 2,
                        UnitKind::SkyLantern => 3,
                        UnitKind::Harvester => 0,
                    };
                    let src = self.sprites.units.frame_rect(frame, row);
                    let dst = FRect::new(ux - 22.0, uy - 22.0, 44.0, 44.0);
                    let _ = canvas.copy(&self.sprites.units.texture, Some(src), Some(dst));
                }
            }
        }

        if let Some(ev) = &sim.greater_event {
            if ev.kind == GreaterEventKind::GildedWarden {
                let wf = ((self.time * 3.0) as u32) % 2;
                let wx = ev.warden_x + sx;
                let wy = ev.warden_y + sy;
                let src = self.sprites.warden.frame_rect(wf, 0);
                let dst = FRect::new(wx - 64.0, wy - 64.0, 128.0, 128.0);
                let _ = canvas.copy(&self.sprites.warden.texture, Some(src), Some(dst));
            }
        }
    }

    pub(crate) fn draw_players(
        &mut self,
        canvas: &mut Canvas<Window>,
        sim: &GameSim,
        sx: f32,
        sy: f32,
    ) {
        let weaver_frame = ((self.time * 6.0) as u32) % 4;
        for p in &sim.players {
            if !p.active || p.civic.collapsed {
                continue;
            }
            let px = p.x + sx;
            let py = p.y + sy;
            let col = PLAYER_COLORS[p.id];

            if let Some(from_id) = p.linking_from {
                let fn_node = &sim.arena.nodes[from_id];
                canvas.set_draw_color(Color::RGBA(col[0], col[1], col[2], 200));
                let _ = canvas.draw_line(
                    FPoint::new(fn_node.x + sx, fn_node.y + sy),
                    FPoint::new(px, py),
                );
            }

            if p.civic.composite_score() >= 75.0 {
                let glow = (self.time * 3.2).sin() * 0.5 + 0.5;
                draw_filled_circle(canvas, px, py - 4.0, 42.0 + glow * 8.0, rgba(SUN_GOLD, 34));
                draw_ring(canvas, px, py - 4.0, 40.0 + glow * 6.0, rgba(SUN_GOLD, 185));
                draw_ring(canvas, px, py - 4.0, 48.0 + glow * 4.0, rgba(CLOUD_BRIGHT, 130));
            }

            if p.civic.stability < 20.0 {
                let flick = ((self.time * 11.0).sin() * 0.5 + 0.5).powf(2.0);
                let a = (50.0 + flick * 140.0) as u8;
                draw_ring(canvas, px, py + 14.0, 28.0 + flick * 5.0, rgba(LIMESTONE, a));
                draw_ring(canvas, px, py + 14.0, 34.0, rgba(EARTH_INK, a / 2));
            }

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

            if p.abilities.has(AbilityId::IronBastion) {
                draw_ring(canvas, px, py, 37.0, rgba(OCHRE_PATH, 215));
            }
            if p.abilities.has(AbilityId::TwinWeaveLoom) {
                draw_ring(canvas, px, py - 8.0, 44.0, rgba(SUN_GOLD, 165));
            }
            if p.abilities.has(AbilityId::CivicLanterns) {
                for k in 0..3 {
                    let a = self.time * 2.2 + k as f32 * (std::f32::consts::TAU / 3.0);
                    let lx = px + a.cos() * 44.0;
                    let ly = py + a.sin() * 28.0;
                    draw_filled_circle(canvas, lx, ly, 5.0, rgba(SUN_GOLD, 185));
                    draw_filled_circle(canvas, lx, ly, 2.5, rgb(CLOUD_BRIGHT));
                }
            }

            draw_filled_circle(canvas, px, py + 19.0, 19.0, rgba(EARTH_INK, 42));
            draw_ring(canvas, px, py + 18.0, 22.0, Color::RGBA(col[0], col[1], col[2], 235));

            self.sprites.weavers.texture.set_color_mod(
                ((col[0] as u16 + 255) / 2) as u8,
                ((col[1] as u16 + 255) / 2) as u8,
                ((col[2] as u16 + 255) / 2) as u8,
            );
            let src = self.sprites.weavers.frame_rect(weaver_frame, 0);
            let dst = FRect::new(px - 32.0, py - 38.0, 64.0, 64.0);
            let _ = canvas.copy(&self.sprites.weavers.texture, Some(src), Some(dst));
            self.sprites.weavers.texture.set_color_mod(255, 255, 255);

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
    }

    pub(crate) fn draw_vfx(
        &mut self,
        canvas: &mut Canvas<Window>,
        sim: &GameSim,
        sx: f32,
        sy: f32,
    ) {
        for pt in &sim.vfx.particles {
            let a = ((pt.life / pt.max_life).clamp(0.0, 1.0) * 235.0) as u8;
            canvas.set_draw_color(Color::RGBA(pt.color[0], pt.color[1], pt.color[2], a));
            let _ = canvas.fill_rect(FRect::new(
                pt.x + sx - pt.size * 0.5,
                pt.y + sy - pt.size * 0.5,
                pt.size,
                pt.size,
            ));
        }
        for ft in &sim.vfx.floating_texts {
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
    }
}
