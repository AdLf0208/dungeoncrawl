//! The pure rule: one carried model, the jar's default theme, deterministic picks.
//!
//! No `mod_api` type appears here: `tables` is generated from the jar and every
//! number in this module is proved by `cargo test` alone. `support.rs` is the
//! thin adapter that hands the answer to the game's `StructurePiece`.

use crate::model_data;
use crate::tables::{self, Choice, Role};

/// A source of whole-number random picks, in the terms the game's structure
/// random already answers.
pub trait Rng {
    /// A pick in `[0, bound)`; 0 when `bound` is 0.
    fn int(&mut self, bound: usize) -> usize;

    /// A draw in `[0, 1)`, the stream's `nextFloat` where it has one.
    fn float(&mut self) -> f32 {
        self.int(1 << 24) as f32 / (1u32 << 24) as f32
    }
}

/// A deterministic stream, so the tests and the readout need no game.
#[derive(Clone, Debug)]
pub struct SplitMix(u64);

impl SplitMix {
    /// A stream from one seed.
    pub fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e37_79b9_7f4a_7c15)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

impl Rng for SplitMix {
    fn int(&mut self, bound: usize) -> usize {
        if bound == 0 {
            return 0;
        }
        (self.next_u64() % bound as u64) as usize
    }
}

/// One themed block the structure writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    /// World position, including the piece's origin.
    pub pos: [i32; 3],
    /// The block id the carried theme chose.
    pub block: &'static str,
}

/// Every block the carried themes name, once, in generated theme order.
pub fn theme_blocks() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for theme in theme_data::THEMES {
        for provider in theme.providers {
            for choice in provider.choices {
                if !out.contains(&choice.block) {
                    out.push(choice.block);
                }
            }
        }
        for decoration in theme.decorations {
            if !out.contains(&decoration.block) {
                out.push(decoration.block);
            }
        }
    }
    for theme in theme_data::SECONDARY_THEMES {
        for provider in theme.providers {
            for choice in provider.choices {
                if !out.contains(&choice.block) {
                    out.push(choice.block);
                }
            }
        }
    }
    out
}

/// The resolved state-table index for one block id a model may write.
pub fn state_index(block: &str) -> Option<usize> {
    all_block_names().iter().position(|name| *name == block)
}

/// The parsed readout for `/dungeoncrawl status`.
pub fn status_lines() -> Vec<String> {
    let blocks = all_block_names();
    let entries: usize = model_data::POOLS
        .iter()
        .map(|pools| {
            crate::selector::Pool::ALL
                .iter()
                .map(|pool| pool.entries(pools).len())
                .sum::<usize>()
        })
        .sum();
    let decorations: usize = theme_data::THEMES
        .iter()
        .map(|theme| theme.decorations.len())
        .sum();
    vec![
        format!("type: {MOD_ID}:dungeon"),
        format!(
            "model: connector, 125 positions, {} themed",
            tables::CONNECTOR.len() - 45
        ),
        format!(
            "theme: {DEFAULT_THEME_KEY}, {} blocks",
            theme_blocks().len()
        ),
        format!(
            "themes: {} primary, {} secondary carried",
            theme_data::THEMES.len(),
            theme_data::SECONDARY_THEMES.len()
        ),
        format!("blocks: {} block ids", blocks.len()),
        format!("roles: {}", tables::CONNECTOR_ROLES.len()),
        format!(
            "model pools: {} layers, {} entries, {} models",
            model_data::POOLS.len(),
            entries,
            model_data::MODELS.len()
        ),
        format!("decorations: {decorations} carried"),
    ]
}

/// The mod id, which is also the structure type's namespace.
const MOD_ID: &str = "dungeoncrawl";

// ---------------------------------------------------------------------------
// Slice 10: the jar's theming system (Theme, SecondaryTheme, biome mapping).
// ---------------------------------------------------------------------------

use crate::theme_data::{self, SecondaryTheme, Theme, Weight};

/// The jar's fallback primary theme key (`Theme.PRIMARY_THEME_FALLBACK`).
pub const DEFAULT_THEME_KEY: &str = "dungeoncrawl:vanilla/default";
/// The jar's fallback secondary theme key (`Theme.SECONDARY_THEME_FALLBACK`).
pub const DEFAULT_SECONDARY_KEY: &str = "dungeoncrawl:vanilla/oak";

/// The index of a primary theme by its jar key.
pub fn theme_index(key: &str) -> Option<u16> {
    theme_data::THEMES
        .iter()
        .position(|theme| theme.key == key)
        .and_then(|index| u16::try_from(index).ok())
}

/// The index of a secondary theme by its jar key.
pub fn secondary_index(key: &str) -> Option<u16> {
    theme_data::SECONDARY_THEMES
        .iter()
        .position(|theme| theme.key == key)
        .and_then(|index| u16::try_from(index).ok())
}

/// The carried `vanilla/default` theme, the jar's built-in fallback.
pub fn default_theme() -> &'static Theme {
    theme(0)
}

/// The carried `vanilla/oak` secondary theme, the jar's built-in fallback.
pub fn default_secondary() -> &'static SecondaryTheme {
    secondary(0)
}

/// One primary theme by index; an unknown index is the jar's fallback theme.
pub fn theme(index: u16) -> &'static Theme {
    theme_data::THEMES
        .get(usize::from(index))
        .unwrap_or(&theme_data::THEMES[0])
}

/// One secondary theme by index; an unknown index is the jar's fallback theme.
pub fn secondary(index: u16) -> &'static SecondaryTheme {
    theme_data::SECONDARY_THEMES
        .get(usize::from(index))
        .unwrap_or(&theme_data::SECONDARY_THEMES[0])
}

/// One weighted draw from a pool of theme indexes (0 when the pool is empty).
fn weighted(pool: &[Weight], rng: &mut dyn Rng) -> u16 {
    if pool.is_empty() {
        return 0;
    }
    let total: u32 = pool.iter().map(|entry| entry.weight).sum();
    let mut pick = rng.int(total as usize) as u32;
    for entry in pool {
        if pick < entry.weight {
            return entry.key;
        }
        pick -= entry.weight;
    }
    pool[0].key
}

/// The weighted primary pool one biome maps to (`Theme.BIOME_TO_THEME`).
pub fn primary_pool(biome: &str) -> &'static [Weight] {
    theme_data::PRIMARY_MAPPING
        .iter()
        .find(|(name, _)| *name == biome)
        .map(|(_, pool)| *pool)
        .unwrap_or(theme_data::PRIMARY_DEFAULT)
}

/// The weighted secondary pool one biome maps to.
pub fn secondary_pool(biome: &str) -> &'static [Weight] {
    theme_data::SECONDARY_MAPPING
        .iter()
        .find(|(name, _)| *name == biome)
        .map(|(_, pool)| *pool)
        .unwrap_or(theme_data::SECONDARY_DEFAULT)
}

/// The primary theme a biome selects, the jar's `Theme.randomTheme`.
pub fn theme_for_biome(biome: &str, rng: &mut dyn Rng) -> u16 {
    weighted(primary_pool(biome), rng)
}

/// The secondary theme a biome selects, the jar's `Theme.randomSecondaryTheme`.
pub fn secondary_for_biome(biome: &str, rng: &mut dyn Rng) -> u16 {
    weighted(secondary_pool(biome), rng)
}

/// The secondary theme of a primary theme: the theme's own pool when it has
/// one, else the biome's mapping, else the mapping's default pool.
pub fn secondary_for(primary: u16, biome: Option<&str>, rng: &mut dyn Rng) -> u16 {
    let theme = theme(primary);
    if !theme.secondary.is_empty() {
        return weighted(theme.secondary, rng);
    }
    match biome {
        Some(biome) => secondary_for_biome(biome, rng),
        None => weighted(theme_data::SECONDARY_DEFAULT, rng),
    }
}

/// One theme pair: the primary and secondary theme indexes.
pub type Pair = (u16, u16);

/// The theme pairs one dungeon rolls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Themes {
    pub top: Pair,
    pub upper: Pair,
    pub catacombs: Pair,
    pub hell: Pair,
}

/// Roll one dungeon's theme pairs in the jar's `DungeonBuilder.determineThemes`
/// order: the top theme (biome mapping), its secondary, the upper catacombs,
/// the catacombs, the lower catacombs and hell pools. `biome` is the start's
/// biome name when the caller has one (`None` from the structure context, whose
/// biome identity is opaque, so the jar's default pool applies).
pub fn roll_themes(biome: Option<&str>, rng: &mut dyn Rng) -> Themes {
    roll_themes_with(biome, None, rng)
}

/// The same roll with an optional forced top pair: the jar's
/// `determineThemes` keeps a theme the caller already assigned
/// (`SpawnDungeonCommand` sets both before it runs) and does not draw it, so
/// the two top draws are skipped; the lower pools are drawn as usual.
pub fn roll_themes_with(
    biome: Option<&str>,
    forced_top: Option<Pair>,
    rng: &mut dyn Rng,
) -> Themes {
    let top = match forced_top {
        Some(pair) => pair,
        None => {
            let primary = match biome {
                Some(biome) => theme_for_biome(biome, rng),
                None => weighted(theme_data::PRIMARY_DEFAULT, rng),
            };
            (primary, secondary_for(primary, biome, rng))
        }
    };
    let upper = (
        weighted(theme_data::UPPER_CATACOMBS_PRIMARY, rng),
        weighted(theme_data::UPPER_CATACOMBS_SECONDARY, rng),
    );
    let catacombs = (
        weighted(theme_data::CATACOMBS_PRIMARY, rng),
        weighted(theme_data::CATACOMBS_SECONDARY, rng),
    );
    let hell = (
        weighted(theme_data::HELL_PRIMARY, rng),
        weighted(theme_data::HELL_SECONDARY, rng),
    );
    Themes {
        top,
        upper,
        catacombs,
        hell,
    }
}

/// The theme pair of one layer, the jar's `postProcessDungeon` switch: layers
/// 0-1 the top theme, 2 the upper catacombs, 3 the catacombs, 4+ hell.
pub fn layer_themes(themes: Themes, layer: i32) -> Pair {
    match layer {
        2 => themes.upper,
        3 => themes.catacombs,
        4.. => themes.hell,
        _ => themes.top,
    }
}

// ---------------------------------------------------------------------------
// Slice 11: the jar's four custom command argument types. `ThemeArgument`,
// `SecondaryThemeArgument`, `DungeonModelArgument` and
// `ModelBlockDefinitionArgument` each read a resource id and refuse an unknown
// one with their own message; their completions are the carried keys.
// ---------------------------------------------------------------------------

/// The jar's `ResourceLocation.read` canonical form: a missing namespace is
/// `minecraft`.
pub fn canonical_id(input: &str) -> String {
    if input.contains(':') {
        input.to_owned()
    } else {
        format!("minecraft:{input}")
    }
}

/// The carried keys of `all` that start with `prefix`, a completion list.
fn matching<'a>(prefix: &str, all: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    all.filter(|key| key.starts_with(prefix)).collect()
}

/// `ThemeArgument.parse`: a carried primary theme, else `Unknown theme: <id>`.
pub fn parse_theme_argument(input: &str) -> Result<u16, String> {
    let id = canonical_id(input);
    theme_index(&id).ok_or_else(|| format!("Unknown theme: {id}"))
}

/// `SecondaryThemeArgument.parse`: a carried secondary theme, else the jar's
/// `Unknown secondary theme: <id>`.
pub fn parse_secondary_argument(input: &str) -> Result<u16, String> {
    let id = canonical_id(input);
    secondary_index(&id).ok_or_else(|| format!("Unknown secondary theme: {id}"))
}

/// `DungeonModelArgument.parse`: a carried model key, else `Unknown model: <id>`.
pub fn parse_model_argument(input: &str) -> Result<u16, String> {
    let id = canonical_id(input);
    u16::try_from(
        crate::model_data::MODELS
            .iter()
            .position(|model| model.key == id)
            .ok_or_else(|| format!("Unknown model: {id}"))?,
    )
    .map_err(|_| format!("Unknown model: {id}"))
}

/// `ModelBlockDefinitionArgument.parse`: a carried definition id, else
/// `Unknown block definition: <id>`.
pub fn parse_definition_argument(input: &str) -> Result<usize, String> {
    let id = canonical_id(input);
    crate::definitions::DEFINITIONS
        .iter()
        .position(|definition| definition.key == id)
        .ok_or_else(|| format!("Unknown block definition: {id}"))
}

/// The carried primary theme keys a completion prefix matches.
pub fn theme_suggestions(prefix: &str) -> Vec<&'static str> {
    matching(prefix, theme_data::THEMES.iter().map(|theme| theme.key))
}

/// The carried secondary theme keys a completion prefix matches.
pub fn secondary_suggestions(prefix: &str) -> Vec<&'static str> {
    matching(
        prefix,
        theme_data::SECONDARY_THEMES.iter().map(|theme| theme.key),
    )
}

/// The carried model keys a completion prefix matches.
pub fn model_suggestions(prefix: &str) -> Vec<&'static str> {
    matching(
        prefix,
        crate::model_data::MODELS.iter().map(|model| model.key),
    )
}

/// The carried block definition ids a completion prefix matches.
pub fn definition_suggestions(prefix: &str) -> Vec<&'static str> {
    matching(
        prefix,
        crate::definitions::DEFINITIONS
            .iter()
            .map(|definition| definition.key),
    )
}

#[cfg(test)]
mod argument_tests {
    use super::*;

    /// Each type accepts a carried id and returns its index.
    #[test]
    fn every_argument_type_accepts_a_carried_id() {
        let desert = theme_index("dungeoncrawl:vanilla/desert/default").expect("carried");
        assert_eq!(
            parse_theme_argument("dungeoncrawl:vanilla/desert/default"),
            Ok(desert)
        );
        let birch = secondary_index("dungeoncrawl:vanilla/birch").expect("carried");
        assert_eq!(
            parse_secondary_argument("dungeoncrawl:vanilla/birch"),
            Ok(birch)
        );
        let model = crate::model_data::MODELS
            .iter()
            .position(|m| m.key == "dungeoncrawl:default/room/spawner_room_2")
            .expect("carried") as u16;
        assert_eq!(
            parse_model_argument("dungeoncrawl:default/room/spawner_room_2"),
            Ok(model)
        );
        assert_eq!(
            parse_definition_argument("dungeoncrawl:default_with_lava"),
            Ok(1)
        );
    }

    /// Each type refuses an unknown id with the jar's own message.
    #[test]
    fn every_argument_type_refuses_an_unknown_id() {
        assert_eq!(
            parse_theme_argument("dungeoncrawl:nope/nope"),
            Err("Unknown theme: dungeoncrawl:nope/nope".to_owned())
        );
        assert_eq!(
            parse_secondary_argument("dungeoncrawl:nope"),
            Err("Unknown secondary theme: dungeoncrawl:nope".to_owned())
        );
        assert_eq!(
            parse_model_argument("dungeoncrawl:nope"),
            Err("Unknown model: dungeoncrawl:nope".to_owned())
        );
        assert_eq!(
            parse_definition_argument("dungeoncrawl:nope"),
            Err("Unknown block definition: dungeoncrawl:nope".to_owned())
        );
    }

    /// `ResourceLocation.read` prefixes a missing namespace with `minecraft`.
    #[test]
    fn a_missing_namespace_is_minecraft() {
        assert_eq!(
            canonical_id("vanilla/desert/default"),
            "minecraft:vanilla/desert/default"
        );
        assert_eq!(canonical_id("dungeoncrawl:default"), "dungeoncrawl:default");
        assert_eq!(
            parse_theme_argument("vanilla/desert/default"),
            Err("Unknown theme: minecraft:vanilla/desert/default".to_owned())
        );
    }

