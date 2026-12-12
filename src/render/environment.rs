use crate::render::palette::*;
use crate::render::Renderer;
use crate::sim::arena::{NodeKind, ResourceKind, ARENA_H, ARENA_W};
use crate::sim::events::GreaterEventKind;
use crate::sim::GameSim;
use sdl3::pixels::Color;
use sdl3::render::{Canvas, FPoint, FRect};
use sdl3::video::Window;

impl Renderer {
    pub(crate) fn draw_sky_and_meadow(
        &self,
        canvas: &mut Canvas<Window>,
        sim: &GameSim,
        sx: f32,
        sy: f32,
    ) {
        // 1. Dynamic Daylight <-> Night Sky Band (Dawn -> Daylight -> Dusk -> Night)
        let day_t = sim.epoch.day_cycle_t();
        let (sky_top, sky_mid, sky_bot, nightness) = day_sky_palette(day_t);
        draw_vertical_gradient(canvas, 0.0, 0.0, ARENA_W, 110.0, sky_top, sky_mid, 18);
        draw_vertical_gradient(canvas, 0.0, 110.0, ARENA_W, 75.0, sky_mid, sky_bot, 14);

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

        self.draw_clouds(canvas, sx * 0.25, sy * 0.25, 1.0 - nightness * 0.55);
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

        canvas.set_draw_color(rgba(CLOUD_CREAM, 34));
        let _ = canvas.fill_rect(FRect::new(90.0 + sx, 136.0 + sy, 1740.0, 845.0));

        self.draw_meadow_flora(canvas, sx, sy);
        self.draw_resource_spots(canvas, sim, sx, sy);
        self.draw_meadow_paths(canvas, sx, sy);

        // 3. Twin Cerulean Rivers & Courtyard
        self.draw_cerulean_rivers(canvas, sx, sy);

        draw_filled_circle(canvas, 960.0 + sx, 550.0 + sy, 124.0, rgba(LIMESTONE, 85));
        draw_ring(canvas, 960.0 + sx, 550.0 + sy, 235.0, rgba(OCHRE_PATH, 85));
        draw_ring(canvas, 960.0 + sx, 550.0 + sy, 124.0, rgba(EARTH_INK, 75));
        draw_ring(canvas, 960.0 + sx, 550.0 + sy, 116.0, rgba(SUN_GOLD, 120));

        // 4. Bridges & Gates
        for b in &sim.arena.bridges {
            self.draw_limestone_bridge(canvas, b.x + sx, b.y + sy, b.w, b.h, b.anim);
        }
        for g in &sim.arena.gates {
            self.draw_portcullis_gate(canvas, g.x + sx, g.y + sy, g.w, g.h, g.anim);
        }
    }

