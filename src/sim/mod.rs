pub mod abilities;
pub mod arena;
pub mod civic;
pub mod events;
pub mod pipes;

use abilities::{all_abilities, all_consumables, AbilityId, ConsumableKind, PlayerAbilities};
use arena::{Arena, NodeKind, PLAY_MAX_X, PLAY_MAX_Y, PLAY_MIN_X, PLAY_MIN_Y};
use civic::{
    CivicIndexes, ObjectiveKind, PersonalObjective, ASCENSION_WIN_SCORE, CRITICAL_STABILITY_LINE,
};
use events::{GreaterEvent, GreaterEventKind};
use pipes::{ActiveUnit, EpochWheel, PipeMode, TemporalCocoon, TemporalPipe, UnitKind};
use rand::Rng;
use serde::{Deserialize, Serialize};

pub const PLAYER_COLORS: [[u8; 3]; 4] = [
    [202, 88, 21],  // P1: Terracotta Rust (#CA5815)
    [230, 176, 52], // P2: Sun Gold (#E6B034)
    [45, 138, 78],  // P3: Living Green (#2D8A4E)
    [58, 123, 213], // P4: Clean Sky Blue (#3A7BD5)
];

pub const PLAYER_NAMES: [&str; 4] = ["CRIMSON", "AURELIA", "VIRIDIAN", "COBALT"];