    /// The completions are the carried keys that start with the typed prefix.
    #[test]
    fn the_argument_suggestions_prefix_filter_the_carried_keys() {
        let desert = theme_suggestions("dungeoncrawl:vanilla/desert");
        assert!(desert.len() >= 3, "{desert:?}");
        assert!(
            desert
                .iter()
                .all(|key| key.starts_with("dungeoncrawl:vanilla/desert"))
        );
        assert!(theme_suggestions("minecraft:").is_empty());
        assert!(!secondary_suggestions("dungeoncrawl:vanilla/").is_empty());
        assert!(!model_suggestions("dungeoncrawl:default/").is_empty());
        assert_eq!(
            definition_suggestions("dungeoncrawl:default"),
            vec!["dungeoncrawl:default", "dungeoncrawl:default_with_lava"]
        );
    }
}

/// The primary theme's provider for one model role (`Theme::get*`).
pub fn theme_provider(theme: &Theme, role: Role) -> Option<&'static [Choice]> {
    let wanted = match role {
        Role::SolidFloor | Role::LooseGround => Role::Floor,
        Role::GenericOrFencing => Role::Generic,
        other => other,
    };
    theme
        .providers
        .iter()
        .find(|p| p.role == wanted)
        .map(|p| p.choices)
}

/// The secondary theme's provider for one model role (`SecondaryTheme::get*`).
pub fn secondary_provider(secondary: &SecondaryTheme, role: Role) -> Option<&'static [Choice]> {
    secondary
        .providers
        .iter()
        .find(|p| p.role == role)
        .map(|p| p.choices)
}

/// Whether the jar reads a role from the secondary theme (`DungeonModelBlockType`).
pub fn secondary_role(role: Role) -> bool {
    matches!(
        role,
        Role::Pillar
            | Role::MaterialStairs
            | Role::Trapdoor
            | Role::Door
            | Role::Fence
            | Role::FenceGate
            | Role::MaterialSlab
            | Role::MaterialButton
            | Role::MaterialPressurePlate
            | Role::Material
    )
}

/// The provider for one role, from whichever theme the jar's block type names.
pub fn provider(
    theme: &Theme,
    secondary: &SecondaryTheme,
    role: Role,
) -> Option<&'static [Choice]> {
    if secondary_role(role) {
        secondary_provider(secondary, role)
    } else {
        theme_provider(theme, role)
    }
}

/// One weighted choice from a theme provider.
fn draw(choices: &[Choice], rng: &mut dyn Rng) -> &'static str {
    let total: u32 = choices.iter().map(|c| c.weight).sum();
    let mut pick = rng.int(total as usize) as u32;
    let mut chosen = choices[0].block;
    for choice in choices {
        if pick < choice.weight {
            chosen = choice.block;
            break;
        }
        pick -= choice.weight;
    }
    chosen
}

/// Place a model's themed blocks at `origin`, drawing one weighted choice per
/// role block. `Air` and `Other` write nothing: the jar leaves those positions
/// to the world it is generated into.
pub fn place(
    origin: [i32; 3],
    model: &[tables::ModelBlock],
    theme: &Theme,
    secondary: &SecondaryTheme,
    rng: &mut dyn Rng,
) -> Vec<Placed> {
    let mut out = Vec::with_capacity(model.len());
    for block in model {
        let Some(choices) = provider(theme, secondary, block.role) else {
            continue;
        };
        out.push(Placed {
            pos: [
                origin[0] + block.pos[0],
                origin[1] + block.pos[1],
                origin[2] + block.pos[2],
            ],
            block: draw(choices, rng),
        });
    }
    out
}

/// Place a model at `origin` rotated by `quarter_turns` clockwise around the
/// vertical axis. The model's footprint is read from its own block positions,
/// so a 9x5x7 corridor turned once occupies 7x5x9.
pub fn place_rotated(
    origin: [i32; 3],
    model: &[tables::ModelBlock],
    quarter_turns: u8,
    theme: &Theme,
    secondary: &SecondaryTheme,
    rng: &mut dyn Rng,
) -> Vec<Placed> {
    let turns = quarter_turns % 4;
    let width = model.iter().map(|b| b.pos[0]).max().unwrap_or(0) + 1;
    let length = model.iter().map(|b| b.pos[2]).max().unwrap_or(0) + 1;
    let mut out = Vec::with_capacity(model.len());
    for block in model {
        let Some(choices) = provider(theme, secondary, block.role) else {
            continue;
        };
        let [x, y, z] = block.pos;
        let pos = match turns {
            1 => [length - 1 - z, y, x],
            2 => [width - 1 - x, y, length - 1 - z],
            3 => [z, y, width - 1 - x],
            _ => [x, y, z],
        };
        out.push(Placed {
            pos: [origin[0] + pos[0], origin[1] + pos[1], origin[2] + pos[2]],
            block: draw(choices, rng),
        });
    }
    out
}

/// The block a role writes when the carried theme has no provider for it: the
/// jar's fixed types (a chest, and the secondary-theme stand-ins this port does
/// not carry a secondary theme for). A model block's own `resourceName` wins
/// over this when it has one.
pub fn fixed_block(role: Role) -> Option<&'static str> {
    Some(match role {
        Role::Chest => "minecraft:chest",
        Role::Fence => "minecraft:oak_fence",
        Role::Trapdoor => "minecraft:oak_trapdoor",
        Role::Door => "minecraft:oak_door",
        Role::FenceGate => "minecraft:oak_fence_gate",
        Role::MaterialButton => "minecraft:stone_button",
        Role::MaterialPressurePlate => "minecraft:stone_pressure_plate",
        Role::Skull => "minecraft:skeleton_skull",
        Role::Carpet => "minecraft:white_carpet",
        _ => return None,
    })
}

/// The fixed blocks [`fixed_block`] can name, for the state table.
pub const FIXED_BLOCKS: [&str; 9] = [
    "minecraft:chest",
    "minecraft:oak_fence",
    "minecraft:oak_trapdoor",
    "minecraft:oak_door",
    "minecraft:oak_fence_gate",
    "minecraft:stone_button",
    "minecraft:stone_pressure_plate",
    "minecraft:skeleton_skull",
    "minecraft:white_carpet",
];

/// Blocks the model feature placements write, for the state table: the jar's
/// fixed feature blocks, its crop table and the carpet colour table.
pub const FEATURE_BLOCKS: [&str; 21] = [
    "minecraft:tnt",
    "minecraft:quartz_block",
    "minecraft:cave_air",
    "minecraft:water",
    "minecraft:lava",
    "minecraft:potatoes",
    "minecraft:wheat",
    "minecraft:carrots",
    "minecraft:beetroots",
    "minecraft:orange_carpet",
    "minecraft:magenta_carpet",
    "minecraft:light_blue_carpet",
    "minecraft:yellow_carpet",
    "minecraft:lime_carpet",
    "minecraft:pink_carpet",
    "minecraft:cyan_carpet",
    "minecraft:blue_carpet",
    "minecraft:purple_carpet",
    "minecraft:green_carpet",
    "minecraft:brown_carpet",
    "minecraft:red_carpet",
];

/// One weighted draw for `role` from the carried themes, the jar's
/// `BlockStateProvider.get`: `None` when the role has no provider.
pub fn draw_role(
    theme: &Theme,
    secondary: &SecondaryTheme,
    role: Role,
    rng: &mut dyn Rng,
) -> Option<&'static str> {
    provider(theme, secondary, role).map(|choices| draw(choices, rng))
}

/// Whether a model role writes a block at all (`Air` never does).
pub fn role_writes(theme: &Theme, secondary: &SecondaryTheme, role: Role) -> bool {
    provider(theme, secondary, role).is_some() || fixed_block(role).is_some()
}

/// Every block id a model can write, in a stable order: the carried theme's
/// blocks first, then the models' own resource names and the fixed role blocks.
pub fn all_block_names() -> Vec<&'static str> {
    let mut out = theme_blocks();
    for name in model_data::EXTRA_BLOCKS
        .iter()
        .chain(FIXED_BLOCKS.iter())
        .chain(FEATURE_BLOCKS.iter())
    {
        if !out.contains(name) {
            out.push(name);
        }
    }
    out
}

/// One weighted draw from the carried theme's provider for `role`: the block a
/// model block of that role writes (`None` when the theme has no provider).
pub fn theme_block(
    theme: &Theme,
    secondary: &SecondaryTheme,
    role: Role,
    rng: &mut dyn Rng,
) -> Option<&'static str> {
    provider(theme, secondary, role).map(|choices| draw(choices, rng))
}

/// One local model block at `quarter_turns`, rotated inside the model's
/// declared width/length. No offset is added: a caller places it itself
/// (`DungeonModelBlock.worldPos`).
pub fn model_local_pos(model: &model_data::Model, quarter_turns: u8, pos: [i16; 3]) -> [i32; 3] {
    let turns = quarter_turns % 4;
    let width = i32::from(model.width);
    let length = i32::from(model.length);
    let x = i32::from(pos[0]);
    let y = i32::from(pos[1]);
    let z = i32::from(pos[2]);
    match turns {
        1 => [length - 1 - z, y, x],
        2 => [width - 1 - x, y, length - 1 - z],
        3 => [z, y, width - 1 - x],
        _ => [x, y, z],
    }
}

/// The model's own offset at `quarter_turns`: swapped for odd turns when the
/// JSON says `rotate`.
pub fn model_offset(model: &model_data::Model, quarter_turns: u8) -> [i16; 3] {
    if quarter_turns % 2 == 1 {
        model.rotated_offset
    } else {
        model.offset
    }
}

/// `Orientation.getOppositeRotationFromFacing`: the jar's `Rotation` ordinal
/// for each open node side (N/E/S/W → 90/180/270/0).
pub const CONNECTOR_JAR_ROTATIONS: [u8; 4] = [1, 2, 3, 0];

/// `DungeonNodeConnector.adjustPositionAndBounds`: the connector's re-centred
/// world origin and bounding-box extent `[x, y, z]` from its ring position,
/// the jar's `Rotation` ordinal, and the model's length and height. For
/// `Rotation.NONE`/`CLOCKWISE_180` the z origin shifts by `-(length-3)/2` and
/// the box is `5 × height × length`; for `CLOCKWISE_90`/`COUNTERCLOCKWISE_90`
/// the x origin shifts by `-(length-3)/2` and the box is `length × height × 5`.
#[must_use]
pub fn connector_adjust(
    ring: [i32; 3],
    jar_rotation: u8,
    length: i32,
    height: i32,
) -> ([i32; 3], [i32; 3]) {
    let shift = (length - 3) / 2;
    match jar_rotation % 4 {
        0 | 2 => ([ring[0], ring[1], ring[2] - shift], [5, height, length]),
        _ => ([ring[0] - shift, ring[1], ring[2]], [length, height, 5]),
    }
}

/// The world position of one local model block at `quarter_turns`: the block is
/// rotated inside the model's declared width/length, then the model's own
/// offset (swapped for odd turns when the JSON says `rotate`) is added.
pub fn model_pos(
    origin: [i32; 3],
    model: &model_data::Model,
    quarter_turns: u8,
    pos: [i16; 3],
) -> [i32; 3] {
    let local = model_local_pos(model, quarter_turns, pos);
    let offset = model_offset(model, quarter_turns);
    [
        origin[0] + local[0] + i32::from(offset[0]),
        origin[1] + local[1] + i32::from(offset[1]),
        origin[2] + local[2] + i32::from(offset[2]),
    ]
}

/// One corner sample of the jar's ground scan: `Dungeon.minHeight` walks eight
/// rings around the chunk centre and takes the lowest corner of each.
pub const GROUND_RINGS: i32 = 8;
/// The distance between two rings (`i * 5` blocks).
pub const GROUND_STEP: i32 = 5;
/// `Dungeon.findGenerationPoint` refuses a dungeon under this margin.
pub const MIN_GROUND_MARGIN: i32 = 45;
/// The jar starts the dungeon this far below the lowest ground.
pub const ENTRY_DEPTH: i32 = 24;
/// `DungeonBuilder.build` refuses a start below this y.
pub const MIN_START_Y: i32 = 16;
/// The entrance piece sits one layer spacing above layer 0
/// (`DungeonBuilder.build`: `startPos.y + 9`).
pub const ENTRANCE_OFFSET: i32 = 9;

/// Why a site cannot hold a dungeon. The jar returns an empty optional at both
/// checks; the port names the check so the refusal is readable in game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryRefusal {
    /// `minGroundHeight - minY` is under [`MIN_GROUND_MARGIN`].
    Margin { margin: i32 },
    /// The start would be below [`MIN_START_Y`].
    StartHeight { start: i32 },
}

impl EntryRefusal {
    /// The one-line refusal the status command prints.
    pub fn message(self) -> String {
        match self {
            EntryRefusal::Margin { margin } => format!(
                "ground margin {margin} < {MIN_GROUND_MARGIN}: the dungeon needs {MIN_GROUND_MARGIN} blocks above the world bottom (Dungeon.findGenerationPoint)"
            ),
            EntryRefusal::StartHeight { start } => {
                format!("entry height {start} < {MIN_START_Y} (DungeonBuilder.build)")
            }
        }
    }
}

/// `DungeonFeatures`' corridor side-room chance: 7.5 % per corridor.
pub const CORRIDOR_SIDE_ROOM_CHANCE: f32 = 0.075;

/// The jar's `rand.nextFloat() < 0.075` roll for a corridor side room.
pub fn corridor_side_room_rolls(draw: f32) -> bool {
    draw < CORRIDOR_SIDE_ROOM_CHANCE
}

#[cfg(test)]
mod corridor_side_room_tests {
    use super::*;

    #[test]
    fn the_corridor_side_room_roll_is_the_jars_seven_and_a_half_percent() {
        assert!(corridor_side_room_rolls(0.0));
        assert!(corridor_side_room_rolls(0.074));
        assert!(
            !corridor_side_room_rolls(0.075),
            "nextFloat < 0.075 is strict"
        );
        assert!(!corridor_side_room_rolls(0.5));
    }
}

/// The four corners of every ring the jar scans around the chunk centre.
pub fn ground_samples(center_x: i32, center_z: i32) -> Vec<[i32; 2]> {
    let mut out = Vec::with_capacity((GROUND_RINGS * 4) as usize);
    for ring in 1..=GROUND_RINGS {
        let size = ring * GROUND_STEP;
        for (dx, dz) in [(-size, -size), (size, -size), (-size, size), (size, size)] {
            out.push([center_x + dx, center_z + dz]);
        }
    }
    out
}

/// The lowest height of the scan (`Dungeon.minHeight`).
pub fn min_ground_height(center: i32, samples: &[i32]) -> i32 {
    samples.iter().copied().fold(center, i32::min)
}

/// The dungeon's start y: `minGroundHeight - 24`, refused under the jar's
/// 45-block margin or below y 16.
pub fn entry_height(min_ground_height: i32, min_y: i32) -> Result<i32, EntryRefusal> {
    let margin = min_ground_height - min_y;
    if margin < MIN_GROUND_MARGIN {
        return Err(EntryRefusal::Margin { margin });
    }
    let start = min_ground_height - ENTRY_DEPTH;
    if start < MIN_START_Y {
        return Err(EntryRefusal::StartHeight { start });
    }
    Ok(start)
}

/// The entrance piece's y on a layer (`startPos.y + 9`).
pub fn entrance_y(layer_y: i32) -> i32 {
    layer_y + ENTRANCE_OFFSET
}

/// How many staircase-layer blocks the entrance column writes: one per block
/// from the entrance up to the surface.
pub fn entrance_levels(entrance_y: i32, surface: i32) -> usize {
    usize::try_from(surface.saturating_sub(entrance_y)).unwrap_or(0)
}

