use crate::sim::abilities::{AbilityId, PlayerAbilities};
use crate::sim::arena::{PLAY_MAX_X, PLAY_MAX_Y, PLAY_MIN_X, PLAY_MIN_Y};
use crate::sim::civic::{
    CivicIndexes, ObjectiveKind, PersonalObjective, ASCENSION_WIN_SCORE, CRITICAL_STABILITY_LINE,
};
use crate::sim::ecs::{issue_rally_order, spawn_harvester, spawn_march_npc};
use crate::sim::pipes::{PipeMode, UnitKind};
use crate::sim::{AudioCue, GameSim};
use rand::Rng;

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
    pub link_pressed: bool,       // Space / Enter: Link Temporal Pipe (on node) OR Rally NPC Swarm (in open arena)
    pub dispatch_pressed: bool,   // R / F: Dispatch NPC along Temporal Pipe OR spawn & march squad
    pub cycle_pipe_pressed: bool, // Q: Cycle pipe mode (+0/+1/+2/Loop)
    pub cycle_unit_pressed: bool, // E: Cycle NPC role (Harvester/Courier/Golem/Pulse)
    pub throw_pressed: bool,      // C / Shift: Throw consumable at Command Cursor!
}

impl PlayerInput {
    pub fn clear_edges(&mut self) {
        self.link_pressed = false;
        self.dispatch_pressed = false;
        self.cycle_pipe_pressed = false;
        self.cycle_unit_pressed = false;
        self.throw_pressed = false;
    }
}

#[derive(Debug, Clone)]
pub struct Player {
    pub id: usize,
    pub active: bool,
    pub phone_connected: bool,
    /// Tactical Command Cursor / Banner coordinates (glides freely over the arena!)
    pub x: f32,
    pub y: f32,
    pub rally_pulse: f32,
    pub stun_timer: f32,
    pub silk: f32,
    pub harvester_spawn_timer: f32,
    pub npc_count: usize,
    pub harvester_count: usize,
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
            active: id < 2,
            phone_connected: false,
            x,
            y,
            rally_pulse: 0.0,
            stun_timer: 0.0,
            silk: 45.0,
            harvester_spawn_timer: 2.0,
            npc_count: 0,
            harvester_count: 0,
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

    pub fn harvester_cap(&self) -> usize {
        let mut cap = 6usize;
        if self.abilities.has(AbilityId::ClandestineExtraction) {
            cap += 4;
        }
        if self.abilities.has(AbilityId::TwinWeaveLoom) {
            cap += 2;
        }
        cap + (self.civic.hdi as usize / 30)
    }

    pub fn harvester_carry_capacity(&self) -> f32 {
        let mut cap = 10.0;
        if self.abilities.has(AbilityId::ClandestineExtraction) {
            cap *= 1.45;
        }
        if self.civic.hdi < 25.0 {
            cap *= 0.7;
        }
        cap
    }

    /// NPC speed multiplier: starts calm (1.0x on Day 1) and grows with Days passed + Ability unlocks!
    pub fn npc_speed_mult(&self, day: u64) -> f32 {
        let day_growth = ((day.saturating_sub(1)) as f32 * 0.08).min(0.48);
        let mut mult = 1.0 + day_growth;
        if self.abilities.has(AbilityId::SwiftStriders) {
            mult += 0.45;
        }
        if self.abilities.has(AbilityId::GildedConduits) {
            mult += 0.15;
        }
        mult
    }
}

