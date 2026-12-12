pub mod abilities;
pub mod arena;
pub mod civic;
pub mod consumables;
pub mod ecs;
pub mod events;
pub mod pipes;
pub mod player;
pub mod vfx;

#[cfg(test)]
mod tests;

pub use player::{Player, PlayerInput, PLAYER_COLORS, PLAYER_NAMES};
pub use vfx::VfxState;

use abilities::{all_abilities, all_consumables, AbilityId, ConsumableKind, PlayerAbilities};
use arena::{Arena, NodeKind};
use civic::{CivicIndexes, ObjectiveKind, PersonalObjective, ASCENSION_WIN_SCORE};
use ecs::{
    count_npcs_by_owner, damage_enemy_npcs_in_radius, snapshot_render_npcs_into, spawn_harvester,
    step_ecs_world, EcsEvent, Faction, RenderNpc,
};
use events::{GreaterEvent, GreaterEventKind};
use hecs::World;
use pipes::{EpochWheel, TemporalCocoon, TemporalPipe, UnitKind};
use rand::rngs::StdRng;
use rand::SeedableRng;
use serde::{Deserialize, Serialize};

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
    CivicReform { player_id: usize },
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchPhase {
    Lobby,
    Playing,
    GameOver,
}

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
    /// Archetype-based hecs ECS World managing all autonomous & commanded NPCs!
    pub ecs: World,
    pub greater_event: Option<GreaterEvent>,
    pub next_event_timer: f32,
    pub event_cycle_idx: usize,
    pub vfx: VfxState,
    pub audio_queue: Vec<AudioCue>,
    pub(crate) rng: StdRng,
    seed: Option<u64>,
    next_id: u32,
}

impl GameSim {
    pub fn new() -> Self {
        Self::with_rng(StdRng::from_os_rng(), None)
    }

    pub fn new_seeded(seed: u64) -> Self {
        Self::with_rng(StdRng::seed_from_u64(seed), Some(seed))
    }

