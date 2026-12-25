//! The glue: register the structure type, resolve the carried theme's block
//! states once per worker, place one model piece, and answer `/dungeoncrawl`.
//!
//! Every decision is in [`crate::runtime`]; this file only speaks the game's
//! vocabulary. The three adapters are `ContextRandom` (the game's
//! `StructureRandom` as the rule's RNG), the state table (resolved once from
//! the worker's block metadata) and the command readout.

use crate::layout;
use crate::loot_tables;
use crate::model_data;
use crate::monsters;
use crate::runtime;
use crate::selector;
use mod_api::{
    self, ActiveEffect, BlockKey, BlockMetadata, BlockState, BoundingBox, Command,
    CommandArgumentError, CommandArgumentKind, CommandArgumentType, CommandArgumentValue,
    CommandSender, CommandSource, CommandSuggestion, Compound, EffectKey, EntityJoinLevelEvent,
    EquipmentSlot, Flow, FoundStructure, GenerationContext, HeightmapType, ItemKey, ItemStack,
    LootFunctionEvent, PieceContext, Registrar, RegistrationContext, RunModCommandEvent,
    ServerHost, StructureError, StructurePiece, StructureRandom, StructureType, Tag, Text,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// The mod's id, which is also its resource namespace.
const MOD_ID: &str = "dungeoncrawl";
/// The `type` the carried data-pack structure names: `dungeoncrawl:dungeon`.
pub const TYPE_ID: &str = "dungeon";
/// The jar's grid start offset: `startPos = chunk * 16 - 8 * 9 - 4`, so grid
/// tile (8, 8) lands four blocks west/north of the chunk's block origin.
const GRID_OFFSET: i32 = 76;
/// The four horizontal direction names, indexed like the jar's facing.
const DIRECTION_NAMES: [&str; 4] = ["north", "east", "south", "west"];
/// The spawner's own defaults at this pin (`SPAWNER_FIELDS`,
/// `horizon-world/src/worldgen/structure/processor.rs`), beyond the jar's
/// delay/count ranges.
const REQUIRED_PLAYER_RANGE: i16 = 16;
const SPAWN_RANGE: i16 = 4;
const MAX_NEARBY_ENTITIES: i16 = 6;
const INITIAL_DELAY: i16 = 20;
/// The last layer stack generated and where grid tile (0,0) of layer 0 sits
/// in the world, for `/dungeoncrawl status` and the positions it prints.
struct Generated {
    layouts: Vec<layout::Layout>,
    origin: [i32; 3],
}

/// The last reason generation refused, for `/dungeoncrawl status`.
static REFUSAL: Mutex<Option<String>> = Mutex::new(None);
/// What the last entrance placement wrote, for `/dungeoncrawl status`: the
/// column it filled and one probe block of each part.
#[derive(Default)]
struct EntranceProbe {
    origin: [i32; 3],
    model: &'static str,
    levels: usize,
    offset: [i32; 3],
    column: Option<([i32; 3], &'static str)>,
    probe: Option<([i32; 3], &'static str)>,
}
static ENTRANCE_PROBE: Mutex<Option<EntranceProbe>> = Mutex::new(None);
/// The last generated layout and its world origin.
static GENERATED: Mutex<Option<Generated>> = Mutex::new(None);
/// The block keys, resolved once at registration in theme order.
static BLOCKS: OnceLock<Vec<BlockKey>> = OnceLock::new();
/// The chest block key.
static CHEST_KEY: OnceLock<BlockKey> = OnceLock::new();
/// The spawner block key.
static SPAWNER_KEY: OnceLock<BlockKey> = OnceLock::new();
/// The item keys the loot functions and the monster equipment may write,
/// and the effect keys the potion table names, resolved at registration.
static ITEM_KEYS: OnceLock<Vec<(String, ItemKey)>> = OnceLock::new();
static EFFECT_KEYS: OnceLock<Vec<(String, EffectKey)>> = OnceLock::new();
/// How many custom loot-function calls the game has dispatched to this mod.
static LOOT_CALLS: AtomicUsize = AtomicUsize::new(0);
static LOOT_DISPATCHED: AtomicUsize = AtomicUsize::new(0);
static LOOT_LAST: Mutex<Option<String>> = Mutex::new(None);
/// Equip writes and potion adds the spawn hook has made, plus the join
/// funnel counters that make a silent hook visible in `/dungeoncrawl status`.
static MONSTER_EQUIPS: AtomicUsize = AtomicUsize::new(0);
static MONSTER_POTIONS: AtomicUsize = AtomicUsize::new(0);
static JOIN_CALLS: AtomicUsize = AtomicUsize::new(0);
static JOIN_TAGGED: AtomicUsize = AtomicUsize::new(0);
/// The first few decoration and secondary-theme blocks the last generation
/// placed, for the in-game read-back (a probe cell may be overwritten later, so
/// several are kept).
static DECORATION_PROBE: Mutex<Vec<String>> = Mutex::new(Vec::new());
static SECONDARY_PROBE: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// How many probe lines the readout keeps per family.
const PROBE_LIMIT: usize = 5;

/// One pillar column the placement grew, for the in-game read-back: the cell
/// below the model block it started from, how many cells it wrote, the first
/// cell it did not write, why it stopped, and the first/last block it wrote.
#[derive(Clone, Debug)]
struct PillarRecord {
    start: [i32; 3],
    cells: usize,
    stop: i32,
    reason: &'static str,
    first: &'static str,
    last: &'static str,
}

/// The last generation's pillar columns, the starts whose below cell already
/// occluded, and the top-stair caps, for `/dungeoncrawl status`.
static PILLAR_PROBE: Mutex<Vec<PillarRecord>> = Mutex::new(Vec::new());
static PILLAR_SKIP_PROBE: Mutex<Vec<[i32; 3]>> = Mutex::new(Vec::new());
static PILLAR_STAIR_PROBE: Mutex<Vec<([i32; 3], &'static str, &'static str)>> =
    Mutex::new(Vec::new());
/// How many pillar records the readout keeps.
const PILLAR_PROBE_LIMIT: usize = 12;
/// The `/dungeoncrawl theme` override: the top theme pair the next generation
/// uses instead of the rolled top pool. The jar's `SpawnDungeonCommand` assigns
/// `builder.theme`/`builder.secondaryTheme` before `determineThemes` keeps them.
static THEME_OVERRIDE: Mutex<Option<(u16, u16)>> = Mutex::new(None);

/// One chest the placement wrote: its position, the rolled table and the roll,
/// the piece's stage (its layer) and the theme pair written into its NBT. A
/// placement-time decision like the decoration probe, kept for the status.
#[derive(Clone, Copy, Debug)]
struct ChestRecord {
    pos: [i32; 3],
    table: &'static str,
    roll: u32,
    stage: i32,
    theme: u16,
    secondary: u16,
}

/// Every chest of the last generation, in placement order (one per position).
static CHEST_LOG: Mutex<Vec<ChestRecord>> = Mutex::new(Vec::new());
/// How many chest records the log keeps.
const CHEST_LOG_LIMIT: usize = 96;

/// The jar's four custom command argument types. Each parses a resource id
/// against carried data and completes from it; the pure rules live in
/// [`crate::runtime`].
#[derive(Clone, Copy, Debug, Default)]
struct ThemeArgument;

impl CommandArgumentType for ThemeArgument {
    fn kind(&self) -> CommandArgumentKind {
        // An id carries `:` and `/`, which end a word.
        CommandArgumentKind::Greedy
    }

    fn parse(&self, input: &str) -> Result<String, CommandArgumentError> {
        runtime::parse_theme_argument(input)
            .map(|index| runtime::theme(index).key.to_owned())
            .map_err(|message| CommandArgumentError::new(Text::literal(message)))
    }

    fn suggest(&self, _sender: Option<&CommandSender>, prefix: &str) -> Vec<CommandSuggestion> {
        runtime::theme_suggestions(prefix)
            .into_iter()
            .map(CommandSuggestion::new)
            .collect()
    }
}

/// The jar's `SecondaryThemeArgument`.
#[derive(Clone, Copy, Debug, Default)]
struct SecondaryThemeArgument;

impl CommandArgumentType for SecondaryThemeArgument {
    fn kind(&self) -> CommandArgumentKind {
        CommandArgumentKind::Greedy
    }

    fn parse(&self, input: &str) -> Result<String, CommandArgumentError> {
        runtime::parse_secondary_argument(input)
            .map(|index| runtime::secondary(index).key.to_owned())
            .map_err(|message| CommandArgumentError::new(Text::literal(message)))
    }

    fn suggest(&self, _sender: Option<&CommandSender>, prefix: &str) -> Vec<CommandSuggestion> {
        runtime::secondary_suggestions(prefix)
            .into_iter()
            .map(CommandSuggestion::new)
            .collect()
    }
}

/// The jar's `DungeonModelArgument`.
#[derive(Clone, Copy, Debug, Default)]
struct DungeonModelArgument;

impl CommandArgumentType for DungeonModelArgument {
    fn kind(&self) -> CommandArgumentKind {
        CommandArgumentKind::Greedy
    }

    fn parse(&self, input: &str) -> Result<String, CommandArgumentError> {
        runtime::parse_model_argument(input)
            .map(|index| model_data::MODELS[index as usize].key.to_owned())
            .map_err(|message| CommandArgumentError::new(Text::literal(message)))
    }

    fn suggest(&self, _sender: Option<&CommandSender>, prefix: &str) -> Vec<CommandSuggestion> {
        runtime::model_suggestions(prefix)
            .into_iter()
            .map(CommandSuggestion::new)
            .collect()
    }
}

/// The jar's `ModelBlockDefinitionArgument`.
#[derive(Clone, Copy, Debug, Default)]
struct ModelBlockDefinitionArgument;

impl CommandArgumentType for ModelBlockDefinitionArgument {
    fn kind(&self) -> CommandArgumentKind {
        CommandArgumentKind::Greedy
    }

    fn parse(&self, input: &str) -> Result<String, CommandArgumentError> {
        runtime::parse_definition_argument(input)
            .map(|index| crate::definitions::DEFINITIONS[index].key.to_owned())
            .map_err(|message| CommandArgumentError::new(Text::literal(message)))
    }

    fn suggest(&self, _sender: Option<&CommandSender>, prefix: &str) -> Vec<CommandSuggestion> {
        runtime::definition_suggestions(prefix)
            .into_iter()
            .map(CommandSuggestion::new)
            .collect()
    }
}
/// Register the structure type and request every block a model can write.
pub fn register(r: &mut dyn Registrar, _cx: &RegistrationContext) {
    let mut keys = Vec::new();
    for name in runtime::all_block_names() {
        keys.push(r.block_key(name));
    }
    let _ = BLOCKS.set(keys);
    let _ = CHEST_KEY.set(r.block_key("minecraft:chest"));

    // Every item id a loot function can write must be resolved before the
    // hook runs: LootFunctionEvent carries no Registrar and no Host.
    let mut items = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut add = |r: &mut dyn Registrar, id: &str| {
        if seen.insert(id.to_owned()) {
            items.push((id.to_owned(), r.item_key(id)));
        }
    };
    for picks in loot_tables::STAGES {
        for (item, _) in picks.iter() {
            add(r, item);
        }
    }
    for id in loot_tables::POTIONS {
        add(r, "minecraft:potion");
        let splash = id.contains("harming") || id.contains("poison");
        add(
            r,
            if splash {
                "minecraft:splash_potion"
            } else {
                "minecraft:potion"
            },
        );
    }
    for id in [
        "minecraft:stone_bricks",
        "minecraft:book",
        "minecraft:shield",
        "minecraft:suspicious_stew",
    ] {
        add(r, id);
    }
    // Every monster equipment id of all five stages, so a spawn hook can
    // resolve the jar's pick to a key without a Registrar.
    for stage in 0..5 {
        for pool in [
            monsters::ARMOR[stage].helmet,
            monsters::ARMOR[stage].chestplate,
            monsters::ARMOR[stage].leggings,
            monsters::ARMOR[stage].boots,
            monsters::WEAPONS[stage].melee,
            monsters::WEAPONS[stage].ranged,
        ] {
            for entry in pool {
                add(r, entry.id);
            }
        }
    }
    let _ = ITEM_KEYS.set(items);

    let mut effects: Vec<(String, EffectKey)> = Vec::new();
    let mut seen_effects = std::collections::BTreeSet::new();
    for stage in monsters::POTIONS {
        for entry in stage.effects.iter().chain(stage.guaranteed.iter()) {
            if seen_effects.insert(entry.effect) {
                effects.push((entry.effect.to_owned(), r.effect_key(entry.effect)));
            }
        }
    }
    let _ = EFFECT_KEYS.set(effects);
    let _ = SPAWNER_KEY.set(r.block_key("minecraft:spawner"));

    // The jar's four custom argument types, named by the command usages.
    r.register_command_argument("dungeoncrawl:theme", ThemeArgument);
    r.register_command_argument("dungeoncrawl:secondary_theme", SecondaryThemeArgument);
    r.register_command_argument("dungeoncrawl:model", DungeonModelArgument);
    r.register_command_argument(
        "dungeoncrawl:block_definition",
        ModelBlockDefinitionArgument,
    );

    r.register_structure_type(TYPE_ID, DungeonType);
}

/// The registered type: the jar's `dungeoncrawl:dungeon`, as this port's code.
#[derive(Clone, Copy, Debug, Default)]
pub struct DungeonType;

impl StructureType for DungeonType {
    fn find_generation_point(&self, context: &mut dyn GenerationContext) -> Option<FoundStructure> {
        match generate(context) {
            Ok(found) => Some(found),
            Err(error) => {
                *REFUSAL.lock().expect("the refusal slot is not poisoned") = Some(error);
                None
            }
        }
    }

    fn load_piece(
        &self,
        metadata: &dyn BlockMetadata,
        tag: &Compound,
    ) -> Result<Arc<dyn StructurePiece>, StructureError> {
        let states = states(metadata)?;
        let origin = saved_origin(tag)
            .ok_or_else(|| StructureError("the saved dungeon piece has no Origin".to_owned()))?;
        let kind = match lookup(tag, "Kind") {
            Some(Tag::String(name)) => {
                let name = name.to_string_lossy();
                layout::Kind::from_name(&name)
                    .ok_or_else(|| StructureError(format!("unknown dungeon piece kind {name}")))?
            }
            // A piece saved before the layout slice is the single connector node.
            _ => layout::Kind::Node,
        };
        let mut sides = [false; 4];
        if let Some(Tag::IntArray(open)) = lookup(tag, "Sides") {
            for (slot, value) in sides.iter_mut().zip(open.iter()) {
                *slot = *value != 0;
            }
        }
        let rotation = match lookup(tag, "Rotation") {
            Some(Tag::Int(value)) => (*value).clamp(0, 3) as u8,
            _ => 0,
        };
        let stage = match lookup(tag, "Stage") {
            Some(Tag::Int(value)) => *value,
            _ => 0,
        };
        let stair_type = match lookup(tag, "StairType") {
            Some(Tag::Int(value)) => (*value).clamp(0, 1) as u8,
            _ => 0,
        };
        let model = match lookup(tag, "Model") {
            Some(Tag::String(key)) => selector::model_index(&key.to_string_lossy()),
            _ => None,
        };
        let mut features = Vec::new();
        if let Some(Tag::List(saved)) = lookup(tag, "Features") {
            features = load_features(saved);
        }
        let mut multipart = Vec::new();
        if let Some(Tag::List(saved)) = lookup(tag, "Multipart") {
            multipart = load_multiparts(saved);
        }
        let variation = match lookup(tag, "Variation") {
            Some(Tag::IntArray(values)) if values.len() == 8 => {
                let mut out = [0u8; 8];
                for (slot, value) in out.iter_mut().zip(values) {
                    *slot = (*value).clamp(0, 255) as u8;
                }
                out
            }
            _ => [0; 8],
        };
        let theme = match lookup(tag, "Theme") {
            Some(Tag::Int(value)) => u16::try_from(*value).unwrap_or(0),
            _ => 0,
        };
        let secondary = match lookup(tag, "Secondary") {
            Some(Tag::Int(value)) => u16::try_from(*value).unwrap_or(0),
            _ => 0,
        };
        Ok(Arc::new(DungeonPiece {
            origin,
            kind,
            sides,
            rotation,
            stair_type,
            stage,
            model,
            features,
            multipart,
            variation,
            theme,
            secondary,
            states: Arc::new(states),
        }))
    }
}

/// The start: the jar's layer stack, each layer a 17x17 grid of rooms, nodes
/// and corridors walked from the layer above's stairs. The jar's layer
/// generator decides where every piece sits; this port places one
/// `StructurePiece` per grid tile of every layer, nine blocks apart.
fn generate(context: &mut dyn GenerationContext) -> Result<FoundStructure, String> {
    DECORATION_PROBE
        .lock()
        .expect("the decoration probe is not poisoned")
        .clear();
    SECONDARY_PROBE
        .lock()
        .expect("the secondary probe is not poisoned")
        .clear();
    CHEST_LOG
        .lock()
        .expect("the chest log is not poisoned")
        .clear();
    *ENTRANCE_PROBE
        .lock()
        .expect("the entrance probe is not poisoned") = None;
    PILLAR_PROBE
        .lock()
        .expect("the pillar probe is not poisoned")
        .clear();
    PILLAR_SKIP_PROBE
        .lock()
        .expect("the pillar skip probe is not poisoned")
        .clear();
    PILLAR_STAIR_PROBE
        .lock()
        .expect("the pillar stair probe is not poisoned")
        .clear();
    let chunk = context.chunk();
    // Dungeon.findGenerationPoint: the ground scan is the lowest column of
    // eight rings of i*5 blocks around the chunk centre; the dungeon starts 24
    // below it and is refused under 45 blocks of margin (or below y 16).
    let center_x = chunk.x * 16 + 7;
    let center_z = chunk.z * 16 + 7;
    // getFirstOccupiedHeight = getBaseHeight - 1; the ring corners use
    // getFirstFreeHeight = getBaseHeight.
    let center_height = context.base_height(center_x, center_z, HeightmapType::WorldSurface) - 1;
    let samples: Vec<i32> = runtime::ground_samples(center_x, center_z)
        .into_iter()
        .map(|[x, z]| context.base_height(x, z, HeightmapType::OceanFloorWg))
        .collect();
    let min_ground = runtime::min_ground_height(center_height, &samples);
    let y = runtime::entry_height(min_ground, context.min_y()).map_err(|r| r.message())?;
    // The jar's DungeonBuilder: startPos = chunk * 16 - HALF_GRID_SIZE * 9 - 4.
    let origin = [chunk.x * 16 - GRID_OFFSET, y, chunk.z * 16 - GRID_OFFSET];
    let states = Arc::new(states(context.metadata()).map_err(|e| e.0)?);
    let count = layout::layer_count(y - context.min_y());
    let forced = *THEME_OVERRIDE
        .lock()
        .expect("the theme override slot is not poisoned");
    let layouts = {
        let mut rng = ContextRandom {
            random: context.random(),
        };
        layout::generate_stack_with(&mut rng, count, forced)
    };
    let total: usize = layouts.iter().map(|l| l.pieces.len()).sum();
    let mut pieces: Vec<Arc<dyn StructurePiece>> = Vec::with_capacity(total);
    for layer in &layouts {
        for planned in &layer.pieces {
            pieces.push(Arc::new(DungeonPiece {
                origin: piece_pos(origin, planned, layer.layer),
                kind: planned.kind,
                sides: planned.sides,
                rotation: planned.rotation,
                stair_type: planned.stair_type,
                stage: planned.stage,
                model: planned.model,
                features: planned.features.clone(),
                multipart: planned.multipart.clone(),
                variation: planned.variation,
                theme: layer.theme,
                secondary: layer.secondary,
                states: Arc::clone(&states),
            }));
        }
    }
    *GENERATED.lock().expect("the layout slot is not poisoned") =
        Some(Generated { layouts, origin });
    *REFUSAL.lock().expect("the refusal slot is not poisoned") = None;
    Ok(FoundStructure {
        // The jar's stub position is the chunk's centre column at ground height.
        position: [center_x, center_height, center_z],
        pieces,
    })
}

/// A grid tile's world position on one layer.
fn world_pos(origin: [i32; 3], tile: [i32; 2], layer: i32) -> [i32; 3] {
    [
        origin[0] + tile[0] * layout::CELL,
        origin[1] - layer * layout::LAYER_SPACING,
        origin[2] + tile[1] * layout::CELL,
    ]
}

/// One planned piece's world position: the layer's grid position, the entrance
/// one layer spacing above layer 0 (`DungeonBuilder.build`), and a node
/// connector re-centred by `DungeonNodeConnector.adjustPositionAndBounds`.
fn piece_pos(origin: [i32; 3], piece: &layout::Piece, layer: i32) -> [i32; 3] {
    let pos = world_pos(origin, piece.pos, layer);
    if piece.kind == layout::Kind::Entrance {
        [pos[0], runtime::entrance_y(pos[1]), pos[2]]
    } else if piece.kind == layout::Kind::NodeConnector
        && let Some(model) = piece.model
    {
        let model = &model_data::MODELS[model as usize];
        runtime::connector_adjust(
            pos,
            piece.rotation,
            i32::from(model.length),
            i32::from(model.height),
        )
        .0
    } else {
        pos
    }
}

/// One piece: a model of the layout, its open sides and where it sits.
#[derive(Debug)]
pub struct DungeonPiece {
    origin: [i32; 3],
    kind: layout::Kind,
    sides: [bool; 4],
    rotation: u8,
    stair_type: u8,
    stage: i32,
    /// The per-role model this piece drew (`None` for stairs and for a piece
    /// saved before the model slice, which falls back to the stand-in tables).
    model: Option<u16>,
    /// Features rolled from the selected model, in the model's local frame.
    features: Vec<runtime::FeaturePick>,
    /// Multipart overrides rolled for this piece.
    multipart: Vec<layout::MultipartPick>,
    /// The jar's variation bytes for a model that enables variation.
    variation: [u8; 8],
    /// The layer's primary and secondary theme indexes (`layout::Piece`).
    theme: u16,
    secondary: u16,
    states: Arc<Vec<BlockState>>,
}

impl DungeonPiece {
    /// The carried per-role model this piece places.
    fn model(&self) -> Option<&'static model_data::Model> {
        self.model.map(|index| &model_data::MODELS[index as usize])
    }

    /// The quarter turns the model is built at (`DungeonRoom` builds unrotated).
    fn model_rotation(&self) -> u8 {
        if self.kind == layout::Kind::Room {
            0
        } else {
            self.rotation
        }
    }

    /// The model's block extent at this piece's rotation, as `[min, max]`
    /// corners relative to the piece origin, unioned with every connector and
    /// every feature position (features write up to two blocks beyond their
    /// position, so they carry a margin).
    fn bounds(&self) -> ([i32; 3], [i32; 3]) {
        let mut min = [i32::MAX; 3];
        let mut max = [i32::MIN; 3];
        {
            let mut include = |origin: [i32; 3], model: &model_data::Model, rotation: u8| {
                for block in model.blocks {
                    let pos = runtime::model_pos(origin, model, rotation, block.pos);
                    for axis in 0..3 {
                        min[axis] = min[axis].min(pos[axis]);
                        max[axis] = max[axis].max(pos[axis]);
                    }
                }
            };
            if let Some(model) = self.model() {
                include([0, 0, 0], model, self.model_rotation());
            }
            for pick in &self.multipart {
                include(
                    pick.offset,
                    &model_data::MODELS[pick.model as usize],
                    pick.rotation,
                );
            }
        }
        if let Some(model) = self.model() {
            for feature in &self.features {
                let pos = runtime::model_pos([0, 0, 0], model, self.model_rotation(), feature.pos);
                include_point(&mut min, &mut max, pos);
            }
            include_multipart_features(&mut min, &mut max, &self.multipart, [0, 0, 0]);
        }
        if min[0] == i32::MAX {
            return ([0, 0, 0], [0, 0, 0]);
        }
        (min, max)
    }

    /// The legacy stand-in model's extent, for a piece with no per-role model.
    fn legacy_extent(&self) -> [i32; 3] {
        let mut extent = [0, 0, 0];
        for block in self.kind.legacy_model(self.stair_type) {
            for (axis, size) in extent.iter_mut().zip(block.pos) {
                *axis = (*axis).max(size + 1);
            }
        }
        if self.rotation % 2 == 1 {
            [extent[2], extent[1], extent[0]]
        } else {
            extent
        }
    }

    /// `DungeonEntrance.postProcess`: fill the staircase layer from the piece up
    /// to the surface (one level per block, a quarter turn each), then place the
    /// entrance model on top at its rotated offset. Records one probe per part.
    fn place_entrance(
        &self,
        context: &mut dyn PieceContext,
        clip: BoundingBox,
    ) -> Result<(), StructureError> {
        let [x, y, z] = self.origin;
        let model = self
            .model()
            .ok_or_else(|| StructureError("the entrance has no carried model".to_owned()))?;
        let theme = runtime::theme(self.theme);
        let secondary = runtime::secondary(self.secondary);
        let surface = context
            .height(HeightmapType::WorldSurface, x + 4, z + 4)
            .unwrap_or(y);
        let levels = runtime::entrance_levels(y, surface);
        let staircase = &model_data::MODELS[model_data::STAIRCASE_LAYER as usize];
        let mut column = None;
        for level in 0..levels {
            let level = i32::try_from(level).unwrap_or(0);
            let placed = {
                let mut rng = ContextRandom {
                    random: context.random(),
                };
                runtime::place_model_at(
                    [x + 2, y + level, z + 2],
                    [0, 0, 0],
                    staircase,
                    runtime::column_rotation(level),
                    None,
                    theme,
                    secondary,
                    &mut rng,
                )
            };
            for block in &placed {
                if clip.is_inside(block.pos) {
                    column.get_or_insert((block.pos, block.block));
                }
            }
            self.write(context, clip, &placed)?;
        }
        let turns = runtime::column_rotation(i32::try_from(levels).unwrap_or(0));
        let offset = runtime::entrance_offset(model.offset, turns, model.width, model.length);
        let placed = {
            let mut rng = ContextRandom {
                random: context.random(),
            };
            runtime::place_model_at(
                [x + 4, y + i32::try_from(levels).unwrap_or(0), z + 4],
                offset,
                model,
                turns,
                None,
                theme,
                secondary,
                &mut rng,
            )
        };
        let mut probe = None;
        for block in &placed {
            if clip.is_inside(block.pos) {
                probe.get_or_insert((block.pos, block.block));
            }
        }
        self.write(context, clip, &placed)?;
        // DungeonEntrance builds with expandDownwards = true: expandable model
        // blocks at local y 0 grow a simple pillar below.
        self.grow_pillars_at(
            context,
            model,
            [x + 4, y + i32::try_from(levels).unwrap_or(0), z + 4],
            offset,
            turns,
            true,
            false,
        )?;
        let mut slot = ENTRANCE_PROBE
            .lock()
            .expect("the entrance probe is not poisoned");
        match slot.as_mut() {
            Some(existing) => {
                existing.column = existing.column.or(column);
                existing.probe = existing.probe.or(probe);
            }
            None => {
                *slot = Some(EntranceProbe {
                    origin: self.origin,
                    model: model.key,
                    levels,
                    offset,
                    column,
                    probe,
                });
            }
        }
        Ok(())
    }

    /// Write one placed block list: resolve each state (properties rotated with
    /// the model), set it, and attach the loot block entity to a chest. One
    /// resolution per distinct block+property set, cached for this placement.
    fn write(
        &self,
        context: &mut dyn PieceContext,
        clip: BoundingBox,
        placed: &[runtime::ModelPlaced],
    ) -> Result<(), StructureError> {
        let mut cache: std::collections::HashMap<(usize, usize, u8), BlockState> =
            std::collections::HashMap::new();
        for block in placed {
            if !clip.is_inside(block.pos) {
                continue;
            }
            let index = runtime::state_index(block.block)
                .ok_or_else(|| StructureError(format!("{} has no block key", block.block)))?;
            let default = *self.states.get(index).ok_or_else(|| {
                StructureError(format!("state {} is not in the resolved table", index))
            })?;
            let state = if block.props.is_empty() {
                default
            } else {
                let key = (index, block.props.as_ptr() as usize, block.turns);
                match cache.get(&key) {
                    Some(state) => *state,
                    None => {
                        let props = runtime::rotate_props(block.props, block.turns);
                        let state = context.state_with(default.block(), &props);
                        cache.insert(key, state);
                        state
                    }
                }
            };
            context.set_block(block.pos, state);
            if block.chest {
                attach_chest(context, block.pos, self.stage, self.theme, self.secondary);
            }
            let mut probe = SECONDARY_PROBE
                .lock()
                .expect("the secondary probe is not poisoned");
            if probe.len() < PROBE_LIMIT
                && !probe.iter().any(|line| {
                    line.starts_with(&format!(
                        "secondary: {} {} {} ",
                        block.pos[0], block.pos[1], block.pos[2]
                    ))
                })
                && runtime::secondary(self.secondary)
                    .providers
                    .iter()
                    .any(|p| p.choices.iter().any(|c| c.block == block.block))
            {
                probe.push(format!(
                    "secondary: {} {} {} {} from {}",
                    block.pos[0],
                    block.pos[1],
                    block.pos[2],
                    block.block,
                    runtime::secondary(self.secondary).key
                ));
            }
            drop(probe);
        }
        Ok(())
    }

    /// The jar's pillar generator for this piece's own model:
    /// `DungeonPiece.placeBlock`'s two branches (`expandDownwards` is the
    /// entrance, everything else the fancy path).
    fn grow_pillars(
        &self,
        context: &mut dyn PieceContext,
        expand_downwards: bool,
    ) -> Result<(), StructureError> {
        let Some(model) = self.model() else {
            return Ok(());
        };
        let turns = self.model_rotation();
        let offset = runtime::model_offset(model, turns);
        self.grow_pillars_at(
            context,
            model,
            self.origin,
            [
                i32::from(offset[0]),
                i32::from(offset[1]),
                i32::from(offset[2]),
            ],
            turns,
            expand_downwards,
            matches!(
                self.kind,
                layout::Kind::Corridor | layout::Kind::NodeConnector
            ),
        )
    }

    /// `PillarGenerator` over one placed model: every model block at local y 0
    /// whose trigger holds and whose below cell does not occlude grows the
    /// theme's solid column down to the first occluding cell (never writing
    /// y 0). The fancy path caps it with top stairs on the four neighbours.
    /// Records what it wrote for the status readout.
    #[expect(
        clippy::too_many_arguments,
        reason = "one placement call: the model frame, the trigger and where it sits"
    )]
    fn grow_pillars_at(
        &self,
        context: &mut dyn PieceContext,
        model: &model_data::Model,
        origin: [i32; 3],
        offset: [i32; 3],
        turns: u8,
        expand_downwards: bool,
        corridor_like: bool,
    ) -> Result<(), StructureError> {
        let theme = runtime::theme(self.theme);
        let secondary = runtime::secondary(self.secondary);
        for block in model.blocks {
            if block.pos[1] != 0 {
                continue;
            }
            let local = runtime::model_local_pos(model, turns, block.pos);
            let pos = [
                origin[0] + local[0] + offset[0],
                origin[1] + local[1] + offset[1],
                origin[2] + local[2] + offset[2],
            ];
            let wanted = if expand_downwards {
                runtime::role_expandable(block.role)
            } else {
                runtime::role_pillar(block.role)
                    || (corridor_like && runtime::has_pillar_at(self.rotation, pos))
            };
            if !wanted {
                continue;
            }
            let start = [pos[0], pos[1] - 1, pos[2]];
            if context
                .block(start)
                .is_some_and(|state| context.solid_render(state))
            {
                record_pillar_skip(start);
                continue;
            }
            let cells = {
                let mut occluding = |p: [i32; 3]| {
                    context
                        .block(p)
                        .is_some_and(|state| context.solid_render(state))
                };
                runtime::pillar_cells(start, &mut occluding)
            };
            let mut written = 0usize;
            let mut first = None;
            let mut last = None;
            for cell in cells {
                let block_id = {
                    let mut rng = ContextRandom {
                        random: context.random(),
                    };
                    runtime::draw_role(theme, secondary, crate::tables::Role::Solid, &mut rng)
                };
                let Some(block_id) = block_id else { break };
                let Some(index) = runtime::state_index(block_id) else {
                    break;
                };
                let Some(state) = self.states.get(index) else {
                    break;
                };
                if !context.set_block(cell, *state) {
                    break;
                }
                written += 1;
                first.get_or_insert(block_id);
                last = Some(block_id);
            }
            if let (Some(first), Some(last)) = (first, last) {
                let stop = start[1] - i32::try_from(written).unwrap_or(0);
                record_pillar(PillarRecord {
                    start,
                    cells: written,
                    stop,
                    reason: if stop <= 0 { "floor" } else { "occluded" },
                    first,
                    last,
                });
            }
            if !expand_downwards {
                self.place_pillar_cap(context, start);
            }
        }
        Ok(())
    }

    /// `PillarGenerator.generateFancyPillar`'s stair cap: for each horizontal
    /// neighbour of the pillar top, an empty cell whose above cell occludes
    /// gets the theme's solid stair, top half, facing the pillar.
    fn place_pillar_cap(&self, context: &mut dyn PieceContext, center: [i32; 3]) {
        // The jar's north/east/south/west probes and the direction each faces
        // back at the centre.
        const CAPS: [([i32; 3], &str); 4] = [
            ([0, 0, -1], "south"),
            ([1, 0, 0], "west"),
            ([0, 0, 1], "north"),
            ([-1, 0, 0], "east"),
        ];
        let theme = runtime::theme(self.theme);
        let secondary = runtime::secondary(self.secondary);
        for (step, facing) in CAPS {
            let pos = [center[0] + step[0], center[1], center[2] + step[2]];
            let Some(state) = context.block(pos) else {
                continue;
            };
            let is_empty = context.is_air(state);
            let above_occludes = context
                .block([pos[0], pos[1] + 1, pos[2]])
                .is_some_and(|state| context.solid_render(state));
            if !runtime::cap_stair_target(is_empty, above_occludes) {
                continue;
            }
            let block_id = {
                let mut rng = ContextRandom {
                    random: context.random(),
                };
                runtime::draw_role(theme, secondary, crate::tables::Role::SolidStairs, &mut rng)
            };
            let Some(block_id) = block_id else { continue };
            let Some(index) = runtime::state_index(block_id) else {
                continue;
            };
            let Some(default) = self.states.get(index) else {
                continue;
            };
            let state = context.state_with(default.block(), &[("facing", facing), ("half", "top")]);
            if context.set_block(pos, state) {
                record_pillar_stair(pos, block_id, facing);
            }
        }
    }

    /// The jar's `placeFeatures`: every rolled feature of the selected model,
    /// at its model position, then every multipart child's own features and
    /// multiparts (the jar's multipart children are pieces too).
    fn place_features(
        &self,
        context: &mut dyn PieceContext,
        clip: BoundingBox,
    ) -> Result<(), StructureError> {
        let Some(model) = self.model() else {
            return Ok(());
        };
        let piece_box = self.bounding_box();
        place_feature_list(
            context,
            clip,
            model,
            self.origin,
            self.model_rotation(),
            &self.features,
            self.stage,
            piece_box,
            self.theme,
            self.secondary,
        )?;
        self.place_multiparts(context, clip, &self.multipart)
    }

    /// The jar's `DungeonDecoration` for the piece's theme: every declared
    /// decoration fills model cells whose neighbours read solid. The solid
    /// test is the world after the model placed (the jar reads the same), in
    /// the model's placed frame; the jar's own loop omits the model JSON
    /// offset, which this port keeps (recorded in notes.md).
    fn decorate(&self, context: &mut dyn PieceContext, clip: BoundingBox) {
        let theme = runtime::theme(self.theme);
        if theme.decorations.is_empty() {
            return;
        }
        let Some(model) = self.model() else {
            return;
        };
        let turns = self.model_rotation();
        let origin = self.origin;
        for decoration in theme.decorations {
            let seed = context.random().next_long();
            let mut rng = runtime::SplitMix::new(seed as u64);
            let targets;
            {
                let mut solid = |local: [i32; 3]| -> bool {
                    let world = runtime::model_pos(
                        origin,
                        model,
                        turns,
                        [local[0] as i16, local[1] as i16, local[2] as i16],
                    );
                    match context.block(world) {
                        Some(state) => !context.is_air(state),
                        None => false,
                    }
                };
                targets =
                    runtime::decoration_targets(model, *decoration, turns, &mut solid, &mut rng);
            }
            for local in targets {
                let world = runtime::model_pos(
                    origin,
                    model,
                    turns,
                    [local[0] as i16, local[1] as i16, local[2] as i16],
                );
                if !clip.is_inside(world) {
                    continue;
                }
                let Some(index) = runtime::state_index(decoration.block) else {
                    continue;
                };
                let Some(&key) = BLOCKS.get().and_then(|keys| keys.get(index)) else {
                    continue;
                };
                // A vine attaches to its solid neighbours; the default state
                // (no face set) is popped by the next block update, so the
                // faces the jar computes are written too.
                let mut props: Vec<(&str, &str)> = Vec::new();
                if decoration.block == "minecraft:vine" {
                    for (name, delta) in [
                        ("north", [0, 0, -1]),
                        ("south", [0, 0, 1]),
                        ("west", [-1, 0, 0]),
                        ("east", [1, 0, 0]),
                        ("up", [0, 1, 0]),
                    ] {
                        let neighbour = [
                            world[0] + delta[0],
                            world[1] + delta[1],
                            world[2] + delta[2],
                        ];
                        if let Some(state) = context.block(neighbour)
                            && context.solid_render(state)
                        {
                            props.push((name, "true"));
                        }
                    }
                }
                let state = context.state_with(key, &props);
                if !context.set_block(world, state) {
                    continue;
                }
                let mut probe = DECORATION_PROBE
                    .lock()
                    .expect("the decoration probe is not poisoned");
                let line = format!(
                    "decoration: {} {} {} {} from {}",
                    world[0], world[1], world[2], decoration.block, theme.key
                );
                if probe.len() < PROBE_LIMIT && !probe.contains(&line) {
                    probe.push(line);
                }
                drop(probe);
            }
        }
    }

    /// Place multipart children, and each child's own features and children.
    fn place_multiparts(
        &self,
        context: &mut dyn PieceContext,
        clip: BoundingBox,
        picks: &[layout::MultipartPick],
    ) -> Result<(), StructureError> {
        for pick in picks {
            let child = &model_data::MODELS[pick.model as usize];
            let origin = [
                self.origin[0] + pick.offset[0],
                self.origin[1] + pick.offset[1],
                self.origin[2] + pick.offset[2],
            ];
            let placed = {
                let mut rng = ContextRandom {
                    random: context.random(),
                };
                runtime::place_model(
                    origin,
                    child,
                    pick.rotation,
                    child.variation.then_some(&pick.variation),
                    runtime::theme(self.theme),
                    runtime::secondary(self.secondary),
                    &mut rng,
                )
            };
            self.write(context, clip, &placed)?;
            let offset = runtime::model_offset(child, pick.rotation);
            self.grow_pillars_at(
                context,
                child,
                origin,
                [
                    i32::from(offset[0]),
                    i32::from(offset[1]),
                    i32::from(offset[2]),
                ],
                pick.rotation,
                false,
                false,
            )?;
            let (min, max) = model_extent(child, pick.rotation);
            let child_box = BoundingBox::new(
                [origin[0] + min[0], origin[1] + min[1], origin[2] + min[2]],
                [origin[0] + max[0], origin[1] + max[1], origin[2] + max[2]],
            );
            place_feature_list(
                context,
                clip,
                child,
                origin,
                pick.rotation,
                &pick.features,
                self.stage,
                child_box,
                self.theme,
                self.secondary,
            )?;
            self.place_multiparts(context, clip, &pick.multipart)?;
        }
        Ok(())
    }
}