/// The entrance column's rotation one level up (clockwise quarter turns).
pub fn column_rotation(level: i32) -> u8 {
    u8::try_from(level.rem_euclid(4)).unwrap_or(0)
}

/// `DungeonEntrance.rotatedOffset`: the entrance model's JSON offset rotated
/// with the column's final rotation.
pub fn entrance_offset(offset: [i16; 3], quarter_turns: u8, width: i16, length: i16) -> [i32; 3] {
    let x = i32::from(offset[0]);
    let y = i32::from(offset[1]);
    let z = i32::from(offset[2]);
    let width = i32::from(width);
    let length = i32::from(length);
    match quarter_turns % 4 {
        1 => [-length - z + 1, y, x],
        2 => [-width - x + 1, y, -length - z + 1],
        3 => [z, y, -width - x + 1],
        _ => [x, y, z],
    }
}

/// A block a per-role model placed: world position, block id, whether it is
/// a chest (the piece then attaches its loot block entity), the model's
/// quarter turns and the block's NBT properties in the model's own frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelPlaced {
    pub pos: [i32; 3],
    pub block: &'static str,
    pub chest: bool,
    pub turns: u8,
    pub props: &'static [model_data::Prop],
}

/// Place one per-role model at `origin`, rotated by `quarter_turns`. When the
/// model enables variation, `variation` picks the carpet colour the jar's
/// block factory would (`None` keeps each block's declared choice).
pub fn place_model(
    origin: [i32; 3],
    model: &model_data::Model,
    quarter_turns: u8,
    variation: Option<&[u8; 8]>,
    theme: &Theme,
    secondary: &SecondaryTheme,
    rng: &mut dyn Rng,
) -> Vec<ModelPlaced> {
    let offset = model_offset(model, quarter_turns);
    place_model_at(
        origin,
        [
            i32::from(offset[0]),
            i32::from(offset[1]),
            i32::from(offset[2]),
        ],
        model,
        quarter_turns,
        variation,
        theme,
        secondary,
        rng,
    )
}

/// The same placement with an explicit offset: `DungeonEntrance` rotates its
/// model's offset with the column instead of the JSON `rotate` swap.
#[expect(
    clippy::too_many_arguments,
    reason = "one placement call: the model frame, the offset and the theme it draws from"
)]
pub fn place_model_at(
    origin: [i32; 3],
    offset: [i32; 3],
    model: &model_data::Model,
    quarter_turns: u8,
    variation: Option<&[u8; 8]>,
    theme: &Theme,
    secondary: &SecondaryTheme,
    rng: &mut dyn Rng,
) -> Vec<ModelPlaced> {
    let mut out = Vec::with_capacity(model.blocks.len());
    for block in model.blocks {
        let block_id = if block.role == Role::Carpet
            && let Some(variation) = variation
        {
            carpet_variant(variation)
        } else {
            match provider(theme, secondary, block.role) {
                Some(choices) => draw(choices, rng),
                None if !block.name.is_empty() => block.name,
                None => match fixed_block(block.role) {
                    Some(fixed) => fixed,
                    None => continue,
                },
            }
        };
        let local = model_local_pos(model, quarter_turns, block.pos);
        out.push(ModelPlaced {
            pos: [
                origin[0] + local[0] + offset[0],
                origin[1] + local[1] + offset[1],
                origin[2] + local[2] + offset[2],
            ],
            block: block_id,
            chest: block.role == Role::Chest,
            turns: quarter_turns % 4,
            props: block.props,
        });
    }
    out
}

// ---------------------------------------------------------------------------
// Slice 14: the jar's pillar generator (`DungeonPiece.placeBlock` /
// `PillarGenerator`): a model block at local y 0 whose below cell does not
// occlude grows a column down to the first occluding cell, and a fancy pillar
// caps it with top-half stairs.
// ---------------------------------------------------------------------------

/// `DungeonModelBlockType.isExpandable`: the types the downwards path (the
/// entrance) grows a pillar from.
pub fn role_expandable(role: Role) -> bool {
    matches!(
        role,
        Role::Solid
            | Role::Generic
            | Role::SolidPillar
            | Role::SolidFloor
            | Role::Pillar
            | Role::Material
    )
}

/// `DungeonModelBlockType.isPillar`: the types the fancy path queues.
pub fn role_pillar(role: Role) -> bool {
    matches!(role, Role::SolidPillar | Role::Pillar)
}

/// `DungeonCorridor`/`DungeonNodeConnector.hasPillarAt`: every sixth block
/// along one axis and every third along the other, the axes following the
/// piece's rotation.
#[expect(
    clippy::manual_is_multiple_of,
    reason = "i32::is_multiple_of is not in this toolchain's std (rust 1.99.1)"
)]
pub fn has_pillar_at(rotation: u8, pos: [i32; 3]) -> bool {
    if rotation % 2 == 0 {
        pos[0] % 6 == 0 && pos[2] % 3 == 0
    } else {
        pos[0] % 3 == 0 && pos[2] % 6 == 0
    }
}

/// `PillarGenerator.generateSimplePillar`: every cell from `start` downwards
/// while y > 0, up to (not including) the first occluding cell.
pub fn pillar_cells(
    start: [i32; 3],
    mut is_occluding: impl FnMut([i32; 3]) -> bool,
) -> Vec<[i32; 3]> {
    let mut cells = Vec::new();
    let mut y = start[1];
    while y > 0 {
        let pos = [start[0], y, start[2]];
        if is_occluding(pos) {
            break;
        }
        cells.push(pos);
        y -= 1;
    }
    cells
}

/// `PillarGenerator.placeTopStair`'s condition: an empty cell whose above cell
/// occludes gets the cap.
pub fn cap_stair_target(is_empty: bool, above_occludes: bool) -> bool {
    is_empty && above_occludes
}

// ---------------------------------------------------------------------------
// Slice 7: DungeonDecoration. The carried `vanilla/default` theme declares no
// decorations, so the rule is unit-tested against fixture themes only.
// ---------------------------------------------------------------------------

/// A local model cell that tests as solid: the piece's own placed blocks plus
/// whatever the world already holds at that cell.
pub type Solid<'a> = &'a mut dyn FnMut([i32; 3]) -> bool;

/// The model's footprint after `quarter_turns` (width and length swap on odd
/// turns; the jar's decoration loops read exactly these).
pub fn rotated_dims(model: &model_data::Model, quarter_turns: u8) -> (i32, i32, i32) {
    let width = i32::from(model.width);
    let height = i32::from(model.height);
    let length = i32::from(model.length);
    if quarter_turns % 2 == 1 {
        (length, height, width)
    } else {
        (width, height, length)
    }
}

/// The cells one theme decoration would fill on one model.
///
/// The four kinds are the jar's `DungeonDecoration` factories, simplified to
/// what a mod hook can express: `Vines` fills empty cells with a solid
/// neighbour, `Floor` the cell above a floor block, `FloorNextToSolid` the
/// cell above a floor block with a solid horizontal neighbour, and `Scattered`
/// an interior empty cell with any solid neighbour. Every candidate is gated by
/// the theme's chance (per mille, so the rule carries no float).
pub fn decoration_targets(
    model: &model_data::Model,
    decoration: tables::Decoration,
    quarter_turns: u8,
    solid: Solid<'_>,
    rng: &mut dyn Rng,
) -> Vec<[i32; 3]> {
    let (width, height, length) = rotated_dims(model, quarter_turns);
    let mut out = Vec::new();
    let chance = |rng: &mut dyn Rng| (rng.int(1000) as u32) < decoration.chance_per_mille;
    match decoration.kind {
        tables::DecorationKind::Vines => {
            for x in 0..width {
                for y in 0..height {
                    for z in 0..length {
                        let pos = [x, y, z];
                        if solid(pos) {
                            continue;
                        }
                        let neighbour = solid([x - 1, y, z])
                            || solid([x + 1, y, z])
                            || solid([x, y, z - 1])
                            || solid([x, y, z + 1])
                            || solid([x, y + 1, z]);
                        if neighbour && chance(rng) {
                            out.push(pos);
                        }
                    }
                }
            }
        }
        tables::DecorationKind::Floor | tables::DecorationKind::FloorNextToSolid => {
            let next_to_solid = decoration.kind == tables::DecorationKind::FloorNextToSolid;
            for block in model.blocks {
                if block.role != Role::Floor || i32::from(block.pos[1]) >= height - 1 {
                    continue;
                }
                let above = [
                    i32::from(block.pos[0]),
                    i32::from(block.pos[1]) + 1,
                    i32::from(block.pos[2]),
                ];
                if solid(above) || !solid([above[0], above[1] - 1, above[2]]) {
                    continue;
                }
                if next_to_solid
                    && !(solid([above[0] - 1, above[1], above[2]])
                        || solid([above[0] + 1, above[1], above[2]])
                        || solid([above[0], above[1], above[2] - 1])
                        || solid([above[0], above[1], above[2] + 1]))
                {
                    continue;
                }
                if chance(rng) {
                    out.push(above);
                }
            }
        }
        tables::DecorationKind::Scattered => {
            for x in 1..width - 1 {
                for y in 0..height {
                    for z in 1..length - 1 {
                        let pos = [x, y, z];
                        if solid(pos) {
                            continue;
                        }
                        let neighbour = solid([x - 1, y, z])
                            || solid([x + 1, y, z])
                            || solid([x, y, z - 1])
                            || solid([x, y, z + 1])
                            || solid([x, y + 1, z]);
                        if neighbour && chance(rng) {
                            out.push(pos);
                        }
                    }
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Slice 2: the jar's six custom loot functions (pure rule).
// ---------------------------------------------------------------------------

use crate::loot_tables;

/// The six ids the jar registers in `Loot.registerLootFunctions`.
pub const FN_IDS: [&str; 6] = [
    "dungeoncrawl:enchanted_book",
    "dungeoncrawl:material_blocks",
    "dungeoncrawl:random_item",
    "dungeoncrawl:random_potion",
    "dungeoncrawl:shield",
    "dungeoncrawl:suspicious_stew",
];

/// What a custom loot function writes onto `LootStack`. Every value is a plain
/// id or integer; `support.rs` turns it into the SDK's typed fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Loot {
    pub item: &'static str,
    pub count: i32,
    pub enchantments: Vec<(&'static str, i32)>,
    pub potion: Option<&'static str>,
    pub stew: Vec<(&'static str, i32)>,
    pub name: Option<String>,
}

/// One weighted pick from a jar treasure pool.
fn pick<'a>(picks: &'a [loot_tables::Pick], rng: &mut dyn Rng) -> &'a str {
    let total: u32 = picks.iter().map(|p| p.1).sum();
    let mut n = rng.int(total as usize) as u32;
    for (item, weight) in picks {
        if n < *weight {
            return item;
        }
        n -= weight;
    }
    picks[0].0
}

/// Resolve one function id. `loot_level` is clamped to 0..=4 as the jar's
/// constructors do; `seed` is the loot roll's own random, so the answer is
/// repeatable without a game.
///
/// The jar calls `EnchantmentHelper.enchantItem` for books, shields and the
/// enchanted share of `random_item`. The pin exposes no enchanting helper to a
/// loot-function hook, so those three write a carried enchantment from the
/// jar's own `unbreaking`/`mending`/`vanishing_curse` vocabulary instead; the
/// item choice, chances, ranges and stew effect table are the jar's. Banner
/// patterns and the five custom potion effects need components the SDK's
/// `LootStack` cannot patch from a hook, so the custom potions keep their
/// names and no effects (recorded as deviations in `notes.md`).
pub fn apply(kind: &str, loot_level: i32, seed: i64) -> Option<Loot> {
    let level = loot_level.clamp(0, 4) as usize;
    let mut rng = SplitMix::new(seed as u64);
    match kind {
        "dungeoncrawl:random_item" => {
            let item = pick(stage_pool(level as i32), &mut rng);
            let mut loot = Loot {
                item,
                count: 1,
                ..Loot::default()
            };
            // RandomItems.generate: 0.5 + 0.1 * lootLevel.
            if rng.int(1000) < 500 + 100 * level {
                loot.enchantments
                    .push(("minecraft:unbreaking", 1 + level as i32));
            }
            Some(loot)
        }
        "dungeoncrawl:material_blocks" => {
            // Range(16, 64) is inclusive at both ends. The jar falls back to
            // stone bricks when the chest carries no theme NBT; this port's
            // chest does not carry one, so the fallback is the honest answer.
            Some(Loot {
                item: "minecraft:stone_bricks",
                count: 16 + rng.int(64 - 16 + 1) as i32,
                ..Loot::default()
            })
        }
        "dungeoncrawl:random_potion" => {
            // TreasureItems.getRandomSpecialPotion: 40% vanilla, then Laudanum
            // at stage 0 or one of the five specials at later stages.
            let id = if rng.int(100) < 40 {
                loot_tables::POTIONS[rng.int(loot_tables::POTIONS.len())]
            } else if level == 0 {
                loot_tables::SPECIALS[0]
            } else {
                loot_tables::SPECIALS[rng.int(loot_tables::SPECIALS.len())]
            };
            let splash = id.contains("harming") || id.contains("poison");
            let name = match id {
                "minecraft:laudanum" => Some("Laudanum".to_owned()),
                "minecraft:animus" => Some("Animus".to_owned()),
                "minecraft:nectar" => Some("Nectar".to_owned()),
                "minecraft:luma" => Some("Luma".to_owned()),
                "minecraft:velocitas" => Some("Velocitas".to_owned()),
                _ => None,
            };
            // The five custom potions have no registered id in the SDK; only
            // the nine vanilla ones may be written as a potion component.
            let potion = if name.is_some() { None } else { Some(id) };
            Some(Loot {
                item: if splash {
                    "minecraft:splash_potion"
                } else {
                    "minecraft:potion"
                },
                count: 1,
                potion,
                name,
                ..Loot::default()
            })
        }
        "dungeoncrawl:shield" => {
            // RandomItems.createShield: one `f` gates both the unbreaking and
            // the mending roll, then vanishing curse is an independent 75%.
            let f = rng.int(10_000) as i32;
            let mut loot = Loot {
                item: "minecraft:shield",
                count: 1,
                ..Loot::default()
            };
            if f < 1200 + 200 * level as i32 {
                let (low, high) = loot_tables::UNBREAKING[level];
                loot.enchantments.push((
                    "minecraft:unbreaking",
                    low + rng.int((high - low + 1) as usize) as i32,
                ));
                if f < 400 + 100 * level as i32 {
                    loot.enchantments.push(("minecraft:mending", 1));
                }
                if rng.int(100) < 75 {
                    loot.enchantments.push(("minecraft:vanishing_curse", 1));
                }
            }
            Some(loot)
        }
        "dungeoncrawl:enchanted_book" => {
            // Upstream power 10 + 3 * level; one carried enchantment stands in
            // for the engine's full selection (see the note above).
            Some(Loot {
                item: "minecraft:book",
                count: 1,
                enchantments: vec![("minecraft:unbreaking", (1 + level as i32).min(3))],
                ..Loot::default()
            })
        }
        "dungeoncrawl:suspicious_stew" => {
            // SuspiciousStew.createEffectList: counter starts at rand.nextInt(2)
            // and advances by 1 + rand.nextInt(3) until the table is exhausted.
            let mut counter = rng.int(2) as i32;
            let mut stew = Vec::new();
            while counter < loot_tables::STEW.len() as i32 {
                stew.push(loot_tables::STEW[counter as usize]);
                counter += 1 + rng.int(3) as i32;
            }
            Some(Loot {
                item: "minecraft:suspicious_stew",
                count: 1,
                stew,
                ..Loot::default()
            })
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Slice 3: the remaining treasure family. The nine chest tables in the jar's
// loaded `loot_table/` path plus `forge`/`library` from its legacy plural path,
// and the `Loot.getLootTable` level -> table map. Stubs until the red tests are
// recorded; `support.rs` needs none of these, so no glue has been written yet.
// ---------------------------------------------------------------------------

/// The eleven chest table ids the jar declares (nine stage/special tables and
/// `forge`/`library`, carried under the singular path this pin loads).
pub const CHEST_TABLES: [&str; 11] = [
    "dungeoncrawl:chests/stage_1",
    "dungeoncrawl:chests/stage_2",
    "dungeoncrawl:chests/stage_3",
    "dungeoncrawl:chests/stage_4",
    "dungeoncrawl:chests/stage_5",
    "dungeoncrawl:chests/food",
    "dungeoncrawl:chests/secret_room",
    "dungeoncrawl:chests/supply",
    "dungeoncrawl:chests/treasure",
    "dungeoncrawl:chests/forge",
    "dungeoncrawl:chests/library",
];

/// `Loot.getLootTable`: the stage table for a loot level, or the jar's 10 %
/// vanilla detour when `roll` (a percentage, 0..100) is below 10.
pub fn chest_table_for_level(level: i32, roll: u32) -> &'static str {
    let vanilla = match level {
        0 => "minecraft:jungle_temple",
        1 | 2 => "minecraft:simple_dungeon",
        3 | 4 => "minecraft:stronghold_crossing",
        _ => "minecraft:stronghold_crossing",
    };
    if roll % 100 < 10 {
        return vanilla;
    }
    CHEST_TABLES[level.clamp(0, 4) as usize]
}

/// The jar treasure pool a loot level draws from (`treasure/stage_<n>.json`).
pub fn stage_pool(level: i32) -> &'static [loot_tables::Pick] {
    loot_tables::STAGES[level.clamp(0, 4) as usize]
}

#[cfg(test)]
mod treasure_tests {
    use super::*;

    #[test]
    fn all_eleven_jar_chest_tables_are_carried() {
        let want = [
            "dungeoncrawl:chests/stage_1",
            "dungeoncrawl:chests/stage_2",
            "dungeoncrawl:chests/stage_3",
            "dungeoncrawl:chests/stage_4",
            "dungeoncrawl:chests/stage_5",
            "dungeoncrawl:chests/food",
            "dungeoncrawl:chests/secret_room",
            "dungeoncrawl:chests/supply",
            "dungeoncrawl:chests/treasure",
            "dungeoncrawl:chests/forge",
            "dungeoncrawl:chests/library",
        ];
        assert_eq!(
            CHEST_TABLES.as_slice(),
            &want,
            "the carried table set is not the jar's"
        );
    }

    #[test]
    fn loot_level_1_maps_to_stage_2_with_the_jar_vanilla_detour() {
        assert_eq!(
            chest_table_for_level(1, 50),
            "dungeoncrawl:chests/stage_2",
            "level 1 must roll the jar's stage_2 table"
        );
        assert_eq!(
            chest_table_for_level(1, 9),
            "minecraft:simple_dungeon",
            "the jar's 10 % detour at level 1 is simple_dungeon"
        );
        assert_eq!(
            chest_table_for_level(0, 9),
            "minecraft:jungle_temple",
            "the jar's 10 % detour at level 0 is jungle_temple"
        );
    }

    #[test]
    fn stage_2_draws_from_the_second_jar_pool_not_the_first() {
        let second = stage_pool(1);
        assert!(
            second
                .iter()
                .any(|(id, _)| *id == "minecraft:chainmail_boots"),
            "stage_2 must carry the jar's chainmail entries"
        );
        assert!(
            !second
                .iter()
                .any(|(id, _)| *id == "minecraft:leather_boots"),
            "stage_2 must not draw from the stage_1 leather pool"
        );
        assert_eq!(
            second,
            loot_tables::STAGES[1],
            "stage_pool(1) is not stage_2"
        );
    }
}

#[cfg(test)]
mod loot_tests {
    use super::*;

    #[test]
    fn all_six_jar_function_ids_are_recognised_and_unknown_is_refused() {
        for kind in FN_IDS {
            assert!(apply(kind, 0, 1).is_some(), "{kind} is not handled");
        }
        assert!(apply("dungeoncrawl:not_a_function", 0, 1).is_none());
        assert!(apply("minecraft:set_count", 0, 1).is_none());
    }

    #[test]
    fn random_item_draws_only_from_the_carried_stage_pool() {
        let allowed: Vec<&str> = loot_tables::STAGES[0].iter().map(|p| p.0).collect();
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..40 {
            let loot = apply("dungeoncrawl:random_item", 0, seed).unwrap();
            assert!(
                allowed.contains(&loot.item),
                "{} is not in stage_1",
                loot.item
            );
            seen.insert(loot.item);
        }
        assert!(
            seen.len() > 1,
            "one seed produced every item: the roll is not random"
        );
    }

    #[test]
    fn material_blocks_count_is_in_the_jar_range() {
        for seed in 0..60 {
            let loot = apply("dungeoncrawl:material_blocks", 0, seed).unwrap();
            assert!(
                (16..=64).contains(&loot.count),
                "count {} outside Range(16, 64)",
                loot.count
            );
        }
    }

    #[test]
    fn suspicious_stew_uses_the_jar_effect_durations() {
        let loot = apply("dungeoncrawl:suspicious_stew", 0, 20261105).unwrap();
        assert!(
            !loot.stew.is_empty(),
            "the jar always adds at least one effect"
        );
        let first = loot.stew[0].0;
        assert!(
            first == "minecraft:regeneration" || first == "minecraft:weakness",
            "the jar's counter starts at 0 or 1, got {first}"
        );
        for (id, ticks) in &loot.stew {
            assert!(
                loot_tables::STEW.iter().any(|(e, t)| e == id && t == ticks),
                "{id} {ticks} is not a jar effect"
            );
        }
        assert_eq!(loot.item, "minecraft:suspicious_stew");
    }

    #[test]
    fn enchanted_book_power_scales_with_loot_level() {
        let low = apply("dungeoncrawl:enchanted_book", 0, 7).unwrap();
        let high = apply("dungeoncrawl:enchanted_book", 3, 7).unwrap();
        assert_eq!(low.item, "minecraft:book");
        assert!(!low.enchantments.is_empty());
        assert!(
            high.enchantments[0].1 > low.enchantments[0].1,
            "loot level 3 must enchant stronger than level 0"
        );
    }

    #[test]
    fn negative_loot_level_is_clamped_like_the_jar_constructor() {
        let negative = apply("dungeoncrawl:random_item", -5, 9).unwrap();
        assert_eq!(negative, apply("dungeoncrawl:random_item", 0, 9).unwrap());
    }
}

// ---------------------------------------------------------------------------
// Slice 4: monsters / spawners. The jar's stage tables, the monster and
// equipment rolls, the potion table and the spawner plan. Stubs until the red
// tests are recorded; `support.rs` needs the finished rules.
// ---------------------------------------------------------------------------

use crate::monsters;

/// The equipment slot a monster plan writes (the pin's `EquipmentSlot` names).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquipSlot {
    Head,
    Chest,
    Legs,
    Feet,
    Mainhand,
    Offhand,
}

/// One planned equipment write: a slot and the jar item id chosen for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Equip {
    pub slot: EquipSlot,
    pub item: &'static str,
}

/// One potion effect the jar would add: id, duration and amplifier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Potion {
    pub effect: &'static str,
    pub duration: i32,
    pub amplifier: i32,
}

/// The spawner a stage's NBT describes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpawnerPlan {
    pub entity: &'static str,
    pub marker: String,
    pub delay_min: u32,
    pub delay_max: u32,
    pub count: u32,
}

/// The stage index the jar clamps to `0..=4`.
pub fn stage_index(stage: i32) -> usize {
    stage.clamp(0, 4) as usize
}

/// The jar's `common`/`rare` entity pools for one stage.
pub fn entity_pools(stage: i32) -> (&'static [monsters::Weighted], &'static [monsters::Weighted]) {
    let s = stage_index(stage);
    (monsters::ENTITIES_COMMON[s], monsters::ENTITIES_RARE[s])
}

/// One weighted draw: `weight` is the jar's default-1 field.
fn weighted_pick(entries: &[monsters::Weighted], rng: &mut dyn Rng) -> Option<&'static str> {
    if entries.is_empty() {
        return None;
    }
    let total: u32 = entries.iter().map(|e| e.weight).sum();
    if total == 0 {
        return Some(entries[0].id);
    }
    let mut n = rng.int(total as usize) as u32;
    for entry in entries {
        if n < entry.weight {
            return Some(entry.id);
        }
        n -= entry.weight;
    }
    entries.last().map(|e| e.id)
}

