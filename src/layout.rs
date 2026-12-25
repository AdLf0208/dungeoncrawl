//! The jar's layer/node walk (`NewLayerGenerator`), one layer of the default
//! dungeon type: a 17x17 grid of rooms, nodes and corridors from one start.
//!
//! No `mod_api` type appears here: `layers` is generated from the jar and the
//! walk draws from [`Rng`], so `cargo test` proves the shape of the dungeon
//! without a game. `support.rs` turns each placed piece into a
//! `StructurePiece` and owns the world position.
//!
//! Only layer 0 is ported. The jar stacks up to five layers nine blocks apart
//! and drills stairs from one to the next; this slice places the first layer's
//! grid (whose stairs pieces mark where the jar would descend) and records the
//! remaining layers as a gap.

use crate::layers::{LAYERS, LayerSettings, MAX_LAYERS};
use crate::model_data;
use crate::runtime;
use crate::runtime::Rng;
use crate::selector;
use crate::tables;

/// The jar's layout grid is 17x17 tiles (`DungeonBuilder.GRID_SIZE`).
pub const GRID: usize = 17;
/// One grid tile is nine blocks apart in the world (`x * 9`).
pub const CELL: i32 = 9;
/// The jar stacks one layer nine blocks below the one above (`DungeonBuilder`
/// places layer `i` at `startPos.y - i * 9`).
pub const LAYER_SPACING: i32 = 9;

/// A horizontal direction, in the jar's N-E-S-W order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dir {
    North,
    East,
    South,
    West,
}

impl Dir {
    /// Every horizontal direction, in the jar's `Orientation.HORIZONTAL_FACINGS` order.
    pub const ALL: [Dir; 4] = [Dir::North, Dir::East, Dir::South, Dir::West];

    /// The direction across the grid.
    pub fn opposite(self) -> Dir {
        match self {
            Dir::North => Dir::South,
            Dir::East => Dir::West,
            Dir::South => Dir::North,
            Dir::West => Dir::East,
        }
    }

    /// One tile step in this direction: north is negative z, east positive x.
    pub fn step(self) -> [i32; 2] {
        match self {
            Dir::North => [0, -1],
            Dir::East => [1, 0],
            Dir::South => [0, 1],
            Dir::West => [-1, 0],
        }
    }

    /// The `sides` index: North, East, South, West.
    pub fn index(self) -> usize {
        match self {
            Dir::North => 0,
            Dir::East => 1,
            Dir::South => 2,
            Dir::West => 3,
        }
    }
}

/// What a grid tile holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Stairs,
    Node,
    Room,
    Corridor,
    SideRoom,
    NodeConnector,
    /// The jar's `DungeonEntrance`: one piece above layer 0, at its start tile.
    Entrance,
}

impl Kind {
    /// The name saved with a piece and counted in the readout.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Stairs => "stairs",
            Kind::Node => "node",
            Kind::Room => "room",
            Kind::Corridor => "corridor",
            Kind::SideRoom => "side_room",
            Kind::NodeConnector => "node_connector",
            Kind::Entrance => "entrance",
        }
    }

    /// The inverse of [`Kind::name`], for a loaded piece.
    pub fn from_name(name: &str) -> Option<Kind> {
        Some(match name {
            "stairs" => Kind::Stairs,
            "node" => Kind::Node,
            "room" => Kind::Room,
            "corridor" => Kind::Corridor,
            "side_room" => Kind::SideRoom,
            "node_connector" => Kind::NodeConnector,
            "entrance" => Kind::Entrance,
            _ => return None,
        })
    }

    /// The carried model for this piece when no per-role model was selected:
    /// the corridor bridges a cell, a stairs piece uses the jar's bottom or top
    /// staircase, everything else the connector stand-in. A finished layout
    /// always selects a per-role model ([`Piece::model`]) except for stairs.
    pub fn legacy_model(self, stair_type: u8) -> &'static [tables::ModelBlock] {
        match self {
            Kind::Corridor => tables::CORRIDOR,
            Kind::Stairs if stair_type == 1 => tables::STAIRS_TOP,
            Kind::Stairs => tables::STAIRS_BOTTOM,
            _ => tables::CONNECTOR,
        }
    }
}

/// One placed piece of the layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// Grid position, in tiles.
    pub pos: [i32; 2],
    pub kind: Kind,
    /// Open sides, in N-E-S-W order.
    pub sides: [bool; 4],
    /// Walk depth at which the piece was placed.
    pub depth: i32,
    /// The layer this piece belongs to, which is also the jar's stage.
    pub stage: i32,
    /// For stairs: 0 is the bottom stairs (descends), 1 the top (ascends).
    pub stair_type: u8,
    /// Quarter turns clockwise; only a corridor model reads it.
    pub rotation: u8,
    /// The per-role model drawn from this layer's `ModelSelector` pool
    /// (`None` for stairs, which use the carried staircase tables).
    pub model: Option<u16>,
    /// Features rolled from the selected model, in the model's local frame.
    pub features: Vec<runtime::FeaturePick>,
    /// Multipart overrides rolled for this piece, in placement order.
    pub multipart: Vec<MultipartPick>,
    /// The jar's eight variation bytes, drawn only when the model enables
    /// variation (`[0; 8]` otherwise); a carpet block reads the first one.
    pub variation: [u8; 8],
    /// Whether this side room is the starter room (its model is fixed).
    pub starter: bool,
    /// Whether this side room was placed by the corridor side-room feature
    /// (`DungeonFeatures.processCorridor`), not the starter or secret room.
    pub corridor: bool,
    /// The primary theme index of this piece's layer (`runtime::theme`).
    pub theme: u16,
    /// The secondary theme index of this piece's layer (`runtime::secondary`).
    pub secondary: u16,
}

/// One multipart instance rolled for a piece: the entry it came from, the
/// model, and where it sits relative to the piece origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultipartPick {
    /// The jar's multipart entry name, e.g. `left` or `entrance_north`.
    pub name: &'static str,
    pub model: u16,
    /// Offset from the piece origin, already rotated for the piece.
    pub offset: [i32; 3],
    /// The instance's full rotation (its own composed with the piece's).
    pub rotation: u8,
    /// Features the child model rolls (the jar's multipart child is its own
    /// piece, whose `setup` runs the same feature chain).
    pub features: Vec<runtime::FeaturePick>,
    /// The child's own multipart overrides, recursively.
    pub multipart: Vec<MultipartPick>,
    /// The child's variation bytes when its model enables variation.
    pub variation: [u8; 8],
}

impl Piece {
    /// How many sides this piece has open.
    pub fn connected_sides(&self) -> usize {
        self.sides.iter().filter(|open| **open).count()
    }

    /// Whether the piece is a straight corridor (two opposite open sides).
    pub fn is_straight(&self) -> bool {
        (self.sides[0] && self.sides[2]) || (self.sides[1] && self.sides[3])
    }

    /// The readout name of this piece's model slot.
    pub fn model_label(&self) -> &'static str {
        match self.kind {
            Kind::Room => "room",
            Kind::SideRoom if self.starter => "starter_room",
            Kind::SideRoom if self.corridor => "side_room (corridor)",
            Kind::SideRoom => "side_room",
            Kind::Node => match self.connected_sides() {
                1 => "node(dead_end)",
                2 if (self.sides[0] && self.sides[2]) || (self.sides[1] && self.sides[3]) => {
                    "node(straight)"
                }
                2 => "node(turn)",
                3 => "node(fork)",
                _ => "node(full)",
            },
            Kind::Corridor => {
                if self.connected_sides() == 2 && self.is_straight() {
                    "corridor"
                } else {
                    "corridor_linker"
                }
            }
            Kind::Stairs if self.stair_type == 1 => "stairs_top",
            Kind::Stairs => "stairs_bottom",
            Kind::NodeConnector => "node_connector",
            Kind::Entrance => "entrance",
        }
    }

    /// The quarter turns the jar's own piece passes when building its model:
    /// a room builds unrotated (`DungeonRoom.postProcess` passes
    /// `Rotation.NONE`), every other piece builds at its piece rotation.
    pub fn model_rotation(&self) -> u8 {
        match self.kind {
            Kind::Room => 0,
            _ => self.rotation,
        }
    }
}

/// The generated dungeon layer: the pieces and the grid facts the readout and
/// the e2e assert.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    /// The layer index, 0 on top.
    pub layer: i32,
    pub pieces: Vec<Piece>,
    pub start: [i32; 2],
    pub end: Option<[i32; 2]>,
    /// Rooms and nodes actually placed (the jar's counters).
    pub rooms: u32,
    pub nodes: u32,
    /// The layer's primary and secondary theme indexes (the jar sets one
    /// theme pair per piece in `postProcessDungeon`; every piece of a layer
    /// shares it).
    pub theme: u16,
    pub secondary: u16,
    /// Occupied tiles (pieces, node placeholders and side-room marks), for
    /// the connectivity questions; `true` at `x * GRID + z`.
    occupied: Vec<bool>,
}