/// Keep one pillar record per start, preferring the run that wrote the most
/// cells (a piece spanning chunks places the same column once per chunk).
fn record_pillar(record: PillarRecord) {
    let mut slot = PILLAR_PROBE
        .lock()
        .expect("the pillar probe is not poisoned");
    if let Some(existing) = slot.iter_mut().find(|r| r.start == record.start) {
        if record.cells > existing.cells {
            *existing = record;
        }
        return;
    }
    if slot.len() < PILLAR_PROBE_LIMIT {
        slot.push(record);
    }
}

fn record_pillar_skip(start: [i32; 3]) {
    let mut slot = PILLAR_SKIP_PROBE
        .lock()
        .expect("the pillar skip probe is not poisoned");
    if slot.len() < PROBE_LIMIT && !slot.contains(&start) {
        slot.push(start);
    }
}

fn record_pillar_stair(pos: [i32; 3], block: &'static str, facing: &'static str) {
    let mut slot = PILLAR_STAIR_PROBE
        .lock()
        .expect("the pillar stair probe is not poisoned");
    if slot.len() < PROBE_LIMIT && !slot.iter().any(|(p, _, _)| *p == pos) {
        slot.push((pos, block, facing));
    }
}

/// The extent of a model's blocks at a rotation, relative to its origin.
fn model_extent(model: &model_data::Model, turns: u8) -> ([i32; 3], [i32; 3]) {
    let mut min = [i32::MAX; 3];
    let mut max = [i32::MIN; 3];
    for block in model.blocks {
        let pos = runtime::model_pos([0, 0, 0], model, turns, block.pos);
        for axis in 0..3 {
            min[axis] = min[axis].min(pos[axis]);
            max[axis] = max[axis].max(pos[axis]);
        }
    }
    if min[0] == i32::MAX {
        return ([0; 3], [0; 3]);
    }
    (min, max)
}

