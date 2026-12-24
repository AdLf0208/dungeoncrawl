//! `dungeoncrawl` — Dungeon Crawl for Horizon, slice 1: the registered structure
//! type and one carried model placed through the jar's default theme.
//!
//! The pure rule lives in [`runtime`] with no `mod_api` types, so `cargo test`
//! proves every number; [`support`] is the thin game glue. The tables in
//! [`tables`] are generated from the cached jar by `tools/gen_tables.py`.
pub mod definitions;
pub mod layers;
pub mod layout;
pub mod loot_tables;
pub mod model_data;
pub mod monsters;
pub mod runtime;
pub mod selector;
pub mod tables;
pub mod theme_data;

use mod_api::{
    self, EntityJoinLevelEvent, Flow, Hooks, LootFunctionEvent, RegisterCommandsEvent, Registrar,
    RegistrationContext, RunModCommandEvent, ServerHost,
};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, cx: &RegistrationContext) {
        support::register(r, cx);
    }

    /// Declare `/dungeoncrawl status` in the server's command tree.
    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        support::declare_commands(event.commands);
    }

    /// Answer `/dungeoncrawl …` and take it.
    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        support::run_command(host, event)
    }

    /// The jar's six custom loot functions on a chest-table roll.
    fn loot_function(&self, event: &mut LootFunctionEvent<'_>) {
        support::loot_function(event)
    }

    /// The jar's monster equipment and potion effects, once the marked mob
    /// a dungeoncrawl spawner made joins the level.
    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        support::entity_join_level(host, event)
    }
}

pub mod support;
