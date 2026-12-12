use serde::{Deserialize, Serialize};

pub const EPOCH_BEAT_SECS: f32 = 7.5;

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
    Harvester,   // Autonomous Silk gatherer NPC (cycles Foundry <-> Shrines/Loom)
    Courier,     // Fast, boosts HDI / fulfills deliveries
    IronGolem,   // Heavy brass walker, holds counterweights / damages Warden / pressures shrines
    PulseSpark,  // Pure temporal energy: toggles Bridge-Valves, Gate-Locks, & Anchor Pylons!
    SkyLantern,  // Unleashed from hidden Sky-Lantern Fireworks stockpile!
}

impl UnitKind {
    pub fn next_dispatchable(self) -> Self {
        match self {
            UnitKind::Harvester => UnitKind::Courier,
            UnitKind::Courier => UnitKind::IronGolem,
            UnitKind::IronGolem => UnitKind::PulseSpark,
            _ => UnitKind::Harvester,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            UnitKind::Harvester => "HARVESTER",
            UnitKind::Courier => "COURIER",
            UnitKind::IronGolem => "GOLEM",
            UnitKind::PulseSpark => "PULSE",
            UnitKind::SkyLantern => "LANTERN",
        }
    }

    pub fn cost(self) -> f32 {
        match self {
            UnitKind::Harvester => 12.0,
            UnitKind::Courier => 8.0,
            UnitKind::IronGolem => 16.0,
            UnitKind::PulseSpark => 6.0,
            UnitKind::SkyLantern => 0.0,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            UnitKind::Harvester => 0.28,
            UnitKind::Courier => 0.34,
            UnitKind::IronGolem => 0.19,
            UnitKind::PulseSpark => 0.56,
            UnitKind::SkyLantern => 0.24,
        }
    }

    pub fn ground_speed(self) -> f32 {
        match self {
            UnitKind::Harvester => 58.0,
            UnitKind::Courier => 95.0,
            UnitKind::IronGolem => 55.0,
            UnitKind::PulseSpark => 165.0,
            UnitKind::SkyLantern => 120.0,
        }
    }

    pub fn max_hp(self) -> f32 {
        match self {
            UnitKind::IronGolem => 90.0,
            UnitKind::Harvester => 30.0,
            UnitKind::SkyLantern => 20.0,
            UnitKind::Courier | UnitKind::PulseSpark => 40.0,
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

    pub fn day_number(&self) -> u64 {
        (self.beat_index / 4) + 1
    }

    pub fn phase_name(&self) -> &'static str {
        match self.phase() {
            0 => "DAWN",
            1 => "DAYLIGHT",
            2 => "DUSK",
            _ => "NIGHT",
        }
    }

    pub fn beat_fraction(&self) -> f32 {
        (self.beat_timer / EPOCH_BEAT_SECS).clamp(0.0, 1.0)
    }

    /// Continuous 0.0..1.0 cycle progress across the full 4-phase day (0.0=Dawn, 0.25=Day, 0.5=Dusk, 0.75=Night)
    pub fn day_cycle_t(&self) -> f32 {
        ((self.phase() as f32) + self.beat_fraction()) / 4.0
    }
}

impl crate::sim::GameSim {
    pub(crate) fn on_epoch_beat(&mut self) {
        use crate::sim::AudioCue;

        let beat = self.epoch.beat_index;
        self.audio_queue.push(AudioCue::EpochBell(self.epoch.phase()));

        let mut ready = Vec::new();
        let mut remaining = Vec::new();
        for c in self.cocoons.drain(..) {
            if c.release_beat <= beat {
                ready.push(c);
            } else {
                remaining.push(c);
            }
        }
        self.cocoons = remaining;

        for c in ready {
            if let Some(pipe) = self.pipes.iter().find(|p| p.id == c.pipe_id).cloned() {
                self.spawn_unit_on_pipe(&pipe, c.owner, c.kind);
            }
        }

        if beat % 4 == 0 {
            let loop_pipes: Vec<TemporalPipe> = self
                .pipes
                .iter()
                .filter(|p| p.mode == PipeMode::CycleLoop && p.loop_payload.is_some())
                .cloned()
                .collect();
            for pipe in loop_pipes {
                if let Some(kind) = pipe.loop_payload {
                    if !self.players[pipe.owner].civic.collapsed {
                        self.spawn_unit_on_pipe(&pipe, pipe.owner, kind);
                    }
                }
            }
        }
    }