/// Resolve one block name against the registered state table.
fn state_named(context: &dyn PieceContext, name: &str) -> Option<BlockState> {
    let index = runtime::state_index(name)?;
    let keys = BLOCKS.get()?;
    Some(context.state(*keys.get(index)?))
}

/// One kind of sewer column: the hole itself (its provider by height) or the
/// surrounding wall (the theme's generic block).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Column {
    Hole,
    Wall,
}

/// The jar's `DungeonModelFeature.Instance.place` for one rolled feature list.
#[expect(
    clippy::too_many_arguments,
    reason = "the feature list needs its model frame, origin, rotation, stage and box"
)]
fn place_feature_list(
    context: &mut dyn PieceContext,
    clip: BoundingBox,
    model: &model_data::Model,
    origin: [i32; 3],
    turns: u8,
    picks: &[runtime::FeaturePick],
    stage: i32,
    piece_box: BoundingBox,
    theme: u16,
    secondary: u16,
) -> Result<(), StructureError> {
    for pick in picks {
        let pos = runtime::model_pos(origin, model, turns, pick.pos);
        if !clip.is_inside(pos) {
            continue;
        }
        let facing = runtime::rotate_facing(pick.facing, turns);
        match pick.kind {
            model_data::FeatureKind::Chest => {
                place_chest(context, pos, facing, stage, theme, secondary)
            }
            model_data::FeatureKind::TntChest => {
                place_chest(context, pos, facing, stage, theme, secondary);
                let tnt = runtime::tnt_position(pos);
                if let Some(block) = context.block(tnt)
                    && !context.is_air(block)
                    && let Some(state) = state_named(context, "minecraft:tnt")
                {
                    context.set_block(tnt, state);
                }
            }
            model_data::FeatureKind::Spawner | model_data::FeatureKind::CeilingSpawner => {
                place_spawner(context, pos, stage);
            }
            model_data::FeatureKind::SpawnerGrave => {
                place_chest(context, pos, facing, stage, theme, secondary);
                let (spawner, quartz) = runtime::grave_offsets(pos, facing);
                place_spawner(context, spawner, stage);
                place_named(context, quartz, "minecraft:quartz_block");
            }
            model_data::FeatureKind::EmptyGrave => {
                let (_, quartz) = runtime::grave_offsets(pos, facing);
                place_named(context, quartz, "minecraft:quartz_block");
            }
            model_data::FeatureKind::Stairs => {
                place_stairs(context, pos, facing, piece_box, stage, theme, secondary);
            }
            model_data::FeatureKind::SewerHole => {
                place_sewer(context, pos, stage, theme, secondary);
            }
            model_data::FeatureKind::Crops => {
                place_crops(context, pos, piece_box);
            }
        }
    }
    Ok(())
}