/// `RandomMonster.randomMonster`: 10 % rare, falling back to common.
pub fn roll_entity(stage: i32, rng: &mut dyn Rng) -> &'static str {
    let (common, rare) = entity_pools(stage);
    if rng.int(100) < 10
        && let Some(id) = weighted_pick(rare, rng)
    {
        return id;
    }
    weighted_pick(common, rng).unwrap_or("minecraft:zombie")
}

/// The jar's `INVENTORY_ENTITIES` (Zombie, Husk, Wither Skeleton, Skeleton,
/// Stray, Bogged): the mobs it gives equipment to.
pub fn has_equipment(kind: &str) -> bool {
    matches!(
        kind,
        "minecraft:zombie"
            | "minecraft:husk"
            | "minecraft:wither_skeleton"
            | "minecraft:skeleton"
            | "minecraft:stray"
            | "minecraft:bogged"
    )
}

/// Whether `kind` takes the ranged weapon pool (`RANGED_INVENTORY_ENTITIES`).
pub fn uses_ranged(kind: &str) -> bool {
    matches!(
        kind,
        "minecraft:skeleton" | "minecraft:stray" | "minecraft:bogged"
    )
}

/// `RandomEquipment.createArmor` + main-hand weapon + the jar's 25 % offhand
/// shield. Armour chance per slot is `0.4 + 0.15 * stage`, compared in
/// thousandths because the rule carries no float.
pub fn roll_equipment(stage: i32, kind: &str, rng: &mut dyn Rng) -> Vec<Equip> {
    if !has_equipment(kind) {
        return Vec::new();
    }
    let s = stage_index(stage);
    let chance = 400 + 150 * s as u32;
    let armor = &monsters::ARMOR[s];
    let mut out = Vec::new();
    for (slot, pool) in [
        (EquipSlot::Head, armor.helmet),
        (EquipSlot::Chest, armor.chestplate),
        (EquipSlot::Legs, armor.leggings),
        (EquipSlot::Feet, armor.boots),
    ] {
        if (rng.int(1000) as u32) >= chance {
            continue;
        }
        if let Some(item) = weighted_pick(pool, rng) {
            out.push(Equip { slot, item });
        }
    }
    let weapons = &monsters::WEAPONS[s];
    let pool = if uses_ranged(kind) {
        weapons.ranged
    } else {
        weapons.melee
    };
    if let Some(item) = weighted_pick(pool, rng) {
        out.push(Equip {
            slot: EquipSlot::Mainhand,
            item,
        });
    }
    if rng.int(1000) < 250 {
        out.push(Equip {
            slot: EquipSlot::Offhand,
            item: "minecraft:shield",
        });
    }
    out
}

/// One potion-table entry: the weighted effect, then its amplifier draw.
fn roll_potion_entry(entry: &monsters::PotionEntry, rng: &mut dyn Rng) -> Potion {
    let amplifier = if entry.amplifier_max > entry.amplifier_min {
        entry.amplifier_min
            + rng.int((entry.amplifier_max - entry.amplifier_min + 1) as usize) as u32
    } else {
        entry.amplifier_min
    };
    Potion {
        effect: entry.effect,
        duration: entry.duration,
        amplifier: amplifier as i32,
    }
}

/// `RandomPotionEffect.createPotionEffects` for one stage: the chance roll,
/// `rolls` weighted entries (deduplicated by effect id like the jar's set),
/// then every guaranteed entry.
pub fn roll_potions(stage: i32, rng: &mut dyn Rng) -> Vec<Potion> {
    let s = stage_index(stage);
    let table = &monsters::POTIONS[s];
    let mut out: Vec<Potion> = Vec::new();
    if (rng.int(1000) as u32) < table.chance_per_mille {
        let span = table.rolls_max - table.rolls_min + 1;
        let rolls = table.rolls_min + rng.int(span as usize) as u32;
        for _ in 0..rolls {
            let total: u32 = table.effects.iter().map(|e| e.weight).sum();
            if total == 0 {
                continue;
            }
            let mut n = rng.int(total as usize) as u32;
            for entry in table.effects {
                if n < entry.weight {
                    if !out.iter().any(|p| p.effect == entry.effect) {
                        out.push(roll_potion_entry(entry, rng));
                    }
                    break;
                }
                n -= entry.weight;
            }
        }
    }
    for entry in table.guaranteed {
        if !out.iter().any(|p| p.effect == entry.effect) {
            out.push(roll_potion_entry(entry, rng));
        }
    }
    out
}

/// The spawner delay and amount ranges for a stage.
pub fn spawn_rates(stage: i32) -> (u32, u32, u32, u32) {
    let rates = &monsters::SPAWN_RATES[stage_index(stage)];
    (
        rates.delay_min,
        rates.delay_max,
        rates.amount_min,
        rates.amount_max,
    )
}

/// The marker tag a dungeoncrawl spawner puts on every mob it spawns.
pub fn marker_tag(stage: usize) -> String {
    format!("dungeoncrawl_stage_{}", stage + 1)
}

/// The stage a mob's tags name, if it carries a dungeoncrawl marker.
pub fn stage_from_tags(tags: &[String]) -> Option<usize> {
    tags.iter().find_map(|tag| {
        let n: usize = tag.strip_prefix("dungeoncrawl_stage_")?.parse().ok()?;
        (1..=5).contains(&n).then_some(n - 1)
    })
}

/// A stable per-mob seed so one spawn's equipment is repeatable: FNV-1a over
/// the position bits, the kind and the stage, with a final avalanche.
pub fn equipment_seed(pos: [f64; 3], kind: &str, stage: usize) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in pos {
        for b in v.to_bits().to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100_0000_01b3);
        }
    }
    for b in kind.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h ^= stage as u64;
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h
}

/// The spawner NBT plan for one stage: the mob, its marker, the jar's delays
/// and a spawn count inside the jar's amount range.
pub fn spawner_plan(stage: i32, rng: &mut dyn Rng) -> SpawnerPlan {
    let entity = roll_entity(stage, rng);
    let (delay_min, delay_max, amount_min, amount_max) = spawn_rates(stage);
    let count = amount_min + rng.int((amount_max - amount_min + 1) as usize) as u32;
    SpawnerPlan {
        entity,
        marker: marker_tag(stage_index(stage)),
        delay_min,
        delay_max,
        count,
    }
}

#[cfg(test)]
mod monster_tests {
    use super::*;

    /// An `Rng` answering a scripted list, so one draw is one assertion.
    struct Scripted(Vec<usize>);

    impl Scripted {
        fn new(values: &[usize]) -> Self {
            Self(values.to_vec())
        }
    }

    impl Rng for Scripted {
        fn int(&mut self, bound: usize) -> usize {
            let value = self.0.remove(0);
            assert!(
                bound == 0 || value < bound,
                "scripted {value} outside {bound}"
            );
            value
        }
    }

