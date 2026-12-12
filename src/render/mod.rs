pub mod assets;
pub mod entities;
pub mod environment;
pub mod font;
pub mod palette;
pub mod ui;

use crate::input::InputManager;
use crate::net::NetBridge;
use crate::sim::ecs::RenderNpc;
use crate::sim::{GameSim, MatchPhase};
use assets::SpriteAssets;
use font::MinimalFont;
use sdl3::render::{BlendMode, Canvas, TextureCreator};
use sdl3::video::{Window, WindowContext};

pub struct Renderer {
    pub sprites: SpriteAssets,
    pub font: MinimalFont,
    pub time: f32,
    pub show_qr_overlay: bool,
    pub(crate) npc_buf: Vec<RenderNpc>,
}

impl Renderer {
    pub fn new(tc: &TextureCreator<WindowContext>) -> Result<Self, String> {
        Ok(Self {
            sprites: SpriteAssets::load(tc)?,
            font: MinimalFont::load()?,
            time: 0.0,
            show_qr_overlay: false,
            npc_buf: Vec::with_capacity(64),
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

    fn render_arena(&mut self, canvas: &mut Canvas<Window>, sim: &GameSim, net: &NetBridge) {
        // Deterministic high-frequency shake without per-frame RNG instantiation
        let (sx, sy) = if sim.vfx.screen_shake > 0.2 {
            let amp = sim.vfx.screen_shake;
            (
                (self.time * 73.1).sin() * amp,
                (self.time * 59.7).cos() * amp,
            )
        } else {
            (0.0, 0.0)
        };

        self.draw_sky_and_meadow(canvas, sim, sx, sy);
        self.draw_greater_event_world_fx(canvas, sim, sx, sy);
        self.draw_pipes_and_cocoons(canvas, sim, sx, sy);
        self.draw_arena_nodes(canvas, sim, sx, sy);
        self.draw_ecs_npcs_and_warden(canvas, sim, sx, sy);
        self.draw_players(canvas, sim, sx, sy);
        self.draw_vfx(canvas, sim, sx, sy);
        self.draw_birds(canvas, sx * 0.3, sy * 0.3);
        self.draw_epoch_atmosphere(canvas, sim);
        self.render_minimal_hud(canvas, sim);

        if self.show_qr_overlay {
            self.render_qr_overlay(canvas, net);
        }
    }
}