impl Layout {
    /// Whether the grid tile is taken by a piece, a node placeholder or a
    /// side-room reservation.
    pub fn is_occupied(&self, pos: [i32; 2]) -> bool {
        usize::try_from(pos[0])
            .ok()
            .zip(usize::try_from(pos[1]).ok())
            .and_then(|(x, z)| (x < GRID && z < GRID).then(|| x * GRID + z))
            .and_then(|index| self.occupied.get(index).copied())
            .unwrap_or(false)
    }

    /// The number of pieces of one kind.
    pub fn count(&self, kind: Kind) -> usize {
        self.pieces.iter().filter(|p| p.kind == kind).count()
    }

    /// The first corridor-placed side room's model and a local position only
    /// that model reaches, for the in-game read-back.
    pub fn corridor_side_room_probe(&self) -> Option<(&Piece, [i16; 3])> {
        self.pieces.iter().find_map(|piece| {
            if piece.kind != Kind::SideRoom || !piece.corridor {
                return None;
            }
            let model = &model_data::MODELS[piece.model? as usize];
            model_probe(model, piece.theme, piece.secondary).map(|local| (piece, local))
        })
    }

    /// The first room's model and a local position only that model reaches
    /// (outside the 5x5x5 connector box), for the in-game read-back.
    pub fn room_probe(&self) -> Option<(&Piece, [i16; 3])> {
        self.pieces.iter().find_map(|piece| {
            if piece.kind != Kind::Room {
                return None;
            }
            let model = &model_data::MODELS[piece.model? as usize];
            model_probe(model, piece.theme, piece.secondary).map(|local| (piece, local))
        })
    }
}

/// The first model position outside the 5x5x5 connector box that writes a
/// block: a room-only position the in-game leg can read back.
fn model_probe(model: &model_data::Model, theme: u16, secondary: u16) -> Option<[i16; 3]> {
    let (theme, secondary) = (
        crate::runtime::theme(theme),
        crate::runtime::secondary(secondary),
    );
    model
        .blocks
        .iter()
        .find(|block| {
            (block.pos[0] >= 5 || block.pos[2] >= 5)
                && crate::runtime::role_writes(theme, secondary, block.role)
        })
        .map(|block| block.pos)
}

/// The readout lines `/dungeoncrawl status` prints for the last layout at
/// world height `y`.
pub fn summary(layout: &Layout, y: i32) -> Vec<String> {
    let mut lines = vec![format!(
        "layout: layer {}, pieces: {} (nodes {}, rooms {}, corridors {}, stairs {}, side rooms {}, connectors {}) at y {}",
        layout.layer,
        layout.pieces.len(),
        layout.nodes,
        layout.rooms,
        layout.count(Kind::Corridor),
        layout.count(Kind::Stairs),
        layout.count(Kind::SideRoom),
        layout.count(Kind::NodeConnector),
        y
    )];
    lines.push(format!(
        "grid: {GRID}x{GRID}, start {} {}, end {}",
        layout.start[0],
        layout.start[1],
        match layout.end {
            Some(end) => format!("{} {}", end[0], end[1]),
            None => "none".to_owned(),
        }
    ));
    let theme = crate::runtime::theme(layout.theme);
    let secondary = crate::runtime::secondary(layout.secondary);
    lines.push(format!(
        "theme: layer {}, primary {}, secondary {}, providers {}/{}, decorations {}",
        layout.layer,
        theme.key,
        secondary.key,
        theme.providers.len(),
        secondary.providers.len(),
        theme.decorations.len()
    ));
    let mut named: Vec<(&'static str, &'static str)> = Vec::new();
    for piece in &layout.pieces {
        let label = piece.model_label();
        if let Some(index) = piece.model {
            let key = model_data::MODELS[index as usize].key;
            if !named.contains(&(label, key)) {
                named.push((label, key));
            }
        }
        for pick in &piece.multipart {
            let key = model_data::MODELS[pick.model as usize].key;
            if !named.contains(&("multipart", key)) {
                named.push(("multipart", key));
            }
        }
    }
    for (label, key) in named {
        lines.push(format!("model: {label} {key}"));
    }
    lines
}

/// The settings one layer of the jar's default dungeon type uses.
pub fn layering(layer: i32) -> LayerSettings {
    LAYERS[layer.clamp(0, LAYERS.len() as i32 - 1) as usize]
}

/// `DungeonBuilder.layerCount`: `min(max_layers, height / 9)`, at least one so
/// the stack always has a top layer (the jar's 45-block margin guarantees two).
pub fn layer_count(height: i32) -> usize {
    (height / LAYER_SPACING).clamp(1, MAX_LAYERS) as usize
}

/// Generate the jar's layer stack from `rng`, layer 0 (top) first.
///
/// This is `DungeonBuilder.generateLayout`: every layer is the
/// `NewLayerGenerator` walk with its own settings, started at the layer above's
/// stairs. The secret room goes to one drawn layer (`DefaultDungeonGenerator`),
/// the starter room only to layer 0, and the last layer places no top stairs.
pub fn generate_stack(rng: &mut dyn Rng, layers: usize) -> Vec<Layout> {
    generate_stack_with(rng, layers, None)
}

/// The same stack with the `/dungeoncrawl theme` override: a forced pair is
/// the top theme (layers 0-1), as `SpawnDungeonCommand` assigns
/// `builder.theme`/`builder.secondaryTheme` before `determineThemes` keeps
/// them; the lower layers still come from the jar's pools.
pub fn generate_stack_with(
    rng: &mut dyn Rng,
    layers: usize,
    forced: Option<crate::runtime::Pair>,
) -> Vec<Layout> {
    let secret_layer = rng.int(2) as i32;
    // DungeonBuilder.determineThemes, once per dungeon: the structure context
    // cannot name its biome (an opaque BiomeId), so the top theme uses the
    // jar's default mapping pool (recorded in notes.md). A forced pair (the
    // `/dungeoncrawl theme` override) is kept without drawing it.
    let themes = runtime::roll_themes_with(None, forced, rng);
    let mut builders: Vec<Builder> = Vec::with_capacity(layers);
    let mut start = [GRID as i32 / 2, GRID as i32 / 2];
    for layer in 0..layers {
        let is_last = layer + 1 == layers;
        let mut builder = Builder::new(layering(layer as i32));
        builder.layer = layer as i32;
        (builder.theme, builder.secondary) = runtime::layer_themes(themes, layer as i32);
        let settings = builder.settings;
        builder.rooms_left = settings.min_rooms
            + rng.int((settings.max_rooms - settings.min_rooms + 1) as usize) as i32;
        builder.nodes_left = settings.min_nodes
            + rng.int((settings.max_nodes - settings.min_nodes + 1) as usize) as i32;
        builder.place_stairs = !is_last;
        builder.start = start;
        let piece = builder.place_piece(Kind::Stairs, start, 0);
        let stairs = Element {
            piece,
            pos: start,
            to_origin: None,
            depth: 0,
        };
        let mut pending = Vec::new();
        builder.generation_step(&stairs, None, rng, &mut pending);
        while !pending.is_empty() {
            let mut next = Vec::new();
            for element in &pending {
                builder.generation_step(element, element.to_origin, rng, &mut next);
            }
            pending = next;
        }
        if layer == 0 {
            builder.starter_room(rng);
        }
        if secret_layer == layer as i32 {
            builder.try_create_secret_room(rng);
        }
        // The jar reads the layer's end to start the next layer's walk, and an
        // unfinished layer stops the loop before the corridor pass.
        let end = builder.end;
        builders.push(builder);
        match end {
            Some(end) => start = end,
            None => break,
        }
    }
    // DungeonBuilder.generateLayout: every layer walks first, then the corridor
    // features run layer by layer, then postProcessDungeon assigns the models.
    for builder in &mut builders {
        builder.process_corridors(rng);
    }
    let mut out: Vec<Layout> = builders
        .into_iter()
        .map(|builder| builder.finish(rng))
        .collect();
    // DungeonBuilder.build: one entrance at the start tile, nine blocks above
    // layer 0 (the piece's y offset is applied when it is placed), stage 0,
    // wearing the top theme pair, with a model from the jar's entrance pool.
    if let Some(top) = out.first_mut() {
        let weights: Vec<u32> = model_data::ENTRANCES.iter().map(|w| w.weight).collect();
        let pick = runtime::weighted_index(&weights, rng);
        let (start, theme, secondary) = (top.start, top.theme, top.secondary);
        top.pieces.push(Piece {
            pos: start,
            kind: Kind::Entrance,
            sides: [false; 4],
            depth: 0,
            stage: 0,
            stair_type: 0,
            rotation: 0,
            model: model_data::ENTRANCES.get(pick).map(|w| w.model),
            features: Vec::new(),
            multipart: Vec::new(),
            variation: [0; 8],
            starter: false,
            corridor: false,
            theme,
            secondary,
        });
    }
    out
}