    fn ids(entries: &[monsters::Weighted]) -> Vec<&'static str> {
        entries.iter().map(|e| e.id).collect()
    }

    #[test]
    fn all_five_stages_of_monster_tables_are_carried() {
        assert_eq!(monsters::ARMOR.len(), 5);
        assert_eq!(monsters::WEAPONS.len(), 5);
        assert_eq!(monsters::POTIONS.len(), 5);
        assert_eq!(monsters::SPAWN_RATES.len(), 5);
        assert_eq!(
            ids(monsters::ENTITIES_COMMON[0]),
            vec!["minecraft:zombie", "minecraft:skeleton", "minecraft:spider"]
        );
        assert_eq!(monsters::POTIONS[0].chance_per_mille, 0);
    }

    #[test]
    fn rare_roll_is_ten_percent_with_a_common_fallback() {
        // int(100) = 9 -> rare; stage-1 rare is [creeper, stray] (weight 1 each).
        assert_eq!(
            roll_entity(0, &mut Scripted::new(&[9, 0])),
            "minecraft:creeper"
        );
        assert_eq!(
            roll_entity(0, &mut Scripted::new(&[9, 1])),
            "minecraft:stray"
        );
        // int(100) = 10 -> common, then the weighted pick.
        assert_eq!(
            roll_entity(0, &mut Scripted::new(&[10, 0])),
            "minecraft:zombie"
        );
    }

    #[test]
    fn weighted_entity_draw_respects_the_jar_weights() {
        // stage_1 common: zombie 2, skeleton 2, spider 1 -> total 5.
        for (pick, want) in [
            (0, "minecraft:zombie"),
            (1, "minecraft:zombie"),
            (2, "minecraft:skeleton"),
            (3, "minecraft:skeleton"),
            (4, "minecraft:spider"),
        ] {
            assert_eq!(
                roll_entity(0, &mut Scripted::new(&[10, pick])),
                want,
                "pick {pick} of 5"
            );
        }
    }

    #[test]
    fn armor_chance_is_the_jar_formula() {
        // stage 0: 0.4. Four chance draws (head, chest, legs, feet), then picks.
        // 399 < 400 fills the helmet; 400 does not.
        let filled = roll_equipment(
            0,
            "minecraft:zombie",
            &mut Scripted::new(&[399, 0, 400, 400, 400, 0, 250]),
        );
        assert_eq!(
            filled,
            vec![
                Equip {
                    slot: EquipSlot::Head,
                    item: "minecraft:leather_helmet"
                },
                Equip {
                    slot: EquipSlot::Mainhand,
                    item: "minecraft:wooden_sword"
                }
            ]
        );
        // stage 4: 1.0 -> every armour slot always fills (int(1000) can never reach 1000).
        let all = roll_equipment(
            4,
            "minecraft:zombie",
            &mut Scripted::new(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 250]),
        );
        let slots: Vec<EquipSlot> = all.iter().map(|e| e.slot).collect();
        assert_eq!(
            slots,
            vec![
                EquipSlot::Head,
                EquipSlot::Chest,
                EquipSlot::Legs,
                EquipSlot::Feet,
                EquipSlot::Mainhand
            ],
            "stage 4 must fill all four armour slots and the main hand"
        );
    }

    #[test]
    fn armor_pieces_come_only_from_their_stage_pool() {
        let pool: Vec<&str> = [
            monsters::ARMOR[0].helmet,
            monsters::ARMOR[0].chestplate,
            monsters::ARMOR[0].leggings,
            monsters::ARMOR[0].boots,
        ]
        .iter()
        .flat_map(|s| ids(s))
        .collect();
        for seed in 0..40 {
            let mut rng = SplitMix::new(seed);
            for e in roll_equipment(0, "minecraft:zombie", &mut rng) {
                if matches!(
                    e.slot,
                    EquipSlot::Head | EquipSlot::Chest | EquipSlot::Legs | EquipSlot::Feet
                ) {
                    assert!(
                        pool.contains(&e.item),
                        "{} is not a stage-1 armour id",
                        e.item
                    );
                }
            }
        }
    }

    #[test]
    fn ranged_entities_get_the_bow_pool_and_melee_the_melee_pool() {
        // Draws: four armour chances (all 400 -> skip), main hand pick, offhand chance.
        let melee = roll_equipment(
            0,
            "minecraft:zombie",
            &mut Scripted::new(&[400, 400, 400, 400, 0, 250]),
        );
        let hand = melee
            .iter()
            .find(|e| e.slot == EquipSlot::Mainhand)
            .unwrap();
        assert!(
            ids(monsters::WEAPONS[0].melee).contains(&hand.item),
            "zombie main hand {} is not a melee weapon",
            hand.item
        );
        let ranged = roll_equipment(
            0,
            "minecraft:skeleton",
            &mut Scripted::new(&[400, 400, 400, 400, 0, 250]),
        );
        let bow = ranged
            .iter()
            .find(|e| e.slot == EquipSlot::Mainhand)
            .unwrap();
        assert_eq!(bow.item, "minecraft:bow");
    }

    #[test]
    fn offhand_shield_is_a_quarter_chance() {
        let lucky = roll_equipment(
            0,
            "minecraft:zombie",
            &mut Scripted::new(&[400, 400, 400, 400, 0, 249]),
        );
        assert!(
            lucky
                .iter()
                .any(|e| e.slot == EquipSlot::Offhand && e.item == "minecraft:shield")
        );
        let unlucky = roll_equipment(
            0,
            "minecraft:zombie",
            &mut Scripted::new(&[400, 400, 400, 400, 0, 250]),
        );
        assert!(!unlucky.iter().any(|e| e.slot == EquipSlot::Offhand));
    }

    #[test]
    fn non_inventory_entities_get_no_equipment() {
        for kind in [
            "minecraft:spider",
            "minecraft:creeper",
            "minecraft:enderman",
        ] {
            assert!(
                roll_equipment(0, kind, &mut SplitMix::new(3)).is_empty(),
                "{kind} must get no equipment"
            );
        }
        assert!(has_equipment("minecraft:zombie"));
        assert!(has_equipment("minecraft:wither_skeleton"));
        assert!(!has_equipment("minecraft:spider"));
    }

    #[test]
    fn potion_stage_1_is_empty_and_stage_5_guarantees_fire_resistance() {
        assert!(roll_potions(0, &mut SplitMix::new(9)).is_empty());
        // stage 5 chance 0.25 -> 250 per mille; a chance miss still adds the guaranteed entry.
        let with_guaranteed = roll_potions(4, &mut Scripted::new(&[999]));
        assert!(
            with_guaranteed
                .iter()
                .any(|p| p.effect == "minecraft:fire_resistance"),
            "stage 5 guarantees fire resistance: {with_guaranteed:?}"
        );
    }

    #[test]
    fn spawn_rates_are_the_jar_stage_1_range() {
        assert_eq!(spawn_rates(0), (200, 400, 1, 2));
        assert_eq!(spawn_rates(9), (260, 400, 2, 3), "stage is clamped to 4");
    }

    #[test]
    fn marker_tag_round_trips_and_unknown_tags_are_ignored() {
        let tag = marker_tag(0);
        assert_eq!(tag, "dungeoncrawl_stage_1");
        assert_eq!(stage_from_tags(&["other".to_owned(), tag]), Some(0));
        assert_eq!(
            stage_from_tags(&["dungeoncrawl_stage_5".to_owned()]),
            Some(4)
        );
        assert_eq!(stage_from_tags(&["other".to_owned()]), None);
        assert_eq!(stage_from_tags(&[]), None);
    }

    #[test]
    fn equipment_is_deterministic_per_position_and_kind() {
        let a = equipment_seed([10.5, 64.0, -3.25], "minecraft:zombie", 0);
        let b = equipment_seed([10.5, 64.0, -3.25], "minecraft:zombie", 0);
        let c = equipment_seed([10.5, 64.0, -3.25], "minecraft:skeleton", 0);
        let d = equipment_seed([10.5, 64.0, -3.24], "minecraft:zombie", 0);
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_ne!(a, d);
    }

    #[test]
    fn spawner_plan_names_a_jar_entity_and_the_stage_delays() {
        let plan = spawner_plan(0, &mut Scripted::new(&[10, 0, 0]));
        assert_eq!(plan.entity, "minecraft:zombie");
        assert_eq!(plan.marker, "dungeoncrawl_stage_1");
        assert_eq!((plan.delay_min, plan.delay_max), (200, 400));
        assert_eq!(plan.count, 1, "stage-1 amount range 1..=2, pick 0 -> 1");
    }
}

#[cfg(test)]
mod model_tests {
    use super::*;
    use crate::selector;

    #[test]
    fn every_pooled_model_places_only_blocks_with_resolved_states() {
        for (i, model) in model_data::MODELS.iter().enumerate() {
            let mut rng = SplitMix::new(i as u64);
            for placed in place_model(
                [0, 0, 0],
                model,
                0,
                None,
                default_theme(),
                default_secondary(),
                &mut rng,
            ) {
                assert!(
                    state_index(placed.block).is_some(),
                    "{} names {}",
                    model.key,
                    placed.block
                );
            }
        }
    }

    #[test]
    fn a_room_model_reaches_beyond_the_connector_box() {
        for entry in selector::Pool::Rooms.entries(selector::pools(0)) {
            let model = &model_data::MODELS[entry.model as usize];
            let mut rng = SplitMix::new(1);
            let placed = place_model(
                [0, 0, 0],
                model,
                0,
                None,
                default_theme(),
                default_secondary(),
                &mut rng,
            );
            assert!(
                placed.iter().any(|p| p.pos[0] > 4 || p.pos[2] > 4),
                "{} stays inside the 5x5x5 connector box",
                model.key
            );
        }
    }

    #[test]
    fn an_odd_quarter_turn_swaps_the_rotated_offset() {
        // The corridor JSON says z=1 rotate=true: a quarter turn moves it to x=1.
        let corridor = model_data::MODELS
            .iter()
            .find(|m| m.key == "dungeoncrawl:default/corridor/corridor")
            .expect("the corridor model is carried");
        assert_eq!(corridor.offset, [0, 0, 1]);
        assert_eq!(corridor.rotated_offset, [1, 0, 0]);
        assert_eq!(model_pos([0, 0, 0], corridor, 0, [0, 0, 0]), [0, 0, 1]);
        assert_eq!(model_pos([0, 0, 0], corridor, 1, [0, 0, 0]), [7, 0, 0]);
        // An even turn keeps the unswapped offset and mirrors the local cell.
        assert_eq!(model_pos([0, 0, 0], corridor, 2, [0, 0, 0]), [8, 0, 7]);
    }

    #[test]
    fn a_chest_role_is_flagged_and_a_named_role_keeps_its_own_block() {
        let chest = model_data::MODELS
            .iter()
            .find(|m| m.blocks.iter().any(|b| b.role == Role::Chest))
            .expect("a pooled model carries a chest");
        let mut rng = SplitMix::new(5);
        let placed = place_model(
            [0, 0, 0],
            chest,
            0,
            None,
            default_theme(),
            default_secondary(),
            &mut rng,
        );
        assert!(
            placed
                .iter()
                .any(|p| p.chest && p.block == "minecraft:chest")
        );
        let named = model_data::MODELS
            .iter()
            .flat_map(|m| m.blocks.iter())
            .find(|b| !b.name.is_empty())
            .expect("a pooled model names its own block");
        assert!(all_block_names().contains(&named.name));
    }
}

#[cfg(test)]
mod decoration_tests {
    use super::*;
    use crate::tables::{Decoration, DecorationKind};

    const FIXTURE: model_data::Model = model_data::Model {
        key: "dungeoncrawl:test/fixture",
        width: 5,
        height: 3,
        length: 5,
        offset: [0, 0, 0],
        rotated_offset: [0, 0, 0],
        blocks: &[
            model_data::ModelBlock {
                pos: [0, 0, 0],
                role: Role::Floor,
                name: "",
                props: &[],
            },
            model_data::ModelBlock {
                pos: [1, 0, 0],
                role: Role::Floor,
                name: "",
                props: &[],
            },
            model_data::ModelBlock {
                pos: [2, 0, 0],
                role: Role::Floor,
                name: "",
                props: &[],
            },
            model_data::ModelBlock {
                pos: [2, 1, 0],
                role: Role::Solid,
                name: "",
                props: &[],
            },
        ],
        features: &[],
        multipart: &[],
        variation: false,
    };

    fn fixture_solid(pos: [i32; 3]) -> bool {
        FIXTURE.blocks.iter().any(|b| {
            [
                i32::from(b.pos[0]),
                i32::from(b.pos[1]),
                i32::from(b.pos[2]),
            ] == pos
        })
    }

    fn spec(kind: DecorationKind, chance_per_mille: u32) -> Decoration {
        Decoration {
            kind,
            block: "minecraft:stone",
            chance_per_mille,
        }
    }

    #[test]
    fn the_carried_theme_declares_no_decorations() {
        assert!(
            tables::DEFAULT_DECORATIONS.is_empty(),
            "the jar's vanilla/default theme has no decorations, so none are carried"
        );
    }

    #[test]
    fn floor_decoration_only_fills_above_floor_blocks() {
        let mut rng = SplitMix::new(1);
        let mut solid = |pos: [i32; 3]| fixture_solid(pos);
        let targets = decoration_targets(
            &FIXTURE,
            spec(DecorationKind::Floor, 1000),
            0,
            &mut solid,
            &mut rng,
        );
        assert_eq!(targets, vec![[0, 1, 0], [1, 1, 0]]);
    }

    #[test]
    fn a_zero_chance_places_nothing() {
        for kind in [
            DecorationKind::Vines,
            DecorationKind::Floor,
            DecorationKind::FloorNextToSolid,
            DecorationKind::Scattered,
        ] {
            let mut rng = SplitMix::new(3);
            let mut solid = |pos: [i32; 3]| fixture_solid(pos);
            assert!(
                decoration_targets(&FIXTURE, spec(kind, 0), 0, &mut solid, &mut rng).is_empty(),
                "{kind:?} placed a block at chance 0"
            );
        }
    }