impl GameSim {
    pub(crate) fn update_player(&mut self, i: usize, dt: f32, inp: PlayerInput) {
        let cap = self.players[i].harvester_cap();
        let carry_cap = self.players[i].harvester_carry_capacity();
        let cur_harvesters = self.players[i].harvester_count;

        let p = &mut self.players[i];

        // Tiny emergency trickle (0.4/s); primary Silk acquisition is performed automatically by ECS Harvesters!
        p.silk = (p.silk + 0.4 * dt).min(300.0);

        // Automatic Foundry Harvester replenishment up to harvester_cap
        if cur_harvesters < cap {
            p.harvester_spawn_timer -= dt;
            if p.harvester_spawn_timer <= 0.0 {
                p.harvester_spawn_timer = 5.5;
                spawn_harvester(&mut self.ecs, &self.arena, i, carry_cap, &mut self.rng);
            }
        }

        if p.abilities.has(AbilityId::CivicLanterns) {
            p.civic.democracy += 0.55 * dt;
            p.civic.hdi += 0.35 * dt;
        }

        p.abilities.update_hidden_charges(dt);
        p.civic.clamp_and_update(dt);
        p.riot_flash = (p.riot_flash - dt * 2.0).max(0.0);
        p.rally_pulse = (p.rally_pulse - dt * 2.2).max(0.0);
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
        if in_riot && self.rng.random_bool(0.14) {
            self.spawn_burst(px, py - 12.0, [202, 88, 21], 2, 75.0);
        }

        // Swift Tactical Command Cursor movement (glides unobstructed across the entire arena!)
        if !stunned && (inp.move_x.abs() > 0.01 || inp.move_y.abs() > 0.01) {
            let speed = 460.0;
            let len = inp.move_x.hypot(inp.move_y).max(1.0);
            self.players[i].x =
                (px + (inp.move_x / len) * speed * dt).clamp(PLAY_MIN_X, PLAY_MAX_X);
            self.players[i].y =
                (py + (inp.move_y / len) * speed * dt).clamp(PLAY_MIN_Y, PLAY_MAX_Y);
        }

        if stunned {
            return;
        }

        if inp.cycle_pipe_pressed {
            self.players[i].selected_pipe_mode = self.players[i].selected_pipe_mode.next();
        }
        if inp.cycle_unit_pressed {
            self.players[i].selected_unit = self.players[i].selected_unit.next_dispatchable();
        }

        let misfire_chance = self.players[i].civic.riot_misfire_chance();

        // Action 1 (Space/Enter): Link Temporal Pipe when on a node, OR Rally nearby NPC swarm!
        if inp.link_pressed {
            let (cx, cy) = (self.players[i].x, self.players[i].y);
            if let Some(node_id) = self.arena.nearest_node(cx, cy, 78.0) {
                if let Some(from_id) = self.players[i].linking_from {
                    if from_id == node_id {
                        self.players[i].linking_from = None;
                    } else if !self.try_riot_misfire(i, misfire_chance, "RIOT: PIPE MISWIRED!") {
                        self.create_or_update_pipe(i, from_id, node_id);
                        self.players[i].linking_from = None;
                    } else {
                        self.players[i].linking_from = None;
                    }
                } else {
                    self.players[i].linking_from = Some(node_id);
                    self.arena.nodes[node_id].pulse_glow = 1.0;
                }
            } else if self.players[i].linking_from.is_some() {
                self.players[i].linking_from = None;
            } else if !self.try_riot_misfire(i, misfire_chance, "RIOT: SQUAD REFUSED ORDER!") {
                let ordered = issue_rally_order(&mut self.ecs, i, cx, cy, 340.0, 10);
                self.players[i].rally_pulse = 1.0;
                if ordered > 0 {
                    self.spawn_burst(cx, cy, PLAYER_COLORS[i], 14, 110.0);
                    self.add_float_text(
                        cx,
                        cy - 28.0,
                        format!("RALLY x{}", ordered),
                        PLAYER_COLORS[i],
                    );
                    self.audio_queue.push(AudioCue::UnitDispatched);
                }
            }
        }

        // Action 2 (R/F): Dispatch NPC into Temporal Pipes (if on node with pipes) OR direct-spawn squad!
        if inp.dispatch_pressed {
            let (cx, cy) = (self.players[i].x, self.players[i].y);
            if !self.try_riot_misfire(i, misfire_chance, "RIOT: DEPLOYMENT STALLED!") {
                if let Some(node_id) = self.arena.nearest_node(cx, cy, 85.0) {
                    let has_outgoing = self
                        .pipes
                        .iter()
                        .any(|p| p.owner == i && p.from_node == node_id);
                    if has_outgoing {
                        self.dispatch_from_node(i, node_id);
                    } else {
                        self.direct_spawn_npc(i, cx, cy);
                    }
                } else {
                    self.direct_spawn_npc(i, cx, cy);
                }
            }
        }

        // Action 3 (C/Shift): Throw Phone-Forged Consumable right at Command Cursor!
        if inp.throw_pressed && !self.players[i].abilities.consumables.is_empty() {
            if !self.try_riot_misfire(i, misfire_chance, "RIOT: CONSUMABLE BACKFIRE!") {
                let kind = self.players[i].abilities.consumables.remove(0);
                self.execute_consumable(i, kind);
            }
        }
    }

