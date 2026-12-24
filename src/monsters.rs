// Generated from the cached jar by tools/gen_monsters.py - do not edit by hand.
// Jar SHA-256 853cd59208f17c25188a419b48d1a9fed3acebf676bb1ddd026fa4e7fb56dad4.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weighted {
    pub id: &'static str,
    pub weight: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArmorStage {
    pub helmet: &'static [Weighted],
    pub chestplate: &'static [Weighted],
    pub leggings: &'static [Weighted],
    pub boots: &'static [Weighted],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponStage {
    pub melee: &'static [Weighted],
    pub ranged: &'static [Weighted],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PotionEntry {
    pub effect: &'static str,
    pub duration: i32,
    pub amplifier_min: u32,
    pub amplifier_max: u32,
    pub weight: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PotionStage {
    /// `chance` in thousandths: the jar compares a float in [0, 1).
    pub chance_per_mille: u32,
    pub rolls_min: u32,
    pub rolls_max: u32,
    pub effects: &'static [PotionEntry],
    pub guaranteed: &'static [PotionEntry],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpawnRates {
    pub delay_min: u32,
    pub delay_max: u32,
    pub amount_min: u32,
    pub amount_max: u32,
}

pub const ENTITIES_COMMON: [&[Weighted]; 5] = [
    &[
        Weighted {
            id: "minecraft:zombie",
            weight: 2,
        },
        Weighted {
            id: "minecraft:skeleton",
            weight: 2,
        },
        Weighted {
            id: "minecraft:spider",
            weight: 1,
        },
    ],
    &[
        Weighted {
            id: "minecraft:zombie",
            weight: 2,
        },
        Weighted {
            id: "minecraft:skeleton",
            weight: 2,
        },
        Weighted {
            id: "minecraft:spider",
            weight: 1,
        },
    ],
    &[
        Weighted {
            id: "minecraft:zombie",
            weight: 2,
        },
        Weighted {
            id: "minecraft:skeleton",
            weight: 2,
        },
        Weighted {
            id: "minecraft:spider",
            weight: 1,
        },
        Weighted {
            id: "minecraft:cave_spider",
            weight: 1,
        },
        Weighted {
            id: "minecraft:stray",
            weight: 2,
        },
    ],
    &[
        Weighted {
            id: "minecraft:zombie",
            weight: 2,
        },
        Weighted {
            id: "minecraft:skeleton",
            weight: 2,
        },
        Weighted {
            id: "minecraft:spider",
            weight: 1,
        },
        Weighted {
            id: "minecraft:cave_spider",
            weight: 1,
        },
        Weighted {
            id: "minecraft:stray",
            weight: 2,
        },
        Weighted {
            id: "minecraft:wither_skeleton",
            weight: 2,
        },
    ],
    &[
        Weighted {
            id: "minecraft:zombie",
            weight: 3,
        },
        Weighted {
            id: "minecraft:skeleton",
            weight: 2,
        },
        Weighted {
            id: "minecraft:stray",
            weight: 2,
        },
        Weighted {
            id: "minecraft:wither_skeleton",
            weight: 1,
        },
    ],
];

pub const ENTITIES_RARE: [&[Weighted]; 5] = [
    &[
        Weighted {
            id: "minecraft:creeper",
            weight: 1,
        },
        Weighted {
            id: "minecraft:stray",
            weight: 1,
        },
    ],
    &[
        Weighted {
            id: "minecraft:creeper",
            weight: 1,
        },
        Weighted {
            id: "minecraft:stray",
            weight: 1,
        },
    ],
    &[
        Weighted {
            id: "minecraft:creeper",
            weight: 1,
        },
        Weighted {
            id: "minecraft:enderman",
            weight: 1,
        },
        Weighted {
            id: "minecraft:silverfish",
            weight: 1,
        },
        Weighted {
            id: "minecraft:wither_skeleton",
            weight: 1,
        },
    ],
    &[
        Weighted {
            id: "minecraft:creeper",
            weight: 1,
        },
        Weighted {
            id: "minecraft:enderman",
            weight: 1,
        },
        Weighted {
            id: "minecraft:silverfish",
            weight: 1,
        },
    ],
    &[
        Weighted {
            id: "minecraft:creeper",
            weight: 1,
        },
        Weighted {
            id: "minecraft:enderman",
            weight: 1,
        },
    ],
];

pub const ARMOR: [ArmorStage; 5] = [
    ArmorStage {
        helmet: &[
            Weighted {
                id: "minecraft:leather_helmet",
                weight: 1,
            },
            Weighted {
                id: "minecraft:chainmail_helmet",
                weight: 1,
            },
        ],
        chestplate: &[
            Weighted {
                id: "minecraft:leather_chestplate",
                weight: 1,
            },
            Weighted {
                id: "minecraft:chainmail_chestplate",
                weight: 1,
            },
        ],
        leggings: &[
            Weighted {
                id: "minecraft:leather_leggings",
                weight: 1,
            },
            Weighted {
                id: "minecraft:chainmail_leggings",
                weight: 1,
            },
        ],
        boots: &[
            Weighted {
                id: "minecraft:leather_boots",
                weight: 1,
            },
            Weighted {
                id: "minecraft:chainmail_boots",
                weight: 1,
            },
        ],
    },
    ArmorStage {
        helmet: &[
            Weighted {
                id: "minecraft:leather_helmet",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_helmet",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_helmet",
                weight: 2,
            },
        ],
        chestplate: &[
            Weighted {
                id: "minecraft:leather_chestplate",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_chestplate",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_chestplate",
                weight: 2,
            },
        ],
        leggings: &[
            Weighted {
                id: "minecraft:leather_leggings",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_leggings",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_leggings",
                weight: 2,
            },
        ],
        boots: &[
            Weighted {
                id: "minecraft:leather_boots",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_boots",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_boots",
                weight: 2,
            },
        ],
    },
    ArmorStage {
        helmet: &[
            Weighted {
                id: "minecraft:leather_helmet",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_helmet",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_helmet",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_helmet",
                weight: 3,
            },
            Weighted {
                id: "minecraft:diamond_helmet",
                weight: 1,
            },
        ],
        chestplate: &[
            Weighted {
                id: "minecraft:leather_chestplate",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_chestplate",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_chestplate",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_chestplate",
                weight: 3,
            },
        ],
        leggings: &[
            Weighted {
                id: "minecraft:leather_leggings",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_leggings",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_leggings",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_leggings",
                weight: 3,
            },
        ],
        boots: &[
            Weighted {
                id: "minecraft:leather_boots",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_boots",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_boots",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_boots",
                weight: 3,
            },
        ],
    },
    ArmorStage {
        helmet: &[
            Weighted {
                id: "minecraft:leather_helmet",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_helmet",
                weight: 2,
            },
            Weighted {
                id: "minecraft:diamond_helmet",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_helmet",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_helmet",
                weight: 2,
            },
        ],
        chestplate: &[
            Weighted {
                id: "minecraft:leather_chestplate",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_chestplate",
                weight: 2,
            },
            Weighted {
                id: "minecraft:golden_chestplate",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_chestplate",
                weight: 2,
            },
        ],
        leggings: &[
            Weighted {
                id: "minecraft:leather_leggings",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_leggings",
                weight: 2,
            },
            Weighted {
                id: "minecraft:golden_leggings",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_leggings",
                weight: 2,
            },
        ],
        boots: &[
            Weighted {
                id: "minecraft:leather_boots",
                weight: 2,
            },
            Weighted {
                id: "minecraft:chainmail_boots",
                weight: 2,
            },
            Weighted {
                id: "minecraft:diamond_boots",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_boots",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_boots",
                weight: 2,
            },
        ],
    },
    ArmorStage {
        helmet: &[
            Weighted {
                id: "minecraft:leather_helmet",
                weight: 1,
            },
            Weighted {
                id: "minecraft:chainmail_helmet",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_helmet",
                weight: 1,
            },
            Weighted {
                id: "minecraft:diamond_helmet",
                weight: 1,
            },
            Weighted {
                id: "minecraft:iron_helmet",
                weight: 2,
            },
        ],
        chestplate: &[
            Weighted {
                id: "minecraft:leather_chestplate",
                weight: 1,
            },
            Weighted {
                id: "minecraft:chainmail_chestplate",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_chestplate",
                weight: 1,
            },
            Weighted {
                id: "minecraft:diamond_chestplate",
                weight: 1,
            },
            Weighted {
                id: "minecraft:iron_chestplate",
                weight: 2,
            },
        ],
        leggings: &[
            Weighted {
                id: "minecraft:leather_leggings",
                weight: 1,
            },
            Weighted {
                id: "minecraft:chainmail_leggings",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_leggings",
                weight: 1,
            },
            Weighted {
                id: "minecraft:diamond_leggings",
                weight: 1,
            },
            Weighted {
                id: "minecraft:iron_leggings",
                weight: 2,
            },
        ],
        boots: &[
            Weighted {
                id: "minecraft:leather_boots",
                weight: 1,
            },
            Weighted {
                id: "minecraft:chainmail_boots",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_boots",
                weight: 1,
            },
            Weighted {
                id: "minecraft:chainmail_boots",
                weight: 1,
            },
            Weighted {
                id: "minecraft:diamond_boots",
                weight: 1,
            },
            Weighted {
                id: "minecraft:iron_boots",
                weight: 2,
            },
        ],
    },
];

pub const WEAPONS: [WeaponStage; 5] = [
    WeaponStage {
        melee: &[
            Weighted {
                id: "minecraft:wooden_sword",
                weight: 1,
            },
            Weighted {
                id: "minecraft:wooden_pickaxe",
                weight: 1,
            },
            Weighted {
                id: "minecraft:wooden_shovel",
                weight: 1,
            },
            Weighted {
                id: "minecraft:stone_sword",
                weight: 1,
            },
            Weighted {
                id: "minecraft:stone_pickaxe",
                weight: 1,
            },
            Weighted {
                id: "minecraft:stone_shovel",
                weight: 1,
            },
        ],
        ranged: &[Weighted {
            id: "minecraft:bow",
            weight: 1,
        }],
    },
    WeaponStage {
        melee: &[
            Weighted {
                id: "minecraft:wooden_sword",
                weight: 1,
            },
            Weighted {
                id: "minecraft:wooden_pickaxe",
                weight: 1,
            },
            Weighted {
                id: "minecraft:wooden_shovel",
                weight: 1,
            },
            Weighted {
                id: "minecraft:stone_sword",
                weight: 3,
            },
            Weighted {
                id: "minecraft:stone_pickaxe",
                weight: 3,
            },
            Weighted {
                id: "minecraft:stone_axe",
                weight: 3,
            },
            Weighted {
                id: "minecraft:stone_shovel",
                weight: 3,
            },
            Weighted {
                id: "minecraft:iron_sword",
                weight: 1,
            },
            Weighted {
                id: "minecraft:iron_pickaxe",
                weight: 1,
            },
            Weighted {
                id: "minecraft:iron_axe",
                weight: 1,
            },
            Weighted {
                id: "minecraft:iron_shovel",
                weight: 1,
            },
        ],
        ranged: &[Weighted {
            id: "minecraft:bow",
            weight: 1,
        }],
    },
    WeaponStage {
        melee: &[
            Weighted {
                id: "minecraft:golden_sword",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_pickaxe",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_axe",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_shovel",
                weight: 1,
            },
            Weighted {
                id: "minecraft:iron_sword",
                weight: 3,
            },
            Weighted {
                id: "minecraft:iron_pickaxe",
                weight: 3,
            },
            Weighted {
                id: "minecraft:iron_axe",
                weight: 3,
            },
            Weighted {
                id: "minecraft:iron_shovel",
                weight: 3,
            },
            Weighted {
                id: "minecraft:diamond_axe",
                weight: 2,
            },
            Weighted {
                id: "minecraft:diamond_shovel",
                weight: 2,
            },
        ],
        ranged: &[Weighted {
            id: "minecraft:bow",
            weight: 1,
        }],
    },
    WeaponStage {
        melee: &[
            Weighted {
                id: "minecraft:golden_sword",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_pickaxe",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_axe",
                weight: 1,
            },
            Weighted {
                id: "minecraft:golden_shovel",
                weight: 1,
            },
            Weighted {
                id: "minecraft:iron_sword",
                weight: 3,
            },
            Weighted {
                id: "minecraft:iron_pickaxe",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_axe",
                weight: 3,
            },
            Weighted {
                id: "minecraft:iron_shovel",
                weight: 2,
            },
            Weighted {
                id: "minecraft:diamond_sword",
                weight: 2,
            },
            Weighted {
                id: "minecraft:diamond_pickaxe",
                weight: 2,
            },
            Weighted {
                id: "minecraft:diamond_axe",
                weight: 2,
            },
            Weighted {
                id: "minecraft:diamond_shovel",
                weight: 2,
            },
        ],
        ranged: &[Weighted {
            id: "minecraft:bow",
            weight: 1,
        }],
    },
    WeaponStage {
        melee: &[
            Weighted {
                id: "minecraft:iron_sword",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_pickaxe",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_axe",
                weight: 2,
            },
            Weighted {
                id: "minecraft:iron_shovel",
                weight: 2,
            },
            Weighted {
                id: "minecraft:diamond_sword",
                weight: 3,
            },
            Weighted {
                id: "minecraft:diamond_pickaxe",
                weight: 2,
            },
            Weighted {
                id: "minecraft:diamond_axe",
                weight: 3,
            },
            Weighted {
                id: "minecraft:diamond_shovel",
                weight: 2,
            },
        ],
        ranged: &[Weighted {
            id: "minecraft:bow",
            weight: 1,
        }],
    },
];

pub const POTIONS: [PotionStage; 5] = [
    PotionStage {
        chance_per_mille: 0,
        rolls_min: 0,
        rolls_max: 0,
        effects: &[],
        guaranteed: &[],
    },
    PotionStage {
        chance_per_mille: 0,
        rolls_min: 0,
        rolls_max: 0,
        effects: &[],
        guaranteed: &[],
    },
    PotionStage {
        chance_per_mille: 150,
        rolls_min: 1,
        rolls_max: 1,
        effects: &[
            PotionEntry {
                effect: "minecraft:strength",
                duration: 6000,
                amplifier_min: 1,
                amplifier_max: 1,
                weight: 1,
            },
            PotionEntry {
                effect: "minecraft:speed",
                duration: 6000,
                amplifier_min: 1,
                amplifier_max: 1,
                weight: 1,
            },
        ],
        guaranteed: &[],
    },
    PotionStage {
        chance_per_mille: 300,
        rolls_min: 1,
        rolls_max: 3,
        effects: &[
            PotionEntry {
                effect: "minecraft:strength",
                duration: 6000,
                amplifier_min: 1,
                amplifier_max: 2,
                weight: 2,
            },
            PotionEntry {
                effect: "minecraft:speed",
                duration: 6000,
                amplifier_min: 1,
                amplifier_max: 2,
                weight: 1,
            },
            PotionEntry {
                effect: "minecraft:fire_resistance",
                duration: 6000,
                amplifier_min: 0,
                amplifier_max: 0,
                weight: 1,
            },
            PotionEntry {
                effect: "minecraft:absorption",
                duration: 6000,
                amplifier_min: 1,
                amplifier_max: 3,
                weight: 2,
            },
        ],
        guaranteed: &[],
    },
    PotionStage {
        chance_per_mille: 250,
        rolls_min: 1,
        rolls_max: 3,
        effects: &[
            PotionEntry {
                effect: "minecraft:strength",
                duration: 6000,
                amplifier_min: 1,
                amplifier_max: 2,
                weight: 2,
            },
            PotionEntry {
                effect: "minecraft:speed",
                duration: 6000,
                amplifier_min: 2,
                amplifier_max: 2,
                weight: 1,
            },
            PotionEntry {
                effect: "minecraft:absorption",
                duration: 6000,
                amplifier_min: 2,
                amplifier_max: 4,
                weight: 2,
            },
        ],
        guaranteed: &[PotionEntry {
            effect: "minecraft:fire_resistance",
            duration: 6000,
            amplifier_min: 0,
            amplifier_max: 0,
            weight: 1,
        }],
    },
];

pub const SPAWN_RATES: [SpawnRates; 5] = [
    SpawnRates {
        delay_min: 200,
        delay_max: 400,
        amount_min: 1,
        amount_max: 2,
    },
    SpawnRates {
        delay_min: 200,
        delay_max: 300,
        amount_min: 1,
        amount_max: 3,
    },
    SpawnRates {
        delay_min: 180,
        delay_max: 240,
        amount_min: 1,
        amount_max: 3,
    },
    SpawnRates {
        delay_min: 180,
        delay_max: 240,
        amount_min: 1,
        amount_max: 3,
    },
    SpawnRates {
        delay_min: 260,
        delay_max: 400,
        amount_min: 2,
        amount_max: 3,
    },
];