    #[test]
    fn vines_only_fill_air_cells_with_a_solid_neighbour() {
        let mut rng = SplitMix::new(1);
        let mut solid = |pos: [i32; 3]| fixture_solid(pos);
        let targets = decoration_targets(
            &FIXTURE,
            spec(DecorationKind::Vines, 1000),
            0,
            &mut solid,
            &mut rng,
        );
        assert!(!targets.is_empty(), "no vine candidate in the fixture");
        for target in &targets {
            assert!(!fixture_solid(*target), "{target:?} is not air");
            let neighbour = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0]]
                .iter()
                .any(|d| fixture_solid([target[0] + d[0], target[1] + d[1], target[2] + d[2]]));
            assert!(neighbour, "{target:?} has no solid neighbour");
        }
    }

    #[test]
    fn scattered_stays_inside_the_models_interior() {
        let mut rng = SplitMix::new(1);
        let mut solid = |pos: [i32; 3]| fixture_solid(pos);
        let targets = decoration_targets(
            &FIXTURE,
            spec(DecorationKind::Scattered, 1000),
            0,
            &mut solid,
            &mut rng,
        );
        for target in targets {
            assert!(
                (1..4).contains(&target[0]) && (1..4).contains(&target[2]),
                "{target:?} is on the model's rim"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_carried_connector_places_eighty_themed_blocks() {
        let placed = place(
            [0, 64, 0],
            tables::CONNECTOR,
            default_theme(),
            default_secondary(),
            &mut SplitMix::new(20261105),
        );
        assert_eq!(
            placed.len(),
            80,
            "125 model blocks - 45 AIR = 80 themed blocks"
        );
    }

    #[test]
    fn the_carried_themes_only_choose_blocks_they_carry() {
        let placed = place(
            [0, 64, 0],
            tables::CONNECTOR,
            default_theme(),
            default_secondary(),
            &mut SplitMix::new(20261105),
        );
        let allowed = all_block_names();
        for p in &placed {
            assert!(
                allowed.contains(&p.block),
                "{} is not in the carried themes",
                p.block
            );
        }
        assert!(placed.iter().any(|p| p.block == "minecraft:stone_bricks"));
    }

    #[test]
    fn placement_is_deterministic_for_one_seed() {
        let a = place(
            [0, 64, 0],
            tables::CONNECTOR,
            default_theme(),
            default_secondary(),
            &mut SplitMix::new(42),
        );
        let b = place(
            [0, 64, 0],
            tables::CONNECTOR,
            default_theme(),
            default_secondary(),
            &mut SplitMix::new(42),
        );
        let c = place(
            [0, 64, 0],
            tables::CONNECTOR,
            default_theme(),
            default_secondary(),
            &mut SplitMix::new(43),
        );
        assert_eq!(a, b, "the same seed must give the same dungeon");
        assert_ne!(a, c, "a different seed must give a different dungeon");
    }

    #[test]
    fn the_origin_offsets_every_position() {
        let placed = place(
            [3, 64, -7],
            tables::CONNECTOR,
            default_theme(),
            default_secondary(),
            &mut SplitMix::new(1),
        );
        assert!(placed.iter().all(|p| p.pos[0] >= 3 && p.pos[2] >= -7));
        assert!(placed.iter().any(|p| p.pos == [3, 64, -7]));
    }

    #[test]
    fn a_quarter_turn_swaps_the_corridor_axes() {
        let straight = place_rotated(
            [0, 64, 0],
            tables::CORRIDOR,
            0,
            default_theme(),
            default_secondary(),
            &mut SplitMix::new(1),
        );
        let turned = place_rotated(
            [0, 64, 0],
            tables::CORRIDOR,
            1,
            default_theme(),
            default_secondary(),
            &mut SplitMix::new(1),
        );
        assert_eq!(straight.len(), turned.len());
        assert!(
            straight.iter().any(|p| p.pos[0] == 8),
            "the unturned corridor is nine long in x"
        );
        assert!(
            turned.iter().all(|p| p.pos[0] < 7 && p.pos[2] < 9),
            "the turned corridor must be 7x9"
        );
        assert!(
            turned.iter().any(|p| p.pos[2] == 8),
            "the turned corridor is nine long in z"
        );
    }

    #[test]
    fn every_placed_block_has_a_resolved_state_index() {
        let placed = place(
            [0, 64, 0],
            tables::CONNECTOR,
            default_theme(),
            default_secondary(),
            &mut SplitMix::new(7),
        );
        assert!(placed.iter().all(|p| state_index(p.block).is_some()));
        assert!(state_index("minecraft:diamond_block").is_none());
    }

    #[test]
    fn the_readout_names_the_registered_type_and_the_carried_counts() {
        let lines = status_lines();
        assert!(lines[0].contains("dungeoncrawl:dungeon"));
        assert!(lines[1].contains("125 positions, 80 themed"));
        assert!(lines[2].contains("vanilla/default"));
    }
}

// ---------------------------------------------------------------------------
// Slice 8: the jar's model extras. Block state properties (rotated with the
// piece), model features (chests, spawners) and multipart overrides.
// ---------------------------------------------------------------------------

/// One block state property after the model's rotation: the property name
/// (a horizontal connection key rotates too) and its value.
pub type RotatedProp = (&'static str, &'static str);

/// The quarter turns a rotation adds: `Rotation.getRotated` composes by adding
/// clockwise quarter turns modulo four.
pub fn compose_rotation(rotation: u8, parent: u8) -> u8 {
    (rotation + parent) % 4
}

/// Rotate a direction index (0 north, 1 east, 2 south, 3 west) by quarter
/// turns clockwise.
pub fn rotate_facing(facing: u8, quarter_turns: u8) -> u8 {
    (facing + quarter_turns) % 4
}

/// Rotate a model block's NBT properties by quarter turns clockwise, as the
/// jar's `BlockState.rotate` does: `facing`/`horizontal_facing` values and
/// `axis` values rotate, the `north`/`east`/`south`/`west` connection keys
/// rotate, and every other property is kept.
pub fn rotate_props(props: &[model_data::Prop], quarter_turns: u8) -> Vec<RotatedProp> {
    let turns = quarter_turns % 4;
    props
        .iter()
        .map(|prop| {
            let name = match prop.name {
                "north" | "east" | "south" | "west" => {
                    let index = ["north", "east", "south", "west"]
                        .iter()
                        .position(|n| *n == prop.name)
                        .unwrap_or(0);
                    ["north", "east", "south", "west"][(index + turns as usize) % 4]
                }
                other => other,
            };
            let value = match prop.name {
                "facing" | "horizontal_facing" => match prop.value {
                    "north" => ["north", "east", "south", "west"][turns as usize],
                    "east" => ["east", "south", "west", "north"][turns as usize],
                    "south" => ["south", "west", "north", "east"][turns as usize],
                    "west" => ["west", "north", "east", "south"][turns as usize],
                    other => other,
                },
                "axis" if turns % 2 == 1 => match prop.value {
                    "x" => "z",
                    "z" => "x",
                    other => other,
                },
                _ => prop.value,
            };
            (name, value)
        })
        .collect()
}

/// The jar's feature type name of a kind, as the save data writes it.
pub fn feature_kind_name(kind: model_data::FeatureKind) -> &'static str {
    use model_data::FeatureKind;
    match kind {
        FeatureKind::Chest => "chest",
        FeatureKind::TntChest => "tnt_chest",
        FeatureKind::Spawner => "spawner",
        FeatureKind::CeilingSpawner => "ceiling_spawner",
        FeatureKind::SpawnerGrave => "spawner_grave",
        FeatureKind::EmptyGrave => "empty_grave",
        FeatureKind::Stairs => "stairs",
        FeatureKind::SewerHole => "sewer_hole",
        FeatureKind::Crops => "crops",
    }
}

/// The inverse of [`feature_kind_name`].
pub fn feature_kind_from_name(name: &str) -> Option<model_data::FeatureKind> {
    use model_data::FeatureKind;
    Some(match name {
        "chest" => FeatureKind::Chest,
        "tnt_chest" => FeatureKind::TntChest,
        "spawner" => FeatureKind::Spawner,
        "ceiling_spawner" => FeatureKind::CeilingSpawner,
        "spawner_grave" => FeatureKind::SpawnerGrave,
        "empty_grave" => FeatureKind::EmptyGrave,
        "stairs" => FeatureKind::Stairs,
        "sewer_hole" => FeatureKind::SewerHole,
        "crops" => FeatureKind::Crops,
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// Slice 9: the remaining feature kinds, follow_up chains, multipart recursion
// and variation. The rules below are pure; `support.rs` writes their answers.
// ---------------------------------------------------------------------------

/// The jar's carpet colour table, in `DungeonBlocks.CARPET` order. A model
/// carpet block carries variation index 0, so one piece variation byte picks.
pub const CARPETS: [&str; 12] = [
    "minecraft:orange_carpet",
    "minecraft:magenta_carpet",
    "minecraft:light_blue_carpet",
    "minecraft:yellow_carpet",
    "minecraft:lime_carpet",
    "minecraft:pink_carpet",
    "minecraft:cyan_carpet",
    "minecraft:blue_carpet",
    "minecraft:purple_carpet",
    "minecraft:green_carpet",
    "minecraft:brown_carpet",
    "minecraft:red_carpet",
];

/// The jar's eight variation bytes for a piece whose model enables variation
/// (`DungeonPiece.setup`: eight draws in `[0, 64)`).
pub fn variation_bytes(rng: &mut dyn Rng) -> [u8; 8] {
    let mut out = [0u8; 8];
    for byte in &mut out {
        *byte = rng.int(64) as u8;
    }
    out
}

/// `DungeonBlocks.CARPET[(block.variation + variation[block.variation % len]) % 12]`
/// for the jar's carpet blocks, whose block variation index is always 0.
pub fn carpet_variant(variation: &[u8; 8]) -> &'static str {
    CARPETS[variation[0] as usize % CARPETS.len()]
}

/// The block a sewer-hole column writes at height `y`: cave air above y 8,
/// water below it, and lava instead of water from stage 4 on.
pub fn sewer_provider(stage: i32, y: i32) -> &'static str {
    if y > 8 {
        "minecraft:cave_air"
    } else if stage < 4 {
        "minecraft:water"
    } else {
        "minecraft:lava"
    }
}

/// The step along a horizontal facing (0 north, 1 east, 2 south, 3 west).
pub fn facing_step(facing: u8) -> [i32; 2] {
    match facing % 4 {
        1 => [1, 0],
        2 => [0, 1],
        3 => [-1, 0],
        _ => [0, -1],
    }
}

/// The positions a grave feature writes beyond its chest: the spawner one step
/// along its facing and the quartz block two steps along it (the jar's
/// `pos.relative(direction)` / `relative(direction, 2)`).
pub fn grave_offsets(pos: [i32; 3], facing: u8) -> ([i32; 3], [i32; 3]) {
    let [dx, dz] = facing_step(facing);
    (
        [pos[0] + dx, pos[1], pos[2] + dz],
        [pos[0] + 2 * dx, pos[1], pos[2] + 2 * dz],
    )
}

/// The TNT position of a tnt chest: two blocks below the chest.
pub fn tnt_position(pos: [i32; 3]) -> [i32; 3] {
    [pos[0], pos[1] - 2, pos[2]]
}

/// The jar's weighted crop table (`DungeonBlocks.CROPS`).
pub const CROP_TABLE: [(&str, u32); 4] = [
    ("minecraft:potatoes", 2),
    ("minecraft:wheat", 2),
    ("minecraft:carrots", 1),
    ("minecraft:beetroots", 1),
];

/// One crop and its age: the weighted table, then the jar's `4 + rand.nextInt(4)`
/// for the AGE_7 crops.
pub fn crop_roll(rng: &mut dyn Rng) -> (&'static str, u8) {
    let weights: Vec<u32> = CROP_TABLE.iter().map(|(_, weight)| *weight).collect();
    let index = weighted_index(&weights, rng);
    let crop = CROP_TABLE[index].0;
    let age = 4 + rng.int(4) as u8;
    (crop, age)
}

/// One weighted index: a pick in `[0, total)` consumed in entry order, the
/// jar's `WeightedRandom.roll` over an index list; 0 when every weight is 0.
pub fn weighted_index(weights: &[u32], rng: &mut dyn Rng) -> usize {
    let total: u32 = weights.iter().sum();
    if total == 0 {
        return 0;
    }
    let mut pick = rng.int(total as usize) as u32;
    for (index, weight) in weights.iter().enumerate() {
        if pick < *weight {
            return index;
        }
        pick -= weight;
    }
    weights.len().saturating_sub(1)
}

/// One feature position the jar's `DungeonModelFeature.setup` chose, in the
/// model's local frame with its declared facing (0 north … 3 west).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeaturePick {
    pub kind: model_data::FeatureKind,
    pub pos: [i16; 3],
    pub facing: u8,
    /// The step of the feature's chain this pick came from: 0 is the feature
    /// itself, 1 its first `follow_up`, and so on.
    pub follow: u8,
}

/// `DungeonModelFeature.setup`: walk the feature's steps over one shared
/// position pool. Each step draws `count` from its inclusive amount range and
/// then either takes every remaining position (when `count >= pool`) without
/// removing them, or `count` distinct positions, each removed as it is picked.
/// The jar hands the same mutable pool to the `follow_up`, so a later step only
/// sees what an earlier one left.
pub fn feature_picks(feature: &model_data::ModelFeature, rng: &mut dyn Rng) -> Vec<FeaturePick> {
    let mut pool: Vec<model_data::FeaturePos> = feature.positions.to_vec();
    let mut out = Vec::new();
    for (follow, step) in feature.steps.iter().enumerate() {
        if pool.is_empty() {
            break;
        }
        let span = step.amount_max.saturating_sub(step.amount_min) as usize + 1;
        let count = step.amount_min as usize + rng.int(span);
        let follow = u8::try_from(follow).unwrap_or(u8::MAX);
        if count >= pool.len() {
            out.extend(pool.iter().map(|p| FeaturePick {
                kind: step.kind,
                pos: p.pos,
                facing: p.facing,
                follow,
            }));
        } else {
            for _ in 0..count {
                let index = rng.int(pool.len());
                let p = pool.remove(index);
                out.push(FeaturePick {
                    kind: step.kind,
                    pos: p.pos,
                    facing: p.facing,
                    follow,
                });
            }
        }
    }
    out
}

/// The facts a multipart condition reads from a piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PieceFacts {
    /// Open sides, N-E-S-W order.
    pub sides: [bool; 4],
    pub rotation: u8,
    pub stage: i32,
}

impl PieceFacts {
    fn connected(&self) -> i32 {
        self.sides.iter().filter(|open| **open).count() as i32
    }

    fn straight(&self) -> bool {
        (self.sides[0] && self.sides[2]) || (self.sides[1] && self.sides[3])
    }
}

/// Whether one multipart condition is met (`MultipartModelData.Condition`).
/// The jar's `multipart_*` properties always answer false.
pub fn condition_met(condition: model_data::Condition, facts: &PieceFacts) -> bool {
    use model_data::Condition;
    let rotated = |index: usize| facts.sides[(index + facts.rotation as usize) % 4];
    match condition {
        Condition::North(v) => facts.sides[0] == v,
        Condition::East(v) => facts.sides[1] == v,
        Condition::South(v) => facts.sides[2] == v,
        Condition::West(v) => facts.sides[3] == v,
        Condition::RotatedNorth(v) => rotated(0) == v,
        Condition::RotatedEast(v) => rotated(1) == v,
        Condition::RotatedSouth(v) => rotated(2) == v,
        Condition::RotatedWest(v) => rotated(3) == v,
        Condition::MultipartNorth(v)
        | Condition::MultipartEast(v)
        | Condition::MultipartSouth(v)
        | Condition::MultipartWest(v) => !v,
        Condition::Straight(v) => facts.straight() == v,
        Condition::Connections(v) => facts.connected() == v,
        Condition::Stage(v) => facts.stage == v,
    }
}

/// `Orientation.rotatedMultipartOffset`: where a multipart instance sits
/// relative to its parent's origin, given the parent's rotation and the
/// instance's full rotation (`instance.getRotated(parent)`).
pub fn multipart_offset(
    parent: &model_data::Model,
    multipart: &model_data::Model,
    offset: [i16; 3],
    parent_turns: u8,
    full_turns: u8,
) -> [i32; 3] {
    let odd = full_turns % 2 == 1;
    let [ox, oy, oz] = [
        i32::from(offset[0]),
        i32::from(offset[1]),
        i32::from(offset[2]),
    ];
    let parent_width = i32::from(parent.width);
    let parent_length = i32::from(parent.length);
    let multipart_width = i32::from(multipart.width);
    let multipart_length = i32::from(multipart.length);
    match parent_turns % 4 {
        1 => {
            let length = if odd {
                multipart_length
            } else {
                multipart_width
            };
            [parent_length - oz - length, oy, ox]
        }
        2 => {
            let width = if odd {
                multipart_length
            } else {
                multipart_width
            };
            let length = if odd {
                multipart_width
            } else {
                multipart_length
            };
            [parent_width - ox - width, oy, parent_length - oz - length]
        }
        3 => {
            let width = if odd {
                multipart_width
            } else {
                multipart_length
            };
            [oz, oy, parent_width - ox - width]
        }
        _ => [ox, oy, oz],
    }
}

#[cfg(test)]
mod extras_tests {
    use super::*;

    fn prop(name: &'static str, value: &'static str) -> model_data::Prop {
        model_data::Prop { name, value }
    }

