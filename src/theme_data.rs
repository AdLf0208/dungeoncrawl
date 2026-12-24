// Generated from the cached jar by tools/gen_themes.py - do not edit by hand.
// Jar SHA-256 853cd59208f17c25188a419b48d1a9fed3acebf676bb1ddd026fa4e7fb56dad4.

use crate::tables::{Choice, Decoration, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Provider {
    pub role: Role,
    pub choices: &'static [Choice],
}

/// One weighted entry of a theme pool: an index into [`THEMES`] or
/// [`SECONDARY_THEMES`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weight {
    pub key: u16,
    pub weight: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub key: &'static str,
    pub providers: &'static [Provider],
    pub decorations: &'static [Decoration],
    /// The theme's own secondary-theme pool (`secondary_theme` in its JSON).
    pub secondary: &'static [Weight],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecondaryTheme {
    pub key: &'static str,
    pub providers: &'static [Provider],
}

/// Every carried primary theme (21), `vanilla/default` first.
pub const THEMES: &[Theme] = &[
    Theme {
        key: "dungeoncrawl:vanilla/default",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 10,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 10,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 10,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 8,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 10,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 8,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 4,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 4,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_wall",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_wall",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:catacombs/crumbled",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:gravel",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:gravel",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 4,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:gravel",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:basalt",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_basalt",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:basalt",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:gravel",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:basalt",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 4,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[Choice {
                    block: "minecraft:mossy_stone_brick_wall",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:air",
                    weight: 1,
                }],
            },
        ],
        decorations: &[Decoration {
            kind: crate::tables::DecorationKind::Vines,
            block: "minecraft:vine",
            chance_per_mille: 500,
        }],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:hell/roguelike",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 200,
                    },
                    Choice {
                        block: "minecraft:netherrack",
                        weight: 20,
                    },
                    Choice {
                        block: "minecraft:soul_sand",
                        weight: 15,
                    },
                    Choice {
                        block: "minecraft:nether_wart_block",
                        weight: 10,
                    },
                    Choice {
                        block: "minecraft:coal_block",
                        weight: 5,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 200,
                    },
                    Choice {
                        block: "minecraft:netherrack",
                        weight: 20,
                    },
                    Choice {
                        block: "minecraft:soul_sand",
                        weight: 15,
                    },
                    Choice {
                        block: "minecraft:nether_wart_block",
                        weight: 10,
                    },
                    Choice {
                        block: "minecraft:coal_block",
                        weight: 5,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 200,
                    },
                    Choice {
                        block: "minecraft:netherrack",
                        weight: 20,
                    },
                    Choice {
                        block: "minecraft:soul_sand",
                        weight: 15,
                    },
                    Choice {
                        block: "minecraft:nether_wart_block",
                        weight: 10,
                    },
                    Choice {
                        block: "minecraft:coal_block",
                        weight: 5,
                    },
                    Choice {
                        block: "minecraft:red_nether_bricks",
                        weight: 50,
                    },
                    Choice {
                        block: "minecraft:redstone_block",
                        weight: 5,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:obsidian",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Stairs,
                choices: &[Choice {
                    block: "minecraft:nether_brick_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[Choice {
                    block: "minecraft:nether_brick_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 200,
                    },
                    Choice {
                        block: "minecraft:netherrack",
                        weight: 20,
                    },
                    Choice {
                        block: "minecraft:soul_sand",
                        weight: 15,
                    },
                    Choice {
                        block: "minecraft:nether_wart_block",
                        weight: 10,
                    },
                    Choice {
                        block: "minecraft:coal_block",
                        weight: 5,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[Choice {
                    block: "minecraft:nether_brick_slab",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[Choice {
                    block: "minecraft:nether_brick_slab",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Wall,
                choices: &[Choice {
                    block: "minecraft:nether_brick_wall",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:lava",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:vanilla/andesite",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:polished_andesite",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_andesite",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_andesite",
                        weight: 4,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_andesite",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:andesite_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_andesite_stairs",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[Choice {
                    block: "minecraft:polished_andesite_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:andesite",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_andesite",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:andesite_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:polished_andesite_slab",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[Choice {
                    block: "minecraft:polished_andesite_slab",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:andesite_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone_wall",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:vanilla/badlands/default",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:red_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_red_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:red_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_red_sandstone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:chiseled_red_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:red_sand",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:cut_red_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_red_sandstone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:red_sandstone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:smooth_red_sandstone_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:red_sandstone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:smooth_red_sandstone_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:red_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_red_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:smooth_red_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:red_sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_red_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:red_sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_red_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[Choice {
                    block: "minecraft:red_sandstone_wall",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:air",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:vanilla/bricks",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:polished_granite",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:bricks",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:granite_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_granite_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:brick_stairs",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:polished_granite_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:granite_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[Choice {
                    block: "minecraft:brick_wall",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:vanilla/bricks_2",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:polished_granite",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:polished_granite",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:bricks",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:granite_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_granite_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:brick_stairs",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:granite_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_granite_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:brick_stairs",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:polished_granite_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:granite_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:polished_granite_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:granite_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[Choice {
                    block: "minecraft:brick_wall",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:vanilla/catacombs/ancient",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:gravel",
                        weight: 4,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 4,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_wall",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[Decoration {
            kind: crate::tables::DecorationKind::Vines,
            block: "minecraft:vine",
            chance_per_mille: 350,
        }],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:vanilla/catacombs/bricks",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[Choice {
                    block: "minecraft:bricks",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:red_terracotta",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:obsidian",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:bricks",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[Choice {
                    block: "minecraft:brick_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[Choice {
                    block: "minecraft:brick_slab",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_wall",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[Decoration {
            kind: crate::tables::DecorationKind::Vines,
            block: "minecraft:vine",
            chance_per_mille: 350,
        }],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:vanilla/catacombs/crumbled_floor",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:gravel",
                        weight: 8,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 16,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 12,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_wall",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[Decoration {
            kind: crate::tables::DecorationKind::Vines,
            block: "minecraft:vine",
            chance_per_mille: 350,
        }],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:vanilla/catacombs/mossy",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:gravel",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_wall",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_wall",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:vanilla/catacombs/overgrown",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:gravel",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_wall",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[Decoration {
            kind: crate::tables::DecorationKind::Vines,
            block: "minecraft:vine",
            chance_per_mille: 350,
        }],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:vanilla/desert/default",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:sand",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:smooth_sandstone_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:smooth_sandstone_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:smooth_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[Choice {
                    block: "minecraft:sandstone_wall",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:air",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[Weight { key: 9, weight: 1 }],
    },
    Theme {
        key: "dungeoncrawl:vanilla/desert/diorite",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[Choice {
                    block: "minecraft:polished_diorite",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:sand",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:polished_diorite",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Stairs,
                choices: &[Choice {
                    block: "minecraft:sandstone_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[Choice {
                    block: "minecraft:polished_diorite_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[Choice {
                    block: "minecraft:sandstone_wall",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:air",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[Weight { key: 10, weight: 1 }],
    },
    Theme {
        key: "dungeoncrawl:vanilla/desert/granite",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[Choice {
                    block: "minecraft:polished_granite",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:sand",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:polished_granite",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Stairs,
                choices: &[Choice {
                    block: "minecraft:sandstone_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[Choice {
                    block: "minecraft:polished_granite_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[Choice {
                    block: "minecraft:sandstone_wall",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:air",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[Weight { key: 11, weight: 1 }],
    },
    Theme {
        key: "dungeoncrawl:vanilla/desert/terracotta",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:yellow_glazed_terracotta",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:sand",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:smooth_sandstone_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:smooth_sandstone_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:smooth_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[Choice {
                    block: "minecraft:sandstone_wall",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:air",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[Weight { key: 9, weight: 1 }],
    },
    Theme {
        key: "dungeoncrawl:vanilla/hell/checked_floor",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:red_nether_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:red_nether_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[Choice {
                    block: "minecraft:netherrack",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_wall",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_wall",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:nether_brick_fence",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:lava",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[Weight { key: 12, weight: 1 }],
    },
    Theme {
        key: "dungeoncrawl:vanilla/hell/default",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:red_nether_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[Choice {
                    block: "minecraft:netherrack",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_wall",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_wall",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:nether_brick_fence",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:lava",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[Weight { key: 12, weight: 1 }],
    },
    Theme {
        key: "dungeoncrawl:vanilla/hell/mossy",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:obsidian",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_cobblestone_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone_wall",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_wall",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[Decoration {
            kind: crate::tables::DecorationKind::Vines,
            block: "minecraft:vine",
            chance_per_mille: 350,
        }],
        secondary: &[Weight { key: 7, weight: 1 }],
    },
    Theme {
        key: "dungeoncrawl:vanilla/jungle/default",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 4,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 4,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 4,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 4,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:gravel",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_wall",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_wall",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[Decoration {
            kind: crate::tables::DecorationKind::Vines,
            block: "minecraft:vine",
            chance_per_mille: 350,
        }],
        secondary: &[],
    },
    Theme {
        key: "dungeoncrawl:vanilla/mountains/default",
        providers: &[
            Provider {
                role: Role::Generic,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 4,
                    },
                ],
            },
            Provider {
                role: Role::Solid,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 4,
                    },
                ],
            },
            Provider {
                role: Role::Floor,
                choices: &[
                    Choice {
                        block: "minecraft:light_blue_terracotta",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:white_terracotta",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:smooth_stone",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Stairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::SolidStairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 4,
                    },
                ],
            },
            Provider {
                role: Role::Slab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::SolidSlab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::Wall,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_brick_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_brick_wall",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::Fencing,
                choices: &[Choice {
                    block: "minecraft:iron_bars",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fluid,
                choices: &[Choice {
                    block: "minecraft:water",
                    weight: 1,
                }],
            },
        ],
        decorations: &[],
        secondary: &[],
    },
];

/// Every carried secondary theme (16), `vanilla/oak` first.
pub const SECONDARY_THEMES: &[SecondaryTheme] = &[
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/oak",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:oak_log",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:oak_trapdoor",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:oak_door",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[Choice {
                    block: "minecraft:oak_planks",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[Choice {
                    block: "minecraft:oak_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[Choice {
                    block: "minecraft:oak_slab",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:oak_fence",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:oak_fence_gate",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:oak_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:oak_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:catacombs/crumbled",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:basalt",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:iron_door",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:gravel",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:basalt",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 3,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:stone_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:stone_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:hell/roguelike",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:magma_block",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:iron_trapdoor",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:iron_door",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 200,
                    },
                    Choice {
                        block: "minecraft:netherrack",
                        weight: 20,
                    },
                    Choice {
                        block: "minecraft:soul_sand",
                        weight: 15,
                    },
                    Choice {
                        block: "minecraft:nether_wart_block",
                        weight: 10,
                    },
                    Choice {
                        block: "minecraft:coal_block",
                        weight: 5,
                    },
                ],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[Choice {
                    block: "minecraft:nether_brick_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[Choice {
                    block: "minecraft:nether_brick_slab",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:nether_brick_fence",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:crimson_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:crimson_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/acacia",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:acacia_log",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:acacia_trapdoor",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:acacia_door",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[Choice {
                    block: "minecraft:acacia_planks",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[Choice {
                    block: "minecraft:acacia_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[Choice {
                    block: "minecraft:acacia_slab",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:acacia_fence",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:acacia_fence_gate",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:acacia_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:acacia_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/badlands/default",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:smooth_red_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_red_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:red_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_red_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_red_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[
                    Choice {
                        block: "minecraft:red_sandstone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:smooth_red_sandstone_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[
                    Choice {
                        block: "minecraft:red_sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_red_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:oak_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:oak_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/birch",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:birch_log",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:birch_trapdoor",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:birch_door",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[Choice {
                    block: "minecraft:birch_planks",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[Choice {
                    block: "minecraft:birch_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[Choice {
                    block: "minecraft:birch_slab",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:birch_fence",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:birch_fence_gate",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:birch_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:birch_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/catacombs/mossy",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:iron_trapdoor",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:iron_door",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fence,
                choices: &[
                    Choice {
                        block: "minecraft:stone_brick_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:cobblestone_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_wall",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_wall",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:stone_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:stone_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/catacombs/overgrown",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:iron_trapdoor",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:iron_door",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:cobblestone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cobblestone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_stairs",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cobblestone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_slab",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::Fence,
                choices: &[
                    Choice {
                        block: "minecraft:stone_brick_wall",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cobblestone_wall",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:mossy_stone_brick_wall",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:mossy_cobblestone_wall",
                        weight: 2,
                    },
                ],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:stone_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:stone_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/dark_oak",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:dark_oak_log",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:dark_oak_trapdoor",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:dark_oak_door",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[Choice {
                    block: "minecraft:dark_oak_planks",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[Choice {
                    block: "minecraft:dark_oak_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[Choice {
                    block: "minecraft:dark_oak_slab",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:dark_oak_fence",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:dark_oak_fence_gate",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:dark_oak_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:dark_oak_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/desert/default",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:smooth_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:smooth_sandstone_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:oak_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:oak_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/desert/diorite",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:diorite",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_diorite",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[
                    Choice {
                        block: "minecraft:diorite_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_diorite_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:oak_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:oak_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/desert/granite",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[
                    Choice {
                        block: "minecraft:granite",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_granite",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:chiseled_sandstone",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[
                    Choice {
                        block: "minecraft:granite_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:polished_granite_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[
                    Choice {
                        block: "minecraft:sandstone_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cut_sandstone_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:oak_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:oak_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/hell/default",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:magma_block",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:nether_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_bricks",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_stairs",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[
                    Choice {
                        block: "minecraft:nether_brick_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:red_nether_brick_slab",
                        weight: 1,
                    },
                ],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:nether_brick_fence",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:cave_air",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:stone_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:stone_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/jungle",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:jungle_log",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:jungle_trapdoor",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:jungle_door",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[Choice {
                    block: "minecraft:jungle_planks",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[Choice {
                    block: "minecraft:jungle_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[Choice {
                    block: "minecraft:jungle_slab",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:jungle_fence",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:jungle_fence_gate",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:jungle_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:jungle_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/mountains/default",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:smooth_stone",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:spruce_trapdoor",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:spruce_door",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_bricks",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:cracked_stone_bricks",
                        weight: 2,
                    },
                    Choice {
                        block: "minecraft:stone_bricks",
                        weight: 4,
                    },
                ],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_brick_stairs",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_stairs",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[
                    Choice {
                        block: "minecraft:mossy_stone_brick_slab",
                        weight: 1,
                    },
                    Choice {
                        block: "minecraft:stone_brick_slab",
                        weight: 3,
                    },
                ],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:spruce_fence",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:spruce_fence_gate",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:stone_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:stone_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
    SecondaryTheme {
        key: "dungeoncrawl:vanilla/spruce",
        providers: &[
            Provider {
                role: Role::Pillar,
                choices: &[Choice {
                    block: "minecraft:spruce_log",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Trapdoor,
                choices: &[Choice {
                    block: "minecraft:spruce_trapdoor",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Door,
                choices: &[Choice {
                    block: "minecraft:spruce_door",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Material,
                choices: &[Choice {
                    block: "minecraft:spruce_planks",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialStairs,
                choices: &[Choice {
                    block: "minecraft:spruce_stairs",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialSlab,
                choices: &[Choice {
                    block: "minecraft:spruce_slab",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::Fence,
                choices: &[Choice {
                    block: "minecraft:spruce_fence",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::FenceGate,
                choices: &[Choice {
                    block: "minecraft:spruce_fence_gate",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialButton,
                choices: &[Choice {
                    block: "minecraft:spruce_button",
                    weight: 1,
                }],
            },
            Provider {
                role: Role::MaterialPressurePlate,
                choices: &[Choice {
                    block: "minecraft:spruce_pressure_plate",
                    weight: 1,
                }],
            },
        ],
    },
];

/// The biome mapping's default primary pool.
pub const PRIMARY_DEFAULT: &[Weight] = &[
    Weight { key: 0, weight: 2 },
    Weight { key: 5, weight: 1 },
    Weight { key: 6, weight: 1 },
    Weight { key: 3, weight: 2 },
];

/// Biome id -> weighted primary theme pool (`theming/mappings/primary`).
pub const PRIMARY_MAPPING: &[(&str, &[Weight])] = &[
    ("minecraft:badlands", &[Weight { key: 4, weight: 1 }]),
    ("minecraft:bamboo_jungle", &[Weight { key: 19, weight: 1 }]),
    (
        "minecraft:desert",
        &[
            Weight { key: 12, weight: 1 },
            Weight { key: 14, weight: 1 },
            Weight { key: 13, weight: 1 },
        ],
    ),
    ("minecraft:eroded_badlands", &[Weight { key: 4, weight: 1 }]),
    (
        "minecraft:frozen_peaks",
        &[Weight { key: 20, weight: 2 }, Weight { key: 0, weight: 1 }],
    ),
    (
        "minecraft:grove",
        &[Weight { key: 20, weight: 2 }, Weight { key: 0, weight: 1 }],
    ),
    (
        "minecraft:jagged_peaks",
        &[Weight { key: 20, weight: 2 }, Weight { key: 0, weight: 1 }],
    ),
    ("minecraft:jungle", &[Weight { key: 19, weight: 1 }]),
    (
        "minecraft:old_growth_pine_taiga",
        &[Weight { key: 20, weight: 1 }, Weight { key: 0, weight: 2 }],
    ),
    (
        "minecraft:old_growth_spruce_taiga",
        &[Weight { key: 20, weight: 1 }, Weight { key: 0, weight: 2 }],
    ),
    (
        "minecraft:snowy_slopes",
        &[Weight { key: 20, weight: 2 }, Weight { key: 0, weight: 1 }],
    ),
    (
        "minecraft:snowy_taiga",
        &[Weight { key: 20, weight: 1 }, Weight { key: 0, weight: 2 }],
    ),
    ("minecraft:sparse_jungle", &[Weight { key: 19, weight: 1 }]),
    (
        "minecraft:stony_peaks",
        &[Weight { key: 20, weight: 2 }, Weight { key: 0, weight: 1 }],
    ),
    ("minecraft:swamp", &[Weight { key: 10, weight: 1 }]),
    (
        "minecraft:taiga",
        &[Weight { key: 20, weight: 1 }, Weight { key: 0, weight: 2 }],
    ),
    (
        "minecraft:windswept_forest",
        &[Weight { key: 20, weight: 2 }, Weight { key: 0, weight: 1 }],
    ),
    (
        "minecraft:windswept_gravelly_hills",
        &[Weight { key: 20, weight: 2 }, Weight { key: 0, weight: 1 }],
    ),
    (
        "minecraft:windswept_hills",
        &[Weight { key: 20, weight: 2 }, Weight { key: 0, weight: 1 }],
    ),
    ("minecraft:wooded_badlands", &[Weight { key: 4, weight: 1 }]),
];

/// The biome mapping's default secondary pool.
pub const SECONDARY_DEFAULT: &[Weight] =
    &[Weight { key: 0, weight: 3 }, Weight { key: 15, weight: 1 }];

/// Biome id -> weighted secondary theme pool (`theming/mappings/secondary`).
pub const SECONDARY_MAPPING: &[(&str, &[Weight])] = &[
    ("minecraft:badlands", &[Weight { key: 4, weight: 1 }]),
    ("minecraft:bamboo_jungle", &[Weight { key: 13, weight: 1 }]),
    ("minecraft:birch_forest", &[Weight { key: 5, weight: 1 }]),
    ("minecraft:dark_forest", &[Weight { key: 8, weight: 1 }]),
    ("minecraft:desert", &[Weight { key: 9, weight: 1 }]),
    ("minecraft:eroded_badlands", &[Weight { key: 4, weight: 1 }]),
    ("minecraft:flower_forest", &[Weight { key: 5, weight: 1 }]),
    (
        "minecraft:frozen_peaks",
        &[Weight { key: 14, weight: 3 }, Weight { key: 15, weight: 1 }],
    ),
    (
        "minecraft:grove",
        &[Weight { key: 14, weight: 3 }, Weight { key: 15, weight: 1 }],
    ),
    (
        "minecraft:jagged_peaks",
        &[Weight { key: 14, weight: 3 }, Weight { key: 15, weight: 1 }],
    ),
    ("minecraft:jungle", &[Weight { key: 13, weight: 1 }]),
    (
        "minecraft:old_growth_birch_forest",
        &[Weight { key: 5, weight: 1 }],
    ),
    (
        "minecraft:old_growth_pine_taiga",
        &[Weight { key: 15, weight: 1 }],
    ),
    (
        "minecraft:old_growth_spruce_taiga",
        &[Weight { key: 15, weight: 1 }],
    ),
    ("minecraft:savanna", &[Weight { key: 3, weight: 1 }]),
    ("minecraft:savanna_plateau", &[Weight { key: 3, weight: 1 }]),
    (
        "minecraft:snowy_slopes",
        &[Weight { key: 14, weight: 3 }, Weight { key: 15, weight: 1 }],
    ),
    ("minecraft:snowy_taiga", &[Weight { key: 15, weight: 1 }]),
    ("minecraft:sparse_jungle", &[Weight { key: 13, weight: 1 }]),
    (
        "minecraft:stony_peaks",
        &[Weight { key: 14, weight: 3 }, Weight { key: 15, weight: 1 }],
    ),
    ("minecraft:taiga", &[Weight { key: 15, weight: 1 }]),
    (
        "minecraft:windswept_forest",
        &[Weight { key: 14, weight: 3 }, Weight { key: 15, weight: 1 }],
    ),
    (
        "minecraft:windswept_gravelly_hills",
        &[Weight { key: 14, weight: 3 }, Weight { key: 15, weight: 1 }],
    ),
    (
        "minecraft:windswept_hills",
        &[Weight { key: 14, weight: 3 }, Weight { key: 15, weight: 1 }],
    ),
    (
        "minecraft:windswept_savanna",
        &[Weight { key: 3, weight: 1 }],
    ),
    ("minecraft:wooded_badlands", &[Weight { key: 4, weight: 1 }]),
];

/// Primary themes of the upper catacombs pool (layer 2).
pub const UPPER_CATACOMBS_PRIMARY: &[Weight] = &[Weight { key: 10, weight: 1 }];

/// Secondary themes of the upper catacombs pool (layer 2).
pub const UPPER_CATACOMBS_SECONDARY: &[Weight] = &[Weight { key: 6, weight: 1 }];

/// Primary themes of the catacombs pool (layer 3).
pub const CATACOMBS_PRIMARY: &[Weight] = &[Weight { key: 11, weight: 1 }];

/// Secondary themes of the catacombs pool (layer 3).
pub const CATACOMBS_SECONDARY: &[Weight] = &[Weight { key: 7, weight: 1 }];

/// Primary themes of the hell pool (layer 4+).
pub const HELL_PRIMARY: &[Weight] = &[Weight { key: 2, weight: 1 }];

/// Secondary themes of the hell pool (layer 4+).
pub const HELL_SECONDARY: &[Weight] = &[Weight { key: 2, weight: 1 }];
