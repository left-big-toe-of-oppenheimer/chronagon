use crate::sim::arena::{
    Arena, NodeKind, ResourceKind, PLAY_MAX_X, PLAY_MAX_Y, PLAY_MIN_X, PLAY_MIN_Y,
};
use crate::sim::pipes::UnitKind;
use hecs::{Entity, World};
use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcRole {
    Harvester,
    Courier,
    IronGolem,
    PulseSpark,
    SkyLantern,
}

impl NpcRole {
    pub fn from_unit_kind(k: UnitKind) -> Self {
        match k {
            UnitKind::Harvester => NpcRole::Harvester,
            UnitKind::Courier => NpcRole::Courier,
            UnitKind::IronGolem => NpcRole::IronGolem,
            UnitKind::PulseSpark => NpcRole::PulseSpark,
            UnitKind::SkyLantern => NpcRole::SkyLantern,
        }
    }

    pub fn to_unit_kind(self) -> UnitKind {
        match self {
            NpcRole::Harvester => UnitKind::Harvester,
            NpcRole::Courier => UnitKind::Courier,
            NpcRole::IronGolem => UnitKind::IronGolem,
            NpcRole::PulseSpark => UnitKind::PulseSpark,
            NpcRole::SkyLantern => UnitKind::SkyLantern,
        }
    }