/// Write one named block at `pos` if the state table resolves it.
fn place_named(context: &mut dyn PieceContext, pos: [i32; 3], name: &str) {
    if let Some(state) = state_named(context, name) {
        context.set_block(pos, state);
    }
}

/// The jar's chest placement: the chest facing the feature, its stage loot.
fn place_chest(
    context: &mut dyn PieceContext,
    pos: [i32; 3],
    facing: u8,
    stage: i32,
    theme: u16,
    secondary: u16,
) {
    let Some(&key) = CHEST_KEY.get() else {
        return;
    };
    let dir = DIRECTION_NAMES[facing as usize % 4];
    let state = context.state_with(key, &[("facing", dir)]);
    context.set_block(pos, state);
    attach_chest(context, pos, stage, theme, secondary);
}

/// The jar's spawner placement: the stage's monster and its spawn plan.
fn place_spawner(context: &mut dyn PieceContext, pos: [i32; 3], stage: i32) {
    let Some(&key) = SPAWNER_KEY.get() else {
        return;
    };
    context.set_block(pos, context.state(key));
    let plan = {
        let mut rng = ContextRandom {
            random: context.random(),
        };
        runtime::spawner_plan(stage, &mut rng)
    };
    context.block_entity(pos, spawner_nbt(pos, &plan));
}

/// The jar's stairs feature: fill the column from the world surface up to the
/// feature position, then place a stairs block facing back along the walk.
fn place_stairs(
    context: &mut dyn PieceContext,
    pos: [i32; 3],
    facing: u8,
    piece_box: BoundingBox,
    _stage: i32,
    theme: u16,
    secondary: u16,
) {
    let [dx, dz] = runtime::facing_step(facing);
    let mut p = pos;
    for _ in 0..10 {
        if !piece_box.is_inside(p) {
            break;
        }
        let Some(height) = context.height(HeightmapType::WorldSurfaceWg, p[0], p[2]) else {
            break;
        };
        if height >= p[1] {
            break;
        }
        for y in height..p[1] {
            let q = [p[0], y, p[2]];
            let drawn = {
                let mut rng = ContextRandom {
                    random: context.random(),
                };
                runtime::theme_block(
                    runtime::theme(theme),
                    runtime::secondary(secondary),
                    crate::tables::Role::Solid,
                    &mut rng,
                )
            };
            if let Some(block) = drawn
                && let Some(state) = state_named(context, block)
            {
                context.set_block(q, state);
            }
        }
        let dir = DIRECTION_NAMES[((facing + 2) % 4) as usize];
        let drawn = {
            let mut rng = ContextRandom {
                random: context.random(),
            };
            runtime::theme_block(
                runtime::theme(theme),
                runtime::secondary(secondary),
                crate::tables::Role::SolidStairs,
                &mut rng,
            )
        };
        if let Some(block) = drawn
            && let Some(key) = runtime::state_index(block).and_then(|i| BLOCKS.get()?.get(i))
        {
            let state = context.state_with(*key, &[("facing", dir)]);
            context.set_block(p, state);
        }
        p = [p[0] + dx, p[1] - 1, p[2] + dz];
    }
}