    pub(crate) fn create_or_update_pipe(&mut self, owner: usize, from_node: usize, to_node: usize) {
        use crate::sim::abilities::AbilityId;
        use crate::sim::civic::ObjectiveKind;
        use crate::sim::{AudioCue, PLAYER_COLORS};

        let mode = self.players[owner].selected_pipe_mode;
        let gilded = self.players[owner].abilities.has(AbilityId::GildedConduits);

        if let Some(existing) = self
            .pipes
            .iter_mut()
            .find(|p| p.owner == owner && p.from_node == from_node && p.to_node == to_node)
        {
            existing.mode = mode;
            existing.gilded = gilded;
        } else {
            let owned_count = self.pipes.iter().filter(|p| p.owner == owner).count();
            if owned_count >= 6 {
                if let Some(pos) = self.pipes.iter().position(|p| p.owner == owner) {
                    self.pipes.remove(pos);
                }
            }
            let pid = self.alloc_id();
            self.pipes.push(TemporalPipe {
                id: pid,
                owner,
                from_node,
                to_node,
                mode,
                loop_payload: None,
                haste_timer: 0.0,
                gilded,
            });
        }

        let (nx, ny) = (self.arena.nodes[to_node].x, self.arena.nodes[to_node].y);
        self.arena.nodes[from_node].pulse_glow = 1.0;
        self.arena.nodes[to_node].pulse_glow = 1.0;
        self.spawn_burst(nx, ny, PLAYER_COLORS[owner], 16, 120.0);
        self.audio_queue.push(AudioCue::PipeLinked);

        if mode != PipeMode::Live {
            self.advance_objective(owner, ObjectiveKind::BuildEchoPipes);
        }
    }

    pub(crate) fn dispatch_from_node(&mut self, owner: usize, from_node: usize) {
        use crate::sim::abilities::AbilityId;
        use crate::sim::civic::ObjectiveKind;
        use crate::sim::AudioCue;

        let unit_kind = self.players[owner].selected_unit;
        let cost = unit_kind.cost();
        if self.players[owner].silk < cost {
            let (px, py) = (self.players[owner].x, self.players[owner].y);
            self.add_float_text(px, py - 30.0, "NEED SILK", [220, 140, 140]);
            return;
        }

        let outgoing: Vec<TemporalPipe> = self
            .pipes
            .iter()
            .filter(|p| p.owner == owner && p.from_node == from_node)
            .cloned()
            .collect();

        if outgoing.is_empty() {
            return;
        }

        self.players[owner].silk -= cost;
        self.players[owner].abilities.dispatch_count += 1;
        let has_twin = self.players[owner].abilities.has(AbilityId::TwinWeaveLoom);
        let has_shadow = self.players[owner].abilities.has(AbilityId::ShadowMobilization)
            && self.players[owner].abilities.dispatch_count % 2 == 0;

        for pipe in &outgoing {
            self.enqueue_on_pipe(pipe, owner, unit_kind);
            if has_twin {
                self.enqueue_on_pipe(pipe, owner, UnitKind::Courier);
            }
            if has_shadow {
                self.enqueue_on_pipe(pipe, owner, unit_kind);
            }
            if pipe.mode == PipeMode::CycleLoop {
                if let Some(p_mut) = self.pipes.iter_mut().find(|p| p.id == pipe.id) {
                    p_mut.loop_payload = Some(unit_kind);
                }
            }
        }

        if unit_kind == UnitKind::IronGolem {
            self.advance_objective(owner, ObjectiveKind::SpawnGolems);
        }
        self.audio_queue.push(AudioCue::UnitDispatched);
    }

    fn enqueue_on_pipe(&mut self, pipe: &TemporalPipe, owner: usize, kind: UnitKind) {
        let delay = pipe.mode.beat_delay();
        if delay == 0 {
            self.spawn_unit_on_pipe(pipe, owner, kind);
        } else {
            self.cocoons.push(TemporalCocoon {
                pipe_id: pipe.id,
                owner,
                kind,
                release_beat: self.epoch.beat_index + delay,
            });
            let n = &self.arena.nodes[pipe.from_node];
            self.spawn_burst(n.x, n.y, [150, 225, 255], 10, 90.0);
        }
    }

    fn spawn_unit_on_pipe(&mut self, pipe: &TemporalPipe, owner: usize, kind: UnitKind) {
        use crate::sim::ecs::spawn_pipe_npc;

        let mut speed_mult = if pipe.gilded { 1.35 } else { 1.0 };
        if pipe.haste_timer > 0.0 {
            speed_mult *= 1.65;
        }
        spawn_pipe_npc(
            &mut self.ecs,
            &self.arena,
            owner,
            kind,
            pipe.from_node,
            pipe.to_node,
            speed_mult,
        );
    }
}
