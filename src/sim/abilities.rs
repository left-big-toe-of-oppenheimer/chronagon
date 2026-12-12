use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AbilityId {
    // --- Branch A: Immediate Visual Upgrades (visible on the main screen!) ---
    GildedConduits,    // Pipes glow gold & flow 35% faster
    SwiftStriders,     // Unlocks faster NPCs (+45% movement & harvesting speed across your swarm!)
    CivicLanterns,     // Floating ivory lanterns orbit your Foundry (+DEM & +HDI passive)
    TwinWeaveLoom,     // Adds an extra halo; dispatches spawn +1 bonus Courier
    IronBastion,       // Armored brass aura; reduces Stability damage by 40%

    // --- Branch B: Hidden / Stealth Upgrades (secret on phone; rivals only see effects!) ---
    ClandestineExtraction, // +45% hidden Silk extraction rate
    ShadowMobilization,    // Every 2nd dispatch secretly spawns a bonus Iron-Golem or Courier
    SilentReserves,        // Hidden stockpiles charge 60% faster

    // --- Branch C: Hidden Stockpile & Unleash All (charge up to 5x privately, toss all at once!) ---
    SkyLanternFireworks, // Floating lantern-balloons raining festive explosive fireworks
    StarfallChoir,       // Synchronized temporal star-sparks that boost your shrines & stun rivals
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AbilityVisibility {
    VisualImmediate,
    HiddenStealth,
    HiddenStockpile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbilityDef {
    pub id: AbilityId,
    pub name: &'static str,
    pub branch: &'static str,
    pub description: &'static str,
    pub cost: f32,
    pub requires: Option<AbilityId>,
    pub visibility: AbilityVisibility,
    pub dem_delta: f32,
    pub hdi_delta: f32,
    pub gci_delta: f32,
}

pub fn all_abilities() -> Vec<AbilityDef> {
    vec![
        AbilityDef {
            id: AbilityId::GildedConduits,
            name: "Gilded Conduits",
            branch: "Visual Loom",
            description: "Pipes shine with gold silk and transport units 35% faster. Visible on map.",
            cost: 30.0,
            requires: None,
            visibility: AbilityVisibility::VisualImmediate,
            dem_delta: 3.0,
            hdi_delta: 6.0,
            gci_delta: 2.0,
        },
        AbilityDef {
            id: AbilityId::SwiftStriders,
            name: "Swift Striders",
            branch: "Visual Loom",
            description: "Unlocks faster NPCs! Harvesters, Couriers & Golems move and gather 45% faster.",
            cost: 38.0,
            requires: None,
            visibility: AbilityVisibility::VisualImmediate,
            dem_delta: 2.0,
            hdi_delta: 8.0,
            gci_delta: 3.0,
        },
        AbilityDef {
            id: AbilityId::CivicLanterns,
            name: "Civic Lanterns",
            branch: "Visual Loom",
            description: "Luminous lanterns orbit your Weaver, passively lifting DEM & HDI.",
            cost: 45.0,
            requires: Some(AbilityId::GildedConduits),
            visibility: AbilityVisibility::VisualImmediate,
            dem_delta: 10.0,
            hdi_delta: 7.0,
            gci_delta: 6.0,
        },
        AbilityDef {
            id: AbilityId::TwinWeaveLoom,
            name: "Twin-Weave Loom",
            branch: "Visual Loom",
            description: "Visible twin-halo crest. Every pipe dispatch weaves +1 bonus Courier.",
            cost: 65.0,
            requires: Some(AbilityId::GildedConduits),
            visibility: AbilityVisibility::VisualImmediate,
            dem_delta: 0.0,
            hdi_delta: 10.0,
            gci_delta: 0.0,
        },
        AbilityDef {
            id: AbilityId::IronBastion,
            name: "Iron Bastion",
            branch: "Visual Loom",
            description: "Visible brass shield ring. Cuts Stability loss from strikes & events by 40%.",
            cost: 55.0,
            requires: Some(AbilityId::CivicLanterns),
            visibility: AbilityVisibility::VisualImmediate,
            dem_delta: 4.0,
            hdi_delta: 5.0,
            gci_delta: 4.0,
        },
        AbilityDef {
            id: AbilityId::ClandestineExtraction,
            name: "Clandestine Extraction",
            branch: "Hidden Ledger",
            description: "HIDDEN: +45% Silk income. Rivals never see this unlock—only your sudden wealth.",
            cost: 35.0,
            requires: None,
            visibility: AbilityVisibility::HiddenStealth,
            dem_delta: -6.0,
            hdi_delta: 4.0,
            gci_delta: -4.0,
        },
        AbilityDef {
            id: AbilityId::ShadowMobilization,
            name: "Shadow Mobilization",
            branch: "Hidden Ledger",
            description: "HIDDEN: Every 2nd dispatch secretly unleashes an extra troop surge.",
            cost: 55.0,
            requires: Some(AbilityId::ClandestineExtraction),
            visibility: AbilityVisibility::HiddenStealth,
            dem_delta: -8.0,
            hdi_delta: 3.0,
            gci_delta: -6.0,
        },
        AbilityDef {
            id: AbilityId::SilentReserves,
            name: "Silent Reserves",
            branch: "Hidden Ledger",
            description: "HIDDEN: Your stockpiled salvos charge 60% faster in secret.",
            cost: 50.0,
            requires: Some(AbilityId::ClandestineExtraction),
            visibility: AbilityVisibility::HiddenStealth,
            dem_delta: -5.0,
            hdi_delta: 5.0,
            gci_delta: -3.0,
        },
        AbilityDef {
            id: AbilityId::SkyLanternFireworks,
            name: "Sky-Lantern Fireworks",
            branch: "Hidden Stockpile",
            description: "STOCKPILE: Secretly charge up to 5 lantern-balloon waves, then UNLEASH ALL at once!",
            cost: 45.0,
            requires: None,
            visibility: AbilityVisibility::HiddenStockpile,
            dem_delta: -3.0,
            hdi_delta: 6.0,
            gci_delta: -5.0,
        },
        AbilityDef {
            id: AbilityId::StarfallChoir,
            name: "Starfall Choir",
            branch: "Hidden Stockpile",
            description: "STOCKPILE: Secretly stack up to 5 radiant comet salvos to bless shrines & shock rivals.",
            cost: 65.0,
            requires: Some(AbilityId::SkyLanternFireworks),
            visibility: AbilityVisibility::HiddenStockpile,
            dem_delta: 4.0,
            hdi_delta: 8.0,
            gci_delta: 2.0,
        },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsumableKind {
    /// Metaphorical air-strike: Explosive Iron Rain at Weaver's position
    IronRain,
    /// Metaphorical earthquake: World-Tremor shaking the arena & flipping nearby gates/bridges
    WorldTremor,
    /// Festive explosive firework burst
    FireworkSalvo,
    /// Temporal surge accelerating nearby pipes
    EpochSlip,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsumableDef {
    pub kind: ConsumableKind,
    pub name: &'static str,
    pub description: &'static str,
    pub cost: f32,
    pub gci_delta: f32,
    pub dem_delta: f32,
}

pub fn all_consumables() -> Vec<ConsumableDef> {
    vec![
        ConsumableDef {
            kind: ConsumableKind::IronRain,
            name: "Explosive Iron Rain",
            description: "Throw with keyboard: rains searing iron shards over nearby rivals & structures.",
            cost: 28.0,
            gci_delta: -7.0,
            dem_delta: -4.0,
        },
        ConsumableDef {
            kind: ConsumableKind::WorldTremor,
            name: "World-Tremor",
            description: "Throw with keyboard: shakes the arena, stuns rivals & flips nearby bridges/gates!",
            cost: 32.0,
            gci_delta: -5.0,
            dem_delta: -2.0,
        },
        ConsumableDef {
            kind: ConsumableKind::FireworkSalvo,
            name: "Gilded Firework Salvo",
            description: "Throw with keyboard: dazzling iron-fireworks burst that rallies DEM & blasts foes.",
            cost: 24.0,
            gci_delta: -2.0,
            dem_delta: 6.0,
        },
        ConsumableDef {
            kind: ConsumableKind::EpochSlip,
            name: "Epoch-Slip",
            description: "Throw with keyboard: floods nearby temporal pipes with instant haste & +HDI.",
            cost: 22.0,
            gci_delta: 4.0,
            dem_delta: 3.0,
        },
    ]
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlayerAbilities {
    pub unlocked: Vec<AbilityId>,
    /// Hidden charge counters (0..=5) for Sky-Lantern Fireworks & Starfall Choir
    pub lantern_stacks: u32,
    pub lantern_charge_progress: f32,
    pub starfall_stacks: u32,
    pub starfall_charge_progress: f32,
    /// Consumables loaded into the player's Keyboard Throw Slot!
    pub consumables: Vec<ConsumableKind>,
    /// Internal counter for Shadow Mobilization
    pub dispatch_count: u32,
}

impl PlayerAbilities {
    pub fn has(&self, id: AbilityId) -> bool {
        self.unlocked.contains(&id)
    }

    pub fn can_unlock(&self, def: &AbilityDef, silk: f32) -> bool {
        if self.has(def.id) || silk < def.cost {
            return false;
        }
        match def.requires {
            Some(req) => self.has(req),
            None => true,
        }
    }

    pub fn update_hidden_charges(&mut self, dt: f32) {
        let speed = if self.has(AbilityId::SilentReserves) {
            1.60
        } else {
            1.0
        };
        if self.has(AbilityId::SkyLanternFireworks) && self.lantern_stacks < 5 {
            self.lantern_charge_progress += dt * 0.14 * speed;
            if self.lantern_charge_progress >= 1.0 {
                self.lantern_charge_progress -= 1.0;
                self.lantern_stacks = (self.lantern_stacks + 1).min(5);
            }
        }
        if self.has(AbilityId::StarfallChoir) && self.starfall_stacks < 5 {
            self.starfall_charge_progress += dt * 0.12 * speed;
            if self.starfall_charge_progress >= 1.0 {
                self.starfall_charge_progress -= 1.0;
                self.starfall_stacks = (self.starfall_stacks + 1).min(5);
            }
        }
    }
}
