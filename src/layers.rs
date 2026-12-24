// Generated from the cached jar by tools/gen_layers.py - do not edit by hand.
// Jar SHA-256 853cd59208f17c25188a419b48d1a9fed3acebf676bb1ddd026fa4e7fb56dad4.

/// One dungeon layer's generator settings (`LayerGeneratorSettings.fromJson`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerSettings {
    pub min_rooms: i32,
    pub max_rooms: i32,
    pub min_nodes: i32,
    pub max_nodes: i32,
    pub min_room_depth: i32,
    pub max_room_depth: i32,
    pub min_node_depth: i32,
    pub max_node_depth: i32,
    pub min_stairs_depth: i32,
    pub max_depth: i32,
    pub min_distance: i32,
    pub max_distance: i32,
}

/// `settings.max_layers` of the jar's default dungeon type.
pub const MAX_LAYERS: i32 = 5;

/// The layer type ids the default dungeon type names, layer 0 (top) first.
pub const LAYER_TYPES: [&str; 5] = ["default", "default", "default", "default", "default"];

/// Every layer of `dungeoncrawl:dungeon/types/default.json`, layer 0 (top)
/// first; the jar stacks them nine blocks apart.
pub const LAYERS: [LayerSettings; 5] = [
    LayerSettings {
        min_rooms: 3,
        max_rooms: 5,
        min_nodes: 4,
        max_nodes: 6,
        min_room_depth: 1,
        max_room_depth: 5,
        min_node_depth: 1,
        max_node_depth: 5,
        min_stairs_depth: 2,
        max_depth: 7,
        min_distance: 2,
        max_distance: 4,
    },
    LayerSettings {
        min_rooms: 4,
        max_rooms: 6,
        min_nodes: 5,
        max_nodes: 7,
        min_room_depth: 1,
        max_room_depth: 8,
        min_node_depth: 1,
        max_node_depth: 8,
        min_stairs_depth: 2,
        max_depth: 7,
        min_distance: 2,
        max_distance: 4,
    },
    LayerSettings {
        min_rooms: 4,
        max_rooms: 6,
        min_nodes: 8,
        max_nodes: 12,
        min_room_depth: 1,
        max_room_depth: 8,
        min_node_depth: 1,
        max_node_depth: 8,
        min_stairs_depth: 2,
        max_depth: 8,
        min_distance: 1,
        max_distance: 3,
    },
    LayerSettings {
        min_rooms: 4,
        max_rooms: 6,
        min_nodes: 8,
        max_nodes: 12,
        min_room_depth: 1,
        max_room_depth: 8,
        min_node_depth: 1,
        max_node_depth: 8,
        min_stairs_depth: 2,
        max_depth: 8,
        min_distance: 1,
        max_distance: 3,
    },
    LayerSettings {
        min_rooms: 4,
        max_rooms: 6,
        min_nodes: 8,
        max_nodes: 12,
        min_room_depth: 1,
        max_room_depth: 8,
        min_node_depth: 1,
        max_node_depth: 8,
        min_stairs_depth: 2,
        max_depth: 8,
        min_distance: 2,
        max_distance: 3,
    },
];
