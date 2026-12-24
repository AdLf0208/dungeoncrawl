//! The jar's `ModelSelector`: one weighted model per piece role.
//!
//! `model_data` is generated from the jar (the five layers' nine pools and
//! every model they name), so this module only holds the selection rules: which
//! pool a piece role reads, and the jar's weighted draw. No `mod_api` type
//! appears here; `layout` calls it while the walk is still pure and
//! `support.rs` places the chosen model.

use crate::model_data::{self, LayerPools, Model, Weighted};
use crate::runtime::Rng;

/// The nine `ModelSelector` pools, named as the jar's fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pool {
    Rooms,
    FullNodes,
    ForkNodes,
    StraightNodes,
    TurnNodes,
    DeadEndNodes,
    Corridors,
    CorridorLinkers,
    NodeConnectors,
}

impl Pool {
    /// Every pool, in the jar's field order.
    pub const ALL: [Pool; 9] = [
        Pool::Rooms,
        Pool::FullNodes,
        Pool::ForkNodes,
        Pool::StraightNodes,
        Pool::TurnNodes,
        Pool::DeadEndNodes,
        Pool::Corridors,
        Pool::CorridorLinkers,
        Pool::NodeConnectors,
    ];

    /// The readout name.
    pub fn name(self) -> &'static str {
        match self {
            Pool::Rooms => "rooms",
            Pool::FullNodes => "full_nodes",
            Pool::ForkNodes => "fork_nodes",
            Pool::StraightNodes => "straight_nodes",
            Pool::TurnNodes => "turn_nodes",
            Pool::DeadEndNodes => "dead_end_nodes",
            Pool::Corridors => "corridors",
            Pool::CorridorLinkers => "corridor_linkers",
            Pool::NodeConnectors => "node_connectors",
        }
    }

    /// One layer's entries for this pool.
    pub fn entries(self, pools: &LayerPools) -> &'static [Weighted] {
        match self {
            Pool::Rooms => pools.rooms,
            Pool::FullNodes => pools.full_nodes,
            Pool::ForkNodes => pools.fork_nodes,
            Pool::StraightNodes => pools.straight_nodes,
            Pool::TurnNodes => pools.turn_nodes,
            Pool::DeadEndNodes => pools.dead_end_nodes,
            Pool::Corridors => pools.corridors,
            Pool::CorridorLinkers => pools.corridor_linkers,
            Pool::NodeConnectors => pools.node_connectors,
        }
    }
}

/// One layer's pools, clamped like the jar's stage.
pub fn pools(layer: i32) -> &'static LayerPools {
    &model_data::POOLS[layer.clamp(0, model_data::POOLS.len() as i32 - 1) as usize]
}

/// The node pool from the final open sides (`DungeonNodeRoom.setupModel`).
pub fn node_pool(sides: [bool; 4]) -> Pool {
    let connected = sides.iter().filter(|open| **open).count();
    match connected {
        1 => Pool::DeadEndNodes,
        2 if (sides[0] && sides[2]) || (sides[1] && sides[3]) => Pool::StraightNodes,
        2 => Pool::TurnNodes,
        3 => Pool::ForkNodes,
        _ => Pool::FullNodes,
    }
}

/// The corridor pool: a straight two-sided run bridges cells, anything else is
/// a linker (`DungeonCorridor.setupModel`).
pub fn corridor_pool(sides: [bool; 4]) -> Pool {
    let connected = sides.iter().filter(|open| **open).count();
    let straight = (sides[0] && sides[2]) || (sides[1] && sides[3]);
    if connected == 2 && straight {
        Pool::Corridors
    } else {
        Pool::CorridorLinkers
    }
}

/// One weighted draw, the jar's `WeightedRandom.roll`: a pick in
/// `[0, total)` consumed in entry order.
pub fn draw(entries: &[Weighted], rng: &mut dyn Rng) -> u16 {
    let total: u32 = entries.iter().map(|e| e.weight).sum();
    if total == 0 {
        return entries.first().map(|e| e.model).unwrap_or(0);
    }
    let mut pick = rng.int(total as usize) as u32;
    for entry in entries {
        if pick < entry.weight {
            return entry.model;
        }
        pick -= entry.weight;
    }
    entries.last().map(|e| e.model).unwrap_or(0)
}

/// Draw a model for one pool of one layer.
pub fn choose(pool: Pool, layer: i32, rng: &mut dyn Rng) -> u16 {
    draw(pool.entries(pools(layer)), rng)
}

/// The carried model behind an index.
pub fn model(index: u16) -> &'static Model {
    &model_data::MODELS[index as usize]
}

/// The index of a model key, for a loaded piece.
pub fn model_index(key: &str) -> Option<u16> {
    model_data::MODELS
        .iter()
        .position(|m| m.key == key)
        .map(|i| i as u16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::SplitMix;

    #[test]
    fn every_layer_has_the_nine_jar_pools_and_every_entry_names_a_model() {
        assert_eq!(model_data::POOLS.len(), 5);
        let mut entries = 0;
        for pools in &model_data::POOLS {
            for pool in Pool::ALL {
                let list = pool.entries(pools);
                assert!(!list.is_empty(), "{} is empty", pool.name());
                for entry in list {
                    assert!(
                        (entry.model as usize) < model_data::MODELS.len(),
                        "{} names model {} of {}",
                        pool.name(),
                        entry.model,
                        model_data::MODELS.len()
                    );
                    assert!(entry.weight > 0, "{} has a zero weight", pool.name());
                    entries += 1;
                }
            }
        }
        assert_eq!(entries, 225, "the jar's five layers hold 225 pool entries");
    }

    #[test]
    fn the_selector_draw_respects_the_weights() {
        // rooms:top is (default/room/spawner_room 1, default/room/spawner_room_2 1).
        let entries = Pool::Rooms.entries(pools(0));
        assert_eq!(entries.len(), 2);
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..64 {
            let mut rng = SplitMix::new(seed);
            let pick = draw(entries, &mut rng);
            assert!(
                entries.iter().any(|e| e.model == pick),
                "drew {pick} outside the pool"
            );
            seen.insert(pick);
        }
        assert_eq!(seen.len(), entries.len(), "a weight was never drawn");
    }

    #[test]
    fn node_pools_follow_the_final_open_sides() {
        assert_eq!(node_pool([true, false, false, false]), Pool::DeadEndNodes);
        assert_eq!(node_pool([true, false, true, false]), Pool::StraightNodes);
        assert_eq!(node_pool([false, true, true, false]), Pool::TurnNodes);
        assert_eq!(node_pool([true, true, true, false]), Pool::ForkNodes);
        assert_eq!(node_pool([true, true, true, true]), Pool::FullNodes);
    }

    #[test]
    fn corridors_split_by_the_jars_straight_test() {
        assert_eq!(corridor_pool([true, false, true, false]), Pool::Corridors);
        assert_eq!(corridor_pool([false, true, false, true]), Pool::Corridors);
        assert_eq!(
            corridor_pool([true, true, false, false]),
            Pool::CorridorLinkers
        );
        assert_eq!(
            corridor_pool([true, true, true, false]),
            Pool::CorridorLinkers
        );
    }

    #[test]
    fn every_pool_entry_round_trips_through_its_key() {
        for (i, model) in model_data::MODELS.iter().enumerate() {
            assert_eq!(model_index(model.key), Some(i as u16));
        }
    }

    #[test]
    fn the_starter_room_is_a_carried_model() {
        let starter = model(model_data::STARTER_ROOM);
        assert_eq!(starter.key, "dungeoncrawl:default/room/starter_room");
        assert!(!starter.blocks.is_empty());
    }
}