/// The jar's sewer hole: nine hole columns beside twelve wall columns, each
/// dug from its start down to y 0, replacing every non-empty block. The hole
/// writes cave air above y 8 and water/lava below; the walls write the
/// theme's generic block.
fn place_sewer(
    context: &mut dyn PieceContext,
    pos: [i32; 3],
    stage: i32,
    theme: u16,
    secondary: u16,
) {
    let [x, y, z] = pos;
    let holes = [
        [x, y, z],
        [x + 1, y, z],
        [x - 1, y, z],
        [x, y, z - 1],
        [x, y, z + 1],
        [x + 1, y, z - 1],
        [x + 1, y, z + 1],
        [x - 1, y, z - 1],
        [x - 1, y, z + 1],
    ];
    for start in holes {
        build_down(context, start, Column::Hole, stage, theme, secondary);
    }
    let walls = [
        [x + 2, y - 1, z],
        [x + 2, y - 1, z - 1],
        [x + 2, y - 1, z + 1],
        [x, y - 1, z + 2],
        [x + 1, y - 1, z + 2],
        [x - 1, y - 1, z + 2],
        [x - 2, y - 1, z],
        [x - 2, y - 1, z - 1],
        [x - 2, y - 1, z + 1],
        [x, y - 1, z - 2],
        [x + 1, y - 1, z - 2],
        [x - 1, y - 1, z - 2],
    ];
    for start in walls {
        build_down(context, start, Column::Wall, stage, theme, secondary);
    }
}

/// The jar's `buildDown`: from `start` to y 0, replace every non-empty block.
fn build_down(
    context: &mut dyn PieceContext,
    start: [i32; 3],
    column: Column,
    stage: i32,
    theme: u16,
    secondary: u16,
) {
    let mut p = start;
    while p[1] > 0 {
        if let Some(block) = context.block(p)
            && !context.is_air(block)
        {
            match column {
                Column::Hole => {
                    place_named(context, p, runtime::sewer_provider(stage, p[1]));
                }
                Column::Wall => {
                    let drawn = {
                        let mut rng = ContextRandom {
                            random: context.random(),
                        };
                        runtime::theme_block(
                            runtime::theme(theme),
                            runtime::secondary(secondary),
                            crate::tables::Role::Generic,
                            &mut rng,
                        )
                    };
                    if let Some(block) = drawn {
                        place_named(context, p, block);
                    }
                }
            }
        }
        p[1] -= 1;
    }
}

/// The jar's crops feature: on farmland, a weighted crop at age 4–7.
fn place_crops(context: &mut dyn PieceContext, pos: [i32; 3], piece_box: BoundingBox) {
    if !piece_box.is_inside(pos) {
        return;
    }
    let Some(below) = context.block([pos[0], pos[1] - 1, pos[2]]) else {
        return;
    };
    let is_farmland = context
        .metadata()
        .name(below.block())
        .map(|name| name == "minecraft:farmland")
        .unwrap_or(false);
    if !is_farmland {
        return;
    }
    let (crop, age) = {
        let mut rng = ContextRandom {
            random: context.random(),
        };
        runtime::crop_roll(&mut rng)
    };
    let Some(key) = runtime::state_index(crop).and_then(|i| BLOCKS.get()?.get(i)) else {
        return;
    };
    let age = age.to_string();
    let state = context.state_with(*key, &[("age", age.as_str())]);
    context.set_block(pos, state);
}

impl StructurePiece for DungeonPiece {
    fn bounding_box(&self) -> BoundingBox {
        let o = self.origin;
        if self.kind == layout::Kind::Entrance {
            // DungeonEntrance.createBoundingBox: the union of every rotation of
            // the offset, the widest side, and the whole column (the ground
            // height is only known at placement).
            let model = self.model().expect("the entrance carries a model");
            let mut min = [i32::MAX; 2];
            for turns in 0..4 {
                let off = runtime::entrance_offset(model.offset, turns, model.width, model.length);
                min[0] = min[0].min(off[0]);
                min[1] = min[1].min(off[2]);
            }
            let side = i32::from(model.width.max(model.length)) - 1;
            let (x, z) = (o[0] + 4 + min[0], o[2] + 4 + min[1]);
            return BoundingBox::new([x, 0, z], [x + side, 512, z + side]);
        }
        if self.kind == layout::Kind::NodeConnector
            && let Some(model) = self.model()
        {
            // `DungeonNodeConnector.adjustPositionAndBounds`: the box is 5 ×
            // height × length for Rotation 0/180, length × height × 5 for
            // 90/270, anchored at the re-centred world position.
            let (_, extent) = runtime::connector_adjust(
                o,
                self.rotation,
                i32::from(model.length),
                i32::from(model.height),
            );
            return BoundingBox::new(
                o,
                [
                    o[0] + extent[0] - 1,
                    o[1] + extent[1] - 1,
                    o[2] + extent[2] - 1,
                ],
            );
        }
        if self.model().is_some() || !self.multipart.is_empty() {
            let (min, max) = self.bounds();
            BoundingBox::new(
                [o[0] + min[0], o[1] + min[1], o[2] + min[2]],
                [o[0] + max[0], o[1] + max[1], o[2] + max[2]],
            )
        } else {
            let e = self.legacy_extent();
            BoundingBox::new(o, [o[0] + e[0] - 1, o[1] + e[1] - 1, o[2] + e[2] - 1])
        }
    }

    fn post_process(&self, context: &mut dyn PieceContext) -> Result<(), StructureError> {
        let clip = context.chunk_box();
        if self.kind == layout::Kind::Entrance {
            return self.place_entrance(context, clip);
        }
        let placed = {
            let mut rng = ContextRandom {
                random: context.random(),
            };
            let theme = runtime::theme(self.theme);
            let secondary = runtime::secondary(self.secondary);
            match self.model() {
                Some(model) => runtime::place_model(
                    self.origin,
                    model,
                    self.model_rotation(),
                    model.variation.then_some(&self.variation),
                    theme,
                    secondary,
                    &mut rng,
                ),
                None => runtime::place_rotated(
                    self.origin,
                    self.kind.legacy_model(self.stair_type),
                    self.rotation,
                    theme,
                    secondary,
                    &mut rng,
                )
                .into_iter()
                .map(|placed| runtime::ModelPlaced {
                    pos: placed.pos,
                    block: placed.block,
                    chest: false,
                    turns: self.rotation % 4,
                    props: &[],
                })
                .collect(),
            }
        };
        self.write(context, clip, &placed)?;
        self.grow_pillars(context, false)?;
        self.place_features(context, clip)?;
        self.decorate(context, clip);
        Ok(())
    }

    fn add_additional_save_data(&self, tag: &mut Compound) {
        tag.insert("Origin".into(), Tag::IntArray(self.origin.to_vec()));
        tag.insert("Kind".into(), Tag::String(self.kind.name().into()));
        tag.insert(
            "Sides".into(),
            Tag::IntArray(self.sides.iter().map(|open| i32::from(*open)).collect()),
        );
        tag.insert("Rotation".into(), Tag::Int(i32::from(self.rotation)));
        tag.insert("StairType".into(), Tag::Int(i32::from(self.stair_type)));
        tag.insert("Stage".into(), Tag::Int(self.stage));
        if let Some(model) = self.model() {
            tag.insert("Model".into(), Tag::String(model.key.into()));
        }
        tag.insert(
            "Variation".into(),
            Tag::IntArray(self.variation.iter().map(|v| i32::from(*v)).collect()),
        );
        tag.insert("Theme".into(), Tag::Int(i32::from(self.theme)));
        tag.insert("Secondary".into(), Tag::Int(i32::from(self.secondary)));
        tag.insert("Features".into(), save_features(&self.features));
        tag.insert("Multipart".into(), save_multiparts(&self.multipart));
    }
}

/// Whether a model block writes anything (mirrors `place_model`'s choice).
fn block_writes(block: &model_data::ModelBlock, theme: u16, secondary: u16) -> bool {
    runtime::role_writes(
        runtime::theme(theme),
        runtime::secondary(secondary),
        block.role,
    ) || !block.name.is_empty()
}

/// Grow a box by one point plus the two-block reach a feature can write.
fn include_point(min: &mut [i32; 3], max: &mut [i32; 3], pos: [i32; 3]) {
    for axis in 0..3 {
        min[axis] = min[axis].min(pos[axis] - 2);
        max[axis] = max[axis].max(pos[axis] + 2);
    }
}

/// Grow a box by every child feature position, recursively.
fn include_multipart_features(
    min: &mut [i32; 3],
    max: &mut [i32; 3],
    picks: &[layout::MultipartPick],
    origin: [i32; 3],
) {
    for pick in picks {
        let child = &model_data::MODELS[pick.model as usize];
        let child_origin = [
            origin[0] + pick.offset[0],
            origin[1] + pick.offset[1],
            origin[2] + pick.offset[2],
        ];
        for feature in &pick.features {
            let pos = runtime::model_pos(child_origin, child, pick.rotation, feature.pos);
            include_point(min, max, pos);
        }
        include_multipart_features(min, max, &pick.multipart, child_origin);
    }
}

/// The first block a model writes at `origin`, as a world position.
/// One connector probe at the far end of the shift axis: for jar Rotation
/// 0/180 (z shift) use the greatest z, for 90/270 (x shift) the greatest x.
/// Shifting that probe back to the unadjusted ring tile therefore lands
/// outside the connector's adjusted box, so a block there proves the
/// re-centring happened.
fn connector_probe_block(
    origin: [i32; 3],
    model: &model_data::Model,
    turns: u8,
    theme: u16,
    secondary: u16,
) -> Option<[i32; 3]> {
    let axis = if turns.is_multiple_of(2) { 2 } else { 0 };
    model
        .blocks
        .iter()
        .filter(|block| block_writes(block, theme, secondary))
        .map(|block| runtime::model_pos(origin, model, turns, block.pos))
        .max_by_key(|pos| pos[axis])
}

/// The first block a legacy table model writes at `origin`, as a world
/// position (the stairs pieces place these models through `place_rotated`).
fn first_legacy_block(
    origin: [i32; 3],
    model: &[crate::tables::ModelBlock],
    turns: u8,
    theme: u16,
    secondary: u16,
) -> Option<[i32; 3]> {
    let theme = runtime::theme(theme);
    let secondary = runtime::secondary(secondary);
    let width = model.iter().map(|b| b.pos[0]).max().unwrap_or(0) + 1;
    let length = model.iter().map(|b| b.pos[2]).max().unwrap_or(0) + 1;
    let turns = turns % 4;
    model
        .iter()
        .filter(|block| runtime::role_writes(theme, secondary, block.role))
        .map(|block| {
            let [x, y, z] = block.pos;
            let pos = match turns {
                1 => [length - 1 - z, y, x],
                2 => [width - 1 - x, y, length - 1 - z],
                3 => [z, y, width - 1 - x],
                _ => [x, y, z],
            };
            [origin[0] + pos[0], origin[1] + pos[1], origin[2] + pos[2]]
        })
        .next()
}