    fn with_rng(mut rng: StdRng, seed: Option<u64>) -> Self {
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
            max_match_time: 720.0,
            winner: None,
            win_reason: String::new(),
            arena,
            epoch: EpochWheel::default(),
            players,
            pipes: Vec::new(),
            cocoons: Vec::new(),
            ecs: World::new(),
            greater_event: None,
            next_event_timer: 65.0,
            event_cycle_idx: 0,
            vfx: VfxState::default(),
            audio_queue: Vec::new(),
            rng,
            seed,
            next_id: 1,
        }
    }

    pub fn start_match(&mut self) {
        let active_flags: Vec<bool> = self.players.iter().map(|p| p.active).collect();
        let phone_flags: Vec<bool> = self.players.iter().map(|p| p.phone_connected).collect();
        *self = match self.seed {
            Some(s) => Self::new_seeded(s),
            None => Self::new(),
        };
        for i in 0..4 {
            self.players[i].active = active_flags[i];
            self.players[i].phone_connected = phone_flags[i];
        }
        if self.players.iter().filter(|p| p.active).count() < 2 {
            self.players[0].active = true;
            self.players[1].active = true;
        }
        for i in 0..4 {
            if self.players[i].active {
                self.players[i]
                    .abilities
                    .consumables
                    .push(ConsumableKind::FireworkSalvo);
                let cap = self.players[i].harvester_carry_capacity();
                for _ in 0..4 {
                    spawn_harvester(&mut self.ecs, &self.arena, i, cap, &mut self.rng);
                }
            }
        }
        self.refresh_npc_counts();
        self.phase = MatchPhase::Playing;
        self.audio_queue.push(AudioCue::EpochBell(0));
    }

    #[cfg(test)]
    pub fn render_npcs(&self) -> Vec<RenderNpc> {
        let mut out = Vec::new();
        self.fill_render_npcs(&mut out);
        out
    }

    pub fn fill_render_npcs(&self, out: &mut Vec<RenderNpc>) {
        snapshot_render_npcs_into(&self.ecs, out);
    }

    fn refresh_npc_counts(&mut self) {
        let (total, harvesters) = count_npcs_by_owner(&self.ecs);
        for i in 0..4 {
            self.players[i].npc_count = total[i];
            self.players[i].harvester_count = harvesters[i];
        }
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

    pub(crate) fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn spawn_burst(&mut self, x: f32, y: f32, color: [u8; 3], count: usize, speed: f32) {
        self.vfx
            .spawn_burst(x, y, color, count, speed, &mut self.rng);
    }

    pub fn add_float_text(&mut self, x: f32, y: f32, text: impl Into<String>, color: [u8; 3]) {
        self.vfx.add_float_text(x, y, text, color);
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
        self.vfx.step(dt);

        if self.phase != MatchPhase::Playing {
            return;
        }

        self.match_time += dt;
        self.arena.update(dt);

        self.epoch.speed_scale = match &self.greater_event {
            Some(ev) if ev.kind == GreaterEventKind::PendulumStall => 0.35,
            _ => 1.0,
        };

        let new_beat = self.epoch.update(dt);
        if new_beat {
            self.on_epoch_beat();
        }

        for pipe in &mut self.pipes {
            pipe.haste_timer = (pipe.haste_timer - dt).max(0.0);
        }

        for i in 0..4 {
            if !self.players[i].active || self.players[i].civic.collapsed {
                continue;
            }
            self.update_player(i, dt, inputs[i]);
        }

        let in_riot = [
            self.players[0].civic.in_riot,
            self.players[1].civic.in_riot,
            self.players[2].civic.in_riot,
            self.players[3].civic.in_riot,
        ];
        let warden_pos = self.greater_event.as_ref().and_then(|ev| {
            if ev.kind == GreaterEventKind::GildedWarden {
                Some((ev.warden_x, ev.warden_y))
            } else {
                None
            }
        });
        let golden_gust = matches!(
            &self.greater_event,
            Some(ev) if ev.kind == GreaterEventKind::GoldenGust
        );
        let day = self.epoch.day_number();
        let gust_mult = if golden_gust { 1.4 } else { 1.0 };
        let speed_mults = [
            self.players[0].npc_speed_mult(day) * gust_mult,
            self.players[1].npc_speed_mult(day) * gust_mult,
            self.players[2].npc_speed_mult(day) * gust_mult,
            self.players[3].npc_speed_mult(day) * gust_mult,
        ];
        let ecs_events = step_ecs_world(
            &mut self.ecs,
            &self.arena,
            dt,
            in_riot,
            speed_mults,
            warden_pos,
            &mut self.rng,
        );
        for ev in ecs_events {
            self.handle_ecs_event(ev);
        }
        self.refresh_npc_counts();

        self.update_greater_events(dt);
        self.check_match_end();
    }

    fn handle_ecs_event(&mut self, ev: EcsEvent) {
        match ev {
            EcsEvent::SilkDelivered { owner, amount, x, y } => {
                if owner < 4 && !self.players[owner].civic.collapsed {
                    self.players[owner].silk = (self.players[owner].silk + amount).min(300.0);
                    self.players[owner].civic.hdi = (self.players[owner].civic.hdi + 0.35).min(100.0);
                    self.spawn_burst(x, y, [255, 224, 125], 6, 55.0);
                }
            }
            EcsEvent::ResourceHarvested {
                resource_id,
                kind,
                amount,
                x,
                y,
            } => {
                if let Some(spot) = self.arena.resources.get_mut(resource_id) {
                    spot.amount = (spot.amount - amount).max(0.0);
                }
                let col = match kind {
                    arena::ResourceKind::Tree => [118, 206, 134],
                    arena::ResourceKind::Stone => [186, 182, 198],
                };
                self.spawn_burst(x, y - 8.0, col, 7, 48.0);
            }
            EcsEvent::PipeArrived { owner, role, to_node } => {
                self.on_pipe_npc_arrived(owner, role, to_node);
            }
            EcsEvent::LanternDetonated { owner, x, y } => {
                self.spawn_burst(x, y, [255, 195, 75], 28, 220.0);
                self.spawn_burst(x, y, [255, 85, 110], 18, 170.0);
                self.vfx.add_shake(6.0);
                self.audio_queue.push(AudioCue::FireworkBurst);
                damage_enemy_npcs_in_radius(
                    &mut self.ecs,
                    Faction::Player(owner),
                    x,
                    y,
                    165.0,
                    45.0,
                );
                for p in &mut self.players {
                    if p.active && p.id != owner && !p.civic.collapsed {
                        let home = &self.arena.nodes[p.id];
                        if (home.x - x).hypot(home.y - y) < 190.0 {
                            let dmg = if p.abilities.has(AbilityId::IronBastion) {
                                3.5
                            } else {
                                6.0
                            };
                            p.civic.stability -= dmg;
                        }
                    }
                }
                if let Some(ev) = &mut self.greater_event {
                    if ev.kind == GreaterEventKind::GildedWarden
                        && (ev.warden_x - x).hypot(ev.warden_y - y) < 190.0
                    {
                        ev.add_contribution(owner, 14.0);
                    }
                }
            }
            EcsEvent::WardenHit { owner, damage, x, y } => {
                if let Some(ev) = &mut self.greater_event {
                    if ev.kind == GreaterEventKind::GildedWarden {
                        ev.add_contribution(owner, damage);
                        self.spawn_burst(x, y, [255, 190, 95], 2, 70.0);
                    }
                }
            }
            EcsEvent::NodeClaimed { owner, node_id, role } => {
                self.arena.nodes[node_id].owner = Some(owner);
                self.arena.nodes[node_id].pulse_glow = 1.0;
                if role == UnitKind::IronGolem {
                    self.players[owner].civic.stability += 1.5;
                    self.players[owner].civic.hdi += 1.5;
                }
            }
            EcsEvent::RiotSpark { x, y } => {
                self.spawn_burst(x, y - 10.0, [255, 65, 75], 2, 65.0);
            }
        }
    }

    fn on_pipe_npc_arrived(&mut self, owner: usize, role: UnitKind, node_id: usize) {
        let node_kind = self.arena.nodes[node_id].kind;
        let linked_mech = self.arena.nodes[node_id].linked_mechanism;
        let (nx, ny) = (self.arena.nodes[node_id].x, self.arena.nodes[node_id].y);
        self.arena.nodes[node_id].pulse_glow = 1.0;

        let mut event_ticked = false;

        match role {
            UnitKind::Courier => {
                self.players[owner].silk += 10.0;
                if matches!(node_kind, NodeKind::BellShrine | NodeKind::CentralLoom) {
                    self.arena.nodes[node_id].owner = Some(owner);
                    self.players[owner].civic.hdi += 3.2;
                    self.players[owner].civic.democracy += 1.5;
                    self.advance_objective(owner, ObjectiveKind::DeliverCouriers);
                }
                if let Some(ev) = &mut self.greater_event {
                    match ev.kind {
                        GreaterEventKind::PendulumStall if node_kind == NodeKind::CentralLoom => {
                            ev.add_contribution(owner, 1.0);
                            event_ticked = true;
                        }
                        GreaterEventKind::GoldenGust => {
                            ev.add_contribution(owner, 1.0);
                            event_ticked = true;
                        }
                        GreaterEventKind::BelfryOmen if node_kind == NodeKind::BellShrine => {
                            ev.add_contribution(owner, 1.0);
                            event_ticked = true;
                        }
                        _ => {}
                    }
                }
                self.spawn_burst(nx, ny, PLAYER_COLORS[owner], 10, 95.0);
            }
            UnitKind::IronGolem => {
                self.arena.nodes[node_id].owner = Some(owner);
                self.players[owner].civic.stability += 2.5;
                self.players[owner].civic.hdi += 2.0;
                if let Some(ev) = &mut self.greater_event {
                    match ev.kind {
                        GreaterEventKind::PendulumStall if node_kind == NodeKind::CentralLoom => {
                            ev.add_contribution(owner, 2.0);
                            event_ticked = true;
                        }
                        GreaterEventKind::GildedWarden => {
                            ev.add_contribution(owner, 15.0);
                            event_ticked = true;
                        }
                        GreaterEventKind::BelfryOmen if node_kind == NodeKind::BellShrine => {
                            ev.add_contribution(owner, 1.0);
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
                            self.advance_objective(owner, ObjectiveKind::ToggleMechanisms);
                        }
                        if let Some(ev) = &mut self.greater_event {
                            if ev.kind == GreaterEventKind::HighTide {
                                ev.add_contribution(owner, 1.0);
                                event_ticked = true;
                            }
                        }
                    }
                    NodeKind::GateLock => {
                        if let Some(g_idx) = linked_mech {
                            self.arena.gates[g_idx].open = !self.arena.gates[g_idx].open;
                            self.audio_queue.push(AudioCue::MechanismShift);
                            self.advance_objective(owner, ObjectiveKind::ToggleMechanisms);
                        }
                    }
                    NodeKind::AnchorPylon => {
                        self.arena.nodes[node_id].last_pulsed_beat = Some(self.epoch.beat_index);
                        if let Some(ev) = &mut self.greater_event {
                            if ev.kind == GreaterEventKind::AbyssalBreach {
                                ev.add_contribution(owner, 1.0);
                                event_ticked = true;
                            }
                        }
                    }
                    NodeKind::CentralLoom => {
                        if let Some(ev) = &mut self.greater_event {
                            if ev.kind == GreaterEventKind::PendulumStall {
                                ev.add_contribution(owner, 1.0);
                                event_ticked = true;
                            } else if ev.kind == GreaterEventKind::GildedWarden {
                                ev.add_contribution(owner, 10.0);
                                event_ticked = true;
                            }
                        }
                    }
                    NodeKind::BellShrine => {
                        self.players[owner].civic.good_realm += 1.2;
                        if let Some(ev) = &mut self.greater_event {
                            if ev.kind == GreaterEventKind::BelfryOmen {
                                ev.add_contribution(owner, 1.0);
                                event_ticked = true;
                            }
                        }
                    }
                    _ => {
                        self.players[owner].civic.good_realm += 1.2;
                    }
                }
                self.spawn_burst(nx, ny, [130, 230, 255], 16, 130.0);
            }
            UnitKind::Harvester | UnitKind::SkyLantern => {}
        }

        if event_ticked {
            self.audio_queue.push(AudioCue::EventProgressTick);
        }
    }

    fn check_match_end(&mut self) {
        let active: Vec<&Player> = self.players.iter().filter(|p| p.active).collect();
        let survivors: Vec<&Player> = active.iter().copied().filter(|p| !p.civic.collapsed).collect();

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

        if active.len() >= 2 && survivors.len() <= 1 {
            self.winner = survivors.first().map(|p| p.id);
            self.win_reason = match self.winner {
                Some(w) => format!("{} SURVIVED AS RIVAL POLITIES COLLAPSED!", PLAYER_NAMES[w]),
                None => "ALL POLITIES COLLAPSED INTO THE ABYSS!".into(),
            };
            self.phase = MatchPhase::GameOver;
            return;
        }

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
