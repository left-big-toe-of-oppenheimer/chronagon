use serde::{Deserialize, Serialize};

pub const EPOCH_BEAT_SECS: f32 = 3.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PipeMode {
    Live,      // +0 beats (immediate)
    EchoOne,   // +1 beat delay
    EchoTwo,   // +2 beats delay
    CycleLoop, // Replays every 4 beats (1 full epoch cycle)
}

impl PipeMode {
    pub fn next(self) -> Self {
        match self {
            PipeMode::Live => PipeMode::EchoOne,
            PipeMode::EchoOne => PipeMode::EchoTwo,
            PipeMode::EchoTwo => PipeMode::CycleLoop,
            PipeMode::CycleLoop => PipeMode::Live,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PipeMode::Live => "+0 LIVE",
            PipeMode::EchoOne => "+1 ECHO",
            PipeMode::EchoTwo => "+2 ECHO",
            PipeMode::CycleLoop => "LOOP x4",
        }
    }

    pub fn beat_delay(self) -> u64 {
        match self {
            PipeMode::Live => 0,
            PipeMode::EchoOne => 1,
            PipeMode::EchoTwo => 2,
            PipeMode::CycleLoop => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitKind {
    Courier,     // Fast, boosts HDI / fulfills deliveries
    IronGolem,   // Heavy brass walker, holds counterweights / damages Warden / pressures shrines
    PulseSpark,  // Pure temporal energy: toggles Bridge-Valves, Gate-Locks, & Anchor Pylons!
    SkyLantern,  // Unleashed from hidden Sky-Lantern Fireworks stockpile!
}

impl UnitKind {
    pub fn next_dispatchable(self) -> Self {
        match self {
            UnitKind::Courier => UnitKind::IronGolem,
            UnitKind::IronGolem => UnitKind::PulseSpark,
            _ => UnitKind::Courier,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            UnitKind::Courier => "COURIER",
            UnitKind::IronGolem => "GOLEM",
            UnitKind::PulseSpark => "PULSE",
            UnitKind::SkyLantern => "LANTERN",
        }
    }

    pub fn cost(self) -> f32 {
        match self {
            UnitKind::Courier => 8.0,
            UnitKind::IronGolem => 16.0,
            UnitKind::PulseSpark => 6.0,
            UnitKind::SkyLantern => 0.0,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            UnitKind::Courier => 0.34,
            UnitKind::IronGolem => 0.19,
            UnitKind::PulseSpark => 0.56,
            UnitKind::SkyLantern => 0.24,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalPipe {
    pub id: u32,
    pub owner: usize,
    pub from_node: usize,
    pub to_node: usize,
    pub mode: PipeMode,
    /// For CycleLoop pipes: what unit type repeats each cycle
    pub loop_payload: Option<UnitKind>,
    pub haste_timer: f32,
    pub gilded: bool,
}

/// A unit/pulse suspended in time inside an Echo or Loop pipe until its target beat arrives!
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemporalCocoon {
    pub pipe_id: u32,
    pub owner: usize,
    pub kind: UnitKind,
    pub release_beat: u64,
}

/// An active unit moving along a Temporal Pipe (or flying free as a Sky-Lantern)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveUnit {
    pub id: u32,
    pub owner: usize,
    pub kind: UnitKind,
    pub pipe_id: Option<u32>,
    pub from_node: usize,
    pub to_node: usize,
    /// 0.0..=1.0 progress along the pipe
    pub progress: f32,
    /// World coordinates (computed every tick for rendering & collisions)
    pub x: f32,
    pub y: f32,
    /// Free-flying target (used by Sky-Lantern Fireworks)
    pub target_x: f32,
    pub target_y: f32,
    pub speed_mult: f32,
}

#[derive(Debug, Clone)]
pub struct EpochWheel {
    pub beat_index: u64,
    pub beat_timer: f32,
    pub speed_scale: f32,
}

impl Default for EpochWheel {
    fn default() -> Self {
        Self {
            beat_index: 0,
            beat_timer: 0.0,
            speed_scale: 1.0,
        }
    }
}

impl EpochWheel {
    /// Returns true if a new beat just struck this frame
    pub fn update(&mut self, dt: f32) -> bool {
        self.beat_timer += dt * self.speed_scale;
        if self.beat_timer >= EPOCH_BEAT_SECS {
            self.beat_timer -= EPOCH_BEAT_SECS;
            self.beat_index += 1;
            true
        } else {
            false
        }
    }

    pub fn phase(&self) -> usize {
        (self.beat_index % 4) as usize
    }

    pub fn phase_name(&self) -> &'static str {
        match self.phase() {
            0 => "DAWN",
            1 => "ZENITH",
            2 => "DUSK",
            _ => "ECLIPSE",
        }
    }

    pub fn beat_fraction(&self) -> f32 {
        (self.beat_timer / EPOCH_BEAT_SECS).clamp(0.0, 1.0)
    }
}