    fn try_riot_misfire(&mut self, player_id: usize, chance: f32, label: &str) -> bool {
        if chance > 0.0 && self.rng.random::<f32>() < chance {
            self.trigger_riot_misfire(player_id, label);
            true
        } else {
            false
        }
    }

    fn direct_spawn_npc(&mut self, owner: usize, target_x: f32, target_y: f32) {
        let unit_kind = self.players[owner].selected_unit;
        let cost = unit_kind.cost();
        if self.players[owner].silk < cost {
            self.add_float_text(target_x, target_y - 28.0, "NEED SILK", [220, 140, 140]);
            return;
        }
        self.players[owner].silk -= cost;
        let home = &self.arena.nodes[owner.min(3)];
        let (hx, hy) = (home.x, home.y);

        if unit_kind == UnitKind::Harvester {
            let cap = self.players[owner].harvester_carry_capacity();
            spawn_harvester(&mut self.ecs, &self.arena, owner, cap, &mut self.rng);
            self.add_float_text(hx, hy - 30.0, "+HARVESTER", PLAYER_COLORS[owner]);
        } else {
            spawn_march_npc(&mut self.ecs, owner, unit_kind, hx, hy, target_x, target_y);
            if unit_kind == UnitKind::IronGolem {
                self.advance_objective(owner, ObjectiveKind::SpawnGolems);
            }
            self.add_float_text(
                target_x,
                target_y - 28.0,
                format!("MARCH {}", unit_kind.label()),
                PLAYER_COLORS[owner],
            );
        }
        self.spawn_burst(hx, hy, PLAYER_COLORS[owner], 10, 95.0);
        self.audio_queue.push(AudioCue::UnitDispatched);
    }

    fn trigger_riot_misfire(&mut self, player_id: usize, label: &str) {
        let (px, py) = (self.players[player_id].x, self.players[player_id].y);
        self.players[player_id].riot_flash = 1.0;
        self.spawn_burst(px, py, [255, 50, 65], 26, 180.0);
        self.add_float_text(px, py - 38.0, label, [255, 80, 90]);
        self.audio_queue.push(AudioCue::RiotMisfire);
        self.vfx.add_shake(6.0);

        match self.rng.random_range(0..3) {
            0 => {
                if self.rng.random_bool(0.5) {
                    let b = self.rng.random_range(0..self.arena.bridges.len());
                    self.arena.bridges[b].raised = !self.arena.bridges[b].raised;
                } else {
                    let g = self.rng.random_range(0..self.arena.gates.len());
                    self.arena.gates[g].open = !self.arena.gates[g].open;
                }
            }
            1 => {
                if let Some(pipe) = self.pipes.iter_mut().find(|p| p.owner == player_id) {
                    std::mem::swap(&mut pipe.from_node, &mut pipe.to_node);
                }
            }
            _ => {
                self.players[player_id].civic.stability -= 3.5;
            }
        }
    }

    pub(crate) fn advance_objective(&mut self, player_id: usize, kind: ObjectiveKind) {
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
            let next_id = obj.id + 4;
            p.objective = PersonalObjective::random(next_id, &mut self.rng);

            self.spawn_burst(px, py, [255, 235, 130], 24, 160.0);
            self.audio_queue.push(AudioCue::ObjectiveComplete);
        }
    }
}