    fn model(key: &str) -> &'static model_data::Model {
        model_data::MODELS
            .iter()
            .find(|m| m.key == key)
            .unwrap_or_else(|| panic!("{key} is not carried"))
    }

    #[test]
    fn properties_rotate_like_the_jars_block_state_rotate() {
        let props = [
            prop("facing", "north"),
            prop("axis", "x"),
            prop("waterlogged", "false"),
            prop("north", "true"),
        ];
        let once = rotate_props(&props, 1);
        assert_eq!(
            once[0],
            ("facing", "east"),
            "a clockwise turn moves north to east"
        );
        assert_eq!(once[1], ("axis", "z"), "a quarter turn swaps the x/z axis");
        assert_eq!(
            once[2],
            ("waterlogged", "false"),
            "waterlogged does not rotate"
        );
        assert_eq!(
            once[3],
            ("east", "true"),
            "a connection key follows the turn"
        );
        let twice = rotate_props(&props, 2);
        assert_eq!(twice[0], ("facing", "south"));
        assert_eq!(twice[1], ("axis", "x"), "two turns keep the axis");
        assert_eq!(twice[3], ("south", "true"));
        let thrice = rotate_props(&props, 3);
        assert_eq!(thrice[0], ("facing", "west"));
        assert_eq!(thrice[3], ("west", "true"));
    }

    #[test]
    fn feature_amount_is_the_jar_inclusive_range_and_positions_are_distinct() {
        // jukebox_room: one chest feature, eight positions, amount 1..=2.
        let model = model("dungeoncrawl:default/node/jukebox_room");
        let feature = model
            .features
            .first()
            .expect("the jukebox room carries a feature");
        assert_eq!(feature.steps[0].kind, model_data::FeatureKind::Chest);
        assert_eq!(feature.positions.len(), 8);
        assert_eq!(
            (feature.steps[0].amount_min, feature.steps[0].amount_max),
            (1, 2)
        );
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..32 {
            let mut rng = SplitMix::new(seed);
            let picks = feature_picks(feature, &mut rng);
            assert!(
                (1..=2).contains(&picks.len()),
                "seed {seed}: {} picks outside the jar amount",
                picks.len()
            );
            let mut local = std::collections::BTreeSet::new();
            for pick in &picks {
                assert_eq!(pick.kind, model_data::FeatureKind::Chest);
                assert!(
                    local.insert(pick.pos),
                    "seed {seed}: a position was picked twice"
                );
                seen.insert(pick.pos);
            }
        }
        assert!(seen.len() > 2, "the pick never moved: {seen:?}");
    }

    #[test]
    fn an_amount_at_or_above_the_position_count_places_every_position() {
        let feature = model_data::ModelFeature {
            positions: &[
                model_data::FeaturePos {
                    pos: [0, 0, 0],
                    facing: 0,
                },
                model_data::FeaturePos {
                    pos: [1, 0, 0],
                    facing: 1,
                },
            ],
            steps: &[model_data::FeatureStep {
                kind: model_data::FeatureKind::Spawner,
                amount_min: 5,
                amount_max: 5,
            }],
        };
        let mut rng = SplitMix::new(1);
        let picks = feature_picks(&feature, &mut rng);
        assert_eq!(picks.len(), 2);
        assert_eq!(picks[0].pos, [0, 0, 0]);
        assert_eq!(picks[1].facing, 1);
    }

    #[test]
    fn a_follow_up_step_rolls_only_from_the_positions_the_first_step_left() {
        // The jar hands the same mutable pool to the follow_up.
        let feature = model_data::ModelFeature {
            positions: &[
                model_data::FeaturePos {
                    pos: [0, 0, 0],
                    facing: 0,
                },
                model_data::FeaturePos {
                    pos: [1, 0, 0],
                    facing: 1,
                },
                model_data::FeaturePos {
                    pos: [2, 0, 0],
                    facing: 2,
                },
                model_data::FeaturePos {
                    pos: [3, 0, 0],
                    facing: 3,
                },
            ],
            steps: &[
                model_data::FeatureStep {
                    kind: model_data::FeatureKind::SpawnerGrave,
                    amount_min: 1,
                    amount_max: 1,
                },
                model_data::FeatureStep {
                    kind: model_data::FeatureKind::EmptyGrave,
                    amount_min: 1,
                    amount_max: 1,
                },
            ],
        };
        for seed in 0..64 {
            let mut rng = SplitMix::new(seed);
            let picks = feature_picks(&feature, &mut rng);
            assert_eq!(picks.len(), 2, "seed {seed}");
            assert_eq!(picks[0].follow, 0);
            assert_eq!(picks[1].follow, 1);
            assert_eq!(picks[1].kind, model_data::FeatureKind::EmptyGrave);
            assert_ne!(
                picks[0].pos, picks[1].pos,
                "seed {seed}: the follow_up reused a removed position"
            );
        }
    }

    #[test]
    fn a_full_first_step_leaves_every_position_for_the_follow_up() {
        // count >= pool: the jar adds every position without removing any, so
        // the follow_up draws from the full list again.
        let feature = model_data::ModelFeature {
            positions: &[model_data::FeaturePos {
                pos: [4, 0, 0],
                facing: 0,
            }],
            steps: &[
                model_data::FeatureStep {
                    kind: model_data::FeatureKind::Spawner,
                    amount_min: 2,
                    amount_max: 2,
                },
                model_data::FeatureStep {
                    kind: model_data::FeatureKind::Chest,
                    amount_min: 1,
                    amount_max: 1,
                },
            ],
        };
        let mut rng = SplitMix::new(3);
        let picks = feature_picks(&feature, &mut rng);
        assert_eq!(picks.len(), 2);
        assert_eq!(picks[0].kind, model_data::FeatureKind::Spawner);
        assert_eq!(picks[1].kind, model_data::FeatureKind::Chest);
        assert_eq!(picks[0].pos, picks[1].pos);
    }

    #[test]
    fn rotated_conditions_read_the_sides_through_the_piece_rotation() {
        let facts = PieceFacts {
            sides: [true, false, false, false],
            rotation: 0,
            stage: 2,
        };
        assert!(condition_met(
            model_data::Condition::RotatedNorth(true),
            &facts
        ));
        assert!(!condition_met(
            model_data::Condition::RotatedEast(true),
            &facts
        ));
        let turned = PieceFacts {
            rotation: 1,
            ..facts
        };
        assert!(condition_met(
            model_data::Condition::RotatedWest(true),
            &turned
        ));
        assert!(!condition_met(
            model_data::Condition::RotatedNorth(true),
            &turned
        ));
        assert!(condition_met(model_data::Condition::Stage(2), &facts));
        assert!(!condition_met(model_data::Condition::Stage(1), &facts));
        assert!(
            !condition_met(model_data::Condition::MultipartNorth(true), &facts),
            "the jar's multipart_* properties always answer false"
        );
        assert!(condition_met(model_data::Condition::Connections(1), &facts));
        assert!(condition_met(
            model_data::Condition::Straight(false),
            &facts
        ));
    }

    #[test]
    fn multipart_offset_is_the_jars_rotated_formula() {
        // The corridor (9x5x7) with the corridor chest multipart (3x5x2),
        // offset x=3 z=5 (the right side), from Orientation.rotatedMultipartOffset.
        let parent = model("dungeoncrawl:default/corridor/corridor");
        let multipart = model("dungeoncrawl:default/multipart/corridor/chest");
        assert_eq!((parent.width, parent.length), (9, 7));
        assert_eq!((multipart.width, multipart.length), (3, 2));
        let offset = [3, 0, 5];
        assert_eq!(multipart_offset(parent, multipart, offset, 0, 0), [3, 0, 5]);
        // parent CLOCKWISE_90, full rotation even: multipartLength = width.
        assert_eq!(
            multipart_offset(parent, multipart, offset, 1, 0),
            [7 - 5 - 3, 0, 3]
        );
        // parent CLOCKWISE_90, full rotation odd: multipartLength = length.
        assert_eq!(
            multipart_offset(parent, multipart, offset, 1, 1),
            [7 - 5 - 2, 0, 3]
        );
        // parent CLOCKWISE_180, full rotation even.
        assert_eq!(
            multipart_offset(parent, multipart, offset, 2, 0),
            [9 - 3 - 3, 0, 7 - 5 - 2]
        );
        // parent COUNTERCLOCKWISE_90 (3), full rotation odd: width = width.
        assert_eq!(
            multipart_offset(parent, multipart, offset, 3, 3),
            [5, 0, 9 - 3 - 3]
        );
    }

    #[test]
    fn every_feature_kind_round_trips_through_its_name() {
        for kind in [
            model_data::FeatureKind::Chest,
            model_data::FeatureKind::TntChest,
            model_data::FeatureKind::Spawner,
            model_data::FeatureKind::CeilingSpawner,
            model_data::FeatureKind::SpawnerGrave,
            model_data::FeatureKind::EmptyGrave,
            model_data::FeatureKind::Stairs,
            model_data::FeatureKind::SewerHole,
            model_data::FeatureKind::Crops,
        ] {
            assert_eq!(feature_kind_from_name(feature_kind_name(kind)), Some(kind));
        }
        assert_eq!(feature_kind_from_name("not a kind"), None);
    }

    #[test]
    fn weighted_index_respects_the_weights() {
        let weights = [2, 1, 5];
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..64 {
            let mut rng = SplitMix::new(seed);
            seen.insert(weighted_index(&weights, &mut rng));
        }
        assert_eq!(
            seen,
            [0, 1, 2].into_iter().collect(),
            "a weight was never drawn"
        );
        assert_eq!(weighted_index(&[], &mut SplitMix::new(0)), 0);
        assert_eq!(weighted_index(&[0, 0], &mut SplitMix::new(0)), 0);
    }

    #[test]
    fn rotation_composes_by_addition() {
        assert_eq!(compose_rotation(1, 1), 2);
        assert_eq!(compose_rotation(3, 1), 0);
        assert_eq!(compose_rotation(0, 3), 3);
        assert_eq!(rotate_facing(0, 1), 1);
        assert_eq!(rotate_facing(3, 1), 0);
    }

    #[test]
    fn the_sewer_provider_is_air_above_y8_and_a_fluid_below_it() {
        for y in [9, 10, 30, 64] {
            assert_eq!(sewer_provider(0, y), "minecraft:cave_air", "y {y}");
        }
        for y in [8, 5, 1, 0] {
            assert_eq!(sewer_provider(0, y), "minecraft:water", "y {y}");
            assert_eq!(sewer_provider(3, y), "minecraft:water", "y {y}");
            assert_eq!(sewer_provider(4, y), "minecraft:lava", "y {y}");
        }
    }

    #[test]
    fn grave_offsets_follow_the_facing() {
        let pos = [10, 20, 30];
        // The jar's Direction: north -z, east +x, south +z, west -x.
        assert_eq!(grave_offsets(pos, 0), ([10, 20, 29], [10, 20, 28]));
        assert_eq!(grave_offsets(pos, 1), ([11, 20, 30], [12, 20, 30]));
        assert_eq!(grave_offsets(pos, 2), ([10, 20, 31], [10, 20, 32]));
        assert_eq!(grave_offsets(pos, 3), ([9, 20, 30], [8, 20, 30]));
    }

    #[test]
    fn the_tnt_sits_two_blocks_below_the_chest() {
        assert_eq!(tnt_position([10, 20, 30]), [10, 18, 30]);
    }

    #[test]
    fn the_crop_roll_is_the_jar_table_with_an_age_4_to_7() {
        let mut counts = std::collections::BTreeMap::new();
        for seed in 0..256 {
            let mut rng = SplitMix::new(seed);
            let (crop, age) = crop_roll(&mut rng);
            assert!((4..=7).contains(&age), "age {age} outside 4..=7");
            *counts.entry(crop).or_insert(0) += 1;
        }
        assert_eq!(counts.len(), 4, "not every jar crop was drawn: {counts:?}");
        let potatoes = counts["minecraft:potatoes"];
        let carrots = counts["minecraft:carrots"];
        assert!(
            potatoes > carrots,
            "the jar weights potatoes 2 and carrots 1: {counts:?}"
        );
    }

    #[test]
    fn the_variation_bytes_are_eight_draws_in_the_jar_range() {
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..16 {
            let mut rng = SplitMix::new(seed);
            let bytes = variation_bytes(&mut rng);
            for b in bytes {
                assert!(b < 64, "variation byte {b} outside [0, 64)");
                seen.insert(b);
            }
        }
        assert!(seen.len() > 8, "the bytes never moved: {seen:?}");
    }

    #[test]
    fn a_carpet_variant_is_the_jars_colour_table_indexed_by_variation() {
        let mut variation = [0u8; 8];
        variation[0] = 0;
        assert_eq!(carpet_variant(&variation), "minecraft:orange_carpet");
        variation[0] = 1;
        assert_eq!(carpet_variant(&variation), "minecraft:magenta_carpet");
        variation[0] = 12; // 12 % 12
        assert_eq!(carpet_variant(&variation), "minecraft:orange_carpet");
        variation[0] = 63; // 63 % 12 = 3
        assert_eq!(carpet_variant(&variation), "minecraft:yellow_carpet");
    }
}

#[cfg(test)]
mod theme_tests {
    use super::*;

    /// Every weighted pool entry of the carried data indexes a carried theme.
    #[test]
    fn every_weighted_pool_index_is_carried() {
        let mut pools = 0;
        for pool in core::iter::once(theme_data::PRIMARY_DEFAULT)
            .chain(theme_data::PRIMARY_MAPPING.iter().map(|(_, pool)| *pool))
            .chain(core::iter::once(theme_data::UPPER_CATACOMBS_PRIMARY))
            .chain(core::iter::once(theme_data::CATACOMBS_PRIMARY))
            .chain(core::iter::once(theme_data::HELL_PRIMARY))
            .chain(theme_data::THEMES.iter().map(|theme| theme.secondary))
        {
            pools += 1;
            if pool.is_empty() {
                continue; // a theme without its own secondary pool is the jar's normal case
            }
            for weight in pool {
                assert!(
                    usize::from(weight.key) < theme_data::THEMES.len(),
                    "pool names primary theme {} of {}",
                    weight.key,
                    theme_data::THEMES.len()
                );
            }
        }
        for pool in core::iter::once(theme_data::SECONDARY_DEFAULT)
            .chain(theme_data::SECONDARY_MAPPING.iter().map(|(_, pool)| *pool))
            .chain(core::iter::once(theme_data::UPPER_CATACOMBS_SECONDARY))
            .chain(core::iter::once(theme_data::CATACOMBS_SECONDARY))
            .chain(core::iter::once(theme_data::HELL_SECONDARY))
        {
            pools += 1;
            assert!(!pool.is_empty(), "a carried secondary pool is empty");
            for weight in pool {
                assert!(
                    usize::from(weight.key) < theme_data::SECONDARY_THEMES.len(),
                    "pool names secondary theme {} of {}",
                    weight.key,
                    theme_data::SECONDARY_THEMES.len()
                );
            }
        }
        assert!(pools > 10, "only {pools} pools read");
    }

    /// `Theme.randomTheme`: the biome's own pool wins, the default otherwise.
    #[test]
    fn the_biome_mapping_selects_the_mapped_theme() {
        let jungle = theme_index("dungeoncrawl:vanilla/jungle/default").expect("carried");
        assert_eq!(
            primary_pool("minecraft:jungle"),
            &[Weight {
                key: jungle,
                weight: 1
            }],
            "jungle must map to its own theme"
        );
        assert_eq!(
            theme_for_biome("minecraft:jungle", &mut SplitMix::new(1)),
            jungle
        );
        assert_eq!(
            primary_pool("minecraft:ocean"),
            theme_data::PRIMARY_DEFAULT,
            "an unmapped biome falls back to the default pool"
        );
    }

