use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GreaterEventKind {
    AbyssalBreach,
    PendulumStall,
    GildedWarden,
    HighTide,
    GoldenGust,
    BelfryOmen,
}

#[allow(dead_code)]
impl GreaterEventKind {
    pub fn title(self) -> &'static str {
        match self {
            GreaterEventKind::AbyssalBreach => "ABYSSAL TIDE",
            GreaterEventKind::PendulumStall => "THE STILLNESS",
            GreaterEventKind::GildedWarden => "THE IVORY WARDEN",
            GreaterEventKind::HighTide => "HIGH TIDE",
            GreaterEventKind::GoldenGust => "GOLDEN GUST",
            GreaterEventKind::BelfryOmen => "BELFRY OMEN",
        }
    }

    pub fn objective_hint(self) -> &'static str {
        match self {
            GreaterEventKind::AbyssalBreach => {
                "CO-OP: Pipe Pulse-Sparks into ALL 4 Anchor Pylons to calm the Abyssal Tide!"
            }
            GreaterEventKind::PendulumStall => {
                "CO-OP: Route 6 units or pulses into the Central Loom to awaken the Epoch Wheel!"
            }
            GreaterEventKind::GildedWarden => {
                "CO-OP: Pacify the Ivory Warden with Iron-Golems, Fireworks, or synchronized Pulses!"
            }
            GreaterEventKind::HighTide => {
                "CO-OP: Send 2 Pulse-Sparks to Bridge-Valves to lift the flooded stone bridges!"
            }
            GreaterEventKind::GoldenGust => {
                "CO-OP: Harvest winds speed Couriers 40%! Deliver 6 Couriers for a prosperity boon!"
            }
            GreaterEventKind::BelfryOmen => {
                "CO-OP: Restlessness stirs (-DEM). Harmonize 4 Bell-Shrines to calm the realm!"
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GreaterEvent {
    pub kind: GreaterEventKind,
    pub time_left: f32,
    pub max_time: f32,
    pub progress: f32,
    pub target: f32,
    /// For Gilded Warden: live position & patrol angle
    pub warden_x: f32,
    pub warden_y: f32,
    pub warden_angle: f32,
    /// Per-player contribution tracking for bonus rewards
    pub contributions: [f32; 4],
}

impl GreaterEvent {
    pub fn new(kind: GreaterEventKind) -> Self {
        let (max_time, target) = match kind {
            GreaterEventKind::AbyssalBreach => (36.0, 4.0),
            GreaterEventKind::PendulumStall => (32.0, 6.0),
            GreaterEventKind::GildedWarden => (42.0, 100.0),
            GreaterEventKind::HighTide => (30.0, 2.0),
            GreaterEventKind::GoldenGust => (30.0, 6.0),
            GreaterEventKind::BelfryOmen => (34.0, 4.0),
        };
        Self {
            kind,
            time_left: max_time,
            max_time,
            progress: 0.0,
            target,
            warden_x: 960.0,
            warden_y: 550.0,
            warden_angle: 0.0,
            contributions: [0.0; 4],
        }
    }

    pub fn add_contribution(&mut self, player_id: usize, amount: f32) {
        self.progress = (self.progress + amount).min(self.target);
        if player_id < 4 {
            self.contributions[player_id] += amount;
        }
    }

    pub fn is_complete(&self) -> bool {
        self.progress >= self.target
    }
}

impl GreaterEventKind {
    pub fn from_cycle_index(idx: usize) -> Self {
        match idx % 6 {
            0 => GreaterEventKind::AbyssalBreach,
            1 => GreaterEventKind::HighTide,
            2 => GreaterEventKind::GoldenGust,
            3 => GreaterEventKind::PendulumStall,
            4 => GreaterEventKind::BelfryOmen,
            _ => GreaterEventKind::GildedWarden,
        }
    }

    pub fn start_audio_cue(self) -> crate::sim::AudioCue {
        use crate::sim::AudioCue;
        match self {
            GreaterEventKind::AbyssalBreach => AudioCue::EventAbyssalTide,
            GreaterEventKind::PendulumStall => AudioCue::EventStillness,
            GreaterEventKind::GildedWarden => AudioCue::EventIvoryWarden,
            GreaterEventKind::HighTide => AudioCue::EventHighTide,
            GreaterEventKind::GoldenGust => AudioCue::EventGoldenGust,
            GreaterEventKind::BelfryOmen => AudioCue::EventBelfryOmen,
        }
    }
}

impl crate::sim::GameSim {
    pub(crate) fn update_greater_events(&mut self, dt: f32) {
        use crate::sim::abilities::AbilityId;
        use crate::sim::ecs::{damage_enemy_npcs_in_radius, Faction};
        use crate::sim::AudioCue;
        use rand::Rng;

        if let Some(mut ev) = self.greater_event.take() {
            ev.time_left -= dt;

            // Active world-event continuous effects
            match ev.kind {
                GreaterEventKind::GildedWarden => {
                    ev.warden_angle += dt * 0.72;
                    ev.warden_x = 960.0 + ev.warden_angle.cos() * 240.0;
                    ev.warden_y = 550.0 + (ev.warden_angle * 1.5).sin() * 140.0;
                    damage_enemy_npcs_in_radius(
                        &mut self.ecs,
                        Faction::Warden,
                        ev.warden_x,
                        ev.warden_y,
                        75.0,
                        12.0 * dt,
                    );
                }
                GreaterEventKind::BelfryOmen => {
                    for p in &mut self.players {
                        if p.active && !p.civic.collapsed {
                            p.civic.democracy = (p.civic.democracy - 1.2 * dt).max(0.0);
                        }
                    }
                }
                _ => {}
            }

            if ev.is_complete() {
                let top_player = (0..4)
                    .max_by(|&a, &b| ev.contributions[a].total_cmp(&ev.contributions[b]))
                    .unwrap_or(0);
                if ev.kind == GreaterEventKind::HighTide {
                    for b in &mut self.arena.bridges {
                        b.raised = true;
                    }
                }
                for p in &mut self.players {
                    if p.active && !p.civic.collapsed {
                        p.civic.good_realm += 12.0;
                        p.civic.stability += 10.0;
                        p.civic.democracy += 6.0;
                        p.silk += 25.0;
                        match ev.kind {
                            GreaterEventKind::HighTide => {
                                p.civic.stability += 4.0;
                                p.civic.good_realm += 4.0;
                            }
                            GreaterEventKind::GoldenGust => {
                                p.civic.hdi += 6.0;
                                p.silk += 15.0;
                            }
                            GreaterEventKind::BelfryOmen => {
                                p.civic.democracy += 8.0;
                                p.civic.stability += 4.0;
                            }
                            _ => {}
                        }
                        if p.id == top_player && ev.contributions[p.id] > 0.0 {
                            p.civic.hdi += 8.0;
                        }
                    }
                }
                self.spawn_burst(960.0, 550.0, [255, 230, 130], 60, 320.0);
                self.audio_queue.push(AudioCue::GreaterEventWin);
                self.next_event_timer = self.rng.random_range(20.0..24.0);
            } else if ev.time_left <= 0.0 {
                for p in &mut self.players {
                    if p.active && !p.civic.collapsed {
                        let dmg = if p.abilities.has(AbilityId::IronBastion) {
                            8.0
                        } else {
                            14.0
                        };
                        p.civic.stability -= dmg;
                        p.civic.good_realm -= 8.0;
                        p.civic.democracy -= 6.0;
                    }
                }
                self.vfx.screen_shake = 14.0;
                self.spawn_burst(960.0, 550.0, [202, 88, 21], 55, 300.0);
                self.audio_queue.push(AudioCue::EventFailed);
                self.next_event_timer = self.rng.random_range(20.0..24.0);
            } else {
                self.greater_event = Some(ev);
            }
        } else {
            self.next_event_timer -= dt;
            if self.next_event_timer <= 0.0 {
                let kind = GreaterEventKind::from_cycle_index(self.event_cycle_idx);
                self.event_cycle_idx += 1;
                self.start_greater_event(kind);
            }
        }
    }

    pub fn start_greater_event(&mut self, kind: GreaterEventKind) {
        if kind == GreaterEventKind::HighTide {
            for b in &mut self.arena.bridges {
                b.raised = false;
            }
        }
        self.greater_event = Some(GreaterEvent::new(kind));
        self.vfx.screen_shake = 8.0;
        self.audio_queue.push(kind.start_audio_cue());
    }
}
