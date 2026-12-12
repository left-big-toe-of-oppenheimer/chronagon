use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GreaterEventKind {
    AbyssalBreach,
    PendulumStall,
    GildedWarden,
}

impl GreaterEventKind {
    pub fn title(self) -> &'static str {
        match self {
            GreaterEventKind::AbyssalBreach => "GREATER EVENT: THE ABYSSAL BREACH",
            GreaterEventKind::PendulumStall => "GREATER EVENT: THE PENDULUM STALL",
            GreaterEventKind::GildedWarden => "GREATER EVENT: THE GILDED WARDEN",
        }
    }

    pub fn objective_hint(self) -> &'static str {
        match self {
            GreaterEventKind::AbyssalBreach => {
                "CO-OP: Pipe Pulse-Sparks into ALL 4 Anchor Pylons before the Breach collapses!"
            }
            GreaterEventKind::PendulumStall => {
                "CO-OP: Route 6 units/pulses into the Central Loom to re-wind the Epoch Wheel!"
            }
            GreaterEventKind::GildedWarden => {
                "CO-OP: Pacify the Gilded Warden with Iron-Golems, Fireworks, or synchronized Pulses!"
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