/// One tile of the layout grid: the piece it belongs to and whether it is a
/// node-room ring placeholder (it blocks placement but is not a piece).
#[derive(Clone, Copy, Debug)]
struct Tile {
    piece: usize,
    placeholder: bool,
}

/// A walk cursor: the element just placed and the direction it came from.
#[derive(Clone, Copy, Debug)]
struct Element {
    piece: usize,
    pos: [i32; 2],
    to_origin: Option<Dir>,
    depth: i32,
}

/// The jar's `DungeonLayer` + `NewLayerGenerator` state for one layer.
struct Builder {
    settings: LayerSettings,
    layer: i32,
    grid: Vec<Option<Tile>>,
    occupied: Vec<bool>,
    pieces: Vec<Piece>,
    corridors: Vec<usize>,
    start: [i32; 2],
    end: Option<[i32; 2]>,
    rooms_left: i32,
    nodes_left: i32,
    rooms: u32,
    nodes: u32,
    place_stairs: bool,
    /// The layer's theme pair, from the dungeon's rolled themes.
    theme: u16,
    secondary: u16,
}

fn shift(pos: [i32; 2], dir: Dir, amount: i32) -> [i32; 2] {
    let step = dir.step();
    [pos[0] + step[0] * amount, pos[1] + step[1] * amount]
}

/// The jar's `LayerElement.getConnectionPoint`: a node connects from its
/// 3x3 ring, every other piece from its own tile.
fn connection_point(pos: [i32; 2], kind: Kind, side: Dir) -> [i32; 2] {
    match kind {
        Kind::Node => shift(pos, side, 1),
        _ => pos,
    }
}

/// `Orientation.getRotationFromFacing`, in quarter turns clockwise.
fn rotation_from_facing(dir: Dir) -> u8 {
    match dir {
        Dir::North => 3,
        Dir::East => 0,
        Dir::South => 1,
        Dir::West => 2,
    }
}

/// Apply a quarter-turn rotation to a direction.
fn rotate_dir(rotation: u8, dir: Dir) -> Dir {
    let steps = match rotation {
        0 => 0,
        1 => 1,
        2 => 2,
        _ => 3,
    };
    Dir::ALL[(dir.index() + steps) % 4]
}

/// The first open side, in N-E-S-W order.
fn open_side(sides: [bool; 4], nth: usize) -> Dir {
    sides
        .iter()
        .enumerate()
        .filter(|(_, open)| **open)
        .map(|(index, _)| Dir::ALL[index])
        .nth(nth)
        .unwrap_or(Dir::North)
}

/// `Orientation.getRotationFromCW90DoubleFacing`: a corner model's rotation,
/// measured from the canonical west+south opening.
fn rotation_from_corner(a: Dir, b: Dir) -> u8 {
    let pair = |x: Dir, y: Dir| (a == x && b == y) || (a == y && b == x);
    if pair(Dir::West, Dir::South) {
        0
    } else if pair(Dir::North, Dir::West) {
        1
    } else if pair(Dir::North, Dir::East) {
        2
    } else {
        3
    }
}

/// `Orientation.getRotationFromTripleFacing`, from the canonical east+south+west.
fn rotation_from_three(a: Dir, b: Dir, c: Dir) -> u8 {
    let has = |x: Dir, y: Dir, z: Dir| {
        [a, b, c].contains(&x) && [a, b, c].contains(&y) && [a, b, c].contains(&z)
    };
    if has(Dir::East, Dir::South, Dir::West) {
        0
    } else if has(Dir::East, Dir::North, Dir::West) {
        2
    } else if has(Dir::North, Dir::South, Dir::East) {
        3
    } else {
        1
    }
}

impl Builder {
    fn new(settings: LayerSettings) -> Self {
        Self {
            settings,
            layer: 0,
            grid: vec![None; GRID * GRID],
            occupied: vec![false; GRID * GRID],
            pieces: Vec::new(),
            corridors: Vec::new(),
            start: [0, 0],
            end: None,
            rooms_left: 0,
            nodes_left: 0,
            rooms: 0,
            nodes: 0,
            place_stairs: false,
            theme: 0,
            secondary: 0,
        }
    }

    fn index(pos: [i32; 2]) -> Option<usize> {
        let x = usize::try_from(pos[0]).ok()?;
        let z = usize::try_from(pos[1]).ok()?;
        (x < GRID && z < GRID).then_some(x * GRID + z)
    }

    fn valid(&self, pos: [i32; 2]) -> bool {
        Self::index(pos).is_some()
    }

    fn free(&self, pos: [i32; 2]) -> bool {
        match Self::index(pos) {
            Some(index) => self.grid[index].is_none() && !self.occupied[index],
            None => false,
        }
    }

    fn tile(&self, pos: [i32; 2]) -> Option<Tile> {
        Self::index(pos).and_then(|index| self.grid[index])
    }

    fn kind(&self, piece: usize) -> Kind {
        self.pieces[piece].kind
    }

    fn push(&mut self, kind: Kind, pos: [i32; 2], depth: i32) -> usize {
        let piece = self.pieces.len();
        self.pieces.push(Piece {
            pos,
            kind,
            sides: [false; 4],
            depth,
            stage: self.layer,
            stair_type: 0,
            rotation: 0,
            model: None,
            features: Vec::new(),
            multipart: Vec::new(),
            variation: [0; 8],
            starter: false,
            corridor: false,
            theme: self.theme,
            secondary: self.secondary,
        });
        piece
    }

    fn place_piece(&mut self, kind: Kind, pos: [i32; 2], depth: i32) -> usize {
        let piece = self.push(kind, pos, depth);
        if let Some(index) = Self::index(pos) {
            self.grid[index] = Some(Tile {
                piece,
                placeholder: false,
            });
        }
        piece
    }