/// A multipart model's first written block whose position the parent model
/// does not write, so an in-game probe proves the multipart itself placed it.
#[expect(
    clippy::too_many_arguments,
    reason = "the probe needs both model frames and the piece's theme pair"
)]
fn multipart_probe(
    origin: [i32; 3],
    child: &model_data::Model,
    rotation: u8,
    parent_origin: [i32; 3],
    parent: &model_data::Model,
    parent_turns: u8,
    theme: u16,
    secondary: u16,
) -> Option<[i32; 3]> {
    let parent_positions: Vec<[i32; 3]> = parent
        .blocks
        .iter()
        .filter(|block| block_writes(block, theme, secondary))
        .map(|block| runtime::model_pos(parent_origin, parent, parent_turns, block.pos))
        .collect();
    child
        .blocks
        .iter()
        .filter(|block| block_writes(block, theme, secondary))
        .map(|block| runtime::model_pos(origin, child, rotation, block.pos))
        .find(|pos| !parent_positions.contains(pos))
}

/// Attach a chest's saved block entity: the jar's rolled loot table (the 10 %
/// vanilla detour included), a fixed seed filled by the game on open, and the
/// `dungeoncrawl` theme info `Loot.setLootInformation` writes.
fn attach_chest(
    context: &mut dyn PieceContext,
    pos: [i32; 3],
    stage: i32,
    theme: u16,
    secondary: u16,
) {
    // Loot.getLootTable: the stage table, or the jar's vanilla detour.
    let roll = (context.random().next_float() * 100.0) as u32;
    let table = runtime::chest_table_for_level(stage, roll);
    {
        let mut log = CHEST_LOG.lock().expect("the chest log is not poisoned");
        log.retain(|record| record.pos != pos);
        if log.len() < CHEST_LOG_LIMIT {
            log.push(ChestRecord {
                pos,
                table,
                roll,
                stage,
                theme,
                secondary,
            });
        }
    }
    let mut info = Compound::new();
    info.insert(
        "theme".into(),
        Tag::String(runtime::theme(theme).key.into()),
    );
    info.insert(
        "secondaryTheme".into(),
        Tag::String(runtime::secondary(secondary).key.into()),
    );
    let mut be = Compound::new();
    be.insert("id".into(), Tag::String("minecraft:chest".into()));
    be.insert("x".into(), Tag::Int(pos[0]));
    be.insert("y".into(), Tag::Int(pos[1]));
    be.insert("z".into(), Tag::Int(pos[2]));
    be.insert("LootTable".into(), Tag::String(table.into()));
    be.insert("LootTableSeed".into(), Tag::Long(20261105));
    be.insert("dungeoncrawl".into(), Tag::Compound(info));
    context.block_entity(pos, be);
}

/// The spawner block entity of one plan: its SpawnData entity carries the
/// stage marker the join hook reads.
fn spawner_nbt(pos: [i32; 3], plan: &runtime::SpawnerPlan) -> Compound {
    let mut entity = Compound::new();
    entity.insert("id".into(), Tag::String(plan.entity.into()));
    entity.insert(
        "Tags".into(),
        Tag::List(vec![Tag::String(plan.marker.as_str().into())]),
    );
    let mut data = Compound::new();
    data.insert("entity".into(), Tag::Compound(entity));
    let mut be = Compound::new();
    be.insert("id".into(), Tag::String("minecraft:mob_spawner".into()));
    be.insert("x".into(), Tag::Int(pos[0]));
    be.insert("y".into(), Tag::Int(pos[1]));
    be.insert("z".into(), Tag::Int(pos[2]));
    be.insert("SpawnData".into(), Tag::Compound(data.clone()));
    let mut potential = Compound::new();
    potential.insert("data".into(), Tag::Compound(data));
    potential.insert("weight".into(), Tag::Int(1));
    be.insert(
        "SpawnPotentials".into(),
        Tag::List(vec![Tag::Compound(potential)]),
    );
    be.insert("MinSpawnDelay".into(), Tag::Short(plan.delay_min as i16));
    be.insert("MaxSpawnDelay".into(), Tag::Short(plan.delay_max as i16));
    be.insert("SpawnCount".into(), Tag::Short(plan.count as i16));
    be.insert(
        "RequiredPlayerRange".into(),
        Tag::Short(REQUIRED_PLAYER_RANGE),
    );
    be.insert("SpawnRange".into(), Tag::Short(SPAWN_RANGE));
    be.insert("MaxNearbyEntities".into(), Tag::Short(MAX_NEARBY_ENTITIES));
    be.insert("Delay".into(), Tag::Short(INITIAL_DELAY));
    be
}

/// The game's structure random, as the rule's `Rng`.
struct ContextRandom<'a> {
    random: &'a mut dyn StructureRandom,
}

impl runtime::Rng for ContextRandom<'_> {
    fn int(&mut self, bound: usize) -> usize {
        let bound = i32::try_from(bound).unwrap_or(i32::MAX);
        self.random.next_int_bound(bound).max(0) as usize
    }

    fn float(&mut self) -> f32 {
        self.random.next_float()
    }
}

/// Resolve every block the carried theme names, once, against this worker's
/// retained metadata. The order is the generated theme order, so an index from
/// `runtime::state_index` is the same on every worker.
fn states(metadata: &dyn BlockMetadata) -> Result<Vec<BlockState>, StructureError> {
    let keys = BLOCKS
        .get()
        .ok_or_else(|| StructureError("the block keys were not registered".to_owned()))?;
    let mut out = Vec::with_capacity(keys.len());
    for (name, key) in runtime::all_block_names().iter().zip(keys.iter()) {
        out.push(
            BlockState::of(metadata, *key, &[])
                .map_err(|error| StructureError(format!("{name}: {error:?}")))?,
        );
    }
    Ok(out)
}

fn saved_origin(tag: &Compound) -> Option<[i32; 3]> {
    let Tag::IntArray(values) = lookup(tag, "Origin")? else {
        return None;
    };
    (values.len() == 3).then(|| [values[0], values[1], values[2]])
}

fn lookup<'a>(tag: &'a Compound, name: &str) -> Option<&'a Tag> {
    tag.iter()
        .find(|(key, _)| key.to_string_lossy() == name)
        .map(|(_, value)| value)
}

/// The variation bytes saved on a piece or multipart entry.
fn saved_variation(entry: &Compound) -> [u8; 8] {
    match lookup(entry, "Variation") {
        Some(Tag::IntArray(values)) if values.len() == 8 => {
            let mut out = [0u8; 8];
            for (slot, value) in out.iter_mut().zip(values) {
                *slot = (*value).clamp(0, 255) as u8;
            }
            out
        }
        _ => [0; 8],
    }
}

/// Load a saved feature list.
fn load_features(saved: &[Tag]) -> Vec<runtime::FeaturePick> {
    let mut features = Vec::new();
    for entry in saved {
        let Tag::Compound(entry) = entry else {
            continue;
        };
        let kind = match lookup(entry, "Kind") {
            Some(Tag::String(name)) => runtime::feature_kind_from_name(&name.to_string_lossy()),
            _ => None,
        };
        let pos = match lookup(entry, "Pos") {
            Some(Tag::IntArray(values)) if values.len() == 3 => {
                [values[0] as i16, values[1] as i16, values[2] as i16]
            }
            _ => continue,
        };
        let facing = match lookup(entry, "Facing") {
            Some(Tag::Int(value)) => (*value).clamp(0, 3) as u8,
            _ => 0,
        };
        let follow = match lookup(entry, "Follow") {
            Some(Tag::Int(value)) => (*value).clamp(0, 255) as u8,
            _ => 0,
        };
        if let Some(kind) = kind {
            features.push(runtime::FeaturePick {
                kind,
                pos,
                facing,
                follow,
            });
        }
    }
    features
}

/// Load a saved multipart list, children included.
fn load_multiparts(saved: &[Tag]) -> Vec<layout::MultipartPick> {
    let mut multipart = Vec::new();
    for entry in saved {
        let Tag::Compound(entry) = entry else {
            continue;
        };
        let name = match lookup(entry, "Name") {
            Some(Tag::String(value)) => value.to_string_lossy(),
            _ => continue,
        };
        let Some(model) = (match lookup(entry, "Model") {
            Some(Tag::String(value)) => selector::model_index(&value.to_string_lossy()),
            _ => None,
        }) else {
            continue;
        };
        let offset = match lookup(entry, "Offset") {
            Some(Tag::IntArray(values)) if values.len() == 3 => [values[0], values[1], values[2]],
            _ => continue,
        };
        let rotation = match lookup(entry, "Rotation") {
            Some(Tag::Int(value)) => (*value).clamp(0, 3) as u8,
            _ => 0,
        };
        // The name is a borrowed jar string: resolve it against the
        // generated multipart entries by equality.
        let name = model_data::MODELS
            .iter()
            .flat_map(|m| m.multipart.iter())
            .find(|e| e.name == name)
            .map(|e| e.name)
            .unwrap_or("multipart");
        let features = match lookup(entry, "Features") {
            Some(Tag::List(saved)) => load_features(saved),
            _ => Vec::new(),
        };
        let children = match lookup(entry, "Multipart") {
            Some(Tag::List(saved)) => load_multiparts(saved),
            _ => Vec::new(),
        };
        multipart.push(layout::MultipartPick {
            name,
            model,
            offset,
            rotation,
            features,
            multipart: children,
            variation: saved_variation(entry),
        });
    }
    multipart
}

/// Save a feature list.
fn save_features(picks: &[runtime::FeaturePick]) -> Tag {
    Tag::List(
        picks
            .iter()
            .map(|pick| {
                let mut entry = Compound::new();
                entry.insert(
                    "Kind".into(),
                    Tag::String(runtime::feature_kind_name(pick.kind).into()),
                );
                entry.insert(
                    "Pos".into(),
                    Tag::IntArray(pick.pos.iter().map(|v| i32::from(*v)).collect()),
                );
                entry.insert("Facing".into(), Tag::Int(i32::from(pick.facing)));
                entry.insert("Follow".into(), Tag::Int(i32::from(pick.follow)));
                Tag::Compound(entry)
            })
            .collect(),
    )
}

/// Save a multipart list, children included.
fn save_multiparts(picks: &[layout::MultipartPick]) -> Tag {
    Tag::List(
        picks
            .iter()
            .map(|pick| {
                let mut entry = Compound::new();
                entry.insert("Name".into(), Tag::String(pick.name.into()));
                entry.insert(
                    "Model".into(),
                    Tag::String(model_data::MODELS[pick.model as usize].key.into()),
                );
                entry.insert("Offset".into(), Tag::IntArray(pick.offset.to_vec()));
                entry.insert("Rotation".into(), Tag::Int(i32::from(pick.rotation)));
                entry.insert(
                    "Variation".into(),
                    Tag::IntArray(pick.variation.iter().map(|v| i32::from(*v)).collect()),
                );
                entry.insert("Features".into(), save_features(&pick.features));
                entry.insert("Multipart".into(), save_multiparts(&pick.multipart));
                Tag::Compound(entry)
            })
            .collect(),
    )
}

/// The commands, each usage on its own.
pub fn declare_commands(commands: &mut Vec<Command>) {
    commands.push(Command::new("dungeoncrawl"));
    commands.push(Command::new("dungeoncrawl status"));
    commands.push(Command::new("dungeoncrawl theme"));
    commands.push(Command::new(
        "dungeoncrawl theme <theme:dungeoncrawl:theme>",
    ));
    commands.push(Command::new("dungeoncrawl secondary"));
    commands.push(Command::new(
        "dungeoncrawl secondary <secondary:dungeoncrawl:secondary_theme>",
    ));
    commands.push(Command::new(
        "dungeoncrawl model <model:dungeoncrawl:model>",
    ));
    commands.push(Command::new(
        "dungeoncrawl block <definition:dungeoncrawl:block_definition>",
    ));
    commands.push(Command::new("dungeoncrawl clear"));
}

