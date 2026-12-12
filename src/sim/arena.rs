use serde::{Deserialize, Serialize};

pub const ARENA_W: f32 = 1920.0;
pub const ARENA_H: f32 = 1080.0;
pub const PLAY_MIN_X: f32 = 110.0;
pub const PLAY_MAX_X: f32 = 1810.0;
pub const PLAY_MIN_Y: f32 = 145.0;
pub const PLAY_MAX_Y: f32 = 955.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeKind {
    Foundry,
    BellShrine,
    BridgeValve,
    GateLock,
    AnchorPylon,
    CentralLoom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArenaNode {
    pub id: usize,
    pub name: String,
    pub kind: NodeKind,
    pub x: f32,
    pub y: f32,
    pub owner: Option<usize>,
    /// Index into bridges or gates for valves/locks
    pub linked_mechanism: Option<usize>,
    /// Glow / activation timer for visual feedback
    pub pulse_glow: f32,
    /// For Anchor Pylons during Abyssal Breach: beat on which it was pulsed
    pub last_pulsed_beat: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SluiceBridge {
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub raised: bool,
    pub anim: f32, // 0.0 lowered (chasm), 1.0 raised (walkable)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IronGate {
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub open: bool,
    pub anim: f32, // 0.0 closed (blocks), 1.0 open (passable)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResourceKind {
    Tree,
    Stone,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceSpot {
    pub id: usize,
    pub kind: ResourceKind,
    pub x: f32,
    pub y: f32,
    pub amount: f32,
    pub max_amount: f32,
}

#[derive(Debug, Clone)]
pub struct Arena {
    pub nodes: Vec<ArenaNode>,
    pub bridges: Vec<SluiceBridge>,
    pub gates: Vec<IronGate>,
    pub resources: Vec<ResourceSpot>,
}

impl Arena {
    pub fn build_default() -> Self {
        let cx = ARENA_W * 0.5; // 960
        let cy = 550.0;

        // 2 Sluice-Bridges spanning the left & right abyssal channels
        let bridges = vec![
            SluiceBridge {
                id: 0,
                x: 560.0,
                y: cy - 60.0,
                w: 110.0,
                h: 120.0,
                raised: true,
                anim: 1.0,
            },
            SluiceBridge {
                id: 1,
                x: 1250.0,
                y: cy - 60.0,
                w: 110.0,
                h: 120.0,
                raised: true,
                anim: 1.0,
            },
        ];

        // 2 Iron Gates guarding north & south approaches to the Central Loom
        let gates = vec![
            IronGate {
                id: 0,
                x: cx - 70.0,
                y: 350.0,
                w: 140.0,
                h: 34.0,
                open: true,
                anim: 1.0,
            },
            IronGate {
                id: 1,
                x: cx - 70.0,
                y: 716.0,
                w: 140.0,
                h: 34.0,
                open: true,
                anim: 1.0,
            },
        ];

        let nodes = vec![
            // 4 Corner Foundries (Player starting anchors)
            ArenaNode {
                id: 0,
                name: "NW Foundry".into(),
                kind: NodeKind::Foundry,
                x: 240.0,
                y: 250.0,
                owner: Some(0),
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            ArenaNode {
                id: 1,
                name: "NE Foundry".into(),
                kind: NodeKind::Foundry,
                x: 1680.0,
                y: 250.0,
                owner: Some(1),
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            ArenaNode {
                id: 2,
                name: "SW Foundry".into(),
                kind: NodeKind::Foundry,
                x: 240.0,
                y: 850.0,
                owner: Some(2),
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            ArenaNode {
                id: 3,
                name: "SE Foundry".into(),
                kind: NodeKind::Foundry,
                x: 1680.0,
                y: 850.0,
                owner: Some(3),
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            // 4 Bell-Shrines (key HDI/DEM objective nodes)
            ArenaNode {
                id: 4,
                name: "North Bell-Shrine".into(),
                kind: NodeKind::BellShrine,
                x: cx,
                y: 225.0,
                owner: None,
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            ArenaNode {
                id: 5,
                name: "South Bell-Shrine".into(),
                kind: NodeKind::BellShrine,
                x: cx,
                y: 875.0,
                owner: None,
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            ArenaNode {
                id: 6,
                name: "West Bell-Shrine".into(),
                kind: NodeKind::BellShrine,
                x: 340.0,
                y: cy,
                owner: None,
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            ArenaNode {
                id: 7,
                name: "East Bell-Shrine".into(),
                kind: NodeKind::BellShrine,
                x: 1580.0,
                y: cy,
                owner: None,
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            // 2 Bridge-Valves (toggle Sluice-Bridges)
            ArenaNode {
                id: 8,
                name: "West Bridge-Valve".into(),
                kind: NodeKind::BridgeValve,
                x: 470.0,
                y: 380.0,
                owner: None,
                linked_mechanism: Some(0),
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            ArenaNode {
                id: 9,
                name: "East Bridge-Valve".into(),
                kind: NodeKind::BridgeValve,
                x: 1450.0,
                y: 720.0,
                owner: None,
                linked_mechanism: Some(1),
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            // 2 Gate-Locks (toggle North/South Iron Gates)
            ArenaNode {
                id: 10,
                name: "North Gate-Lock".into(),
                kind: NodeKind::GateLock,
                x: 1210.0,
                y: 280.0,
                owner: None,
                linked_mechanism: Some(0),
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            ArenaNode {
                id: 11,
                name: "South Gate-Lock".into(),
                kind: NodeKind::GateLock,
                x: 710.0,
                y: 820.0,
                owner: None,
                linked_mechanism: Some(1),
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            // 4 Anchor Pylons (ring around Central Loom — crucial for Abyssal Breach!)
            ArenaNode {
                id: 12,
                name: "NW Anchor Pylon".into(),
                kind: NodeKind::AnchorPylon,
                x: cx - 190.0,
                y: cy - 135.0,
                owner: None,
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            ArenaNode {
                id: 13,
                name: "NE Anchor Pylon".into(),
                kind: NodeKind::AnchorPylon,
                x: cx + 190.0,
                y: cy - 135.0,
                owner: None,
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            ArenaNode {
                id: 14,
                name: "SW Anchor Pylon".into(),
                kind: NodeKind::AnchorPylon,
                x: cx - 190.0,
                y: cy + 135.0,
                owner: None,
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            ArenaNode {
                id: 15,
                name: "SE Anchor Pylon".into(),
                kind: NodeKind::AnchorPylon,
                x: cx + 190.0,
                y: cy + 135.0,
                owner: None,
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
            // Central Loom
            ArenaNode {
                id: 16,
                name: "The Central Loom".into(),
                kind: NodeKind::CentralLoom,
                x: cx,
                y: cy,
                owner: None,
                linked_mechanism: None,
                pulse_glow: 0.0,
                last_pulsed_beat: None,
            },
        ];

        // Natural groves of Ancient Trees & Stone Outcrops near all 4 Foundries and central approaches
        let raw_spots: &[(ResourceKind, f32, f32)] = &[
            // NW sector (near P1 Foundry 240,250)
            (ResourceKind::Tree, 155.0, 210.0),
            (ResourceKind::Tree, 170.0, 330.0),
            (ResourceKind::Tree, 335.0, 200.0),
            (ResourceKind::Stone, 355.0, 315.0),
            (ResourceKind::Stone, 260.0, 390.0),
            // NE sector (near P2 Foundry 1680,250)
            (ResourceKind::Tree, 1765.0, 210.0),
            (ResourceKind::Tree, 1750.0, 330.0),
            (ResourceKind::Tree, 1585.0, 200.0),
            (ResourceKind::Stone, 1565.0, 315.0),
            (ResourceKind::Stone, 1660.0, 390.0),
            // SW sector (near P3 Foundry 240,850)
            (ResourceKind::Tree, 155.0, 890.0),
            (ResourceKind::Tree, 170.0, 770.0),
            (ResourceKind::Tree, 335.0, 900.0),
            (ResourceKind::Stone, 355.0, 785.0),
            (ResourceKind::Stone, 260.0, 710.0),
            // SE sector (near P4 Foundry 1680,850)
            (ResourceKind::Tree, 1765.0, 890.0),
            (ResourceKind::Tree, 1750.0, 770.0),
            (ResourceKind::Tree, 1585.0, 900.0),
            (ResourceKind::Stone, 1565.0, 785.0),
            (ResourceKind::Stone, 1660.0, 710.0),
            // Inner courtyard groves
            (ResourceKind::Tree, 760.0, 460.0),
            (ResourceKind::Tree, 1160.0, 640.0),
            (ResourceKind::Stone, 1160.0, 460.0),
            (ResourceKind::Stone, 760.0, 640.0),
        ];

        let resources: Vec<ResourceSpot> = raw_spots
            .iter()
            .enumerate()
            .map(|(id, &(kind, x, y))| ResourceSpot {
                id,
                kind,
                x,
                y,
                amount: 100.0,
                max_amount: 100.0,
            })
            .collect();

        Self {
            nodes,
            bridges,
            gates,
            resources,
        }
    }

    pub fn update(&mut self, dt: f32) {
        for n in &mut self.nodes {
            n.pulse_glow = (n.pulse_glow - dt * 1.4).max(0.0);
        }
        for b in &mut self.bridges {
            let target = if b.raised { 1.0 } else { 0.0 };
            b.anim += (target - b.anim) * (dt * 6.0).min(1.0);
        }
        for g in &mut self.gates {
            let target = if g.open { 1.0 } else { 0.0 };
            g.anim += (target - g.anim) * (dt * 7.0).min(1.0);
        }
        // Trees & stone outcrops gently regrow over time as days pass!
        for r in &mut self.resources {
            let rate = match r.kind {
                ResourceKind::Tree => 2.2,
                ResourceKind::Stone => 1.5,
            };
            r.amount = (r.amount + rate * dt).min(r.max_amount);
        }
    }

    pub fn nearest_node(&self, x: f32, y: f32, max_dist: f32) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for n in &self.nodes {
            let d = (n.x - x).hypot(n.y - y);
            if d <= max_dist && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                best = Some((n.id, d));
            }
        }
        best.map(|(id, _)| id)
    }

    /// Returns true if a point is blocked by a closed Iron Gate or a lowered Sluice-Bridge chasm
    pub fn is_blocked(&self, x: f32, y: f32) -> bool {
        for g in &self.gates {
            if !g.open && x >= g.x && x <= g.x + g.w && y >= g.y && y <= g.y + g.h {
                return true;
            }
        }
        for b in &self.bridges {
            if !b.raised && x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h {
                return true;
            }
        }
        false
    }
}
