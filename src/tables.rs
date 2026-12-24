// Generated from the cached jar by tools/gen_tables.py — do not edit by hand.
// Jar SHA-256 853cd59208f17c25188a419b48d1a9fed3acebf676bb1ddd026fa4e7fb56dad4.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Air,
    Solid,
    SolidStairs,
    SolidSlab,
    Generic,
    GenericOrFencing,
    Slab,
    SolidPillar,
    SolidFloor,
    Fencing,
    Floor,
    Fluid,
    LooseGround,
    Stairs,
    Wall,
    Pillar,
    MaterialStairs,
    Trapdoor,
    Door,
    Fence,
    FenceGate,
    MaterialSlab,
    MaterialButton,
    MaterialPressurePlate,
    Material,
    Chest,
    Skull,
    Carpet,
    Other,
    GenericSecondary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelBlock {
    pub pos: [i32; 3],
    pub role: Role,
}

/// The carried `default/node/connector` model: 125 positions in a 5x5x5 box.
pub const CONNECTOR: &[ModelBlock] = &[
    ModelBlock {
        pos: [0, 0, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 1, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 2, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 3, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 0, 0],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [1, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 4],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [1, 1, 0],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [1, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 4],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [1, 2, 0],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [1, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 4],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [1, 3, 0],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [1, 3, 1],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [1, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 3],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [1, 3, 4],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [1, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 0, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 1, 0],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 0],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 0],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [2, 3, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 4],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [2, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 0, 0],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [3, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 4],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [3, 1, 0],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [3, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 4],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [3, 2, 0],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [3, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 4],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [3, 3, 0],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [3, 3, 1],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [3, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 3],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [3, 3, 4],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [3, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 0, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 3, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 4, 4],
        role: Role::Generic,
    },
];

