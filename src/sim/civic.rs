use rand::Rng;
use serde::{Deserialize, Serialize};

pub const CRITICAL_DEMOCRACY_LINE: f32 = 25.0;
pub const CRITICAL_STABILITY_LINE: f32 = 15.0;
pub const ASCENSION_WIN_SCORE: f32 = 88.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CivicIndexes {
    /// Democracy / Civic Harmony (0..100). Below 25 triggers RIOTS & keyboard misfires!
    pub democracy: f32,
    /// Human Development Index (0..100). Driven by shrines, upgrades, couriers.
    pub hdi: f32,
    /// Good-Realm Index (0..100). Rises via Greater Events & benevolence; drops from destructive strikes.
    pub good_realm: f32,
    /// Structural Stability / Survival integrity (0..100). Hits 0 = Collapse!
    pub stability: f32,
    /// Total seconds survived cleanly
    pub survival_secs: f32,
    /// Whether this polity is currently experiencing a Civic Riot (democracy < 25)
    pub in_riot: bool,
    /// Whether this polity has collapsed (stability <= 0)
    pub collapsed: bool,
}

impl Default for CivicIndexes {
    fn default() -> Self {
        Self {
            democracy: 62.0,
            hdi: 40.0,
            good_realm: 55.0,
            stability: 78.0,
            survival_secs: 0.0,
            in_riot: false,
            collapsed: false,
        }
    }
}

impl CivicIndexes {
    pub fn clamp_and_update(&mut self, dt: f32) {
        if self.collapsed {
            return;
        }
        self.survival_secs += dt;
        self.democracy = self.democracy.clamp(0.0, 100.0);
        self.hdi = self.hdi.clamp(0.0, 100.0);
        self.good_realm = self.good_realm.clamp(0.0, 100.0);
        self.stability = self.stability.clamp(0.0, 100.0);

        self.in_riot = self.democracy < CRITICAL_DEMOCRACY_LINE;

        // Prolonged riots slowly erode stability
        if self.in_riot {
            let severity = (CRITICAL_DEMOCRACY_LINE - self.democracy) / CRITICAL_DEMOCRACY_LINE;
            self.stability = (self.stability - (0.6 + severity * 1.1) * dt).max(0.0);
        } else if self.democracy > 60.0 && self.good_realm > 55.0 {
            // Healthy polities slowly recover stability
            self.stability = (self.stability + 0.25 * dt).min(100.0);
        }

        if self.stability <= 0.0 {
            self.collapsed = true;
        }
    }

    /// Composite Ascension Score (0..100+): weighted mixture of HDI, Good-Realm, Democracy, Stability, and Survival
    pub fn composite_score(&self) -> f32 {
        if self.collapsed {
            return 0.0;
        }
        let survival_bonus = (self.survival_secs / 300.0).min(1.0) * 12.0;
        let base = self.hdi * 0.30
            + self.good_realm * 0.28
            + self.democracy * 0.22
            + self.stability * 0.20;
        (base + survival_bonus).min(100.0)
    }

    /// Chance (0..1) that a keyboard action misfires due to Civic Riot
    pub fn riot_misfire_chance(&self) -> f32 {
        if !self.in_riot {
            return 0.0;
        }
        let deficit = (CRITICAL_DEMOCRACY_LINE - self.democracy) / CRITICAL_DEMOCRACY_LINE;
        (0.18 + deficit * 0.42).clamp(0.18, 0.60)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectiveKind {
    DeliverCouriers,
    BuildEchoPipes,
    ToggleMechanisms,
    SpawnGolems,
    TriggerConsumable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalObjective {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub kind: ObjectiveKind,
    pub progress: u32,
    pub target: u32,
    pub reward_silk: f32,
    pub delta_hdi: f32,
    pub delta_dem: f32,
    pub delta_gci: f32,
    pub delta_stb: f32,
}

impl PersonalObjective {
    pub fn random(id: u32, rng: &mut impl Rng) -> Self {
        match rng.random_range(0..5) {
            0 => Self {
                id,
                title: "Silk Caravan".into(),
                description: "Deliver 3 Couriers to Shrines or Loom".into(),
                kind: ObjectiveKind::DeliverCouriers,
                progress: 0,
                target: 3,
                reward_silk: 35.0,
                delta_hdi: 10.0,
                delta_dem: 4.0,
                delta_gci: 3.0,
                delta_stb: 2.0,
            },
            1 => Self {
                id,
                title: "Temporal Weave".into(),
                description: "Link 2 Echo or Loop Temporal Pipes".into(),
                kind: ObjectiveKind::BuildEchoPipes,
                progress: 0,
                target: 2,
                reward_silk: 40.0,
                delta_hdi: 12.0,
                delta_dem: -4.0,
                delta_gci: 2.0,
                delta_stb: 0.0,
            },
            2 => Self {
                id,
                title: "Civic Architect".into(),
                description: "Shift 3 Bridges or Iron Gates with Pulses".into(),
                kind: ObjectiveKind::ToggleMechanisms,
                progress: 0,
                target: 3,
                reward_silk: 30.0,
                delta_hdi: 5.0,
                delta_dem: 9.0,
                delta_gci: 8.0,
                delta_stb: 4.0,
            },
            3 => Self {
                id,
                title: "Brass Mobilization".into(),
                description: "Dispatch 2 Iron-Golems through pipes".into(),
                kind: ObjectiveKind::SpawnGolems,
                progress: 0,
                target: 2,
                reward_silk: 45.0,
                delta_hdi: 8.0,
                delta_dem: -7.0,
                delta_gci: -4.0,
                delta_stb: 8.0,
            },
            _ => Self {
                id,
                title: "Festival of Sparks".into(),
                description: "Throw 1 Consumable on the Arena".into(),
                kind: ObjectiveKind::TriggerConsumable,
                progress: 0,
                target: 1,
                reward_silk: 40.0,
                delta_hdi: 6.0,
                delta_dem: 5.0,
                delta_gci: -3.0,
                delta_stb: 3.0,
            },
        }
    }
}