/// Answer `/dungeoncrawl …` and take it; `Flow::Continue` for a line that is not ours.
pub fn run_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let path: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
    let lines = match path.as_slice() {
        ["dungeoncrawl"] => vec![format!("{MOD_ID}: /dungeoncrawl status")],
        ["dungeoncrawl", "status"] => {
            let mut lines = status();
            if let Some(line) = biome_mapping_line(host, event.source) {
                lines.push(line);
            }
            lines
        }
        ["dungeoncrawl", "theme"] => theme_command(event),
        ["dungeoncrawl", "secondary"] => secondary_command(event),
        ["dungeoncrawl", "model"] => model_command(event),
        ["dungeoncrawl", "block"] => definition_command(event),
        ["dungeoncrawl", "clear"] => {
            *THEME_OVERRIDE
                .lock()
                .expect("the theme override slot is not poisoned") = None;
            vec![override_line()]
        }
        _ => return Flow::Continue,
    };
    for line in lines {
        let _ = host.commands().feedback(Text::literal(line));
    }
    Flow::Cancel
}

/// The custom argument `name`'s canonical value, when the usage carried it.
fn custom_argument<'a>(event: &'a RunModCommandEvent<'_>, name: &str) -> Option<&'a str> {
    match event.command.argument(name) {
        Some(CommandArgumentValue::Custom { value, .. }) => Some(value.as_str()),
        _ => None,
    }
}

/// The carried index of the jar's fallback themes.
fn default_theme_index() -> u16 {
    runtime::theme_index(runtime::DEFAULT_THEME_KEY).expect("the fallback theme is carried")
}

fn default_secondary_index() -> u16 {
    runtime::secondary_index(runtime::DEFAULT_SECONDARY_KEY)
        .expect("the fallback secondary theme is carried")
}

/// The `/dungeoncrawl theme` override as one status line.
fn override_line() -> String {
    match *THEME_OVERRIDE
        .lock()
        .expect("the theme override slot is not poisoned")
    {
        Some((theme, secondary)) => format!(
            "theme override: {} + {}",
            runtime::theme(theme).key,
            runtime::secondary(secondary).key
        ),
        None => "theme override: none (the jar's pools)".to_owned(),
    }
}

/// `/dungeoncrawl theme [theme]`: read or set the top theme override. With a
/// theme only, the secondary is the jar's builtin default
/// (`SpawnDungeonCommand`), or the one already set.
fn theme_command(event: &RunModCommandEvent<'_>) -> Vec<String> {
    let Some(value) = custom_argument(event, "theme") else {
        return vec![override_line()];
    };
    let theme = runtime::theme_index(value).expect("the argument parser returned a carried theme");
    let mut slot = THEME_OVERRIDE
        .lock()
        .expect("the theme override slot is not poisoned");
    let secondary = slot
        .map(|(_, secondary)| secondary)
        .unwrap_or_else(default_secondary_index);
    *slot = Some((theme, secondary));
    drop(slot);
    vec![override_line()]
}

/// `/dungeoncrawl secondary [secondary]`: read or set the secondary override.
fn secondary_command(event: &RunModCommandEvent<'_>) -> Vec<String> {
    let Some(value) = custom_argument(event, "secondary") else {
        return vec![override_line()];
    };
    let secondary =
        runtime::secondary_index(value).expect("the argument parser returned a carried theme");
    let mut slot = THEME_OVERRIDE
        .lock()
        .expect("the theme override slot is not poisoned");
    let theme = slot
        .map(|(theme, _)| theme)
        .unwrap_or_else(default_theme_index);
    *slot = Some((theme, secondary));
    drop(slot);
    vec![override_line()]
}

/// `/dungeoncrawl model <model>`: the carried model's facts.
fn model_command(event: &RunModCommandEvent<'_>) -> Vec<String> {
    let Some(value) = custom_argument(event, "model") else {
        return Vec::new();
    };
    let index =
        runtime::parse_model_argument(value).expect("the argument parser returned a carried model");
    let model = &model_data::MODELS[index as usize];
    let entries: usize = model_data::POOLS
        .iter()
        .map(|pools| {
            selector::Pool::ALL
                .iter()
                .flat_map(|pool| pool.entries(pools))
                .filter(|entry| entry.model == index)
                .count()
        })
        .sum();
    vec![format!(
        "model: {}, {}x{}x{}, {} blocks, {} features, {} multipart, {} pool entries",
        model.key,
        model.width,
        model.height,
        model.length,
        model.blocks.len(),
        model.features.len(),
        model.multipart.len(),
        entries
    )]
}

/// `/dungeoncrawl block <definition>`: the carried definition's facts.
fn definition_command(event: &RunModCommandEvent<'_>) -> Vec<String> {
    let Some(value) = custom_argument(event, "definition") else {
        return Vec::new();
    };
    let index = runtime::parse_definition_argument(value)
        .expect("the argument parser returned a carried definition");
    let definition = &crate::definitions::DEFINITIONS[index];
    vec![format!(
        "definition: {}, {} entries, fallback {}",
        definition.key,
        definition.entries.len(),
        definition.fallback.unwrap_or("none")
    )]
}

/// The biome the command's player stands in, and the theme pools its id maps
/// to: the jar's `DungeonBuilder.determineThemes` biome read, at the one
/// surface of this pin that can name a biome (`LevelRef::biome_at`).
fn biome_mapping_line(host: &mut dyn ServerHost, source: &CommandSource) -> Option<String> {
    let CommandSource::Player { player, .. } = source else {
        return None;
    };
    let entity = player.entity();
    let pos = entity.block_position(host)?;
    let level = entity.level(host)?;
    let biome = level.biome_at(host, pos)?;
    let primary: Vec<&str> = runtime::primary_pool(&biome)
        .iter()
        .map(|weight| runtime::theme(weight.key).key)
        .collect();
    let secondary: Vec<&str> = runtime::secondary_pool(&biome)
        .iter()
        .map(|weight| runtime::secondary(weight.key).key)
        .collect();
    let mapped = runtime::primary_pool(&biome) != crate::theme_data::PRIMARY_DEFAULT;
    Some(format!(
        "biome: {biome} at {} {} {}, themes [{}], secondary [{}] ({})",
        pos[0],
        pos[1],
        pos[2],
        primary.join(", "),
        secondary.join(", "),
        if mapped {
            "mapped pool"
        } else {
            "default pool"
        }
    ))
}

fn status() -> Vec<String> {
    let mut lines = runtime::status_lines();
    lines.push(override_line());
    lines.push(format!(
        "loot calls: {} dispatched {} last {:?}",
        LOOT_CALLS.load(Ordering::Relaxed),
        LOOT_DISPATCHED.load(Ordering::Relaxed),
        LOOT_LAST
            .lock()
            .expect("the loot-kind slot is not poisoned")
            .clone()
    ));
    if let Some(generated) = GENERATED
        .lock()
        .expect("the layout slot is not poisoned")
        .as_ref()
    {
        let mut chests = 0;
        let mut spawners = 0;
        let mut prop_probed = false;
        for layer in &generated.layouts {
            let y = generated.origin[1] - layer.layer * layout::LAYER_SPACING;
            lines.extend(layout::summary(layer, y));
            if let Some((piece, local)) = layer.room_probe()
                && let Some(index) = piece.model
            {
                let model = &model_data::MODELS[index as usize];
                let [x, y, z] = runtime::model_pos(
                    piece_pos(generated.origin, piece, layer.layer),
                    model,
                    piece.model_rotation(),
                    local,
                );
                lines.push(format!("room probe: {x} {y} {z}, model {}", model.key));
            }
            if let Some((piece, local)) = layer.corridor_side_room_probe()
                && let Some(index) = piece.model
            {
                let model = &model_data::MODELS[index as usize];
                let [x, y, z] = runtime::model_pos(
                    piece_pos(generated.origin, piece, layer.layer),
                    model,
                    piece.model_rotation(),
                    local,
                );
                lines.push(format!(
                    "side room (corridor): {x} {y} {z}, model {}, probe {x} {y} {z}",
                    model.key
                ));
            }
            for p in &layer.pieces {
                let pos = piece_pos(generated.origin, p, layer.layer);
                if p.kind == layout::Kind::Stairs {
                    let [x, y, z] = pos;
                    let kind = if p.stair_type == 1 { "top" } else { "bottom" };
                    match first_legacy_block(
                        pos,
                        p.kind.legacy_model(p.stair_type),
                        p.rotation,
                        p.theme,
                        p.secondary,
                    ) {
                        Some([px, py, pz]) => lines.push(format!(
                            "stairs: {x} {y} {z} {kind}, layer {}, probe {px} {py} {pz}",
                            layer.layer
                        )),
                        None => {
                            lines.push(format!("stairs: {x} {y} {z} {kind}, layer {}", layer.layer))
                        }
                    }
                }
                let Some(model) = p.model.map(|index| &model_data::MODELS[index as usize]) else {
                    continue;
                };
                let turns = p.model_rotation();
                for pick in &p.features {
                    let feature_pos = runtime::model_pos(pos, model, turns, pick.pos);
                    let facing = runtime::rotate_facing(pick.facing, turns);
                    feature_lines(
                        &mut lines,
                        "",
                        pick,
                        feature_pos,
                        facing,
                        layer.layer,
                        p.stage,
                        &mut chests,
                        &mut spawners,
                    );
                }
                multipart_lines(
                    &mut lines,
                    &p.multipart,
                    pos,
                    model,
                    turns,
                    layer.layer,
                    p.stage,
                    &mut chests,
                    &mut spawners,
                    p.theme,
                    p.secondary,
                );
                if model.variation
                    && let Some(block) = model
                        .blocks
                        .iter()
                        .find(|b| b.role == crate::tables::Role::Carpet)
                {
                    let picked = runtime::carpet_variant(&p.variation);
                    if picked != block.name {
                        let [x, y, z] = runtime::model_pos(pos, model, turns, block.pos);
                        lines.push(format!(
                            "variation: {x} {y} {z} declared {} picked {picked}",
                            block.name
                        ));
                    }
                }
                if p.kind == layout::Kind::NodeConnector {
                    let [x, y, z] = pos;
                    let [rx, ry, rz] = world_pos(generated.origin, p.pos, layer.layer);
                    let rest = format!(
                        "node connector: {x} {y} {z} ring {rx} {ry} {rz} rot {} len {} model {}",
                        p.rotation, model.length, model.key
                    );
                    match connector_probe_block(pos, model, turns, p.theme, p.secondary) {
                        Some([px, py, pz]) => lines.push(format!("{rest}, probe {px} {py} {pz}")),
                        None => lines.push(rest),
                    }
                }
                if !prop_probed
                    && let Some(block) = model.blocks.iter().find(|b| {
                        !b.name.is_empty()
                            && !b.props.is_empty()
                            && runtime::provider(
                                runtime::theme(p.theme),
                                runtime::secondary(p.secondary),
                                b.role,
                            )
                            .is_none()
                    })
                {
                    let [x, y, z] = runtime::model_pos(pos, model, turns, block.pos);
                    let props = runtime::rotate_props(block.props, turns);
                    let (name, value) = props.first().copied().unwrap_or(("", ""));
                    lines.push(format!(
                        "property: {x} {y} {z} {} {name}={value}",
                        block.name
                    ));
                    prop_probed = true;
                }
            }
        }
        lines.push(format!("layers: {}", generated.layouts.len()));
        if let Some(probe) = ENTRANCE_PROBE
            .lock()
            .expect("the entrance probe is not poisoned")
            .as_ref()
        {
            let [x, y, z] = probe.origin;
            lines.push(format!(
                "entrance: {x} {y} {z} model {}, layer 0, offset {} {} {}, column {}",
                probe.model, probe.offset[0], probe.offset[1], probe.offset[2], probe.levels
            ));
            match probe.probe {
                Some(([px, py, pz], block)) => {
                    lines.push(format!("entrance probe: {px} {py} {pz} {block}"));
                }
                None => lines.push("entrance probe: none".to_owned()),
            }
            match probe.column {
                Some(([cx, cy, cz], block)) => {
                    lines.push(format!("entrance stairs: {cx} {cy} {cz} {block}"));
                }
                None => lines.push("entrance stairs: none".to_owned()),
            }
        }
        for record in PILLAR_PROBE
            .lock()
            .expect("the pillar probe is not poisoned")
            .iter()
        {
            lines.push(format!(
                "pillar: {} {} {} cells {} stop {} {} first {} last {}",
                record.start[0],
                record.start[1],
                record.start[2],
                record.cells,
                record.stop,
                record.reason,
                record.first,
                record.last
            ));
        }
        for start in PILLAR_SKIP_PROBE
            .lock()
            .expect("the pillar skip probe is not poisoned")
            .iter()
        {
            lines.push(format!(
                "pillar skip: {} {} {} below solid",
                start[0], start[1], start[2]
            ));
        }
        for (pos, block, facing) in PILLAR_STAIR_PROBE
            .lock()
            .expect("the pillar stair probe is not poisoned")
            .iter()
        {
            lines.push(format!(
                "pillar stair: {} {} {} {block} facing={facing} half=top",
                pos[0], pos[1], pos[2]
            ));
        }
        // Every chest the placement wrote, with the table it actually rolled
        // (the 10 % vanilla detour included) and the theme info in its NBT.
        for record in CHEST_LOG
            .lock()
            .expect("the chest log is not poisoned")
            .iter()
        {
            lines.push(format!(
                "chest: {} {} {}, table {}, roll {}, layer {}, theme {}, secondary {}",
                record.pos[0],
                record.pos[1],
                record.pos[2],
                record.table,
                record.roll,
                record.stage,
                runtime::theme(record.theme).key,
                runtime::secondary(record.secondary).key
            ));
        }
        lines.push(format!("chests: {chests}"));
        lines.push(format!("spawners: {spawners}"));
    }
    lines.push(format!(
        "monsters: {} equips, {} potions; joins {} seen, {} marked",
        MONSTER_EQUIPS.load(Ordering::Relaxed),
        MONSTER_POTIONS.load(Ordering::Relaxed),
        JOIN_CALLS.load(Ordering::Relaxed),
        JOIN_TAGGED.load(Ordering::Relaxed)
    ));
    for probe in [&DECORATION_PROBE, &SECONDARY_PROBE] {
        lines.extend(
            probe
                .lock()
                .expect("the probe slot is not poisoned")
                .iter()
                .cloned(),
        );
    }
    if let Some(refusal) = REFUSAL
        .lock()
        .expect("the refusal slot is not poisoned")
        .clone()
    {
        lines.push(format!("  last refusal: {refusal}"));
    }
    lines
}