/// The carried `default/corridor/corridor` model: 9x5x7, the 9-axis
/// bridging one grid cell to the next.
pub const CORRIDOR: &[ModelBlock] = &[
    ModelBlock {
        pos: [0, 0, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [0, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 1, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [0, 2, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [0, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 2, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [0, 3, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [0, 3, 2],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [0, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [0, 3, 4],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [0, 3, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [0, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 0, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 1],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [1, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 5],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [1, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 0, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 1, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [2, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [2, 2, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [2, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [2, 3, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [2, 3, 2],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [2, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 4],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [2, 3, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [2, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 0, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 1, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [6, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [6, 2, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [6, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [6, 3, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [6, 3, 2],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [6, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 4],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [6, 3, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [6, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 4, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 0, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [7, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [7, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [7, 0, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 1],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [7, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 5],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [7, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 0, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [8, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [8, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [8, 0, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [8, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [8, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [8, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [8, 1, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [8, 2, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [8, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [8, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [8, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [8, 2, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [8, 3, 1],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [8, 3, 2],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [8, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [8, 3, 4],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [8, 3, 5],
        role: Role::Pillar,
    },
    ModelBlock {
        pos: [8, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 5],
        role: Role::Generic,
    },
];

/// The carried `default/stairs_bottom` model: 9x9x9, the jar's descending staircase.
pub const STAIRS_BOTTOM: &[ModelBlock] = &[
    ModelBlock {
        pos: [0, 0, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [0, 0, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [0, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [0, 0, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [0, 1, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 6, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 6, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 6, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 6, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 6, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 6, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 6, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 7, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 7, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 7, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 7, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 7, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 7, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 7, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 8, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [0, 8, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [0, 8, 3],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [0, 8, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [0, 8, 5],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [0, 8, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [0, 8, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 0, 0],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 0, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 0, 8],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 1, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 2, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 3, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 4, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 4, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 5, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 5, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 5, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 5, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 5, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 5, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 5, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 6, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 6, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 6, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 6, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 6, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 6, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 6, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 6, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 6, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 7, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 7, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 7, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 7, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 7, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 7, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 7, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 7, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 7, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 8, 0],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 8, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 8, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 8, 3],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 8, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 8, 5],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 8, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 8, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 8, 8],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 0, 0],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 7],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 8],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 3, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 5, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 5, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 5, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 5, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 5, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 5, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 5, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 6, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 6, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 6, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 6, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 6, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 6, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 6, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 6, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 6, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 7, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 7, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 7, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 7, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 7, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 7, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 7, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 7, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 7, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 8, 0],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 8, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 8, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 8, 3],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 8, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 8, 5],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 8, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 8, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 8, 8],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [3, 0, 0],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 7],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 8],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 3, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 4],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [3, 3, 5],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [3, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 4, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 4, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [3, 4, 4],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [3, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 4, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 5, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 5, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 5, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 5, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 5, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 5, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 5, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 6, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 6, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 6, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 6, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 6, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 6, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 6, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 6, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 6, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 7, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 7, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 7, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 7, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 7, 4],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [3, 7, 5],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [3, 7, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 7, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 7, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 8, 0],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [3, 8, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [3, 8, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [3, 8, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [3, 8, 4],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [3, 8, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 8, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [3, 8, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [3, 8, 8],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 0, 0],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 7],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 8],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [4, 1, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 2, 5],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [4, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 3, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 3, 5],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [4, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 4, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [4, 4, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 5, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 5, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 5, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [4, 5, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 5, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 5, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 5, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 6, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 6, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 6, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 6, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 6, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 6, 5],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [4, 6, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 6, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 6, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 7, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 7, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 7, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 7, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 7, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 7, 5],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [4, 7, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 7, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 7, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 8, 0],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 8, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 8, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 8, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [4, 8, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 8, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 8, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 8, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 8, 8],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [5, 0, 0],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 7],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 8],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 1, 4],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 4],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 2, 5],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 3, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 4, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 5, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 5, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 5, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 5, 4],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 5, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 5, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 5, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 6, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 6, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 6, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 6, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 6, 4],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 6, 5],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 6, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 6, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 6, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 7, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 7, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 7, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 7, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 7, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 7, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 7, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 7, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 7, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 8, 0],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [5, 8, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [5, 8, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [5, 8, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 8, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 8, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 8, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [5, 8, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [5, 8, 8],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 0, 0],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 7],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 8],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 3, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 4, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 5, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 5, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 5, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 5, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 5, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 5, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 5, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 6, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 6, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 6, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 6, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 6, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 6, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 6, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 6, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 6, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 7, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 7, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 7, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 7, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 7, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 7, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 7, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 7, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 7, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 8, 0],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 8, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 8, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 8, 3],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 8, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 8, 5],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 8, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 8, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 8, 8],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 0, 0],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 0, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [7, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [7, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [7, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [7, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [7, 0, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 0, 8],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 1, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 2, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 3, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 4, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 4, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 5, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 5, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 5, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 5, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 5, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 5, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 5, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 6, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 6, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 6, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 6, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 6, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 6, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 6, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 6, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 6, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 7, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 7, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 7, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 7, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 7, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 7, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 7, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 7, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 7, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 8, 0],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 8, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 8, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 8, 3],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 8, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 8, 5],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 8, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 8, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 8, 8],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [8, 0, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [8, 0, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [8, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [8, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [8, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [8, 0, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [8, 0, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [8, 1, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 6, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 6, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 6, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 6, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 6, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 6, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 6, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 7, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 7, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 7, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 7, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 7, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 7, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 7, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 8, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [8, 8, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [8, 8, 3],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [8, 8, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [8, 8, 5],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [8, 8, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [8, 8, 7],
        role: Role::Solid,
    },
];

/// The carried `default/stairs_top` model: 9x7x9, the jar's ascending staircase.
pub const STAIRS_TOP: &[ModelBlock] = &[
    ModelBlock {
        pos: [0, 0, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 0, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [0, 0, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 0, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 1, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 2, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 3, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 4, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [0, 5, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 0, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 0, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 0, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [1, 0, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 0, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 0, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 1, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 1, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 2, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 2, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 3, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 3, 2],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [1, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 3, 6],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [1, 3, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 4, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [1, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [1, 4, 5],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [1, 4, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 4, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 5, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 5, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 5, 3],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 5, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 5, 5],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [1, 5, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [1, 5, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 0, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 0, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [2, 0, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 0, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 3, 1],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [2, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 3, 7],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [2, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 4, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [2, 4, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [2, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 5, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 5, 2],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [2, 5, 3],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [2, 5, 4],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [2, 5, 5],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [2, 5, 6],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [2, 5, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 6, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 6, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [2, 6, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 0, 0],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 0, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 0, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 7],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 0, 8],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [3, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 3, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 4, 1],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [3, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 4, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 4, 7],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [3, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 5, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [3, 5, 2],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [3, 5, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 5, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 5, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [3, 5, 6],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [3, 5, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [3, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 6, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 6, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 6, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 6, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [3, 6, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 0, 0],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [4, 0, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 0, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 7],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 0, 8],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [4, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 3, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 4, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 5, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 5, 2],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [4, 5, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 5, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 5, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [4, 5, 6],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [4, 5, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [4, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 6, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 6, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 6, 4],
        role: Role::Other,
    },
    ModelBlock {
        pos: [4, 6, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [4, 6, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 0, 0],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 1],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 0, 4],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 0, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 7],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 0, 8],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [5, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 3, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 4, 1],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 4, 7],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [5, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 5, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [5, 5, 2],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [5, 5, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 5, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 5, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [5, 5, 6],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [5, 5, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [5, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 6, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 6, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 6, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 6, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [5, 6, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 0, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 0, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 0, 2],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 6],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [6, 0, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 0, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 1, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 2, 1],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 7],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 3, 1],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [6, 3, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 3, 7],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [6, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 4, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 4, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [6, 4, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [6, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 5, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 5, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 5, 2],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [6, 5, 3],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [6, 5, 4],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [6, 5, 5],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [6, 5, 6],
        role: Role::Stairs,
    },
    ModelBlock {
        pos: [6, 5, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 5, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 6, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 6, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [6, 6, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 0, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 0, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 0, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [7, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [7, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [7, 0, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 0, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 0, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 1, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 1, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 1, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 1, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 1, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 2, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 2, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 2, 2],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 6],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 2, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 2, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 3, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 3, 1],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 3, 2],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [7, 3, 3],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 5],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 3, 6],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [7, 3, 7],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 3, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 0],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 2],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 4, 3],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [7, 4, 4],
        role: Role::Air,
    },
    ModelBlock {
        pos: [7, 4, 5],
        role: Role::SolidStairs,
    },
    ModelBlock {
        pos: [7, 4, 6],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 4, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 4, 8],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 5, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 5, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 5, 3],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 5, 4],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 5, 5],
        role: Role::Solid,
    },
    ModelBlock {
        pos: [7, 5, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [7, 5, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 0, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 0, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 0, 3],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [8, 0, 4],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [8, 0, 5],
        role: Role::Floor,
    },
    ModelBlock {
        pos: [8, 0, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 0, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 1, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 2, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 3, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 1],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 6],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 4, 7],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 2],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 3],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 4],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 5],
        role: Role::Generic,
    },
    ModelBlock {
        pos: [8, 5, 6],
        role: Role::Generic,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub block: &'static str,
    pub weight: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Provider {
    pub role: Role,
    pub choices: &'static [Choice],
}

/// The carried `vanilla/default` primary theme (id 0).
pub const DEFAULT_THEME: &[Provider] = &[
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
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecorationKind {
    Vines,
    Floor,
    FloorNextToSolid,
    Scattered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decoration {
    pub kind: DecorationKind,
    pub block: &'static str,
    pub chance_per_mille: u32,
}

/// The carried `vanilla/default` theme's decorations (0).
pub const DEFAULT_DECORATIONS: &[Decoration] = &[];

/// Role counts in the carried model, for the readout.
pub const CONNECTOR_ROLES: &[(&str, usize)] = &[
    ("AIR", 45),
    ("FLOOR", 15),
    ("GENERIC", 43),
    ("MATERIAL_STAIRS", 6),
    ("PILLAR", 16),
];

/// Role counts in the carried corridor model, for the readout.
pub const CORRIDOR_ROLES: &[(&str, usize)] = &[
    ("AIR", 81),
    ("FLOOR", 27),
    ("GENERIC", 51),
    ("MATERIAL_STAIRS", 12),
    ("PILLAR", 24),
];

/// Role counts in the carried bottom stairs model, for the readout.
pub const STAIRS_BOTTOM_ROLES: &[(&str, usize)] = &[
    ("AIR", 292),
    ("FLOOR", 56),
    ("GENERIC", 229),
    ("SOLID", 92),
    ("SOLID_STAIRS", 24),
];

/// Role counts in the carried top stairs model, for the readout.
pub const STAIRS_TOP_ROLES: &[(&str, usize)] = &[
    ("AIR", 170),
    ("FLOOR", 40),
    ("GENERIC", 184),
    ("OTHER", 1),
    ("SOLID", 21),
    ("SOLID_FLOOR", 8),
    ("SOLID_PILLAR", 16),
    ("SOLID_STAIRS", 19),
    ("STAIRS", 16),
];