    pub fn base_move_speed(self) -> f32 {
        match self {
            NpcRole::Harvester => 58.0,
            NpcRole::Courier => 95.0,
            NpcRole::IronGolem => 55.0,
            NpcRole::PulseSpark => 165.0,
            NpcRole::SkyLantern => 120.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Pos {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Vel {
    pub vx: f32,
    pub vy: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Owner(pub usize);

#[derive(Debug, Clone, Copy)]
pub struct Role(pub NpcRole);

#[derive(Debug, Clone, Copy)]
pub struct Carry {
    pub silk: f32,
    pub capacity: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Health {
    pub hp: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Anim {
    pub phase: f32,
}

#[derive(Debug, Clone, Copy)]
pub enum Task {
    /// Autonomous resource gathering loop between nearby Trees/Stone and home foundry
    AutoHarvest {
        home_foundry: usize,
        target_resource: usize,
        returning: bool,
        gather_timer: f32,
    },
    /// Keyboard-issued rally/march command to an arena coordinate
    MarchTo {
        tx: f32,
        ty: f32,
        hold_timer: f32,
        return_home: Option<usize>,
    },
    /// Travelling along a Temporal Pipe
    PipeTransit {
        from_node: usize,
        to_node: usize,
        progress: f32,
        speed_mult: f32,
    },
    /// Free-flying Sky-Lantern Firework
    LanternFlight {
        tx: f32,
        ty: f32,
    },
    /// Striking / rioting NPC when DEM < 25
    RiotStrike {
        timer: f32,
        wander_angle: f32,
        home_foundry: usize,
    },
}

/// Events emitted by ECS systems back to GameSim
#[derive(Debug, Clone)]
pub enum EcsEvent {
    SilkDelivered {
        owner: usize,
        amount: f32,
        x: f32,
        y: f32,
    },
    ResourceHarvested {
        resource_id: usize,
        kind: ResourceKind,
        amount: f32,
        x: f32,
        y: f32,
    },
    PipeArrived {
        owner: usize,
        role: NpcRole,
        to_node: usize,
    },
    LanternDetonated {
        owner: usize,
        x: f32,
        y: f32,
    },
    WardenHit {
        owner: usize,
        damage: f32,
        x: f32,
        y: f32,
    },
    NodeClaimed {
        owner: usize,
        node_id: usize,
        role: NpcRole,
    },
    RiotSpark {
        x: f32,
        y: f32,
    },
}

/// Lightweight render snapshot extracted from hecs::World
#[derive(Debug, Clone, Copy)]
pub struct RenderNpc {
    pub x: f32,
    pub y: f32,
    pub owner: usize,
    pub role: NpcRole,
    pub carrying_silk: f32,
    pub rioting: bool,
    pub rallied: bool,
    pub phase: f32,
}

pub fn pick_harvest_target(arena: &Arena, home_foundry: usize, rng: &mut impl Rng) -> usize {
    let home = &arena.nodes[home_foundry];
    // Pick among the closest nearby Trees & Stone outcrops that have resources left!
    let mut by_dist: Vec<(usize, f32)> = arena
        .resources
        .iter()
        .filter(|r| r.amount >= 8.0)
        .map(|r| (r.id, (r.x - home.x).hypot(r.y - home.y)))
        .collect();
    if by_dist.is_empty() {
        return 0;
    }
    by_dist.sort_by(|a, b| a.1.total_cmp(&b.1));
    let pool = 5.min(by_dist.len());
    by_dist[rng.random_range(0..pool)].0
}

pub fn spawn_harvester(
    world: &mut World,
    arena: &Arena,
    owner: usize,
    capacity: f32,
    rng: &mut impl Rng,
) -> Entity {
    let home_foundry = owner.min(3);
    let home = &arena.nodes[home_foundry];
    let target_resource = pick_harvest_target(arena, home_foundry, rng);
    world.spawn((
        Pos {
            x: home.x + rng.random_range(-26.0..26.0),
            y: home.y + rng.random_range(-26.0..26.0),
        },
        Vel { vx: 0.0, vy: 0.0 },
        Owner(owner),
        Role(NpcRole::Harvester),
        Carry { silk: 0.0, capacity },
        Health { hp: 30.0 },
        Anim {
            phase: rng.random_range(0.0..std::f32::consts::TAU),
        },
        Task::AutoHarvest {
            home_foundry,
            target_resource,
            returning: false,
            gather_timer: 0.0,
        },
    ))
}

pub fn spawn_pipe_npc(
    world: &mut World,
    arena: &Arena,
    owner: usize,
    role: NpcRole,
    from_node: usize,
    to_node: usize,
    speed_mult: f32,
) -> Entity {
    let from = &arena.nodes[from_node];
    let max_hp = match role {
        NpcRole::IronGolem => 90.0,
        NpcRole::Harvester => 30.0,
        _ => 40.0,
    };
    world.spawn((
        Pos {
            x: from.x,
            y: from.y,
        },
        Vel { vx: 0.0, vy: 0.0 },
        Owner(owner),
        Role(role),
        Carry {
            silk: 0.0,
            capacity: 12.0,
        },
        Health { hp: max_hp },
        Anim { phase: 0.0 },
        Task::PipeTransit {
            from_node,
            to_node,
            progress: 0.0,
            speed_mult,
        },
    ))
}

pub fn spawn_march_npc(
    world: &mut World,
    owner: usize,
    role: NpcRole,
    x: f32,
    y: f32,
    tx: f32,
    ty: f32,
) -> Entity {
    let max_hp = if role == NpcRole::IronGolem { 90.0 } else { 40.0 };
    world.spawn((
        Pos { x, y },
        Vel { vx: 0.0, vy: 0.0 },
        Owner(owner),
        Role(role),
        Carry {
            silk: 0.0,
            capacity: 12.0,
        },
        Health { hp: max_hp },
        Anim { phase: 0.0 },
        Task::MarchTo {
            tx,
            ty,
            hold_timer: 4.0,
            return_home: if role == NpcRole::Harvester {
                Some(owner.min(3))
            } else {
                None
            },
        },
    ))
}

pub fn spawn_sky_lantern(
    world: &mut World,
    owner: usize,
    x: f32,
    y: f32,
    tx: f32,
    ty: f32,
) -> Entity {
    world.spawn((
        Pos { x, y },
        Vel { vx: 0.0, vy: 0.0 },
        Owner(owner),
        Role(NpcRole::SkyLantern),
        Carry {
            silk: 0.0,
            capacity: 0.0,
        },
        Health { hp: 20.0 },
        Anim { phase: 0.0 },
        Task::LanternFlight { tx, ty },
    ))
}

/// Keyboard Rally Command: orders up to `max_units` owned NPCs within `radius` to march to `(cx, cy)`!
pub fn issue_rally_order(
    world: &mut World,
    owner: usize,
    cx: f32,
    cy: f32,
    radius: f32,
    max_units: usize,
) -> usize {
    let mut candidates: Vec<(Entity, f32, NpcRole)> = Vec::new();
    for (ent, pos, own, role, task) in world.query::<(Entity, &Pos, &Owner, &Role, &Task)>().iter() {
        if own.0 != owner {
            continue;
        }
        if matches!(role.0, NpcRole::SkyLantern | NpcRole::PulseSpark) {
            continue;
        }
        if matches!(task, Task::PipeTransit { .. } | Task::RiotStrike { .. }) {
            continue;
        }
        let d = (pos.x - cx).hypot(pos.y - cy);
        if d <= radius {
            candidates.push((ent, d, role.0));
        }
    }
    candidates.sort_by(|a, b| a.1.total_cmp(&b.1));

    let mut ordered = 0usize;
    for (ent, _, role) in candidates.into_iter().take(max_units) {
        if let Ok(mut task) = world.get::<&mut Task>(ent) {
            let angle = (ordered as f32) * 1.15;
            let spread = if ordered == 0 { 0.0 } else { 22.0 + (ordered as f32) * 4.0 };
            *task = Task::MarchTo {
                tx: (cx + angle.cos() * spread).clamp(PLAY_MIN_X, PLAY_MAX_X),
                ty: (cy + angle.sin() * spread).clamp(PLAY_MIN_Y, PLAY_MAX_Y),
                hold_timer: 5.5,
                return_home: if role == NpcRole::Harvester {
                    Some(owner.min(3))
                } else {
                    None
                },
            };
            ordered += 1;
        }
    }
    ordered
}

/// Damage enemy NPCs in an area (e.g. from Explosive Iron Rain, World-Tremor, or Sky-Lanterns)
pub fn damage_enemy_npcs_in_radius(
    world: &mut World,
    attacker: usize,
    cx: f32,
    cy: f32,
    radius: f32,
    damage: f32,
) -> usize {
    let mut to_despawn = Vec::new();
    for (ent, pos, own, hp) in world.query::<(Entity, &Pos, &Owner, &mut Health)>().iter() {
        if own.0 == attacker {
            continue;
        }
        if (pos.x - cx).hypot(pos.y - cy) <= radius {
            hp.hp -= damage;
            if hp.hp <= 0.0 {
                to_despawn.push(ent);
            }
        }
    }
    let killed = to_despawn.len();
    for ent in to_despawn {
        let _ = world.despawn(ent);
    }
    killed
}

pub fn count_npcs_by_owner(world: &World) -> ([usize; 4], [usize; 4]) {
    let mut total = [0usize; 4];
    let mut harvesters = [0usize; 4];
    for (own, role) in world.query::<(&Owner, &Role)>().iter() {
        if own.0 < 4 {
            total[own.0] += 1;
            if role.0 == NpcRole::Harvester {
                harvesters[own.0] += 1;
            }
        }
    }
    (total, harvesters)
}

pub fn snapshot_render_npcs(world: &World) -> Vec<RenderNpc> {
    let mut out = Vec::with_capacity(world.len() as usize);
    for (pos, own, role, carry, anim, task) in
        world.query::<(&Pos, &Owner, &Role, &Carry, &Anim, &Task)>().iter()
    {
        out.push(RenderNpc {
            x: pos.x,
            y: pos.y,
            owner: own.0,
            role: role.0,
            carrying_silk: carry.silk,
            rioting: matches!(task, Task::RiotStrike { .. }),
            rallied: matches!(task, Task::MarchTo { .. }),
            phase: anim.phase,
        });
    }
    out
}

pub fn step_ecs_world(
    world: &mut World,
    arena: &Arena,
    dt: f32,
    in_riot: [bool; 4],
    speed_mults: [f32; 4],
    warden_pos: Option<(f32, f32)>,
) -> Vec<EcsEvent> {
    let mut rng = rand::rng();
    let mut events = Vec::new();
    let mut to_despawn: Vec<Entity> = Vec::new();

    // 1. Snapshot ground NPC positions for lightweight O(N) local swarm separation
    let positions: Vec<(Entity, f32, f32)> = world
        .query::<(Entity, &Pos, &Task)>()
        .iter()
        .filter(|(_, _, t)| !matches!(t, Task::PipeTransit { .. } | Task::LanternFlight { .. }))
        .map(|(e, p, _)| (e, p.x, p.y))
        .collect();

    // 2. Main ECS simulation pass
    for (ent, pos, vel, own, role, carry, anim, task) in world
        .query::<(Entity, &mut Pos, &mut Vel, &Owner, &Role, &mut Carry, &mut Anim, &mut Task)>()
        .iter()
    {
        let owner = own.0;
        let player_speed_mult = if owner < 4 { speed_mults[owner] } else { 1.0 };
        anim.phase += dt * (4.5 * player_speed_mult);
        let speed = role.0.base_move_speed() * player_speed_mult;

        // Riot transition: if owner is in Civic Riot, Harvesters can go on strike!
        if owner < 4 && in_riot[owner] && role.0 == NpcRole::Harvester {
            if let Task::AutoHarvest { home_foundry, .. } = *task {
                if rng.random_bool(0.015) {
                    *task = Task::RiotStrike {
                        timer: rng.random_range(3.0..6.0),
                        wander_angle: rng.random_range(0.0..std::f32::consts::TAU),
                        home_foundry,
                    };
                }
            }
        }

        match task {
            Task::PipeTransit {
                from_node,
                to_node,
                progress,
                speed_mult,
            } => {
                *progress += role.0.to_unit_kind().speed() * *speed_mult * player_speed_mult * dt;
                let from = &arena.nodes[*from_node];
                let to = &arena.nodes[*to_node];
                let t = progress.clamp(0.0, 1.0);
                let mx = (from.x + to.x) * 0.5;
                let my = (from.y + to.y) * 0.5 - 32.0;
                let inv = 1.0 - t;
                pos.x = inv * inv * from.x + 2.0 * inv * t * mx + t * t * to.x;
                pos.y = inv * inv * from.y + 2.0 * inv * t * my + t * t * to.y;

                if *progress >= 1.0 {
                    events.push(EcsEvent::PipeArrived {
                        owner,
                        role: role.0,
                        to_node: *to_node,
                    });
                    // Harvesters & Golems emerging from a pipe stay alive in the arena!
                    if role.0 == NpcRole::Harvester {
                        let home = owner.min(3);
                        let target = pick_harvest_target(arena, home, &mut rng);
                        *task = Task::AutoHarvest {
                            home_foundry: home,
                            target_resource: target,
                            returning: false,
                            gather_timer: 0.0,
                        };
                    } else if role.0 == NpcRole::IronGolem {
                        *task = Task::MarchTo {
                            tx: to.x,
                            ty: to.y,
                            hold_timer: 14.0,
                            return_home: None,
                        };
                    } else {
                        to_despawn.push(ent);
                    }
                }
            }
            Task::LanternFlight { tx, ty } => {
                let dx = *tx - pos.x;
                let dy = *ty - pos.y;
                let dist = dx.hypot(dy);
                let step = speed * dt;
                if dist <= step + 10.0 {
                    pos.x = *tx;
                    pos.y = *ty;
                    events.push(EcsEvent::LanternDetonated {
                        owner,
                        x: pos.x,
                        y: pos.y,
                    });
                    to_despawn.push(ent);
                } else {
                    pos.x += (dx / dist) * step;
                    pos.y += (dy / dist) * step;
                }
            }
            Task::AutoHarvest {
                home_foundry,
                target_resource,
                returning,
                gather_timer,
            } => {
                let (dest_x, dest_y) = if *returning {
                    let n = &arena.nodes[*home_foundry];
                    (n.x, n.y)
                } else {
                    let r = &arena.resources[(*target_resource).min(arena.resources.len() - 1)];
                    (r.x, r.y)
                };
                let dx = dest_x - pos.x;
                let dy = dest_y - pos.y;
                let dist = dx.hypot(dy);

                if dist < 30.0 {
                    if *returning {
                        if carry.silk > 0.1 {
                            events.push(EcsEvent::SilkDelivered {
                                owner,
                                amount: carry.silk,
                                x: pos.x,
                                y: pos.y,
                            });
                            carry.silk = 0.0;
                        }
                        *returning = false;
                        *target_resource = pick_harvest_target(arena, *home_foundry, &mut rng);
                    } else {
                        // Calm, steady harvesting of nearby Trees & Stone (speeds up with player_speed_mult!)
                        *gather_timer += dt * player_speed_mult;
                        if *gather_timer >= 2.2 {
                            *gather_timer = 0.0;
                            let r_idx = (*target_resource).min(arena.resources.len() - 1);
                            let r = &arena.resources[r_idx];
                            let harvested = carry.capacity.min(r.amount.max(4.0));
                            carry.silk = harvested;
                            events.push(EcsEvent::ResourceHarvested {
                                resource_id: r_idx,
                                kind: r.kind,
                                amount: harvested,
                                x: r.x,
                                y: r.y,
                            });
                            *returning = true;
                        }
                    }
                } else {
                    let (sep_x, sep_y) = compute_separation(ent, pos.x, pos.y, &positions);
                    let dir_x = dx / dist + sep_x * 0.55;
                    let dir_y = dy / dist + sep_y * 0.55;
                    let dlen = dir_x.hypot(dir_y).max(0.001);
                    vel.vx = (dir_x / dlen) * speed;
                    vel.vy = (dir_y / dlen) * speed;
                    move_with_arena_collision(pos, vel.vx * dt, vel.vy * dt, arena);
                }
            }
            Task::MarchTo {
                tx,
                ty,
                hold_timer,
                return_home,
            } => {
                // If Gilded Warden is active and close to an IronGolem, engage it!
                if role.0 == NpcRole::IronGolem {
                    if let Some((wx, wy)) = warden_pos {
                        let wd = (wx - pos.x).hypot(wy - pos.y);
                        if wd < 220.0 {
                            *tx = wx;
                            *ty = wy;
                            if wd < 75.0 {
                                events.push(EcsEvent::WardenHit {
                                    owner,
                                    damage: 14.0 * dt,
                                    x: wx,
                                    y: wy,
                                });
                            }
                        }
                    }
                }

                let dx = *tx - pos.x;
                let dy = *ty - pos.y;
                let dist = dx.hypot(dy);
                if dist > 18.0 {
                    let (sep_x, sep_y) = compute_separation(ent, pos.x, pos.y, &positions);
                    let dir_x = dx / dist + sep_x * 0.65;
                    let dir_y = dy / dist + sep_y * 0.65;
                    let dlen = dir_x.hypot(dir_y).max(0.001);
                    vel.vx = (dir_x / dlen) * speed;
                    vel.vy = (dir_y / dlen) * speed;
                    move_with_arena_collision(pos, vel.vx * dt, vel.vy * dt, arena);
                } else {
                    // Arrived at rally point: claim nearby neutral/enemy shrine or hold!
                    if let Some(nid) = arena.nearest_node(pos.x, pos.y, 68.0) {
                        if matches!(
                            arena.nodes[nid].kind,
                            NodeKind::BellShrine | NodeKind::CentralLoom
                        ) && arena.nodes[nid].owner != Some(owner)
                        {
                            events.push(EcsEvent::NodeClaimed {
                                owner,
                                node_id: nid,
                                role: role.0,
                            });
                        }
                    }
                    *hold_timer -= dt;
                    if *hold_timer <= 0.0 {
                        if let Some(home) = *return_home {
                            let target = pick_harvest_target(arena, home, &mut rng);
                            *task = Task::AutoHarvest {
                                home_foundry: home,
                                target_resource: target,
                                returning: carry.silk > 0.1,
                                gather_timer: 0.0,
                            };
                        } else if role.0 != NpcRole::IronGolem {
                            to_despawn.push(ent);
                        }
                    }
                }
            }
            Task::RiotStrike {
                timer,
                wander_angle,
                home_foundry,
            } => {
                *timer -= dt;
                *wander_angle += rng.random_range(-2.2..2.2) * dt;
                let wx = wander_angle.cos() * 55.0 * dt;
                let wy = wander_angle.sin() * 55.0 * dt;
                move_with_arena_collision(pos, wx, wy, arena);
                if rng.random_bool(0.06) {
                    events.push(EcsEvent::RiotSpark { x: pos.x, y: pos.y });
                }
                if *timer <= 0.0 && (owner >= 4 || !in_riot[owner]) {
                    let target = pick_harvest_target(arena, *home_foundry, &mut rng);
                    *task = Task::AutoHarvest {
                        home_foundry: *home_foundry,
                        target_resource: target,
                        returning: false,
                        gather_timer: 0.0,
                    };
                }
            }
        }
    }

    for ent in to_despawn {
        let _ = world.despawn(ent);
    }

    events
}

fn compute_separation(
    self_ent: Entity,
    x: f32,
    y: f32,
    positions: &[(Entity, f32, f32)],
) -> (f32, f32) {
    let mut sx = 0.0_f32;
    let mut sy = 0.0_f32;
    let min_dist = 24.0;
    for &(other, ox, oy) in positions {
        if other == self_ent {
            continue;
        }
        let dx = x - ox;
        let dy = y - oy;
        let d2 = dx * dx + dy * dy;
        if d2 > 0.01 && d2 < min_dist * min_dist {
            let d = d2.sqrt();
            let push = (min_dist - d) / min_dist;
            sx += (dx / d) * push;
            sy += (dy / d) * push;
        }
    }
    (sx, sy)
}

fn move_with_arena_collision(pos: &mut Pos, dx: f32, dy: f32, arena: &Arena) {
    let nx = (pos.x + dx).clamp(PLAY_MIN_X, PLAY_MAX_X);
    let ny = (pos.y + dy).clamp(PLAY_MIN_Y, PLAY_MAX_Y);
    if !arena.is_blocked(nx, pos.y) {
        pos.x = nx;
    }
    if !arena.is_blocked(pos.x, ny) {
        pos.y = ny;
    }
}