/// One feature's readout lines, the text the e2e parses. `prefix` is empty for
/// the piece's own features and `child ` for a multipart child's.
#[expect(
    clippy::too_many_arguments,
    reason = "one line helper: the feature, its world position and the piece frame"
)]
fn feature_lines(
    out: &mut Vec<String>,
    prefix: &str,
    pick: &runtime::FeaturePick,
    pos: [i32; 3],
    facing: u8,
    layer: i32,
    stage: i32,
    chests: &mut usize,
    spawners: &mut usize,
) {
    let [x, y, z] = pos;
    match pick.kind {
        model_data::FeatureKind::Chest => {
            // The placed chest is read from CHEST_LOG in `status`: its table is a
            // placement-time roll, not the stage's fixed table.
            *chests += 1;
        }
        model_data::FeatureKind::Spawner | model_data::FeatureKind::CeilingSpawner => {
            out.push(format!(
                "{prefix}spawner: {x} {y} {z}, stage {}, layer {layer}",
                stage + 1
            ));
            *spawners += 1;
        }
        model_data::FeatureKind::TntChest => {
            let [tx, ty, tz] = runtime::tnt_position(pos);
            out.push(format!(
                "{prefix}tnt chest: {x} {y} {z}, tnt {tx} {ty} {tz}, layer {layer}"
            ));
        }
        model_data::FeatureKind::SpawnerGrave => {
            let (s, q) = runtime::grave_offsets(pos, facing);
            out.push(format!(
                "{prefix}grave: {x} {y} {z}, spawner {} {} {}, quartz {} {} {}, layer {layer}",
                s[0], s[1], s[2], q[0], q[1], q[2]
            ));
        }
        model_data::FeatureKind::EmptyGrave => {
            let (_, q) = runtime::grave_offsets(pos, facing);
            out.push(format!(
                "{prefix}grave: {x} {y} {z}, quartz {} {} {}, layer {layer}",
                q[0], q[1], q[2]
            ));
        }
        model_data::FeatureKind::Stairs => {
            out.push(format!(
                "{prefix}stairs feature: {x} {y} {z}, layer {layer}"
            ));
        }
        model_data::FeatureKind::SewerHole => {
            out.push(format!(
                "{prefix}sewer: {x} {y} {z}, stage {stage}, layer {layer}"
            ));
        }
        model_data::FeatureKind::Crops => {
            out.push(format!("{prefix}crops: {x} {y} {z}, layer {layer}"));
        }
    }
    if pick.follow > 0 {
        out.push(format!(
            "{prefix}follow {}: {} {x} {y} {z}, layer {layer}",
            pick.follow,
            runtime::feature_kind_name(pick.kind)
        ));
    }
}

/// A multipart list's readout lines, children recursively.
#[expect(
    clippy::too_many_arguments,
    reason = "one line helper: the picks and the parent piece frame"
)]
fn multipart_lines(
    out: &mut Vec<String>,
    picks: &[layout::MultipartPick],
    pos: [i32; 3],
    parent: &model_data::Model,
    parent_turns: u8,
    layer: i32,
    stage: i32,
    chests: &mut usize,
    spawners: &mut usize,
    theme: u16,
    secondary: u16,
) {
    for pick in picks {
        let child = &model_data::MODELS[pick.model as usize];
        let origin = [
            pos[0] + pick.offset[0],
            pos[1] + pick.offset[1],
            pos[2] + pick.offset[2],
        ];
        let probe = multipart_probe(
            origin,
            child,
            pick.rotation,
            pos,
            parent,
            parent_turns,
            theme,
            secondary,
        );
        match probe {
            Some([x, y, z]) => out.push(format!(
                "multipart: {} {} at {} {} {} rot {}, probe {x} {y} {z}",
                pick.name, child.key, origin[0], origin[1], origin[2], pick.rotation
            )),
            None => out.push(format!(
                "multipart: {} {} at {} {} {} rot {}",
                pick.name, child.key, origin[0], origin[1], origin[2], pick.rotation
            )),
        }
        for feature in &pick.features {
            let feature_pos = runtime::model_pos(origin, child, pick.rotation, feature.pos);
            let facing = runtime::rotate_facing(feature.facing, pick.rotation);
            feature_lines(
                out,
                "child ",
                feature,
                feature_pos,
                facing,
                layer,
                stage,
                chests,
                spawners,
            );
        }
        multipart_lines(
            out,
            &pick.multipart,
            origin,
            child,
            pick.rotation,
            layer,
            stage,
            chests,
            spawners,
            theme,
            secondary,
        );
    }
}

/// `Hooks::loot_function`, the jar's six registered custom loot functions.
/// The engine dispatches every non-vanilla kind to us; `runtime::apply`
/// recognises only the six the jar declares and leaves the rest untouched.
pub fn loot_function(event: &mut LootFunctionEvent<'_>) {
    LOOT_DISPATCHED.fetch_add(1, Ordering::Relaxed);
    *LOOT_LAST
        .lock()
        .expect("the loot-kind slot is not poisoned") = Some(event.kind.to_owned());
    let loot_level = event
        .data
        .get("loot_level")
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;
    let Some(outcome) = runtime::apply(event.kind, loot_level, event.ctx.seed) else {
        return;
    };
    LOOT_CALLS.fetch_add(1, Ordering::Relaxed);
    let Some(keys) = ITEM_KEYS.get() else {
        return;
    };
    let Some((_, key)) = keys.iter().find(|(id, _)| id == outcome.item) else {
        return;
    };
    event.stack.item = *key;
    event.stack.count = outcome.count;
    event.stack.enchantments = outcome
        .enchantments
        .iter()
        .map(|(id, level)| ((*id).to_owned(), *level))
        .collect();
    event.stack.stew_effects = outcome
        .stew
        .iter()
        .map(|(id, ticks)| ((*id).to_owned(), *ticks))
        .collect();
    event.stack.potion = outcome.potion.map(str::to_owned);
    if let Some(name) = outcome.name {
        event
            .stack
            .names
            .push(("minecraft:custom_name".to_owned(), Text::literal(name)));
    }
}

/// The pin's equipment slot for a planned write.
fn equipment_slot(slot: runtime::EquipSlot) -> EquipmentSlot {
    match slot {
        runtime::EquipSlot::Head => EquipmentSlot::Head,
        runtime::EquipSlot::Chest => EquipmentSlot::Chest,
        runtime::EquipSlot::Legs => EquipmentSlot::Legs,
        runtime::EquipSlot::Feet => EquipmentSlot::Feet,
        runtime::EquipSlot::Mainhand => EquipmentSlot::MainHand,
        runtime::EquipSlot::Offhand => EquipmentSlot::OffHand,
    }
}

/// `Hooks::entity_join_level`: the jar's `RandomMonster`/`RandomEquipment`
/// patch and potion table, as this pin expresses them.
///
/// A spawner's `SpawnData` entity that carries a marker tag is *configured*
/// NBT, so the pin loads it through `loadEntityRecursive` and never fires
/// `finalize_spawn` for it (`mobs/spawner.rs`: `unconfigured()` is one key,
/// the id, only). The first moment with a mob handle is therefore the join:
/// `LivingRef::set_equipment` (API 382) and `LivingRef::add_effect` write the
/// same slots the jar's NBT patch did. A mob loaded from disk is skipped.
pub fn entity_join_level(host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
    JOIN_CALLS.fetch_add(1, Ordering::Relaxed);
    let Some(entity) = host.entity(event.entity) else {
        return Flow::Continue;
    };
    let Some(tags) = entity.tags(host) else {
        return Flow::Continue;
    };
    if event.loaded_from_disk {
        return Flow::Continue;
    }
    let Some(stage) = runtime::stage_from_tags(&tags) else {
        return Flow::Continue;
    };
    JOIN_TAGGED.fetch_add(1, Ordering::Relaxed);
    if !runtime::has_equipment(event.kind) {
        return Flow::Continue;
    }
    let Some(living) = host.living(entity) else {
        return Flow::Continue;
    };
    let seed = runtime::equipment_seed(event.pos, event.kind, stage);
    let mut rng = runtime::SplitMix::new(seed);
    let plan = runtime::roll_equipment(stage as i32, event.kind, &mut rng);
    if let Some(keys) = ITEM_KEYS.get() {
        for equip in plan {
            let Some((_, key)) = keys.iter().find(|(id, _)| id == equip.item) else {
                continue;
            };
            if living
                .set_equipment(host, equipment_slot(equip.slot), Some(ItemStack::of(*key)))
                .is_ok()
            {
                MONSTER_EQUIPS.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    let mut rng = runtime::SplitMix::new(seed ^ 0x706f_7469_6f6e);
    let effects = runtime::roll_potions(stage as i32, &mut rng);
    if let Some(keys) = EFFECT_KEYS.get() {
        for effect in effects {
            let Some((_, key)) = keys.iter().find(|(id, _)| id == effect.effect) else {
                continue;
            };
            let active =
                ActiveEffect::new(*key, effect.duration, effect.amplifier, false, true, true);
            if living.add_effect(host, &active) {
                MONSTER_POTIONS.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    Flow::Continue
}