    fn place_node(&mut self, pos: [i32; 2], depth: i32) -> usize {
        let piece = self.push(Kind::Node, pos, depth);
        for dx in -1..=1 {
            for dz in -1..=1 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                if let Some(index) = Self::index([pos[0] + dx, pos[1] + dz]) {
                    self.grid[index] = Some(Tile {
                        piece,
                        placeholder: true,
                    });
                }
            }
        }
        if let Some(index) = Self::index(pos) {
            self.grid[index] = Some(Tile {
                piece,
                placeholder: false,
            });
        }
        piece
    }

    fn open_side(&mut self, piece: usize, dir: Dir) {
        self.pieces[piece].sides[dir.index()] = true;
    }

    fn open_side_if_present(&mut self, pos: [i32; 2], dir: Dir) {
        if let Some(tile) = self.tile(pos) {
            self.open_side(tile.piece, dir);
        }
    }

    /// A node only connects along its own row or column (`DungeonNodeRoom.canConnect`).
    fn piece_can_connect(&self, piece: usize, _dir: Dir, other: [i32; 2]) -> bool {
        let placed = &self.pieces[piece];
        match placed.kind {
            Kind::Node => other[0] == placed.pos[0] || other[1] == placed.pos[1],
            _ => true,
        }
    }

    fn kind_can_connect(kind: Kind, _dir: Dir, pos: [i32; 2], other: [i32; 2]) -> bool {
        match kind {
            Kind::Node => other[0] == pos[0] || other[1] == pos[1],
            _ => true,
        }
    }

    /// Whether a corridor between two tiles is blocked by a piece that cannot
    /// join on both sides (`NewLayerGenerator.pieceCannotConnect`).
    fn cell_can_connect(&self, pos: [i32; 2], from: Dir, to: Dir) -> bool {
        match self.tile(pos) {
            Some(tile) => {
                self.piece_can_connect(tile.piece, from, pos)
                    && self.piece_can_connect(tile.piece, to, pos)
            }
            None => true,
        }
    }

    fn max_distance(&self, pos: [i32; 2], dir: Dir) -> i32 {
        let edge = match dir {
            Dir::North => pos[1],
            Dir::South => GRID as i32 - pos[1] - 1,
            Dir::West => pos[0],
            Dir::East => GRID as i32 - pos[0] - 1,
        };
        edge.min(self.settings.max_distance)
    }

    fn can_place_node(&self, pos: [i32; 2]) -> bool {
        for dx in -1..=1 {
            for dz in -1..=1 {
                let current = [pos[0] + dx, pos[1] + dz];
                if dx == 0 && dz == 0 {
                    if !self.free(current) {
                        return false;
                    }
                } else if self.valid(current) && !self.free(current) {
                    return false;
                }
            }
        }
        true
    }

    fn generation_step(
        &mut self,
        cursor: &Element,
        excluded: Option<Dir>,
        rng: &mut dyn Rng,
        pending: &mut Vec<Element>,
    ) {
        let depth = cursor.depth + 1;
        if depth > self.settings.max_depth {
            return;
        }
        let mut directions: Vec<Dir> = Dir::ALL
            .into_iter()
            .filter(|dir| Some(*dir) != excluded)
            .collect();
        let mut left = if depth < 2 {
            2 + rng.int(2)
        } else {
            1 + rng.int(3)
        };
        while left > 0 && !directions.is_empty() {
            let pick = rng.int(directions.len());
            let dir = directions.remove(pick);
            let max_distance = self.max_distance(cursor.pos, dir);
            if max_distance < self.settings.min_distance {
                continue;
            }
            let span = (max_distance - self.settings.min_distance + 1) as usize;
            let distance = self.settings.min_distance + rng.int(span) as i32;
            let next = shift(cursor.pos, dir, distance);
            if !self.valid(next) {
                continue;
            }
            let Some(kind) = self.next_element(next, rng, depth) else {
                continue;
            };
            if !self.can_connect_straight(cursor.piece, cursor.pos, kind, next) {
                continue;
            }
            let element = self.place_element(kind, next, dir.opposite(), depth);
            let from = connection_point(cursor.pos, self.kind(cursor.piece), dir);
            let to = connection_point(next, kind, dir.opposite());
            self.connect_straight(from, to);
            pending.push(element);
            left -= 1;
        }
    }

    /// `NewLayerGenerator.nextElement`: stairs, then a node, then a room.
    fn next_element(&mut self, pos: [i32; 2], rng: &mut dyn Rng, depth: i32) -> Option<Kind> {
        if !self.free(pos) {
            return None;
        }
        if self.place_stairs && depth >= self.settings.min_stairs_depth {
            self.end = Some(pos);
            return Some(Kind::Stairs);
        }
        if depth <= self.settings.max_node_depth
            && self.nodes_left > 0
            && (self.rooms_left == 0 || depth > self.settings.max_room_depth || rng.int(100) < 65)
            && self.can_place_node(pos)
        {
            return Some(Kind::Node);
        }
        if depth <= self.settings.max_room_depth && self.rooms_left > 0 {
            return Some(Kind::Room);
        }
        None
    }

    fn place_element(&mut self, kind: Kind, pos: [i32; 2], to_origin: Dir, depth: i32) -> Element {
        let piece = match kind {
            Kind::Node => self.place_node(pos, depth),
            _ => self.place_piece(kind, pos, depth),
        };
        match kind {
            Kind::Room => {
                self.rooms_left -= 1;
                self.rooms += 1;
            }
            Kind::Node => {
                self.nodes_left -= 1;
                self.nodes += 1;
            }
            Kind::Stairs => {
                self.pieces[piece].stair_type = 1;
                self.place_stairs = false;
            }
            _ => {}
        }
        Element {
            piece,
            pos,
            to_origin: Some(to_origin),
            depth,
        }
    }

    fn can_connect_straight(
        &self,
        start_piece: usize,
        start: [i32; 2],
        end_kind: Kind,
        end: [i32; 2],
    ) -> bool {
        if start == end {
            return false;
        }
        if start[0] == end[0] {
            if start[1] > end[1] {
                if !self.piece_can_connect(start_piece, Dir::North, end)
                    || !Self::kind_can_connect(end_kind, Dir::South, end, start)
                {
                    return false;
                }
                for z in (end[1] + 1..start[1]).rev() {
                    if !self.cell_can_connect([start[0], z], Dir::North, Dir::South) {
                        return false;
                    }
                }
            } else {
                if !self.piece_can_connect(start_piece, Dir::South, end)
                    || !Self::kind_can_connect(end_kind, Dir::North, end, start)
                {
                    return false;
                }
                for z in start[1] + 1..end[1] {
                    if !self.cell_can_connect([start[0], z], Dir::South, Dir::North) {
                        return false;
                    }
                }
            }
            true
        } else if start[1] == end[1] {
            if start[0] > end[0] {
                if !self.piece_can_connect(start_piece, Dir::West, end)
                    || !Self::kind_can_connect(end_kind, Dir::East, end, start)
                {
                    return false;
                }
                for x in (end[0] + 1..start[0]).rev() {
                    if !self.cell_can_connect([x, start[1]], Dir::West, Dir::East) {
                        return false;
                    }
                }
            } else {
                if !self.piece_can_connect(start_piece, Dir::East, end)
                    || !Self::kind_can_connect(end_kind, Dir::West, end, start)
                {
                    return false;
                }
                for x in start[0] + 1..end[0] {
                    if !self.cell_can_connect([x, start[1]], Dir::East, Dir::West) {
                        return false;
                    }
                }
            }
            true
        } else {
            false
        }
    }

    /// `NewLayerGenerator.connectStraight`: open the endpoints and lay a
    /// corridor in every empty tile between them.
    fn connect_straight(&mut self, start: [i32; 2], end: [i32; 2]) {
        if start == end {
            return;
        }
        if start[0] == end[0] {
            if start[1] > end[1] {
                self.open_side_if_present(start, Dir::North);
                self.open_side_if_present(end, Dir::South);
                for z in (end[1] + 1..start[1]).rev() {
                    self.corridor_at([start[0], z], Dir::North, Dir::South);
                }
            } else {
                self.open_side_if_present(start, Dir::South);
                self.open_side_if_present(end, Dir::North);
                for z in start[1] + 1..end[1] {
                    self.corridor_at([start[0], z], Dir::South, Dir::North);
                }
            }
        } else if start[1] == end[1] {
            if start[0] > end[0] {
                self.open_side_if_present(start, Dir::West);
                self.open_side_if_present(end, Dir::East);
                for x in (end[0] + 1..start[0]).rev() {
                    self.corridor_at([x, start[1]], Dir::West, Dir::East);
                }
            } else {
                self.open_side_if_present(start, Dir::East);
                self.open_side_if_present(end, Dir::West);
                for x in start[0] + 1..end[0] {
                    self.corridor_at([x, start[1]], Dir::East, Dir::West);
                }
            }
        }
    }

    fn corridor_at(&mut self, pos: [i32; 2], from: Dir, to: Dir) {
        match self.tile(pos) {
            Some(tile) => {
                if self.piece_can_connect(tile.piece, from, pos)
                    && self.piece_can_connect(tile.piece, to, pos)
                {
                    self.open_side(tile.piece, from);
                    self.open_side(tile.piece, to);
                }
            }
            None => {
                let piece = self.place_piece(Kind::Corridor, pos, 0);
                self.open_side(piece, from);
                self.open_side(piece, to);
                self.pieces[piece].rotation = if from == Dir::North || from == Dir::South {
                    1
                } else {
                    0
                };
                self.corridors.push(piece);
            }
        }
    }

    /// `LayerGenerator.createStarterRoom` on layer 0.
    fn starter_room(&mut self, rng: &mut dyn Rng) {
        let Some((pos, rotation)) = self.find_starter_room_data(rng) else {
            return;
        };
        let dir = rotate_dir(rotation, Dir::West);
        let piece = self.push(Kind::SideRoom, pos, 0);
        self.pieces[piece].starter = true;
        self.pieces[piece].rotation = rotation;
        self.open_side(piece, dir);
        if let Some(index) = Self::index(pos) {
            self.occupied[index] = true;
            self.grid[index] = Some(Tile {
                piece,
                placeholder: false,
            });
        }
        let connected = shift(pos, dir, 1);
        if let Some(index) = Self::index(connected)
            && let Some(tile) = self.grid[index]
        {
            self.open_side(tile.piece, dir.opposite());
            self.rotate_piece(tile.piece, rng);
        }
    }

    /// `DungeonLayer.findStarterRoomData`.
    fn find_starter_room_data(&mut self, rng: &mut dyn Rng) -> Option<([i32; 2], u8)> {
        let mut index = rng.int(4) as i32;
        for i in 0..4 {
            index = (index + i) % 4;
            for j in 0..2 {
                let current = shift(self.start, Dir::ALL[index as usize], j + 1);
                if !self.valid(current) {
                    continue;
                }
                let Some(tile) = self.tile(current) else {
                    continue;
                };
                if tile.placeholder
                    || self.pieces[tile.piece].kind != Kind::Corridor
                    || self.pieces[tile.piece].connected_sides() >= 4
                {
                    continue;
                }
                if let Some(data) = self.find_side_room_data(current, rng) {
                    return Some(data);
                }
            }
        }
        None
    }

    /// `DungeonLayer.findSideRoomData`: a free tile next to `base`, with the
    /// rotation the side room needs to face it.
    fn find_side_room_data(&mut self, base: [i32; 2], rng: &mut dyn Rng) -> Option<([i32; 2], u8)> {
        let order: [(Dir, u8); 4] = if rng.int(2) == 1 {
            [
                (Dir::North, 3),
                (Dir::East, 0),
                (Dir::South, 1),
                (Dir::West, 2),
            ]
        } else {
            [
                (Dir::West, 2),
                (Dir::South, 1),
                (Dir::East, 0),
                (Dir::North, 3),
            ]
        };
        for (dir, rotation) in order {
            let pos = shift(base, dir, 1);
            if self.valid(pos) && self.free(pos) {
                return Some((pos, rotation));
            }
        }
        None
    }

    /// `DungeonFeatures.processCorridor` after the layer walk: a corridor
    /// with fewer than four open sides rolls the jar's 7.5 % for one side room.
    fn process_corridors(&mut self, rng: &mut dyn Rng) {
        for x in 0..GRID {
            for z in 0..GRID {
                let Some(tile) = self.grid[x * GRID + z] else {
                    continue;
                };
                if tile.placeholder {
                    continue;
                }
                let corridor = tile.piece;
                if self.pieces[corridor].kind != Kind::Corridor
                    || self.pieces[corridor].connected_sides() >= 4
                {
                    continue;
                }
                if !runtime::corridor_side_room_rolls(rng.float()) {
                    continue;
                }
                let base = [x as i32, z as i32];
                let Some((pos, rotation)) = self.find_side_room_data(base, rng) else {
                    continue;
                };
                // Direction.rotate(WEST) by the side room's rotation: the side
                // the room opens toward, and the corridor opens the opposite.
                let dir = rotate_dir(rotation, Dir::West);
                let room = self.place_piece(Kind::SideRoom, pos, 0);
                self.pieces[room].sides[dir.index()] = true;
                self.pieces[room].rotation = rotation;
                self.pieces[room].corridor = true;
                self.pieces[corridor].sides[dir.opposite().index()] = true;
                if let Some(index) = Self::index(pos) {
                    self.occupied[index] = true;
                }
                self.rotate_piece(corridor, rng);
            }
        }
    }

    /// `DungeonLayer.rotatePiece`: the piece's rotation from its open sides,
    /// drawing the jar's random only where it draws one.
    fn rotate_piece(&mut self, piece: usize, rng: &mut dyn Rng) {
        let sides = self.pieces[piece].sides;
        let connected = sides.iter().filter(|open| **open).count();
        let rotation = match connected {
            1 => rotation_from_facing(open_side(sides, 0)),
            2 => {
                if sides[0] && sides[2] {
                    rotation_from_facing(if rng.int(2) == 1 {
                        Dir::South
                    } else {
                        Dir::North
                    })
                } else if sides[1] && sides[3] {
                    rotation_from_facing(if rng.int(2) == 1 {
                        Dir::West
                    } else {
                        Dir::East
                    })
                } else {
                    rotation_from_corner(open_side(sides, 0), open_side(sides, 1))
                }
            }
            3 => rotation_from_three(
                open_side(sides, 0),
                open_side(sides, 1),
                open_side(sides, 2),
            ),
            _ => rng.int(4) as u8,
        };
        self.pieces[piece].rotation = rotation;
    }

    /// `LayerGenerator.tryCreateSecretRoom`: up to eight attempts on the
    /// collected corridors, dropping the ones that cannot host a room.
    fn try_create_secret_room(&mut self, rng: &mut dyn Rng) {
        for _ in 0..8 {
            if self.corridors.is_empty() {
                break;
            }
            let pick = rng.int(self.corridors.len());
            let corridor = self.corridors[pick];
            if self.pieces[corridor].is_straight()
                && self.pieces[corridor].connected_sides() == 2
                && self.place_secret_room(corridor, rng)
            {
                break;
            }
            self.corridors.remove(pick);
        }
    }

    /// `DungeonLayer.placeSecretRoom`: try one side of the corridor, then the
    /// other.
    fn place_secret_room(&mut self, corridor: usize, rng: &mut dyn Rng) -> bool {
        let rotation = self.pieces[corridor].rotation;
        let dir = if rotation == 0 || rotation == 2 {
            if rng.int(2) == 1 {
                Dir::South
            } else {
                Dir::North
            }
        } else if rng.int(2) == 1 {
            Dir::West
        } else {
            Dir::East
        };
        if self.attempt_secret_room(corridor, dir) {
            return true;
        }
        let dir = dir.opposite();
        self.attempt_secret_room(corridor, dir)
    }

    fn attempt_secret_room(&mut self, corridor: usize, dir: Dir) -> bool {
        let corridor_pos = self.pieces[corridor].pos;
        let outer = shift(corridor_pos, dir, 2);
        if !self.valid(outer) {
            return false;
        }
        let inner = shift(corridor_pos, dir, 1);
        if !self.free(outer) || !self.free(inner) {
            return false;
        }
        let x = outer[0].min(inner[0]);
        let z = outer[1].min(inner[1]);
        let piece = self.push(Kind::SideRoom, [x, z], 0);
        self.pieces[piece].rotation = (rotation_from_facing(dir) + 1) % 4;
        self.open_side(piece, dir);
        if let Some(index) = Self::index([x, z]) {
            self.occupied[index] = true;
            self.grid[index] = Some(Tile {
                piece,
                placeholder: false,
            });
        }
        let other = match dir {
            Dir::East | Dir::West => [x + 1, z],
            _ => [x, z + 1],
        };
        if let Some(index) = Self::index(other) {
            self.grid[index] = Some(Tile {
                piece,
                placeholder: true,
            });
        }
        self.pieces[corridor].rotation = (rotation_from_facing(dir) + 1) % 4;
        true
    }

    /// The jar's `setupModel` pass over the finished grid: every piece draws its
    /// per-role model from this layer's pools; a node's connectors become their
    /// own pieces (the jar's `DungeonNodeConnector`), one per open side at the
    /// ring tile; and every chosen model rolls its features and multipart
    /// overrides. The starter room's model is fixed (the jar assigns it while
    /// generating the room) and stairs keep their carried staircase tables.
    fn assign_models(&mut self, rng: &mut dyn Rng) {
        let layer = self.layer;
        let mut extras: Vec<Piece> = Vec::new();
        for x in 0..GRID {
            for z in 0..GRID {
                let Some(tile) = self.grid[x * GRID + z] else {
                    continue;
                };
                if tile.placeholder {
                    continue;
                }
                let piece = &mut self.pieces[tile.piece];
                match piece.kind {
                    Kind::Room => {
                        piece.model = Some(selector::choose(selector::Pool::Rooms, layer, rng));
                    }
                    Kind::SideRoom if piece.starter => {
                        piece.model = Some(model_data::STARTER_ROOM);
                    }
                    Kind::SideRoom => {
                        piece.model = Some(selector::choose(selector::Pool::Rooms, layer, rng));
                    }
                    Kind::Node => {
                        piece.model = Some(selector::choose(
                            selector::node_pool(piece.sides),
                            layer,
                            rng,
                        ));
                    }
                    Kind::Corridor => {
                        piece.model = Some(selector::choose(
                            selector::corridor_pool(piece.sides),
                            layer,
                            rng,
                        ));
                    }
                    Kind::Stairs | Kind::NodeConnector | Kind::Entrance => {}
                }
                let Some(index) = piece.model else {
                    continue;
                };
                let model = &model_data::MODELS[index as usize];
                let turns = piece.model_rotation();
                let facts = runtime::PieceFacts {
                    sides: piece.sides,
                    rotation: turns,
                    stage: piece.stage,
                };
                piece.features = roll_features(model, rng);
                piece.multipart = roll_multipart(model, facts, rng);
                // The jar's setup draws the variation bytes after the features,
                // and only for a model that enables variation.
                piece.variation = if model.variation {
                    runtime::variation_bytes(rng)
                } else {
                    [0; 8]
                };
                if piece.kind != Kind::Node {
                    continue;
                }
                let node = piece.pos;
                let depth = piece.depth;
                let stage = piece.stage;
                for side in 0..4 {
                    if !piece.sides[side] {
                        continue;
                    }
                    let step = Dir::ALL[side].step();
                    let connector = selector::choose(selector::Pool::NodeConnectors, layer, rng);
                    extras.push(Piece {
                        pos: [node[0] + step[0], node[1] + step[1]],
                        kind: Kind::NodeConnector,
                        sides: [false; 4],
                        depth,
                        stage,
                        stair_type: 0,
                        rotation: connector_rotation(side),
                        model: Some(connector),
                        features: Vec::new(),
                        multipart: Vec::new(),
                        variation: [0; 8],
                        starter: false,
                        corridor: false,
                        theme: self.theme,
                        secondary: self.secondary,
                    });
                }
            }
        }
        self.pieces.extend(extras);
    }

    /// The grid in the jar's post-process order (x, then z), placeholders
    /// dropped, plus the occupancy map the connectivity tests read.
    fn finish(mut self, rng: &mut dyn Rng) -> Layout {
        self.assign_models(rng);
        let mut occupied: Vec<bool> = self.grid.iter().map(Option::is_some).collect();
        for (index, marked) in self.occupied.iter().enumerate() {
            occupied[index] |= *marked;
        }
        let mut pieces = Vec::new();
        let mut on_grid = vec![false; self.pieces.len()];
        for x in 0..GRID {
            for z in 0..GRID {
                if let Some(tile) = self.grid[x * GRID + z]
                    && !tile.placeholder
                {
                    on_grid[tile.piece] = true;
                    pieces.push(self.pieces[tile.piece].clone());
                }
            }
        }
        // A node connector has no grid tile: it is a child piece at the ring,
        // placed after every grid piece like the jar's child-piece list.
        for (index, piece) in self.pieces.iter().enumerate() {
            if !on_grid[index] {
                pieces.push(piece.clone());
            }
        }
        Layout {
            layer: self.layer,
            pieces,
            start: self.start,
            end: self.end,
            rooms: self.rooms,
            nodes: self.nodes,
            theme: self.theme,
            secondary: self.secondary,
            occupied,
        }
    }
}

