use crate::sim::abilities::{
    all_abilities, all_consumables, AbilityId, AbilityVisibility, ConsumableKind,
};
use crate::sim::civic::ObjectiveKind;
use crate::sim::ecs::{damage_enemy_npcs_in_radius, spawn_sky_lantern, Faction};
use crate::sim::events::GreaterEventKind;
use crate::sim::{AudioCue, GameSim, MatchPhase, PhoneCommand};
use rand::Rng;

impl GameSim {
    pub fn apply_phone_command(&mut self, cmd: PhoneCommand) {
        if self.phase != MatchPhase::Playing {
            return;
        }
        match cmd {
            PhoneCommand::UnlockAbility { player_id, ability } => {
                if !self.is_player_operable(player_id) {
                    return;
                }
                let catalog = all_abilities();
                let Some(def) = catalog.into_iter().find(|a| a.id == ability) else {
                    return;
                };
                if !self.players[player_id]
                    .abilities
                    .can_unlock(&def, self.players[player_id].silk)
                {
                    return;
                }
                self.players[player_id].silk -= def.cost;
                self.players[player_id].abilities.unlocked.push(ability);
                self.players[player_id].civic.democracy += def.dem_delta;
                self.players[player_id].civic.hdi += def.hdi_delta;
                self.players[player_id].civic.good_realm += def.gci_delta;

                if ability == AbilityId::GildedConduits {
                    for pipe in &mut self.pipes {
                        if pipe.owner == player_id {
                            pipe.gilded = true;
                        }
                    }
                }
                if def.visibility == AbilityVisibility::VisualImmediate {
                    let (px, py) = (self.players[player_id].x, self.players[player_id].y);
                    self.spawn_burst(px, py, [255, 220, 120], 24, 150.0);
                    self.audio_queue.push(AudioCue::AbilityUnlocked);
                }
            }
            PhoneCommand::BuyConsumable { player_id, kind } => {
                if !self.is_player_operable(player_id) {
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
                self.unleash_lanterns(player_id);
            }
            PhoneCommand::UnleashStarfall { player_id } => {
                self.unleash_starfall(player_id);
            }
            PhoneCommand::CivicReform { player_id } => {
                if !self.is_player_operable(player_id) || self.players[player_id].silk < 20.0 {
                    return;
                }
                self.players[player_id].silk -= 20.0;
                self.players[player_id].civic.democracy += 14.0;
                self.players[player_id].civic.good_realm += 6.0;
                let (px, py) = (self.players[player_id].x, self.players[player_id].y);
                self.spawn_burst(px, py, [120, 240, 185], 20, 120.0);
                self.audio_queue.push(AudioCue::AbilityUnlocked);
            }
            PhoneCommand::KeyState { .. } | PhoneCommand::KeyAction { .. } => {}
        }
    }

    fn is_player_operable(&self, player_id: usize) -> bool {
        player_id < 4 && self.players[player_id].active && !self.players[player_id].civic.collapsed
    }

    fn unleash_lanterns(&mut self, player_id: usize) {
        if !self.is_player_operable(player_id) {
            return;
        }
        let stacks = self.players[player_id].abilities.lantern_stacks;
        if stacks == 0 {
            return;
        }
        self.players[player_id].abilities.lantern_stacks = 0;
        let home = &self.arena.nodes[player_id];
        let (hx, hy) = (home.x, home.y);
        let count = stacks * 2;
        for _ in 0..count {
            let (tx, ty) = if let Some(ev) = &self.greater_event {
                if ev.kind == GreaterEventKind::GildedWarden {
                    (ev.warden_x, ev.warden_y)
                } else {
                    let target_node = self.rng.random_range(0..self.arena.nodes.len());
                    (
                        self.arena.nodes[target_node].x,
                        self.arena.nodes[target_node].y,
                    )
                }
            } else {
                let rivals: Vec<(f32, f32)> = self
                    .players
                    .iter()
                    .filter(|p| p.active && p.id != player_id && !p.civic.collapsed)
                    .map(|p| (self.arena.nodes[p.id].x, self.arena.nodes[p.id].y))
                    .collect();
                if !rivals.is_empty() && self.rng.random_bool(0.65) {
                    rivals[self.rng.random_range(0..rivals.len())]
                } else {
                    let n = self.rng.random_range(4..12);
                    (self.arena.nodes[n].x, self.arena.nodes[n].y)
                }
            };
            let sx = hx + self.rng.random_range(-28.0..28.0);
            let sy = hy + self.rng.random_range(-28.0..28.0);
            let ex = tx + self.rng.random_range(-40.0..40.0);
            let ey = ty + self.rng.random_range(-40.0..40.0);
            spawn_sky_lantern(&mut self.ecs, player_id, sx, sy, ex, ey);
        }
        self.players[player_id].civic.good_realm -= stacks as f32 * 2.5;
        self.spawn_burst(hx, hy, [255, 165, 70], 35, 220.0);
        self.audio_queue.push(AudioCue::FireworkBurst);
    }

    fn unleash_starfall(&mut self, player_id: usize) {
        if !self.is_player_operable(player_id) {
            return;
        }
        let stacks = self.players[player_id].abilities.starfall_stacks;
        if stacks == 0 {
            return;
        }
        self.players[player_id].abilities.starfall_stacks = 0;
        let (px, py) = (self.players[player_id].x, self.players[player_id].y);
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
        self.vfx.add_shake(10.0);
        self.spawn_burst(px, py, [150, 225, 255], 45, 280.0);
        self.audio_queue.push(AudioCue::FireworkBurst);
    }

    pub(crate) fn execute_consumable(&mut self, owner: usize, kind: ConsumableKind) {
        let (px, py) = (self.players[owner].x, self.players[owner].y);
        self.advance_objective(owner, ObjectiveKind::TriggerConsumable);

        match kind {
            ConsumableKind::IronRain => {
                self.players[owner].civic.good_realm -= 7.0;
                self.players[owner].civic.democracy -= 4.0;
                self.vfx.add_shake(12.0);
                self.spawn_burst(px, py, [255, 115, 65], 45, 290.0);
                let killed = damage_enemy_npcs_in_radius(
                    &mut self.ecs,
                    Faction::Player(owner),
                    px,
                    py,
                    240.0,
                    55.0,
                );
                self.add_float_text(
                    px,
                    py - 40.0,
                    if killed > 0 {
                        format!("IRON RAIN! (-{} NPC)", killed)
                    } else {
                        "EXPLOSIVE IRON RAIN!".into()
                    },
                    [255, 130, 75],
                );
                self.audio_queue.push(AudioCue::IronRain);

                for p in &mut self.players {
                    if p.active && p.id != owner && !p.civic.collapsed {
                        let home = &self.arena.nodes[p.id];
                        if (home.x - px).hypot(home.y - py) < 280.0 {
                            let dmg = if p.abilities.has(AbilityId::IronBastion) {
                                6.0
                            } else {
                                10.0
                            };
                            p.civic.stability -= dmg;
                        }
                    }
                }
                if let Some(ev) = &mut self.greater_event {
                    if ev.kind == GreaterEventKind::GildedWarden
                        && (ev.warden_x - px).hypot(ev.warden_y - py) < 340.0
                    {
                        ev.add_contribution(owner, 26.0);
                    }
                }
            }
            ConsumableKind::WorldTremor => {
                self.players[owner].civic.good_realm -= 5.0;
                self.players[owner].civic.democracy -= 2.0;
                self.vfx.add_shake(18.0);
                self.spawn_burst(px, py, [215, 175, 110], 50, 320.0);
                damage_enemy_npcs_in_radius(
                    &mut self.ecs,
                    Faction::Player(owner),
                    px,
                    py,
                    320.0,
                    30.0,
                );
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
                        let dmg = if p.abilities.has(AbilityId::IronBastion) {
                            3.5
                        } else {
                            6.5
                        };
                        p.civic.stability -= dmg;
                    }
                }
            }
            ConsumableKind::FireworkSalvo => {
                self.players[owner].civic.democracy += 6.0;
                self.players[owner].civic.good_realm -= 2.0;
                self.vfx.add_shake(9.0);
                self.spawn_burst(px, py, [255, 225, 95], 40, 260.0);
                self.spawn_burst(px, py, [255, 95, 130], 25, 210.0);
                damage_enemy_npcs_in_radius(
                    &mut self.ecs,
                    Faction::Player(owner),
                    px,
                    py,
                    200.0,
                    35.0,
                );
                self.add_float_text(px, py - 40.0, "GILDED FIREWORKS!", [255, 230, 115]);
                self.audio_queue.push(AudioCue::FireworkBurst);

                if let Some(ev) = &mut self.greater_event {
                    if ev.kind == GreaterEventKind::GildedWarden {
                        ev.add_contribution(owner, 18.0);
                    }
                }
            }
            ConsumableKind::EpochSlip => {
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
}
