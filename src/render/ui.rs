use crate::input::InputManager;
use crate::net::NetBridge;
use crate::render::palette::*;
use crate::render::Renderer;
use crate::sim::arena::{ARENA_H, ARENA_W};
use crate::sim::{GameSim, PLAYER_COLORS, PLAYER_NAMES};
use sdl3::pixels::Color;
use sdl3::render::{Canvas, FPoint, FRect};
use sdl3::video::Window;

impl Renderer {
    pub(crate) fn render_lobby(
        &mut self,
        canvas: &mut Canvas<Window>,
        sim: &GameSim,
        input: &InputManager,
        net: &NetBridge,
    ) {
        draw_vertical_gradient(canvas, 0.0, 0.0, ARENA_W, 380.0, SKY_SOFT, LIMESTONE, 32);
        canvas.set_draw_color(rgb(LIMESTONE));
        let _ = canvas.fill_rect(FRect::new(0.0, 380.0, ARENA_W, ARENA_H - 380.0));

        self.draw_clouds(canvas, 0.0, 0.0, 0.75);
        self.draw_birds(canvas, 0.0, 0.0);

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

        let card_w = 396.0;
        let card_h = 540.0;
        let gap = 38.0;
        let start_x = (ARENA_W - (card_w * 4.0 + gap * 3.0)) * 0.5;
        let y0 = 238.0;

        for i in 0..4 {
            let x = start_x + i as f32 * (card_w + gap);
            let p = &sim.players[i];
            let col = PLAYER_COLORS[i];

            canvas.set_draw_color(if p.active {
                rgba(CLOUD_BRIGHT, 245)
            } else {
                rgba(LIMESTONE, 185)
            });
            let _ = canvas.fill_rect(FRect::new(x, y0, card_w, card_h));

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

            let frame = ((self.time * 4.0) as u32) % 4;
            let src = self.sprites.weavers.frame_rect(frame, 0);
            let dst = FRect::new(x + card_w * 0.5 - 30.0, y0 + 454.0, 60.0, 60.0);
            let _ = canvas.copy(&self.sprites.weavers.texture, Some(src), Some(dst));
        }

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

    pub(crate) fn render_minimal_hud(&mut self, canvas: &mut Canvas<Window>, sim: &GameSim) {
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

        let corners = [
            (32.0_f32, 24.0_f32, true),
            (ARENA_W - 104.0, 24.0, true),
            (32.0, ARENA_H - 46.0, false),
            (ARENA_W - 104.0, ARENA_H - 46.0, false),
        ];
        for i in 0..4 {
            let p = &sim.players[i];
            if !p.active {
                continue;
            }
            let (cx, cy, over_sky) = corners[i];
            let col = PLAYER_COLORS[i];
            let dot_alpha = if p.civic.collapsed { 75 } else { 235 };

            draw_filled_circle(
                canvas,
                cx + 8.0,
                cy + 13.0,
                6.0,
                Color::RGBA(col[0], col[1], col[2], dot_alpha),
            );
            draw_ring(canvas, cx + 8.0, cy + 13.0, 6.5, rgba(CLOUD_BRIGHT, 140));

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

            if p.phone_connected {
                draw_filled_circle(canvas, cx + 62.0, cy + 13.0, 3.0, rgba(SUN_GOLD, 225));
            }
        }
    }

    pub(crate) fn render_qr_overlay(&mut self, canvas: &mut Canvas<Window>, net: &NetBridge) {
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

    pub(crate) fn render_gameover_overlay(&mut self, canvas: &mut Canvas<Window>, sim: &GameSim) {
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
