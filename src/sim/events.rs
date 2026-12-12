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