/// The quarter turns a node connector's model reads:
/// `Orientation.getOppositeRotationFromFacing` (N/E/S/W → 1/2/3/0). Using the
/// jar's ordinal makes the rotated model's length axis agree with the box in
/// `DungeonNodeConnector.adjustPositionAndBounds`.
fn connector_rotation(side: usize) -> u8 {
    runtime::CONNECTOR_JAR_ROTATIONS[side % 4]
}

/// Roll a model's features. The facing stays in the model's own frame; the
/// placement and the readout rotate it once by the piece's rotation, as the
/// jar's `Position.worldPos` does.
fn roll_features(model: &model_data::Model, rng: &mut dyn Rng) -> Vec<runtime::FeaturePick> {
    let mut out = Vec::new();
    for feature in model.features {
        out.extend(runtime::feature_picks(feature, rng));
    }
    out
}

/// How deep multipart children may nest before the roll stops; the jar's model
/// graph is finite, the cap only keeps a data cycle from recursing forever.
const MAX_MULTIPART_DEPTH: usize = 8;

/// Roll a model's multipart entries whose conditions hold, one weighted instance
/// per entry (plus its alternatives), positioned by the jar's rotated offset.
/// Each chosen instance is the jar's own child piece: its features, variation
/// and multipart entries are rolled too, with the child's full rotation.
fn roll_multipart(
    model: &model_data::Model,
    facts: runtime::PieceFacts,
    rng: &mut dyn Rng,
) -> Vec<MultipartPick> {
    roll_multipart_at(model, facts, rng, 0)
}