    /// The jar's default pool holds more than one theme, so the draw varies.
    #[test]
    fn the_default_pool_draw_spreads_over_seeds() {
        assert!(theme_data::PRIMARY_DEFAULT.len() > 1);
        let mut drawn = Vec::new();
        for seed in 0..32 {
            let theme = weighted(theme_data::PRIMARY_DEFAULT, &mut SplitMix::new(seed));
            if !drawn.contains(&theme) {
                drawn.push(theme);
            }
        }
        assert!(drawn.len() > 1, "the default draw always picked {drawn:?}");
    }

    /// A theme's own secondary pool wins over the biome's.
    #[test]
    fn the_secondary_theme_prefers_the_themes_own_pool() {
        let desert = theme_index("dungeoncrawl:vanilla/desert/default").expect("carried");
        assert!(!theme(desert).secondary.is_empty());
        let own: Vec<u16> = theme(desert).secondary.iter().map(|w| w.key).collect();
        for seed in 0..16 {
            let picked = secondary_for(desert, Some("minecraft:jungle"), &mut SplitMix::new(seed));
            assert!(own.contains(&picked), "picked {picked}, own {own:?}");
        }
        // A theme without its own pool reads the biome's mapping.
        let plain = theme_index(DEFAULT_THEME_KEY).expect("carried");
        assert!(theme(plain).secondary.is_empty());
        let jungle: Vec<u16> = secondary_pool("minecraft:jungle")
            .iter()
            .map(|w| w.key)
            .collect();
        for seed in 0..16 {
            let picked = secondary_for(plain, Some("minecraft:jungle"), &mut SplitMix::new(seed));
            assert!(jungle.contains(&picked));
        }
    }

    /// `postProcessDungeon`: layers 0-1 top, 2 upper, 3 catacombs, 4+ hell.
    #[test]
    fn layers_map_to_the_jar_pools() {
        let themes = Themes {
            top: (1, 2),
            upper: (3, 4),
            catacombs: (5, 6),
            hell: (7, 8),
        };
        assert_eq!(layer_themes(themes, 0), (1, 2));
        assert_eq!(layer_themes(themes, 1), (1, 2));
        assert_eq!(layer_themes(themes, 2), (3, 4));
        assert_eq!(layer_themes(themes, 3), (5, 6));
        assert_eq!(layer_themes(themes, 4), (7, 8));
        assert_eq!(layer_themes(themes, 9), (7, 8));
    }

    /// A forced top pair is kept and the lower pools are still drawn.
    #[test]
    fn a_forced_pair_keeps_the_lower_pools() {
        let desert = theme_index("dungeoncrawl:vanilla/desert/default").expect("carried");
        let birch = secondary_index("dungeoncrawl:vanilla/birch").expect("carried");
        let themes = roll_themes_with(None, Some((desert, birch)), &mut SplitMix::new(9));
        assert_eq!(themes.top, (desert, birch));
        assert!(
            theme_data::UPPER_CATACOMBS_PRIMARY
                .iter()
                .any(|w| w.key == themes.upper.0)
        );
        assert!(
            theme_data::CATACOMBS_PRIMARY
                .iter()
                .any(|w| w.key == themes.catacombs.0)
        );
        assert!(
            theme_data::HELL_PRIMARY
                .iter()
                .any(|w| w.key == themes.hell.0)
        );
    }

    /// A lower-layer pool reaches a theme that declares a decoration, so
    /// `DungeonDecoration` is reachable in game (the catacombs pool's
    /// `vanilla/catacombs/overgrown` declares vines).
    #[test]
    fn a_lower_layer_pool_reaches_a_decorated_theme() {
        let decorated: Vec<&str> = [
            theme_data::UPPER_CATACOMBS_PRIMARY,
            theme_data::CATACOMBS_PRIMARY,
            theme_data::HELL_PRIMARY,
        ]
        .iter()
        .flat_map(|pool| pool.iter())
        .filter(|weight| !theme(weight.key).decorations.is_empty())
        .map(|weight| theme(weight.key).key)
        .collect();
        assert!(
            !decorated.is_empty(),
            "no lower-layer pool theme declares a decoration"
        );
        assert!(
            theme_data::CATACOMBS_PRIMARY
                .iter()
                .any(|weight| !theme(weight.key).decorations.is_empty()),
            "the layer-3 pool must reach a decorated theme, found {decorated:?}"
        );
    }

    /// The jar's secondary block types read the secondary theme.
    #[test]
    fn a_secondary_role_reads_the_secondary_theme() {
        assert!(secondary_role(Role::Fence));
        assert!(secondary_role(Role::Pillar));
        assert!(!secondary_role(Role::Solid));
        let theme = default_theme();
        let secondary = secondary(secondary_index("dungeoncrawl:vanilla/birch").expect("carried"));
        assert_eq!(
            provider(theme, secondary, Role::Fence),
            secondary_provider(secondary, Role::Fence)
        );
        assert_eq!(
            provider(theme, secondary, Role::Solid),
            theme_provider(theme, Role::Solid)
        );
    }

    /// Every carried block id is a minecraft one: a mod block cannot resolve at
    /// this pin, so none is requested (the jar logs them as unknown instead).
    #[test]
    fn every_carried_choice_is_a_vanilla_block() {
        for choice in theme_data::THEMES
            .iter()
            .flat_map(|theme| theme.providers)
            .chain(
                theme_data::SECONDARY_THEMES
                    .iter()
                    .flat_map(|theme| theme.providers),
            )
            .flat_map(|provider| provider.choices)
        {
            assert!(
                choice.block.starts_with("minecraft:"),
                "{} is not a vanilla block",
                choice.block
            );
        }
    }
}

#[cfg(test)]
mod entrance_tests {
    use super::*;

    /// `Dungeon.findGenerationPoint`: `startHeight = minGroundHeight - 24`.
    #[test]
    fn entry_height_is_the_lowest_ground_minus_24() {
        assert_eq!(entry_height(100, -64), Ok(76));
        assert_eq!(entry_height(64, 0), Ok(40));
    }

    /// `marginToBottom = minGroundHeight - minY`, refused under 45.
    #[test]
    fn a_site_under_the_jars_45_block_margin_is_refused() {
        assert_eq!(
            entry_height(-20, -64),
            Err(EntryRefusal::Margin { margin: 44 })
        );
        assert!(entry_height(-20, -64).unwrap_err().message().contains("44"));
    }

    /// `DungeonBuilder.build`: `if (startPos.getY() < 16) return empty`.
    #[test]
    fn a_start_below_y_16_is_refused_like_the_jar_build() {
        assert_eq!(
            entry_height(35, -64),
            Err(EntryRefusal::StartHeight { start: 11 })
        );
        assert_eq!(entry_height(40, -64), Ok(16), "y 16 is not below 16");
    }

    /// `Dungeon.minHeight`: eight rings of `i * 5` blocks, four corners each.
    #[test]
    fn the_ground_samples_are_the_jars_eight_corner_rings() {
        let samples = ground_samples(100, 200);
        assert_eq!(samples.len(), 32);
        assert_eq!(samples[0], [95, 195]);
        assert_eq!(samples[1], [105, 195]);
        assert_eq!(samples[2], [95, 205]);
        assert_eq!(samples[3], [105, 205]);
        assert_eq!(samples[28], [60, 160], "the last ring is 40 blocks out");
        assert_eq!(samples[31], [140, 240]);
    }

    #[test]
    fn the_lowest_corner_decides_the_margin() {
        assert_eq!(min_ground_height(70, &[90, 12, 80]), 12);
        assert_eq!(min_ground_height(70, &[]), 70);
    }

    /// `DungeonEntrance.rotatedOffset`, all four rotations.
    #[test]
    fn the_entrance_offset_is_the_jars_rotated_offset() {
        assert_eq!(entrance_offset([1, 0, 2], 0, 5, 7), [1, 0, 2]);
        assert_eq!(entrance_offset([1, 0, 2], 1, 5, 7), [-8, 0, 1]);
        assert_eq!(entrance_offset([1, 0, 2], 2, 5, 7), [-5, 0, -8]);
        assert_eq!(entrance_offset([1, 0, 2], 3, 5, 7), [2, 0, -5]);
    }

    /// The entrance column runs from the piece to the surface, one turn per level.
    #[test]
    fn the_entrance_column_is_the_ground_above_the_piece() {
        assert_eq!(entrance_levels(40, 55), 15);
        assert_eq!(entrance_levels(40, 40), 0);
        assert_eq!(
            entrance_levels(40, 30),
            0,
            "a surface below the entrance adds no level"
        );
        assert_eq!(column_rotation(0), 0);
        assert_eq!(column_rotation(3), 3);
        assert_eq!(column_rotation(4), 0);
    }

    #[test]
    fn the_entrance_sits_one_layer_above_its_layer() {
        assert_eq!(entrance_y(64), 73);
        assert_eq!(entrance_y(64) - 64, ENTRANCE_OFFSET);
    }
}

#[cfg(test)]
mod pillar_tests {
    use super::*;

    fn occluding(set: &'static [[i32; 3]]) -> impl FnMut([i32; 3]) -> bool {
        move |pos| set.contains(&pos)
    }

    /// `generateSimplePillar`: the column fills every cell up to the first
    /// occluding one, which it keeps.
    #[test]
    fn the_descent_stops_at_the_first_occluding_cell() {
        let cells = pillar_cells([10, 5, 10], occluding(&[[10, 2, 10]]));
        assert_eq!(cells, vec![[10, 5, 10], [10, 4, 10], [10, 3, 10]]);
    }

    /// A start whose own cell occludes writes nothing (the jar returns first).
    #[test]
    fn an_occluded_start_writes_nothing() {
        assert!(pillar_cells([0, 5, 0], occluding(&[[0, 5, 0]])).is_empty());
    }

    /// The descent is bounded by y > 0: the y 0 cell is never written.
    #[test]
    fn the_descent_never_writes_y_zero() {
        assert_eq!(
            pillar_cells([0, 2, 0], |_| false),
            vec![[0, 2, 0], [0, 1, 0]]
        );
        assert!(pillar_cells([0, 0, 0], |_| false).is_empty());
    }

    /// The descent is one column: x and z never move.
    #[test]
    fn the_descent_keeps_its_column() {
        let cells = pillar_cells([-7, 4, 3], |_| false);
        assert!(cells.iter().all(|c| c[0] == -7 && c[2] == 3));
        assert_eq!(cells.len(), 4);
    }

    /// `DungeonModelBlockType`: exactly the six `.expandable()` types.
    #[test]
    fn expandable_roles_are_the_jars_six() {
        for role in [
            Role::Solid,
            Role::Generic,
            Role::SolidPillar,
            Role::SolidFloor,
            Role::Pillar,
            Role::Material,
        ] {
            assert!(role_expandable(role), "{role:?} is expandable");
        }
        for role in [
            Role::Air,
            Role::Chest,
            Role::Floor,
            Role::SolidStairs,
            Role::Carpet,
            Role::Other,
            Role::Fence,
        ] {
            assert!(!role_expandable(role), "{role:?} is not expandable");
        }
    }

    /// `DungeonModelBlockType`: exactly the two `.pillar()` types.
    #[test]
    fn pillar_roles_are_the_jars_two() {
        assert!(role_pillar(Role::SolidPillar));
        assert!(role_pillar(Role::Pillar));
        for role in [Role::Solid, Role::Material, Role::Chest, Role::Air] {
            assert!(!role_pillar(role), "{role:?} is not a pillar type");
        }
    }

    /// `hasPillarAt`: `x % 6 == 0 && z % 3 == 0` on the unrotated axes, swapped
    /// for a quarter turn; negative world coordinates are ordinary multiples.
    #[test]
    fn the_grid_rule_follows_the_piece_rotation() {
        assert!(has_pillar_at(0, [12, 5, 9]));
        assert!(!has_pillar_at(0, [9, 5, 12]), "x is not a sixth");
        assert!(has_pillar_at(2, [12, 5, 9]), "180 keeps the axes");
        assert!(has_pillar_at(1, [9, 5, 12]), "a quarter turn swaps them");
        assert!(!has_pillar_at(1, [12, 5, 9]));
        assert!(has_pillar_at(3, [9, 5, 12]));
        assert!(has_pillar_at(0, [-12, 5, -9]));
        assert!(!has_pillar_at(0, [0, 5, 1]));
    }

    /// The pillar draws the theme's own solid provider, not a fixed stand-in.
    #[test]
    fn the_pillar_draws_the_themes_solid_block() {
        let theme = theme(0);
        let secondary = secondary(0);
        let mut rng = SplitMix::new(11);
        let block = draw_role(theme, secondary, Role::Solid, &mut rng)
            .expect("the default theme provides a solid block");
        let choices = provider(theme, secondary, Role::Solid).expect("a solid provider");
        assert!(choices.iter().any(|choice| choice.block == block));
    }

    /// `placeTopStair`: empty cell, occluding cell above, nothing else.
    #[test]
    fn the_cap_needs_an_empty_cell_under_a_solid_one() {
        assert!(cap_stair_target(true, true));
        assert!(
            !cap_stair_target(false, true),
            "a filled cell keeps its block"
        );
        assert!(
            !cap_stair_target(true, false),
            "nothing to hang the stair from"
        );
    }

    /// `Orientation.getOppositeRotationFromFacing`: N/E/S/W → 1/2/3/0.
    #[test]
    fn connector_jar_rotations_match_the_jars_orientation() {
        assert_eq!(CONNECTOR_JAR_ROTATIONS, [1, 2, 3, 0]);
    }

    /// Jar Rotation 0/180 (W/E sides): shift z by -(length-3)/2, box x=5,
    /// z=length.
    #[test]
    fn connector_adjust_shifts_z_for_east_and_west_sides() {
        assert_eq!(
            connector_adjust([100, 64, 200], 2, 5, 5),
            ([100, 64, 199], [5, 5, 5])
        );
        assert_eq!(
            connector_adjust([100, 64, 200], 0, 5, 5),
            ([100, 64, 199], [5, 5, 5])
        );
    }

    /// Jar Rotation 90/270 (N/S sides): shift x by -(length-3)/2, box
    /// x=length, z=5.
    #[test]
    fn connector_adjust_shifts_x_for_north_and_south_sides() {
        assert_eq!(
            connector_adjust([100, 64, 200], 1, 5, 5),
            ([99, 64, 200], [5, 5, 5])
        );
        assert_eq!(
            connector_adjust([100, 64, 200], 3, 5, 5),
            ([99, 64, 200], [5, 5, 5])
        );
    }

    /// A length-7 connector shifts by 2, not 1, and its box is 7 along the
    /// shifted axis.
    #[test]
    fn connector_adjust_scales_with_the_model_length() {
        assert_eq!(
            connector_adjust([100, 64, 200], 2, 7, 5),
            ([100, 64, 198], [5, 5, 7])
        );
        assert_eq!(
            connector_adjust([100, 64, 200], 1, 7, 5),
            ([98, 64, 200], [7, 5, 5])
        );
    }

    /// The branch is keyed on the jar's rotation: E/W (odd sides) use the z
    /// branch, N/S (even sides) the x branch, opposite the old turn parity.
    #[test]
    fn connector_adjust_uses_the_jars_rotation_across_all_four_sides() {
        let ring = [40, 12, -80];
        for (side, jar_rotation) in CONNECTOR_JAR_ROTATIONS.iter().copied().enumerate() {
            let (origin, extent) = connector_adjust(ring, jar_rotation, 7, 5);
            if side.is_multiple_of(2) {
                assert_eq!(origin, [38, 12, -80], "side {side} shifts x");
                assert_eq!(extent, [7, 5, 5], "side {side} box");
            } else {
                assert_eq!(origin, [40, 12, -82], "side {side} shifts z");
                assert_eq!(extent, [5, 5, 7], "side {side} box");
            }
        }
    }
}