    pub(crate) fn draw_greater_event_world_fx(
        &self,
        canvas: &mut Canvas<Window>,
        sim: &GameSim,
        sx: f32,
        sy: f32,
    ) {
        let Some(ev) = &sim.greater_event else {
            return;
        };
        let progress_frac = if ev.target > 0.0 {
            (ev.progress / ev.target).clamp(0.0, 1.0)
        } else {
            0.0
        };
        match ev.kind {
            GreaterEventKind::AbyssalBreach => {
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

    pub(crate) fn draw_clouds(
        &self,
        canvas: &mut Canvas<Window>,
        ox: f32,
        oy: f32,
        opacity_scale: f32,
    ) {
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

            draw_filled_circle(canvas, x - 34.0 * scale, cy + 9.0 * scale, 24.0 * scale, rgba(CLOUD_CREAM, a_under));
            draw_filled_circle(canvas, x + 2.0 * scale, cy + 12.0 * scale, 30.0 * scale, rgba(CLOUD_CREAM, a_under));
            draw_filled_circle(canvas, x + 38.0 * scale, cy + 8.0 * scale, 22.0 * scale, rgba(CLOUD_CREAM, a_under));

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
            let h1 = 128.0 + (x * 0.0042).sin() * 18.0 + (x * 0.0095 + 1.2).cos() * 9.0;
            canvas.set_draw_color(rgba((118, 178, 152), 185));
            let _ = canvas.fill_rect(FRect::new(x + ox, h1 + oy, step + 1.0, 175.0 - h1));

            let h2 = 140.0 + (x * 0.0055 + 2.4).sin() * 14.0 + (x * 0.011).cos() * 7.0;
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
        canvas.set_draw_color(rgba(CLOUD_CREAM, 135));
        let _ = canvas.fill_rect(FRect::new(220.0 + sx, 526.0 + sy, 1480.0, 48.0));
        let _ = canvas.fill_rect(FRect::new(936.0 + sx, 195.0 + sy, 48.0, 720.0));
        canvas.set_draw_color(rgba(CLOUD_CREAM, 105));
        let _ = canvas.fill_rect(FRect::new(220.0 + sx, 206.0 + sy, 1480.0, 38.0));
        let _ = canvas.fill_rect(FRect::new(220.0 + sx, 856.0 + sy, 1480.0, 38.0));

        canvas.set_draw_color(rgba(OCHRE_PATH, 70));
        let _ = canvas.draw_line(
            FPoint::new(220.0 + sx, 526.0 + sy),
            FPoint::new(1700.0 + sx, 526.0 + sy),
        );
        let _ = canvas.draw_line(
            FPoint::new(220.0 + sx, 574.0 + sy),
            FPoint::new(1700.0 + sx, 574.0 + sy),
        );
    }

    fn draw_cerulean_rivers(&self, canvas: &mut Canvas<Window>, sx: f32, sy: f32) {
        for rx in [560.0_f32, 1250.0] {
            canvas.set_draw_color(rgba(CLOUD_CREAM, 185));
            let _ = canvas.fill_rect(FRect::new(rx - 8.0 + sx, 148.0 + sy, 126.0, ARENA_H - 148.0));

            canvas.set_draw_color(rgb(RIVER_BLUE));
            let _ = canvas.fill_rect(FRect::new(rx + sx, 148.0 + sy, 110.0, ARENA_H - 148.0));

            canvas.set_draw_color(rgba(SKY_SOFT, 85));
            let _ = canvas.fill_rect(FRect::new(rx + 18.0 + sx, 148.0 + sy, 74.0, ARENA_H - 148.0));

            canvas.set_draw_color(rgba(RIVER_SHIMMER, 175));
            for k in 0..18 {
                let ry = 158.0 + ((k as f32 * 54.0 + self.time * 28.0) % (ARENA_H - 170.0));
                let phase = (self.time * 1.6 + k as f32 * 1.1).sin();
                let rw = 26.0 + (k % 3) as f32 * 10.0;
                let lx = rx + 16.0 + (phase * 0.5 + 0.5) * (78.0 - rw);
                let _ = canvas.fill_rect(FRect::new(lx + sx, ry + sy, rw, 2.5));
            }

            canvas.set_draw_color(rgba(EARTH_INK, 105));
            let _ = canvas.draw_line(FPoint::new(rx + sx, 148.0 + sy), FPoint::new(rx + sx, ARENA_H + sy));
            let _ = canvas.draw_line(
                FPoint::new(rx + 110.0 + sx, 148.0 + sy),
                FPoint::new(rx + 110.0 + sx, ARENA_H + sy),
            );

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

            canvas.set_draw_color(rgba(EARTH_INK, 55));
            let _ = canvas.fill_rect(FRect::new(x, by + bh, w, 7.0));

            canvas.set_draw_color(rgb(LIMESTONE));
            let _ = canvas.fill_rect(FRect::new(x, by, w, bh));

            canvas.set_draw_color(rgba(CLOUD_CREAM, 210));
            let _ = canvas.fill_rect(FRect::new(x + 4.0, by + 10.0, (w - 8.0).max(0.0), bh - 20.0));

            canvas.set_draw_color(rgb(EARTH_INK));
            let _ = canvas.draw_rect(FRect::new(x, by, w, bh));
            let _ = canvas.draw_line(FPoint::new(x, by + 8.0), FPoint::new(x + w, by + 8.0));
            let _ = canvas.draw_line(
                FPoint::new(x, by + bh - 8.0),
                FPoint::new(x + w, by + bh - 8.0),
            );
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
            canvas.set_draw_color(rgba(EARTH_INK, 165));
            let _ = canvas.fill_rect(FRect::new(gx, gy + 4.0, bar_w, gh - 8.0));
            canvas.set_draw_color(rgb(OCHRE_PATH));
            let mut bx = gx + 8.0;
            while bx < gx + bar_w - 4.0 {
                let _ = canvas.fill_rect(FRect::new(bx, gy + 2.0, 4.0, gh - 4.0));
                bx += 14.0;
            }
            canvas.set_draw_color(rgb(EARTH_INK));
            let _ = canvas.draw_rect(FRect::new(gx, gy + 4.0, bar_w, gh - 8.0));
        } else {
            canvas.set_draw_color(rgba(LIMESTONE, 125));
            let _ = canvas.fill_rect(FRect::new(gx, gy + gh * 0.35, gw, gh * 0.3));
            canvas.set_draw_color(rgba(EARTH_INK, 65));
            let _ = canvas.draw_rect(FRect::new(gx, gy + gh * 0.35, gw, gh * 0.3));
        }
    }

    pub(crate) fn draw_birds(&self, canvas: &mut Canvas<Window>, ox: f32, oy: f32) {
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
                let _ = canvas.draw_line(FPoint::new(bx - 6.0, by - flap), FPoint::new(bx, by));
                let _ = canvas.draw_line(FPoint::new(bx, by), FPoint::new(bx + 6.0, by - flap));
            }
        }
    }

    fn draw_resource_spots(&self, canvas: &mut Canvas<Window>, sim: &GameSim, sx: f32, sy: f32) {
        for r in &sim.arena.resources {
            let rx = r.x + sx;
            let ry = r.y + sy;
            let fullness = (r.amount / r.max_amount).clamp(0.18, 1.0);
            match r.kind {
                ResourceKind::Tree => {
                    let sway = (self.time * 1.4 + r.id as f32 * 0.9).sin() * 2.0 * fullness;
                    draw_filled_circle(canvas, rx + 3.0, ry + 8.0, 17.0 * fullness, rgba(EARTH_INK, 48));
                    canvas.set_draw_color(Color::RGB(108, 76, 56));
                    let _ = canvas.fill_rect(FRect::new(rx - 3.5, ry - 4.0, 7.0, 14.0));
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

    pub(crate) fn draw_epoch_atmosphere(&self, canvas: &mut Canvas<Window>, sim: &GameSim) {
        let tints: [(u8, u8, u8, f32); 4] = [
            (255, 198, 128, 28.0),
            (255, 252, 240, 4.0),
            (242, 138, 82, 46.0),
            (18, 28, 66, 124.0),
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
}