fn roll_multipart_at(
    model: &model_data::Model,
    facts: runtime::PieceFacts,
    rng: &mut dyn Rng,
    depth: usize,
) -> Vec<MultipartPick> {
    if depth >= MAX_MULTIPART_DEPTH {
        return Vec::new();
    }
    let mut out = Vec::new();
    for entry in model.multipart {
        if !entry
            .conditions
            .iter()
            .all(|condition| runtime::condition_met(*condition, &facts))
        {
            continue;
        }
        for instances in [entry.models, entry.alternatives] {
            if instances.is_empty() {
                continue;
            }
            let weights: Vec<u32> = instances.iter().map(|instance| instance.weight).collect();
            let instance = &instances[runtime::weighted_index(&weights, rng)];
            let rotation = runtime::compose_rotation(instance.rotation, facts.rotation);
            let child = &model_data::MODELS[instance.model as usize];
            let features = roll_features(child, rng);
            let variation = if child.variation {
                runtime::variation_bytes(rng)
            } else {
                [0; 8]
            };
            // The child piece has no open sides of its own; its rotation is the
            // full one, so rotated_* conditions read through it.
            let child_facts = runtime::PieceFacts {
                sides: [false; 4],
                rotation,
                stage: facts.stage,
            };
            let multipart = roll_multipart_at(child, child_facts, rng, depth + 1);
            out.push(MultipartPick {
                name: entry.name,
                model: instance.model,
                offset: runtime::multipart_offset(
                    model,
                    child,
                    instance.offset,
                    facts.rotation,
                    rotation,
                ),
                rotation,
                features,
                multipart,
                variation,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::SplitMix;
    use std::collections::BTreeSet;

    fn stack(seed: u64, layers: usize) -> Vec<Layout> {
        generate_stack(&mut SplitMix::new(seed), layers)
    }

    /// Layer 0 of a five-layer stack, the shape the game generates.
    fn layout(seed: u64) -> Layout {
        stack(seed, 5).remove(0)
    }

    fn shift(pos: [i32; 2], dir: Dir, amount: i32) -> [i32; 2] {
        let step = dir.step();
        [pos[0] + step[0] * amount, pos[1] + step[1] * amount]
    }

    #[test]
    fn the_layout_places_more_than_one_piece_and_both_kinds() {
        let l = layout(20261105);
        assert!(
            l.pieces.len() > 1,
            "one piece is not a dungeon: {}",
            l.pieces.len()
        );
        assert!(
            l.pieces.iter().any(|p| p.kind == Kind::Node),
            "{:?}",
            l.pieces
        );
        assert!(
            l.pieces.iter().any(|p| p.kind == Kind::Room),
            "{:?}",
            l.pieces
        );
        assert!(
            l.pieces.iter().any(|p| p.kind == Kind::Corridor),
            "no corridor connects the pieces: {:?}",
            l.pieces
        );
    }

    #[test]
    fn room_and_node_counts_stay_within_the_jar_settings() {
        let s = layering(0);
        for seed in 0..24 {
            let l = layout(seed);
            assert!(
                (l.rooms as i32) <= s.max_rooms,
                "seed {seed}: {} rooms over the jar max {}",
                l.rooms,
                s.max_rooms
            );
            assert!(
                (l.nodes as i32) <= s.max_nodes,
                "seed {seed}: {} nodes over the jar max {}",
                l.nodes,
                s.max_nodes
            );
            assert_eq!(
                l.pieces.iter().filter(|p| p.kind == Kind::Room).count(),
                l.rooms as usize,
                "the room counter and the placed rooms disagree"
            );
            assert_eq!(
                l.pieces.iter().filter(|p| p.kind == Kind::Node).count(),
                l.nodes as usize,
                "the node counter and the placed nodes disagree"
            );
        }
    }

    #[test]
    fn the_same_seed_places_the_same_layout_and_another_seed_differs() {
        assert_eq!(layout(7), layout(7), "the walk is not deterministic");
        assert_ne!(layout(7), layout(8), "two seeds gave one layout");
    }

    #[test]
    fn every_piece_sits_on_one_unique_grid_cell() {
        let l = layout(11);
        let mut seen = BTreeSet::new();
        for p in &l.pieces {
            // The entrance is not a grid tile: it sits above layer 0's start.
            if p.kind == Kind::Entrance {
                assert_eq!(p.pos, l.start, "the entrance is above the start");
                continue;
            }
            assert!(
                p.pos[0] >= 0 && p.pos[0] < GRID as i32 && p.pos[1] >= 0 && p.pos[1] < GRID as i32,
                "piece {:?} outside the {GRID}x{GRID} grid",
                p.pos
            );
            assert!(seen.insert(p.pos), "two pieces share {:?}", p.pos);
        }
    }

    #[test]
    fn the_start_holds_the_bottom_stairs_and_the_walk_ends_at_the_top_stairs() {
        let l = layout(3);
        assert!(
            l.pieces
                .iter()
                .any(|p| p.kind == Kind::Stairs && p.pos == l.start),
            "no stairs at the start {:?}",
            l.start
        );
        let end = l.end.expect("the walk placed no top stairs");
        assert!(
            l.pieces
                .iter()
                .any(|p| p.kind == Kind::Stairs && p.pos == end),
            "the end {:?} has no stairs piece",
            end
        );
    }

    #[test]
    fn every_corridor_joins_two_opposite_sides_and_its_neighbours_are_occupied() {
        let l = layout(5);
        for p in l.pieces.iter().filter(|p| p.kind == Kind::Corridor) {
            let sides: Vec<usize> = (0..4).filter(|&i| p.sides[i]).collect();
            assert!(
                sides.len() >= 2,
                "corridor {:?} has {sides:?}: a corridor joins its neighbours",
                p.pos
            );
            if sides.len() == 2 {
                assert_eq!(
                    (sides[0] + 2) % 4,
                    sides[1],
                    "a two-sided corridor {:?} is not straight",
                    p.pos
                );
            }
            for side in sides {
                let next = shift(p.pos, Dir::ALL[side], 1);
                assert!(
                    l.is_occupied(next),
                    "corridor {:?} opens {side} into empty {next:?}",
                    p.pos
                );
            }
        }
    }

    #[test]
    fn a_starter_room_sits_beside_the_start() {
        let l = layout(20261105);
        let starter = l
            .pieces
            .iter()
            .find(|p| p.kind == Kind::SideRoom)
            .expect("no starter room");
        let distance = (starter.pos[0] - l.start[0]).abs() + (starter.pos[1] - l.start[1]).abs();
        assert!(
            (2..=4).contains(&distance),
            "starter room {:?} is {distance} tiles from the start {:?}",
            starter.pos,
            l.start
        );
    }

    #[test]
    fn the_summary_counts_every_kind() {
        let l = layout(1);
        let lines = summary(&l, 65);
        assert!(
            lines[0].starts_with("layout: layer 0, pieces: "),
            "{}",
            lines[0]
        );
        for kind in ["nodes", "rooms", "corridors", "stairs", "side rooms"] {
            assert!(lines[0].contains(kind), "{} lacks {kind}", lines[0]);
        }
        assert!(
            lines[1].starts_with(&format!("grid: {GRID}x{GRID}, start 8 8")),
            "{}",
            lines[1]
        );
        assert!(Kind::from_name("node") == Some(Kind::Node));
        assert!(Kind::from_name("not a piece").is_none());
    }

    #[test]
    fn the_jar_type_carries_five_layers_each_with_its_own_settings() {
        assert_eq!(crate::layers::MAX_LAYERS, 5);
        assert_eq!(crate::layers::LAYERS.len(), 5);
        assert_eq!(crate::layers::LAYERS[1].min_rooms, 4);
        assert_eq!(crate::layers::LAYERS[2].max_nodes, 12);
        assert_eq!(crate::layers::LAYERS[4].min_distance, 2);
        assert_eq!(layering(1), crate::layers::LAYERS[1]);
        assert_eq!(
            layering(9),
            crate::layers::LAYERS[4],
            "the stage clamps at the last layer"
        );
    }

    #[test]
    fn layer_count_is_the_jar_rule_and_never_zero() {
        assert_eq!(
            layer_count(129),
            5,
            "the campaign height clamps at max_layers"
        );
        assert_eq!(layer_count(45), 5);
        assert_eq!(layer_count(44), 4);
        assert_eq!(layer_count(9), 1);
        assert_eq!(
            layer_count(8),
            1,
            "the jar would have no layer here; the port keeps one"
        );
    }

    #[test]
    fn the_stack_stacks_every_layer_and_joins_them_by_stairs() {
        let layers = stack(20261105, 5);
        assert_eq!(layers.len(), 5, "one layer per jar layer");
        for (i, l) in layers.iter().enumerate() {
            assert_eq!(l.layer, i as i32);
            assert!(l.pieces.len() > 1, "layer {i} placed {}", l.pieces.len());
        }
        for i in 1..5 {
            assert_eq!(
                layers[i].start,
                layers[i - 1]
                    .end
                    .expect("the layer above placed no top stairs"),
                "layer {i} does not start at the layer above's stairs"
            );
        }
        for l in &layers[..4] {
            assert_eq!(l.count(Kind::Stairs), 2, "bottom at start + top at end");
        }
        assert!(layers[4].end.is_none(), "the last layer has nothing below");
        assert_eq!(layers[4].count(Kind::Stairs), 1, "only its bottom stairs");
    }

    #[test]
    fn the_stairs_pieces_carry_the_jar_stair_type() {
        let layers = stack(3, 5);
        let top = layers[0]
            .pieces
            .iter()
            .find(|p| p.kind == Kind::Stairs && p.stair_type == 1)
            .expect("no top stairs");
        assert_eq!(Some(top.pos), layers[0].end);
        let bottom = layers[1]
            .pieces
            .iter()
            .find(|p| p.kind == Kind::Stairs && p.stair_type == 0)
            .expect("no bottom stairs");
        assert_eq!(bottom.pos, layers[1].start);
    }

    #[test]
    fn every_layer_uses_its_own_jar_settings() {
        let layers = stack(5, 5);
        for (i, l) in layers.iter().enumerate() {
            let set = layering(i as i32);
            assert!(
                (l.rooms as i32) <= set.max_rooms,
                "layer {i}: {} rooms over the jar max {}",
                l.rooms,
                set.max_rooms
            );
            assert!(
                (l.nodes as i32) <= set.max_nodes,
                "layer {i}: {} nodes over the jar max {}",
                l.nodes,
                set.max_nodes
            );
        }
    }

    #[test]
    fn every_piece_carries_its_layers_stage() {
        let layers = stack(9, 5);
        for (i, l) in layers.iter().enumerate() {
            for p in &l.pieces {
                assert_eq!(p.stage, i as i32, "piece {:?} in layer {i}", p.pos);
            }
        }
    }

    #[test]
    fn the_summary_names_each_layer_and_its_world_y() {
        let layers = stack(1, 2);
        let lines = summary(&layers[1], 56);
        assert!(
            lines[0].starts_with("layout: layer 1, pieces: "),
            "{}",
            lines[0]
        );
        assert!(lines[0].contains("at y 56"), "{}", lines[0]);
        let top = summary(&layers[0], 65);
        assert!(
            top[0].starts_with("layout: layer 0, pieces: "),
            "{}",
            top[0]
        );
    }

    #[test]
    fn every_selector_piece_carries_a_model_from_its_own_pool() {
        let layers = stack(20261105, 5);
        for l in &layers {
            for p in &l.pieces {
                match p.kind {
                    Kind::Stairs => assert!(p.model.is_none(), "stairs draw no pool model"),
                    Kind::NodeConnector => {
                        let entries =
                            selector::Pool::NodeConnectors.entries(selector::pools(l.layer));
                        assert!(
                            entries.iter().any(|e| Some(e.model) == p.model),
                            "layer {} {:?}: {:?} not in node_connectors",
                            l.layer,
                            p.pos,
                            p.model
                        );
                    }
                    Kind::SideRoom if p.starter => {
                        assert_eq!(p.model, Some(model_data::STARTER_ROOM));
                    }
                    Kind::Room | Kind::SideRoom | Kind::Node | Kind::Corridor => {
                        let pool = match p.kind {
                            Kind::Room | Kind::SideRoom => selector::Pool::Rooms,
                            Kind::Node => selector::node_pool(p.sides),
                            _ => selector::corridor_pool(p.sides),
                        };
                        let entries = pool.entries(selector::pools(l.layer));
                        assert!(
                            entries.iter().any(|e| Some(e.model) == p.model),
                            "layer {} {:?}: {:?} not in {}",
                            l.layer,
                            p.pos,
                            p.model,
                            pool.name()
                        );
                    }
                    Kind::Entrance => {
                        let key = model_data::MODELS
                            [p.model.expect("the entrance has a model") as usize]
                            .key;
                        assert!(
                            key.starts_with("dungeoncrawl:entrance/"),
                            "layer {}: entrance model {key} is not an entrance",
                            l.layer
                        );
                    }
                }
                if p.kind == Kind::NodeConnector {
                    assert!(p.model.is_some(), "a node connector carries a model");
                }
            }
        }
    }

    #[test]
    fn the_model_selector_draws_more_than_one_model_per_pool() {
        let mut rooms = std::collections::BTreeSet::new();
        for seed in 0..8 {
            // Layer 0 only: one pool, so one entry per draw would collapse it.
            let l = stack(seed, 5).remove(0);
            for p in &l.pieces {
                if p.kind == Kind::Room {
                    rooms.insert(p.model.expect("a room has a model"));
                }
            }
        }
        assert!(rooms.len() > 1, "every room drew the same model: {rooms:?}");
    }

    #[test]
    fn the_model_choice_is_deterministic_for_one_seed() {
        let a = stack(7, 5);
        let b = stack(7, 5);
        assert_eq!(a, b, "the model draws are not deterministic");
        let c = stack(8, 5);
        assert_ne!(a, c, "two seeds selected the same models");
    }

    #[test]
    fn the_room_probe_is_beyond_the_connector_box() {
        for seed in 0..8 {
            let l = layout(seed);
            let (piece, local) = l.room_probe().expect("a room with a probe");
            assert_eq!(piece.kind, Kind::Room);
            assert!(
                local[0] >= 5 || local[2] >= 5,
                "seed {seed}: probe {local:?} is inside the 5x5x5 connector box"
            );
            assert!(crate::runtime::role_writes(
                crate::runtime::theme(piece.theme),
                crate::runtime::secondary(piece.secondary),
                crate::model_data::MODELS[piece.model.unwrap() as usize]
                    .blocks
                    .iter()
                    .find(|b| b.pos == local)
                    .unwrap()
                    .role
            ));
        }
    }

    #[test]
    fn a_nodes_open_sides_become_their_own_connector_pieces_at_the_ring() {
        let layers = stack(20261105, 5);
        let mut connectors = 0;
        for l in &layers {
            for node in l.pieces.iter().filter(|p| p.kind == Kind::Node) {
                for side in 0..4 {
                    if !node.sides[side] {
                        continue;
                    }
                    let step = Dir::ALL[side].step();
                    let want = [node.pos[0] + step[0], node.pos[1] + step[1]];
                    assert!(
                        l.pieces
                            .iter()
                            .any(|p| p.kind == Kind::NodeConnector && p.pos == want),
                        "node {:?} opens {side} with no connector piece at {want:?}",
                        node.pos
                    );
                    connectors += 1;
                }
            }
        }
        assert!(connectors > 0, "the stack has no node connector at all");
        for l in &layers {
            assert_eq!(
                l.count(Kind::NodeConnector),
                connectors_for(l),
                "layer {}: connector pieces and open node sides disagree",
                l.layer
            );
        }
    }

    /// `Orientation.getOppositeRotationFromFacing`: the connector's quarter
    /// turns must be the jar's rotation ordinal, so the rotated model's length
    /// axis agrees with `adjustPositionAndBounds`' box.
    #[test]
    fn connector_turns_are_the_jars_rotation_ordinal() {
        assert_eq!(
            (0..4).map(connector_rotation).collect::<Vec<_>>(),
            vec![1, 2, 3, 0]
        );
    }

    #[test]
    fn the_models_features_and_multipart_are_rolled_into_the_pieces() {
        let layers = stack(20261105, 5);
        let with_features = layers
            .iter()
            .flat_map(|l| &l.pieces)
            .filter(|p| {
                p.model
                    .map(|i| !model_data::MODELS[i as usize].features.is_empty())
                    .unwrap_or(false)
            })
            .count();
        assert!(with_features > 0, "no piece selected a model with features");
        for l in &layers {
            for p in &l.pieces {
                let Some(model) = p.model.map(|i| &model_data::MODELS[i as usize]) else {
                    continue;
                };
                if !model.features.is_empty() {
                    assert!(
                        !p.features.is_empty(),
                        "{} carries features but the piece rolled none",
                        model.key
                    );
                }
                for feature in model.features {
                    for (index, step) in feature.steps.iter().enumerate() {
                        let got = p
                            .features
                            .iter()
                            .filter(|f| f.follow as usize == index && f.kind == step.kind)
                            .count();
                        assert!(
                            got <= feature.positions.len(),
                            "{}: {got} picks over {} positions",
                            model.key,
                            feature.positions.len()
                        );
                    }
                }
                if !model.multipart.is_empty() && has_unconditional_multipart(model) {
                    assert!(
                        !p.multipart.is_empty(),
                        "{} has unconditional multipart entries but the piece rolled none",
                        model.key
                    );
                }
            }
        }
        assert_eq!(
            stack(20261105, 5),
            layers,
            "the rolls are not deterministic"
        );
        assert_ne!(stack(20261106, 5), layers, "two seeds gave one layout");
    }

    #[test]
    fn a_corridor_multipart_pick_is_positioned_relative_to_its_parent() {
        let l = layout(20261105);
        let corridor = l
            .pieces
            .iter()
            .find(|p| p.kind == Kind::Corridor && !p.multipart.is_empty())
            .expect("no corridor rolled a multipart model");
        let parent = &model_data::MODELS[corridor.model.unwrap() as usize];
        for pick in &corridor.multipart {
            let child = &model_data::MODELS[pick.model as usize];
            assert!(!child.blocks.is_empty(), "{} has no blocks", child.key);
            // The jar's offset formula is bounded by the parent's own footprint.
            assert!(
                pick.offset[0].abs() <= parent.width as i32 + parent.length as i32,
                "{:?} is far outside the parent {}",
                pick.offset,
                parent.key
            );
        }
    }

    /// Open node sides across a layer, for the connector-piece count.
    fn connectors_for(l: &Layout) -> usize {
        l.pieces
            .iter()
            .filter(|p| p.kind == Kind::Node)
            .map(|p| p.sides.iter().filter(|open| **open).count())
            .sum()
    }

    /// Whether a model has any multipart entry with no conditions.
    fn has_unconditional_multipart(model: &model_data::Model) -> bool {
        model.multipart.iter().any(|m| m.conditions.is_empty())
    }

    #[test]
    fn multipart_children_roll_their_own_features_and_multipart() {
        let mut probed = 0;
        for seed in 0..8 {
            let layers = stack(seed, 5);
            for l in &layers {
                for p in &l.pieces {
                    for pick in &p.multipart {
                        let child = &model_data::MODELS[pick.model as usize];
                        if !child.features.is_empty() {
                            probed += 1;
                            assert!(
                                !pick.features.is_empty(),
                                "{} carries features but its multipart pick rolled none",
                                child.key
                            );
                            for feature in child.features {
                                for step in feature.steps {
                                    let got = pick
                                        .features
                                        .iter()
                                        .filter(|f| f.kind == step.kind)
                                        .count();
                                    assert!(got <= feature.positions.len());
                                }
                            }
                        }
                        if has_unconditional_multipart(child) {
                            assert!(
                                !pick.multipart.is_empty(),
                                "{} has unconditional multipart entries but the pick rolled none",
                                child.key
                            );
                        }
                    }
                }
            }
        }
        assert!(probed > 0, "no placed multipart child carried a feature");
    }

    #[test]
    fn variation_is_rolled_only_for_models_that_enable_it() {
        let mut enabled = 0;
        for seed in 0..8 {
            let layers = stack(seed, 5);
            for l in &layers {
                for p in &l.pieces {
                    let Some(model) = p.model.map(|i| &model_data::MODELS[i as usize]) else {
                        continue;
                    };
                    if model.variation {
                        enabled += 1;
                    } else {
                        assert_eq!(
                            p.variation, [0; 8],
                            "{} does not enable variation but bytes were drawn",
                            model.key
                        );
                    }
                }
            }
        }
        assert!(enabled > 0, "no variation model was ever selected");
    }

    /// The `/dungeoncrawl theme` override is the top pair (layers 0-1); the
    /// lower layers still come from the jar's catacombs and hell pools.
    #[test]
    fn a_forced_theme_pair_replaces_the_top_layers_only() {
        let desert =
            crate::runtime::theme_index("dungeoncrawl:vanilla/desert/default").expect("carried");
        let birch = crate::runtime::secondary_index("dungeoncrawl:vanilla/birch").expect("carried");
        let upper: Vec<u16> = crate::theme_data::UPPER_CATACOMBS_PRIMARY
            .iter()
            .map(|w| w.key)
            .collect();
        let catacombs: Vec<u16> = crate::theme_data::CATACOMBS_PRIMARY
            .iter()
            .map(|w| w.key)
            .collect();
        let hell: Vec<u16> = crate::theme_data::HELL_PRIMARY
            .iter()
            .map(|w| w.key)
            .collect();
        for seed in 0..8 {
            let layers = generate_stack_with(&mut SplitMix::new(seed), 5, Some((desert, birch)));
            assert_eq!(layers.len(), 5);
            for (layer, planned) in layers.iter().enumerate().take(2) {
                assert_eq!(
                    (planned.theme, planned.secondary),
                    (desert, birch),
                    "seed {seed}: layer {layer} did not take the forced pair"
                );
            }
            assert!(
                upper.contains(&layers[2].theme),
                "seed {seed}: layer 2 is not upper catacombs"
            );
            assert!(
                catacombs.contains(&layers[3].theme),
                "seed {seed}: layer 3 is not catacombs"
            );
            assert!(
                hell.contains(&layers[4].theme),
                "seed {seed}: layer 4 is not hell"
            );
        }
    }

    /// `DungeonBuilder.build` adds one `DungeonEntrance` at the start tile,
    /// nine blocks above layer 0, carrying a model from the entrance pool.
    #[test]
    fn the_entrance_sits_nine_blocks_above_layer_0_with_a_pool_model() {
        let layers = stack(20261105, 5);
        let entrance = layers[0]
            .pieces
            .iter()
            .find(|p| p.kind == Kind::Entrance)
            .expect("layer 0 has no entrance piece");
        assert_eq!(
            entrance.pos, layers[0].start,
            "the entrance sits on the start tile"
        );
        assert_eq!(entrance.stage, 0, "the jar sets the entrance's stage to 0");
        assert_eq!(
            (entrance.theme, entrance.secondary),
            (layers[0].theme, layers[0].secondary),
            "the entrance wears the top theme pair"
        );
        assert!(
            entrance.model.is_some(),
            "the entrance carries a model from the jar's entrance pool"
        );
        assert_eq!(
            entrance.model_label(),
            "entrance",
            "the readout names the entrance"
        );
        assert!(
            layers[1..].iter().all(|l| l.count(Kind::Entrance) == 0),
            "only layer 0 carries an entrance"
        );
    }
    #[test]
    fn a_corridor_places_the_jars_side_room() {
        let layouts = stack(20261105, 5);
        let mut found = 0;
        for layer in &layouts {
            for room in layer
                .pieces
                .iter()
                .filter(|piece| piece.kind == Kind::SideRoom && piece.corridor)
            {
                found += 1;
                let dir = open_side(room.sides, 0);
                let corridor = layer
                    .pieces
                    .iter()
                    .find(|piece| {
                        piece.pos == shift(room.pos, dir, 1) && piece.kind == Kind::Corridor
                    })
                    .expect("the corridor side room is next to its corridor");
                assert!(
                    corridor.sides[dir.opposite().index()],
                    "the corridor did not open the side toward its side room"
                );
            }
        }
        assert!(found > 0, "the 7.5% corridor roll placed no side room");
    }

    #[test]
    fn the_corridor_side_room_pass_is_deterministic_for_one_seed() {
        assert_eq!(stack(7, 3), stack(7, 3));
    }
}