#[derive(Debug, Clone, Copy, Default)]
pub struct PlayerInput {
    pub move_x: f32,
    pub move_y: f32,
    pub link_pressed: bool,       // Space / Enter: start or finish linking a Temporal Pipe
    pub dispatch_pressed: bool,   // R / F: dispatch selected unit into outgoing pipes
    pub cycle_pipe_pressed: bool, // Q: cycle pipe mode (+0/+1/+2/Loop)
    pub cycle_unit_pressed: bool, // E: cycle unit type (Courier/Golem/Pulse)
    pub throw_pressed: bool,      // C / Shift: throw consumable crafted on phone!
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RemoteAction {
    Link,
    Dispatch,
    CyclePipe,
    CycleUnit,
    ThrowConsumable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum PhoneCommand {
    UnlockAbility { player_id: usize, ability: AbilityId },
    BuyConsumable { player_id: usize, kind: ConsumableKind },
    UnleashLanterns { player_id: usize },
    UnleashStarfall { player_id: usize },
    CivicReform { player_id: usize }, // Spend silk to calm riots (+DEM, +GCI)
    /// Remote Laptop/Browser Keyboard movement state (Wi-Fi / Ethernet / USB-Tether / BT PAN)
    KeyState {
        player_id: usize,
        up: bool,
        down: bool,
        left: bool,
        right: bool,
    },
    /// Remote Laptop/Browser Keyboard edge-triggered action
    KeyAction {
        player_id: usize,
        action: RemoteAction,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioCue {
    EpochBell(usize),
    PipeLinked,
    UnitDispatched,
    MechanismShift,
    AbilityUnlocked,
    FireworkBurst,
    Earthquake,
    IronRain,
    RiotMisfire,
    #[allow(dead_code)]
    GreaterEventStart,
    GreaterEventWin,
    ObjectiveComplete,
    // Fundamental world event signatures
    EventAbyssalTide,
    EventStillness,
    EventIvoryWarden,
    EventHighTide,
    EventGoldenGust,
    EventBelfryOmen,
    EventProgressTick,
    EventFailed,
    // Edge-triggered realm state alerts
    RiotStarted,
    StabilityCritical,
    PolityCollapsed,
    AscensionNear,
}

#[derive(Debug, Clone)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: [u8; 3],
}

#[derive(Debug, Clone)]
pub struct FloatingText {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: [u8; 3],
    pub life: f32,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub id: usize,
    pub active: bool,
    pub phone_connected: bool,
    pub x: f32,
    pub y: f32,
    pub facing: f32,
    pub stun_timer: f32,
    pub silk: f32,
    pub selected_pipe_mode: PipeMode,
    pub selected_unit: UnitKind,
    /// If player started linking a pipe from a node, store its ID
    pub linking_from: Option<usize>,
    pub civic: CivicIndexes,
    pub abilities: PlayerAbilities,
    pub objective: PersonalObjective,
    pub riot_flash: f32,
    /// Edge-trigger state trackers for audio-first alerts
    pub was_in_riot: bool,
    pub was_low_stability: bool,
    pub was_collapsed: bool,
    pub was_near_ascension: bool,
}

impl Player {
    pub fn new(id: usize, x: f32, y: f32, rng: &mut impl Rng) -> Self {
        Self {
            id,
            active: id < 2, // P1 & P2 active by default; P3/P4 join via keyboard or lobby
            phone_connected: false,
            x,
            y,
            facing: 1.0,
            stun_timer: 0.0,
            silk: 45.0,
            selected_pipe_mode: PipeMode::EchoOne,
            selected_unit: UnitKind::Courier,
            linking_from: None,
            civic: CivicIndexes::default(),
            abilities: PlayerAbilities::default(),
            objective: PersonalObjective::random(100 + id as u32, rng),
            riot_flash: 0.0,
            was_in_riot: false,
            was_low_stability: false,
            was_collapsed: false,
            was_near_ascension: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchPhase {
    Lobby,
    Playing,
    GameOver,
}

/// Snapshot sent to a player's Phone Companion via WebSocket
#[derive(Debug, Clone, Serialize)]
pub struct PhonePlayerView {
    pub player_id: usize,
    pub player_name: String,
    pub color: [u8; 3],
    pub phase: String,
    pub silk: f32,
    pub epoch_phase: String,
    pub epoch_beat: u64,
    pub civic: CivicIndexes,
    pub composite_score: f32,
    pub abilities: PlayerAbilities,
    pub objective: PersonalObjective,
    pub greater_event: Option<GreaterEvent>,
    pub ability_catalog: Vec<abilities::AbilityDef>,
    pub consumable_catalog: Vec<abilities::ConsumableDef>,
}

pub struct GameSim {
    pub phase: MatchPhase,
    pub match_time: f32,
    pub max_match_time: f32,
    pub winner: Option<usize>,
    pub win_reason: String,
    pub arena: Arena,
    pub epoch: EpochWheel,
    pub players: Vec<Player>,
    pub pipes: Vec<TemporalPipe>,
    pub cocoons: Vec<TemporalCocoon>,
    pub units: Vec<ActiveUnit>,
    pub greater_event: Option<GreaterEvent>,
    pub next_event_timer: f32,
    pub event_cycle_idx: usize,
    pub particles: Vec<Particle>,
    pub floating_texts: Vec<FloatingText>,
    pub screen_shake: f32,
    pub audio_queue: Vec<AudioCue>,
    next_id: u32,
}

impl GameSim {
    pub fn new() -> Self {
        let mut rng = rand::rng();
        let arena = Arena::build_default();
        let starts = [
            (240.0, 295.0),
            (1680.0, 295.0),
            (240.0, 805.0),
            (1680.0, 805.0),
        ];
        let players = (0..4)
            .map(|i| Player::new(i, starts[i].0, starts[i].1, &mut rng))
            .collect();

        Self {
            phase: MatchPhase::Lobby,
            match_time: 0.0,
            max_match_time: 420.0, // 7 minute match cap
            winner: None,
            win_reason: String::new(),
            arena,
            epoch: EpochWheel::default(),
            players,
            pipes: Vec::new(),
            cocoons: Vec::new(),
            units: Vec::new(),
            greater_event: None,
            next_event_timer: 18.0,
            event_cycle_idx: 0,
            particles: Vec::new(),
            floating_texts: Vec::new(),
            screen_shake: 0.0,
            audio_queue: Vec::new(),
            next_id: 1,
        }
    }

    pub fn start_match(&mut self) {
        let active_flags: Vec<bool> = self.players.iter().map(|p| p.active).collect();
        let phone_flags: Vec<bool> = self.players.iter().map(|p| p.phone_connected).collect();
        *self = Self::new();
        for i in 0..4 {
            self.players[i].active = active_flags[i];
            self.players[i].phone_connected = phone_flags[i];
        }
        // Ensure at least 2 players are active
        if self.players.iter().filter(|p| p.active).count() < 2 {
            self.players[0].active = true;
            self.players[1].active = true;
        }
        // Seed starter consumables so players can also test throwing right away
        for p in &mut self.players {
            if p.active {
                p.abilities.consumables.push(ConsumableKind::FireworkSalvo);
            }
        }
        self.phase = MatchPhase::Playing;
        self.audio_queue.push(AudioCue::EpochBell(0));
    }

    pub fn toggle_player_active(&mut self, id: usize) {
        if id < self.players.len() {
            self.players[id].active = !self.players[id].active;
        }
    }

    pub fn set_phone_connected(&mut self, id: usize, connected: bool) {
        if id < self.players.len() {
            self.players[id].phone_connected = connected;
            if connected && self.phase == MatchPhase::Lobby {
                self.players[id].active = true;
            }
        }
    }

    fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn spawn_burst(&mut self, x: f32, y: f32, color: [u8; 3], count: usize, speed: f32) {
        let mut rng = rand::rng();
        for _ in 0..count {
            let a = rng.random_range(0.0..std::f32::consts::TAU);
            let s = rng.random_range(speed * 0.25..speed);
            let life = rng.random_range(0.35..0.95);
            self.particles.push(Particle {
                x,
                y,
                vx: a.cos() * s,
                vy: a.sin() * s,
                life,
                max_life: life,
                size: rng.random_range(2.5..6.5),
                color,
            });
        }
    }

    pub fn add_float_text(&mut self, x: f32, y: f32, text: impl Into<String>, color: [u8; 3]) {
        self.floating_texts.push(FloatingText {
            x,
            y,
            text: text.into(),
            color,
            life: 1.8,
        });
    }

    pub fn apply_phone_command(&mut self, cmd: PhoneCommand) {
        if self.phase != MatchPhase::Playing {
            return;
        }
        match cmd {
            PhoneCommand::UnlockAbility { player_id, ability } => {
                if player_id >= 4 || !self.players[player_id].active || self.players[player_id].civic.collapsed {
                    return;
                }
                let catalog = all_abilities();
                let Some(def) = catalog.into_iter().find(|a| a.id == ability) else {
                    return;
                };
                if !self.players[player_id].abilities.can_unlock(&def, self.players[player_id].silk) {
                    return;
                }
                self.players[player_id].silk -= def.cost;
                self.players[player_id].abilities.unlocked.push(ability);
                self.players[player_id].civic.democracy += def.dem_delta;
                self.players[player_id].civic.hdi += def.hdi_delta;
                self.players[player_id].civic.good_realm += def.gci_delta;

                // Continuous visual integration for Immediate Visual upgrades!
                if ability == AbilityId::GildedConduits {
                    for pipe in &mut self.pipes {
                        if pipe.owner == player_id {
                            pipe.gilded = true;
                        }
                    }
                }
                if def.visibility == abilities::AbilityVisibility::VisualImmediate {
                    let (px, py) = (self.players[player_id].x, self.players[player_id].y);
                    self.spawn_burst(px, py, [255, 220, 120], 24, 150.0);
                    self.audio_queue.push(AudioCue::AbilityUnlocked);
                }
                // Note: HiddenStealth & HiddenStockpile deliberately show NO reveal on the main screen!
            }
            PhoneCommand::BuyConsumable { player_id, kind } => {
                if player_id >= 4 || !self.players[player_id].active || self.players[player_id].civic.collapsed {
                    return;
                }
                if self.players[player_id].abilities.consumables.len() >= 4 {
                    return;
                }
                let catalog = all_consumables();
                let Some(def) = catalog.into_iter().find(|c| c.kind == kind) else {
                    return;
                };
                if self.players[player_id].silk < def.cost {
                    return;
                }
                self.players[player_id].silk -= def.cost;
                self.players[player_id].abilities.consumables.push(kind);
                self.audio_queue.push(AudioCue::AbilityUnlocked);
            }
            PhoneCommand::UnleashLanterns { player_id } => {
                if player_id >= 4 || !self.players[player_id].active || self.players[player_id].civic.collapsed {
                    return;
                }
                let stacks = self.players[player_id].abilities.lantern_stacks;
                if stacks == 0 {
                    return;
                }
                self.players[player_id].abilities.lantern_stacks = 0;
                let (px, py) = (self.players[player_id].x, self.players[player_id].y);
                let mut rng = rand::rng();
                let count = stacks * 2;
                for _ in 0..count {
                    // Pick a rival weaver or enemy-owned node or Warden as firework target!
                    let (tx, ty) = if let Some(ev) = &self.greater_event {
                        if ev.kind == GreaterEventKind::GildedWarden {
                            (ev.warden_x, ev.warden_y)
                        } else {
                            let target_node = rng.random_range(0..self.arena.nodes.len());
                            (self.arena.nodes[target_node].x, self.arena.nodes[target_node].y)
                        }
                    } else {
                        let rivals: Vec<(f32, f32)> = self
                            .players
                            .iter()
                            .filter(|p| p.active && p.id != player_id && !p.civic.collapsed)
                            .map(|p| (p.x, p.y))
                            .collect();
                        if !rivals.is_empty() && rng.random_bool(0.65) {
                            rivals[rng.random_range(0..rivals.len())]
                        } else {
                            let n = rng.random_range(4..12);
                            (self.arena.nodes[n].x, self.arena.nodes[n].y)
                        }
                    };
                    let uid = self.alloc_id();
                    self.units.push(ActiveUnit {
                        id: uid,
                        owner: player_id,
                        kind: UnitKind::SkyLantern,
                        pipe_id: None,
                        from_node: 0,
                        to_node: 0,
                        progress: 0.0,
                        x: px + rng.random_range(-28.0..28.0),
                        y: py + rng.random_range(-28.0..28.0),
                        target_x: tx + rng.random_range(-40.0..40.0),
                        target_y: ty + rng.random_range(-40.0..40.0),
                        speed_mult: 1.0,
                    });
                }
                self.players[player_id].civic.good_realm -= stacks as f32 * 2.5;
                self.spawn_burst(px, py, [255, 165, 70], 35, 220.0);
                self.audio_queue.push(AudioCue::FireworkBurst);
            }
            PhoneCommand::UnleashStarfall { player_id } => {
                if player_id >= 4 || !self.players[player_id].active || self.players[player_id].civic.collapsed {
                    return;
                }
                let stacks = self.players[player_id].abilities.starfall_stacks;
                if stacks == 0 {
                    return;
                }
                self.players[player_id].abilities.starfall_stacks = 0;
                let (px, py) = (self.players[player_id].x, self.players[player_id].y);
                // Bless own civic indexes & haste all own pipes & shock rivals!
                self.players[player_id].civic.hdi += stacks as f32 * 3.5;
                self.players[player_id].civic.democracy += stacks as f32 * 2.5;
                for pipe in &mut self.pipes {
                    if pipe.owner == player_id {
                        pipe.haste_timer = pipe.haste_timer.max(5.0 + stacks as f32 * 2.0);
                    }
                }
                for p in &mut self.players {
                    if p.active && p.id != player_id && !p.civic.collapsed {
                        p.stun_timer = p.stun_timer.max(0.8 + stacks as f32 * 0.35);
                    }
                }
                if let Some(ev) = &mut self.greater_event {
                    if ev.kind == GreaterEventKind::GildedWarden {
                        ev.add_contribution(player_id, stacks as f32 * 14.0);
                    }
                }
                self.screen_shake = self.screen_shake.max(10.0);
                self.spawn_burst(px, py, [150, 225, 255], 45, 280.0);
                self.audio_queue.push(AudioCue::FireworkBurst);
            }
            PhoneCommand::CivicReform { player_id } => {
                if player_id >= 4 || !self.players[player_id].active || self.players[player_id].civic.collapsed {
                    return;
                }
                if self.players[player_id].silk < 20.0 {
                    return;
                }
                self.players[player_id].silk -= 20.0;
                self.players[player_id].civic.democracy += 14.0;
                self.players[player_id].civic.good_realm += 6.0;
                let (px, py) = (self.players[player_id].x, self.players[player_id].y);
                self.spawn_burst(px, py, [120, 240, 185], 20, 120.0);
                self.audio_queue.push(AudioCue::AbilityUnlocked);
            }
            PhoneCommand::KeyState { .. } | PhoneCommand::KeyAction { .. } => {
                // Routed to InputManager's remote keyboard abstraction layer
            }
        }
    }

    pub fn phone_view(&self, player_id: usize) -> PhonePlayerView {
        let p = &self.players[player_id.min(3)];
        PhonePlayerView {
            player_id: p.id,
            player_name: PLAYER_NAMES[p.id].to_string(),
            color: PLAYER_COLORS[p.id],
            phase: match self.phase {
                MatchPhase::Lobby => "LOBBY".into(),
                MatchPhase::Playing => "PLAYING".into(),
                MatchPhase::GameOver => "GAME_OVER".into(),
            },
            silk: p.silk,
            epoch_phase: self.epoch.phase_name().to_string(),
            epoch_beat: self.epoch.beat_index,
            civic: p.civic.clone(),
            composite_score: p.civic.composite_score(),
            abilities: p.abilities.clone(),
            objective: p.objective.clone(),
            greater_event: self.greater_event.clone(),
            ability_catalog: all_abilities(),
            consumable_catalog: all_consumables(),
        }
    }

    pub fn step(&mut self, dt: f32, inputs: &[PlayerInput; 4]) {
        self.screen_shake = (self.screen_shake - dt * 24.0).max(0.0);

        // Update particles & floating text even in lobby/gameover
        for pt in &mut self.particles {
            pt.x += pt.vx * dt;
            pt.y += pt.vy * dt;
            pt.vx *= 0.96;
            pt.vy *= 0.96;
            pt.life -= dt;
        }
        self.particles.retain(|pt| pt.life > 0.0);

        for ft in &mut self.floating_texts {
            ft.y -= 28.0 * dt;
            ft.life -= dt;
        }
        self.floating_texts.retain(|ft| ft.life > 0.0);

        if self.phase != MatchPhase::Playing {
            return;
        }

        self.match_time += dt;
        self.arena.update(dt);

        // Epoch wheel speed slows during Pendulum Stall!
        self.epoch.speed_scale = match &self.greater_event {
            Some(ev) if ev.kind == GreaterEventKind::PendulumStall => 0.35,
            _ => 1.0,
        };

        let new_beat = self.epoch.update(dt);
        if new_beat {
            self.on_epoch_beat();
        }

        // Update pipe haste timers
        for pipe in &mut self.pipes {
            pipe.haste_timer = (pipe.haste_timer - dt).max(0.0);
        }

        // Update players & process keyboard inputs
        for i in 0..4 {
            if !self.players[i].active || self.players[i].civic.collapsed {
                continue;
            }
            self.update_player(i, dt, inputs[i]);
        }

        // Update travelling units
        self.update_units(dt);

        // Update Greater Events
        self.update_greater_events(dt);

        // Check Win / Collapse conditions
        self.check_match_end();
    }

    fn on_epoch_beat(&mut self) {
        let beat = self.epoch.beat_index;
        self.audio_queue.push(AudioCue::EpochBell(self.epoch.phase()));

        // Release Temporal Cocoons whose release_beat has arrived!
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

        // CycleLoop pipes automatically re-fire every 4 beats!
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

    fn update_player(&mut self, i: usize, dt: f32, inp: PlayerInput) {
        let mut rng = rand::rng();
        let p = &mut self.players[i];

        // Passive Silk income (boosted secretly by Clandestine Extraction!)
        let mut income = 3.2;
        if p.abilities.has(AbilityId::ClandestineExtraction) {
            income *= 1.45;
        }
        if p.civic.hdi < 25.0 {
            income *= 0.7;
        }
        p.silk = (p.silk + income * dt).min(250.0);

        // Passive Civic Lanterns aura
        if p.abilities.has(AbilityId::CivicLanterns) {
            p.civic.democracy += 0.55 * dt;
            p.civic.hdi += 0.35 * dt;
        }

        // Hidden stockpile charging
        p.abilities.update_hidden_charges(dt);

        // Update Civic Indexes & Riot state
        p.civic.clamp_and_update(dt);
        p.riot_flash = (p.riot_flash - dt * 2.0).max(0.0);
        p.stun_timer = (p.stun_timer - dt).max(0.0);

        // Edge-triggered audio-first state alerts
        let now_in_riot = p.civic.in_riot;
        let now_low_stability = p.civic.stability < CRITICAL_STABILITY_LINE && !p.civic.collapsed;
        let now_collapsed = p.civic.collapsed;
        let now_near_ascension =
            !p.civic.collapsed && p.civic.composite_score() >= ASCENSION_WIN_SCORE - 10.0;

        let riot_edge = !p.was_in_riot && now_in_riot;
        let low_stb_edge = !p.was_low_stability && now_low_stability;
        let collapsed_edge = !p.was_collapsed && now_collapsed;
        let ascension_edge = !p.was_near_ascension && now_near_ascension;

        p.was_in_riot = now_in_riot;
        p.was_low_stability = now_low_stability;
        p.was_collapsed = now_collapsed;
        p.was_near_ascension = now_near_ascension;

        // Emit riot sparks visually when Democracy < 25!
        let (px, py, in_riot, stunned, collapsed) =
            (p.x, p.y, p.civic.in_riot, p.stun_timer > 0.0, p.civic.collapsed);

        if riot_edge {
            self.audio_queue.push(AudioCue::RiotStarted);
        }
        if low_stb_edge {
            self.audio_queue.push(AudioCue::StabilityCritical);
        }
        if collapsed_edge {
            self.audio_queue.push(AudioCue::PolityCollapsed);
        }
        if ascension_edge {
            self.audio_queue.push(AudioCue::AscensionNear);
        }
        if collapsed {
            return;
        }
        if in_riot && rng.random_bool(0.14) {
            self.spawn_burst(px, py - 12.0, [255, 65, 75], 2, 75.0);
        }

        // Movement (blocked by closed Iron Gates or lowered Sluice-Bridges!)
        if !stunned && (inp.move_x.abs() > 0.01 || inp.move_y.abs() > 0.01) {
            let speed = 320.0;
            let len = inp.move_x.hypot(inp.move_y).max(1.0);
            let nx = (px + (inp.move_x / len) * speed * dt).clamp(PLAY_MIN_X, PLAY_MAX_X);
            let ny = (py + (inp.move_y / len) * speed * dt).clamp(PLAY_MIN_Y, PLAY_MAX_Y);
            if !self.arena.is_blocked(nx, py) {
                self.players[i].x = nx;
            }
            if !self.arena.is_blocked(self.players[i].x, ny) {
                self.players[i].y = ny;
            }
            if inp.move_x.abs() > 0.05 {
                self.players[i].facing = inp.move_x.signum();
            }
        }

        if stunned {
            return;
        }

        // Cycle Pipe Mode
        if inp.cycle_pipe_pressed {
            self.players[i].selected_pipe_mode = self.players[i].selected_pipe_mode.next();
        }
        // Cycle Unit Type
        if inp.cycle_unit_pressed {
            self.players[i].selected_unit = self.players[i].selected_unit.next_dispatchable();
        }

        // Check for Civic Riot misfire on major actions!
        let misfire_chance = self.players[i].civic.riot_misfire_chance();
        let mut try_misfire = |sim: &mut Self, action_label: &str| -> bool {
            if misfire_chance > 0.0 && rng.random::<f32>() < misfire_chance {
                sim.trigger_riot_misfire(i, action_label);
                true
            } else {
                false
            }
        };

        // Action 1: Link Temporal Pipe between nearest Arena Nodes
        if inp.link_pressed {
            let (cx, cy) = (self.players[i].x, self.players[i].y);
            if let Some(node_id) = self.arena.nearest_node(cx, cy, 82.0) {
                if let Some(from_id) = self.players[i].linking_from {
                    if from_id == node_id {
                        self.players[i].linking_from = None;
                    } else if !try_misfire(self, "RIOT: PIPE MISWIRED!") {
                        self.create_or_update_pipe(i, from_id, node_id);
                        self.players[i].linking_from = None;
                    } else {
                        self.players[i].linking_from = None;
                    }
                } else {
                    self.players[i].linking_from = Some(node_id);
                    self.arena.nodes[node_id].pulse_glow = 1.0;
                }
            } else {
                self.players[i].linking_from = None;
            }
        }

        // Action 2: Dispatch Unit / Pulse-Spark into outgoing Temporal Pipes at nearest node
        if inp.dispatch_pressed {
            let (cx, cy) = (self.players[i].x, self.players[i].y);
            if let Some(node_id) = self.arena.nearest_node(cx, cy, 90.0) {
                if !try_misfire(self, "RIOT: STRIKE REFUSED!") {
                    self.dispatch_from_node(i, node_id);
                }
            }
        }

        // Action 3: Throw Consumable crafted on Phone via Keyboard!
        if inp.throw_pressed {
            if !self.players[i].abilities.consumables.is_empty() {
                if !try_misfire(self, "RIOT: CONSUMABLE BACKFIRE!") {
                    let kind = self.players[i].abilities.consumables.remove(0);
                    self.execute_consumable(i, kind);
                }
            }
        }
    }

    fn trigger_riot_misfire(&mut self, player_id: usize, label: &str) {
        let mut rng = rand::rng();
        let (px, py) = (self.players[player_id].x, self.players[player_id].y);
        self.players[player_id].riot_flash = 1.0;
        self.spawn_burst(px, py, [255, 50, 65], 26, 180.0);
        self.add_float_text(px, py - 38.0, label, [255, 80, 90]);
        self.audio_queue.push(AudioCue::RiotMisfire);
        self.screen_shake = self.screen_shake.max(6.0);

        // Unwanted side-effect on the arena!
        match rng.random_range(0..3) {
            0 => {
                // Randomly flip a bridge or gate!
                if rng.random_bool(0.5) {
                    let b = rng.random_range(0..self.arena.bridges.len());
                    self.arena.bridges[b].raised = !self.arena.bridges[b].raised;
                } else {
                    let g = rng.random_range(0..self.arena.gates.len());
                    self.arena.gates[g].open = !self.arena.gates[g].open;
                }
            }
            1 => {
                // Reverse one of the player's own pipes!
                if let Some(pipe) = self.pipes.iter_mut().find(|p| p.owner == player_id) {
                    std::mem::swap(&mut pipe.from_node, &mut pipe.to_node);
                }
            }
            _ => {
                // Drain a bit of stability from civil unrest
                self.players[player_id].civic.stability -= 3.5;
            }
        }
    }

    fn create_or_update_pipe(&mut self, owner: usize, from_node: usize, to_node: usize) {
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
            // Limit 6 pipes per player (replace oldest if exceeding)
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

    fn dispatch_from_node(&mut self, owner: usize, from_node: usize) {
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
            let (px, py) = (self.players[owner].x, self.players[owner].y);
            self.add_float_text(px, py - 30.0, "LINK A PIPE FIRST!", [240, 200, 130]);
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
                // Hidden surprise surge!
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
        let (from_x, from_y) = {
            let from = &self.arena.nodes[pipe.from_node];
            (from.x, from.y)
        };
        let mut speed_mult = if pipe.gilded { 1.35 } else { 1.0 };
        if pipe.haste_timer > 0.0 {
            speed_mult *= 1.65;
        }
        let uid = self.alloc_id();
        self.units.push(ActiveUnit {
            id: uid,
            owner,
            kind,
            pipe_id: Some(pipe.id),
            from_node: pipe.from_node,
            to_node: pipe.to_node,
            progress: 0.0,
            x: from_x,
            y: from_y,
            target_x: 0.0,
            target_y: 0.0,
            speed_mult,
        });
    }

    fn execute_consumable(&mut self, owner: usize, kind: ConsumableKind) {
        let (px, py) = (self.players[owner].x, self.players[owner].y);
        self.advance_objective(owner, ObjectiveKind::TriggerConsumable);

        match kind {
            ConsumableKind::IronRain => {
                // Metaphorical Air Strike: Explosive Iron Rain around target zone
                self.players[owner].civic.good_realm -= 7.0;
                self.players[owner].civic.democracy -= 4.0;
                self.screen_shake = self.screen_shake.max(12.0);
                self.spawn_burst(px, py, [255, 115, 65], 45, 290.0);
                self.add_float_text(px, py - 40.0, "EXPLOSIVE IRON RAIN!", [255, 130, 75]);
                self.audio_queue.push(AudioCue::IronRain);

                for p in &mut self.players {
                    if p.active && p.id != owner && !p.civic.collapsed {
                        let d = (p.x - px).hypot(p.y - py);
                        if d < 320.0 {
                            let dmg = if p.abilities.has(AbilityId::IronBastion) { 6.5 } else { 11.0 };
                            p.civic.stability -= dmg;
                            p.stun_timer = p.stun_timer.max(1.5);
                        }
                    }
                }
                if let Some(ev) = &mut self.greater_event {
                    if ev.kind == GreaterEventKind::GildedWarden {
                        let d = (ev.warden_x - px).hypot(ev.warden_y - py);
                        if d < 340.0 {
                            ev.add_contribution(owner, 26.0);
                        }
                    }
                }
            }
            ConsumableKind::WorldTremor => {
                // Metaphorical Earthquake: Shakes the entire arena, stuns rivals, flips nearby bridges/gates!
                self.players[owner].civic.good_realm -= 5.0;
                self.players[owner].civic.democracy -= 2.0;
                self.screen_shake = self.screen_shake.max(18.0);
                self.spawn_burst(px, py, [215, 175, 110], 50, 320.0);
                self.add_float_text(px, py - 40.0, "WORLD-TREMOR!", [235, 195, 120]);
                self.audio_queue.push(AudioCue::Earthquake);

                for b in &mut self.arena.bridges {
                    if (b.x - px).hypot(b.y - py) < 520.0 {
                        b.raised = !b.raised;
                    }
                }
                for g in &mut self.arena.gates {
                    if (g.x - px).hypot(g.y - py) < 520.0 {
                        g.open = !g.open;
                    }
                }
                for p in &mut self.players {
                    if p.active && p.id != owner && !p.civic.collapsed {
                        p.stun_timer = p.stun_timer.max(1.8);
                        let dmg = if p.abilities.has(AbilityId::IronBastion) { 4.0 } else { 7.0 };
                        p.civic.stability -= dmg;
                    }
                }
            }
            ConsumableKind::FireworkSalvo => {
                // Festive explosive iron-fireworks burst
                self.players[owner].civic.democracy += 6.0;
                self.players[owner].civic.good_realm -= 2.0;
                self.screen_shake = self.screen_shake.max(9.0);
                self.spawn_burst(px, py, [255, 225, 95], 40, 260.0);
                self.spawn_burst(px, py, [255, 95, 130], 25, 210.0);
                self.add_float_text(px, py - 40.0, "GILDED FIREWORKS!", [255, 230, 115]);
                self.audio_queue.push(AudioCue::FireworkBurst);

                for p in &mut self.players {
                    if p.active && p.id != owner && !p.civic.collapsed && (p.x - px).hypot(p.y - py) < 260.0 {
                        let dmg = if p.abilities.has(AbilityId::IronBastion) { 4.5 } else { 7.5 };
                        p.civic.stability -= dmg;
                    }
                }
                if let Some(ev) = &mut self.greater_event {
                    if ev.kind == GreaterEventKind::GildedWarden {
                        ev.add_contribution(owner, 18.0);
                    }
                }
            }
            ConsumableKind::EpochSlip => {
                // Benevolent temporal haste surge
                self.players[owner].civic.good_realm += 4.0;
                self.players[owner].civic.democracy += 3.0;
                self.players[owner].civic.hdi += 4.0;
                for pipe in &mut self.pipes {
                    if pipe.owner == owner {
                        pipe.haste_timer = pipe.haste_timer.max(8.0);
                    }
                }
                self.spawn_burst(px, py, [120, 235, 255], 36, 220.0);
                self.add_float_text(px, py - 40.0, "EPOCH-SLIP HASTE!", [130, 240, 255]);
                self.audio_queue.push(AudioCue::AbilityUnlocked);
            }
        }
    }

    fn update_units(&mut self, dt: f32) {
        let mut arrived: Vec<ActiveUnit> = Vec::new();
        let mut keep: Vec<ActiveUnit> = Vec::new();

        for mut u in self.units.drain(..) {
            if u.kind == UnitKind::SkyLantern {
                let dx = u.target_x - u.x;
                let dy = u.target_y - u.y;
                let dist = dx.hypot(dy);
                let step = 230.0 * dt;
                if dist <= step + 10.0 {
                    u.x = u.target_x;
                    u.y = u.target_y;
                    arrived.push(u);
                } else {
                    u.x += (dx / dist) * step;
                    u.y += (dy / dist) * step;
                    keep.push(u);
                }
            } else {
                let gust_mult = if u.kind == UnitKind::Courier
                    && matches!(
                        &self.greater_event,
                        Some(ev) if ev.kind == GreaterEventKind::GoldenGust
                    )
                {
                    1.4
                } else {
                    1.0
                };
                u.progress += u.kind.speed() * u.speed_mult * gust_mult * dt;
                let from = &self.arena.nodes[u.from_node];
                let to = &self.arena.nodes[u.to_node];
                let t = u.progress.clamp(0.0, 1.0);
                // Smooth curved arc for silk conduit visual feel
                let mx = (from.x + to.x) * 0.5;
                let my = (from.y + to.y) * 0.5 - 32.0;
                let inv = 1.0 - t;
                u.x = inv * inv * from.x + 2.0 * inv * t * mx + t * t * to.x;
                u.y = inv * inv * from.y + 2.0 * inv * t * my + t * t * to.y;

                if u.progress >= 1.0 {
                    arrived.push(u);
                } else {
                    keep.push(u);
                }
            }
        }
        self.units = keep;

        for u in arrived {
            self.on_unit_arrived(u);
        }
    }

    fn on_unit_arrived(&mut self, u: ActiveUnit) {
        if u.kind == UnitKind::SkyLantern {
            // Festive firework detonation!
            self.spawn_burst(u.x, u.y, [255, 195, 75], 28, 220.0);
            self.spawn_burst(u.x, u.y, [255, 85, 110], 18, 170.0);
            self.screen_shake = self.screen_shake.max(6.0);
            self.audio_queue.push(AudioCue::FireworkBurst);

            for p in &mut self.players {
                if p.active && p.id != u.owner && !p.civic.collapsed && (p.x - u.x).hypot(p.y - u.y) < 165.0 {
                    let dmg = if p.abilities.has(AbilityId::IronBastion) { 3.5 } else { 6.0 };
                    p.civic.stability -= dmg;
                }
            }
            if let Some(ev) = &mut self.greater_event {
                if ev.kind == GreaterEventKind::GildedWarden
                    && (ev.warden_x - u.x).hypot(ev.warden_y - u.y) < 190.0
                {
                    ev.add_contribution(u.owner, 14.0);
                }
            }
            return;
        }

        let node_id = u.to_node;
        let node_kind = self.arena.nodes[node_id].kind;
        let linked_mech = self.arena.nodes[node_id].linked_mechanism;
        let (nx, ny) = (self.arena.nodes[node_id].x, self.arena.nodes[node_id].y);
        self.arena.nodes[node_id].pulse_glow = 1.0;

        let mut event_ticked = false;

        match u.kind {
            UnitKind::Courier => {
                self.players[u.owner].silk += 10.0;
                if matches!(node_kind, NodeKind::BellShrine | NodeKind::CentralLoom) {
                    self.arena.nodes[node_id].owner = Some(u.owner);
                    self.players[u.owner].civic.hdi += 3.2;
                    self.players[u.owner].civic.democracy += 1.5;
                    self.advance_objective(u.owner, ObjectiveKind::DeliverCouriers);
                }
                if let Some(ev) = &mut self.greater_event {
                    match ev.kind {
                        GreaterEventKind::PendulumStall if node_kind == NodeKind::CentralLoom => {
                            ev.add_contribution(u.owner, 1.0);
                            event_ticked = true;
                        }
                        GreaterEventKind::GoldenGust => {
                            ev.add_contribution(u.owner, 1.0);
                            event_ticked = true;
                        }
                        GreaterEventKind::BelfryOmen if node_kind == NodeKind::BellShrine => {
                            ev.add_contribution(u.owner, 1.0);
                            event_ticked = true;
                        }
                        _ => {}
                    }
                }
                self.spawn_burst(nx, ny, PLAYER_COLORS[u.owner], 10, 95.0);
            }
            UnitKind::IronGolem => {
                self.arena.nodes[node_id].owner = Some(u.owner);
                self.players[u.owner].civic.stability += 2.5;
                self.players[u.owner].civic.hdi += 2.0;
                if let Some(ev) = &mut self.greater_event {
                    match ev.kind {
                        GreaterEventKind::PendulumStall if node_kind == NodeKind::CentralLoom => {
                            ev.add_contribution(u.owner, 2.0);
                            event_ticked = true;
                        }
                        GreaterEventKind::GildedWarden => {
                            ev.add_contribution(u.owner, 15.0);
                            event_ticked = true;
                        }
                        GreaterEventKind::BelfryOmen if node_kind == NodeKind::BellShrine => {
                            ev.add_contribution(u.owner, 1.0);
                            event_ticked = true;
                        }
                        _ => {}
                    }
                }
                self.spawn_burst(nx, ny, [230, 176, 52], 14, 115.0);
            }
            UnitKind::PulseSpark => {
                match node_kind {
                    NodeKind::BridgeValve => {
                        if let Some(b_idx) = linked_mech {
                            self.arena.bridges[b_idx].raised = !self.arena.bridges[b_idx].raised;
                            self.audio_queue.push(AudioCue::MechanismShift);
                            self.advance_objective(u.owner, ObjectiveKind::ToggleMechanisms);
                        }
                        if let Some(ev) = &mut self.greater_event {
                            if ev.kind == GreaterEventKind::HighTide {
                                ev.add_contribution(u.owner, 1.0);
                                event_ticked = true;
                            }
                        }
                    }
                    NodeKind::GateLock => {
                        if let Some(g_idx) = linked_mech {
                            self.arena.gates[g_idx].open = !self.arena.gates[g_idx].open;
                            self.audio_queue.push(AudioCue::MechanismShift);
                            self.advance_objective(u.owner, ObjectiveKind::ToggleMechanisms);
                        }
                    }
                    NodeKind::AnchorPylon => {
                        self.arena.nodes[node_id].last_pulsed_beat = Some(self.epoch.beat_index);
                        if let Some(ev) = &mut self.greater_event {
                            if ev.kind == GreaterEventKind::AbyssalBreach {
                                ev.add_contribution(u.owner, 1.0);
                                event_ticked = true;
                            }
                        }
                    }
                    NodeKind::CentralLoom => {
                        if let Some(ev) = &mut self.greater_event {
                            if ev.kind == GreaterEventKind::PendulumStall {
                                ev.add_contribution(u.owner, 1.0);
                                event_ticked = true;
                            } else if ev.kind == GreaterEventKind::GildedWarden {
                                ev.add_contribution(u.owner, 10.0);
                                event_ticked = true;
                            }
                        }
                    }
                    NodeKind::BellShrine => {
                        self.players[u.owner].civic.good_realm += 1.2;
                        if let Some(ev) = &mut self.greater_event {
                            if ev.kind == GreaterEventKind::BelfryOmen {
                                ev.add_contribution(u.owner, 1.0);
                                event_ticked = true;
                            }
                        }
                    }
                    _ => {
                        self.players[u.owner].civic.good_realm += 1.2;
                    }
                }
                self.spawn_burst(nx, ny, [130, 230, 255], 16, 130.0);
            }
            UnitKind::SkyLantern => {}
        }

        if event_ticked {
            self.audio_queue.push(AudioCue::EventProgressTick);
        }
    }

    fn advance_objective(&mut self, player_id: usize, kind: ObjectiveKind) {
        if self.players[player_id].objective.kind != kind {
            return;
        }
        self.players[player_id].objective.progress += 1;
        if self.players[player_id].objective.progress >= self.players[player_id].objective.target {
            let obj = self.players[player_id].objective.clone();
            let p = &mut self.players[player_id];
            p.silk += obj.reward_silk;
            p.civic.hdi += obj.delta_hdi;
            p.civic.democracy += obj.delta_dem;
            p.civic.good_realm += obj.delta_gci;
            p.civic.stability += obj.delta_stb;
            let (px, py) = (p.x, p.y);
            let mut rng = rand::rng();
            let next_id = obj.id + 4;
            p.objective = PersonalObjective::random(next_id, &mut rng);

            self.spawn_burst(px, py, [255, 235, 130], 24, 160.0);
            self.audio_queue.push(AudioCue::ObjectiveComplete);
        }
    }

    fn update_greater_events(&mut self, dt: f32) {
        let mut rng = rand::rng();
        if let Some(mut ev) = self.greater_event.take() {
            ev.time_left -= dt;

            // Active world-event continuous effects
            match ev.kind {
                GreaterEventKind::GildedWarden => {
                    ev.warden_angle += dt * 0.72;
                    ev.warden_x = 960.0 + ev.warden_angle.cos() * 240.0;
                    ev.warden_y = 550.0 + (ev.warden_angle * 1.5).sin() * 140.0;
                    for p in &mut self.players {
                        if p.active
                            && !p.civic.collapsed
                            && (p.x - ev.warden_x).hypot(p.y - ev.warden_y) < 95.0
                        {
                            let dmg = if p.abilities.has(AbilityId::IronBastion) { 3.0 } else { 5.5 };
                            p.civic.stability -= dmg * dt;
                        }
                    }
                }
                GreaterEventKind::BelfryOmen => {
                    // Solemn civic omen gently drifts DEM down (-1.2/s)
                    for p in &mut self.players {
                        if p.active && !p.civic.collapsed {
                            p.civic.democracy = (p.civic.democracy - 1.2 * dt).max(0.0);
                        }
                    }
                }
                _ => {}
            }

            if ev.is_complete() {
                // Cooperative Victory! Everyone gets shared boons; top contributor gets bonus HDI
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
                self.next_event_timer = rng.random_range(20.0..24.0);
            } else if ev.time_left <= 0.0 {
                // Cooperative Failure! Everyone suffers unrest/corruption
                for p in &mut self.players {
                    if p.active && !p.civic.collapsed {
                        let dmg = if p.abilities.has(AbilityId::IronBastion) { 8.0 } else { 14.0 };
                        p.civic.stability -= dmg;
                        p.civic.good_realm -= 8.0;
                        p.civic.democracy -= 6.0;
                    }
                }
                self.screen_shake = 14.0;
                self.spawn_burst(960.0, 550.0, [202, 88, 21], 55, 300.0);
                self.audio_queue.push(AudioCue::EventFailed);
                self.next_event_timer = rng.random_range(20.0..24.0);
            } else {
                self.greater_event = Some(ev);
            }
        } else {
            self.next_event_timer -= dt;
            if self.next_event_timer <= 0.0 {
                let kind = match self.event_cycle_idx % 6 {
                    0 => GreaterEventKind::AbyssalBreach,
                    1 => GreaterEventKind::HighTide,
                    2 => GreaterEventKind::GoldenGust,
                    3 => GreaterEventKind::PendulumStall,
                    4 => GreaterEventKind::BelfryOmen,
                    _ => GreaterEventKind::GildedWarden,
                };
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
        self.screen_shake = 8.0;
        let cue = match kind {
            GreaterEventKind::AbyssalBreach => AudioCue::EventAbyssalTide,
            GreaterEventKind::PendulumStall => AudioCue::EventStillness,
            GreaterEventKind::GildedWarden => AudioCue::EventIvoryWarden,
            GreaterEventKind::HighTide => AudioCue::EventHighTide,
            GreaterEventKind::GoldenGust => AudioCue::EventGoldenGust,
            GreaterEventKind::BelfryOmen => AudioCue::EventBelfryOmen,
        };
        self.audio_queue.push(cue);
    }

    fn check_match_end(&mut self) {
        let active: Vec<&Player> = self.players.iter().filter(|p| p.active).collect();
        let survivors: Vec<&Player> = active.iter().copied().filter(|p| !p.civic.collapsed).collect();

        // 1. Ascension Victory (composite index reaches threshold)
        if let Some(winner) = survivors
            .iter()
            .find(|p| p.civic.composite_score() >= ASCENSION_WIN_SCORE)
        {
            self.winner = Some(winner.id);
            self.win_reason = format!(
                "{} ASCENDED WITH {:.1} COMPOSITE INDEX!",
                PLAYER_NAMES[winner.id],
                winner.civic.composite_score()
            );
            self.phase = MatchPhase::GameOver;
            self.audio_queue.push(AudioCue::GreaterEventWin);
            return;
        }

        // 2. Last Polity Standing (if 2+ started and only 1 or 0 remain uncollapsed)
        if active.len() >= 2 && survivors.len() <= 1 {
            self.winner = survivors.first().map(|p| p.id);
            self.win_reason = match self.winner {
                Some(w) => format!("{} SURVIVED AS RIVAL POLITIES COLLAPSED!", PLAYER_NAMES[w]),
                None => "ALL POLITIES COLLAPSED INTO THE ABYSS!".into(),
            };
            self.phase = MatchPhase::GameOver;
            return;
        }

        // 3. Match Timer Expired -> Highest Composite Index wins
        if self.match_time >= self.max_match_time {
            let best = survivors
                .iter()
                .max_by(|a, b| a.civic.composite_score().total_cmp(&b.civic.composite_score()));
            self.winner = best.map(|p| p.id);
            self.win_reason = match self.winner {
                Some(w) => format!(
                    "EPOCH ENDED — {} LEADS WITH {:.1} INDEX!",
                    PLAYER_NAMES[w],
                    self.players[w].civic.composite_score()
                ),
                None => "EPOCH ENDED IN STALEMATE.".into(),
            };
            self.phase = MatchPhase::GameOver;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_temporal_pipe_echo_and_bridge_toggle() {
        let mut sim = GameSim::new();
        sim.start_match();
        // Link P1 from NW Foundry (0) -> West Bridge-Valve (8) with +1 Echo
        sim.players[0].selected_pipe_mode = PipeMode::EchoOne;
        sim.players[0].selected_unit = UnitKind::PulseSpark;
        sim.create_or_update_pipe(0, 0, 8);
        assert_eq!(sim.pipes.len(), 1);

        let initial_raised = sim.arena.bridges[0].raised;
        sim.dispatch_from_node(0, 0);
        // Should be suspended in a Temporal Cocoon waiting for Beat 1!
        assert_eq!(sim.cocoons.len(), 1);
        assert_eq!(sim.units.len(), 0);

        // Advance simulation past 1 Epoch Beat (~3.6s) + unit travel time (~2.5s)
        let idle = [PlayerInput::default(); 4];
        for _ in 0..420 {
            sim.step(1.0 / 60.0, &idle);
        }
        // PulseSpark should have released on Beat 1, travelled to Bridge-Valve, and toggled Bridge 0!
        assert_eq!(sim.cocoons.len(), 0);
        assert_ne!(sim.arena.bridges[0].raised, initial_raised);
    }

    #[test]
    fn test_phone_ability_tree_hidden_stockpile_and_keyboard_consumable() {
        let mut sim = GameSim::new();
        sim.start_match();
        sim.players[0].silk = 200.0;
        sim.create_or_update_pipe(0, 0, 4);

        // 1. Immediate Visual Upgrade -> GildedConduits immediately turns existing pipe gilded
        sim.apply_phone_command(PhoneCommand::UnlockAbility {
            player_id: 0,
            ability: AbilityId::GildedConduits,
        });
        assert!(sim.players[0].abilities.has(AbilityId::GildedConduits));
        assert!(sim.pipes[0].gilded);

        // 2. Hidden Stockpile -> Unlock Sky-Lantern Fireworks, charge stacks, then UNLEASH ALL!
        sim.apply_phone_command(PhoneCommand::UnlockAbility {
            player_id: 0,
            ability: AbilityId::SkyLanternFireworks,
        });
        sim.players[0].abilities.lantern_stacks = 3;
        sim.apply_phone_command(PhoneCommand::UnleashLanterns { player_id: 0 });
        assert_eq!(sim.players[0].abilities.lantern_stacks, 0);
        let lanterns = sim
            .units
            .iter()
            .filter(|u| u.kind == UnitKind::SkyLantern)
            .count();
        assert_eq!(lanterns, 6); // 3 stacks * 2 lanterns per stack

        // 3. Buy Consumable on Phone -> Throw via Keyboard!
        sim.players[0].abilities.consumables.clear();
        sim.apply_phone_command(PhoneCommand::BuyConsumable {
            player_id: 0,
            kind: ConsumableKind::WorldTremor,
        });
        assert_eq!(
            sim.players[0].abilities.consumables,
            vec![ConsumableKind::WorldTremor]
        );
        let mut inputs = [PlayerInput::default(); 4];
        inputs[0].throw_pressed = true;
        sim.step(1.0 / 60.0, &inputs);
        assert!(sim.players[0].abilities.consumables.is_empty());
        assert!(sim.screen_shake >= 15.0);
    }

    #[test]
    fn test_civic_riot_and_collapse_thresholds() {
        let mut sim = GameSim::new();
        sim.start_match();
        sim.players[0].civic.democracy = 18.0;
        let idle = [PlayerInput::default(); 4];
        sim.step(1.0 / 60.0, &idle);
        assert!(sim.players[0].civic.in_riot);
        assert!(sim.players[0].civic.riot_misfire_chance() > 0.2);

        sim.players[0].civic.stability = 0.0;
        sim.step(1.0 / 60.0, &idle);
        assert!(sim.players[0].civic.collapsed);
        assert_eq!(sim.phase, MatchPhase::GameOver);
    }

    #[test]
    fn test_greater_event_coop_resolution() {
        let mut sim = GameSim::new();
        sim.start_match();
        sim.greater_event = Some(GreaterEvent::new(GreaterEventKind::AbyssalBreach));
        let before_gci_p2 = sim.players[1].civic.good_realm;

        // Contribute 4 pylon pulses across P1 & P2
        if let Some(ev) = &mut sim.greater_event {
            ev.add_contribution(0, 2.0);
            ev.add_contribution(1, 2.0);
        }
        let idle = [PlayerInput::default(); 4];
        sim.step(1.0 / 60.0, &idle);
        assert!(sim.greater_event.is_none());
        assert!(sim.players[1].civic.good_realm > before_gci_p2 + 10.0);
    }

    #[test]
    fn test_high_tide_event_bridges_and_resolution() {
        let mut sim = GameSim::new();
        sim.start_match();
        sim.audio_queue.clear();

        // Start HighTide -> both stone bridges submerge and EventHighTide cue fires
        sim.start_greater_event(GreaterEventKind::HighTide);
        assert!(sim.arena.bridges.iter().all(|b| !b.raised));
        assert!(sim.audio_queue.contains(&AudioCue::EventHighTide));

        // Link Live pipes from Foundry 0 -> Bridge-Valve 8 (and Foundry 1 -> Bridge-Valve 9)
        sim.players[0].selected_pipe_mode = PipeMode::Live;
        sim.players[0].selected_unit = UnitKind::PulseSpark;
        sim.players[0].silk = 100.0;
        sim.create_or_update_pipe(0, 0, 8);
        sim.create_or_update_pipe(0, 0, 9);

        let before_stb = sim.players[0].civic.stability;
        let before_gci = sim.players[0].civic.good_realm;
        sim.audio_queue.clear();

        // Dispatch sends 2 Pulse-Sparks (one to each Bridge-Valve)
        sim.dispatch_from_node(0, 0);
        let idle = [PlayerInput::default(); 4];
        for _ in 0..240 {
            sim.step(1.0 / 60.0, &idle);
        }

        assert!(sim.greater_event.is_none());
        assert!(sim.arena.bridges.iter().all(|b| b.raised));
        assert!(sim.audio_queue.contains(&AudioCue::EventProgressTick));
        assert!(sim.audio_queue.contains(&AudioCue::GreaterEventWin));
        assert!(sim.players[0].civic.stability > before_stb + 10.0);
        assert!(sim.players[0].civic.good_realm > before_gci + 12.0);
    }

    #[test]
    fn test_golden_gust_speed_boost_and_completion() {
        let mut sim = GameSim::new();
        sim.start_match();
        sim.audio_queue.clear();

        // Compare single-step courier progress without vs with GoldenGust
        sim.players[0].selected_pipe_mode = PipeMode::Live;
        sim.players[0].selected_unit = UnitKind::Courier;
        sim.players[0].silk = 200.0;
        sim.create_or_update_pipe(0, 0, 4); // Foundry 0 -> BellShrine 4
        sim.dispatch_from_node(0, 0);

        let idle = [PlayerInput::default(); 4];
        sim.step(0.1, &idle);
        let normal_prog = sim.units[0].progress;

        sim.start_greater_event(GreaterEventKind::GoldenGust);
        assert!(sim.audio_queue.contains(&AudioCue::EventGoldenGust));
        sim.step(0.1, &idle);
        let gust_delta = sim.units[0].progress - normal_prog;
        assert!(
            (gust_delta / normal_prog - 1.4).abs() < 0.02,
            "Expected 1.4x courier speed during GoldenGust, got ratio {}",
            gust_delta / normal_prog
        );

        // Dispatch 5 more couriers (6 total) to complete GoldenGust
        let before_hdi = sim.players[1].civic.hdi;
        for _ in 0..5 {
            sim.dispatch_from_node(0, 0);
        }
        for _ in 0..240 {
            sim.step(1.0 / 60.0, &idle);
        }
        assert!(sim.greater_event.is_none());
        assert!(sim.audio_queue.contains(&AudioCue::GreaterEventWin));
        assert!(sim.players[1].civic.hdi >= before_hdi + 6.0);
    }

    #[test]
    fn test_belfry_omen_dem_drain_and_shrine_harmony() {
        let mut sim = GameSim::new();
        sim.start_match();
        sim.audio_queue.clear();

        sim.start_greater_event(GreaterEventKind::BelfryOmen);
        assert!(sim.audio_queue.contains(&AudioCue::EventBelfryOmen));

        let dem_before = sim.players[0].civic.democracy;
        let idle = [PlayerInput::default(); 4];
        sim.step(1.0, &idle);
        assert!(
            sim.players[0].civic.democracy < dem_before - 1.0,
            "Expected BelfryOmen to gently drain DEM"
        );

        // Send 4 units to BellShrine (node 4) to harmonize and resolve BelfryOmen
        sim.players[0].selected_pipe_mode = PipeMode::Live;
        sim.players[0].selected_unit = UnitKind::PulseSpark;
        sim.players[0].silk = 200.0;
        sim.create_or_update_pipe(0, 0, 4);
        for _ in 0..4 {
            sim.dispatch_from_node(0, 0);
        }
        let dem_mid = sim.players[1].civic.democracy;
        for _ in 0..240 {
            sim.step(1.0 / 60.0, &idle);
        }
        assert!(sim.greater_event.is_none());
        assert!(sim.audio_queue.contains(&AudioCue::EventProgressTick));
        assert!(sim.audio_queue.contains(&AudioCue::GreaterEventWin));
        assert!(sim.players[1].civic.democracy > dem_mid + 8.0);
    }

    #[test]
    fn test_edge_triggered_audio_state_alerts() {
        let mut sim = GameSim::new();
        sim.start_match();
        sim.audio_queue.clear();
        let idle = [PlayerInput::default(); 4];

        // 1. RiotStarted edge trigger (fires once, not repeatedly)
        sim.players[0].civic.democracy = 20.0;
        sim.step(1.0 / 60.0, &idle);
        assert_eq!(
            sim.audio_queue.iter().filter(|&&c| c == AudioCue::RiotStarted).count(),
            1
        );
        sim.audio_queue.clear();
        sim.step(1.0 / 60.0, &idle);
        assert_eq!(
            sim.audio_queue.iter().filter(|&&c| c == AudioCue::RiotStarted).count(),
            0
        );

        // 2. StabilityCritical edge trigger (fires once below CRITICAL_STABILITY_LINE)
        sim.players[0].civic.stability = 12.0;
        sim.step(1.0 / 60.0, &idle);
        assert_eq!(
            sim.audio_queue.iter().filter(|&&c| c == AudioCue::StabilityCritical).count(),
            1
        );
        sim.audio_queue.clear();
        sim.step(1.0 / 60.0, &idle);
        assert_eq!(
            sim.audio_queue.iter().filter(|&&c| c == AudioCue::StabilityCritical).count(),
            0
        );

        // 3. AscensionNear edge trigger on P2
        sim.players[1].civic.democracy = 82.0;
        sim.players[1].civic.hdi = 82.0;
        sim.players[1].civic.good_realm = 82.0;
        sim.players[1].civic.stability = 82.0;
        sim.step(1.0 / 60.0, &idle);
        assert_eq!(
            sim.audio_queue.iter().filter(|&&c| c == AudioCue::AscensionNear).count(),
            1
        );

        // 4. PolityCollapsed edge trigger when stability hits 0
        sim.audio_queue.clear();
        sim.players[0].civic.stability = 0.0;
        sim.step(1.0 / 60.0, &idle);
        assert_eq!(
            sim.audio_queue.iter().filter(|&&c| c == AudioCue::PolityCollapsed).count(),
            1
        );
    }
}

