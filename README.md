# Dungeon Crawl — Horizon port

A clean-room Rust rewrite of Dungeon Crawl 2.3.17 (`DungeonCrawl-NeoForge-1.21-2.3.17.jar`)
for Horizon at pin `7ec3f5b` + mixins `e59da909` (launcher 0.2.110). The original mod is
GPL-3.0-only; this port ships its complete corresponding source under the same licence.

Version 0.1.9 registers the jar's `dungeoncrawl:dungeon` structure type and generates the
jar's whole dungeon: a 17×17 tile grid walked per layer, five layers nine blocks apart and
joined by stairs, one structure piece per tile, with the starter and secret rooms. Every
piece places its own per-role model drawn from the layer's `ModelSelector` pools (44
models, 225 weighted pool entries: rooms, full/fork/straight/turn/dead-end nodes,
corridors, corridor linkers and node connectors), with a chest carrying the layer's stage
table and a spawner whose mob comes from the jar's stage tables. The jar's whole theming
system is carried (21 primary and 16 secondary themes, the biome mappings and the
lower-layer pools): layers 0-1 use the top theme pool, layer 2 the upper catacombs, 3 the
catacombs and 4+ hell, the secondary-theme block types are real, and `DungeonDecoration`
places the vines a theme declares.

The models' extras are placed too: their NBT block state properties (rotated with the
piece), their baked features (every kind the jar's data declares: chest, spawner,
ceiling spawner, spawner grave, empty grave, sewer hole, crops; tnt chest and stairs are
implemented rules but no jar model declares them), their multipart overrides with the
children's own features, multiparts and variation, and the node connector as its own
piece. `follow_up` feature chains are honoured and a piece's variation bytes pick carpet
colours.

Earlier slices carried: the jar's six custom loot functions on the `loot_function` v2
hook (`random_item`, `enchanted_book`, `material_blocks`, `random_potion`, `shield`,
`suspicious_stew`), all eleven chest tables and the loot-level map, and the five stages
of monster/armour/weapon/potion tables applied to the mobs a dungeoncrawl spawner marks
(`dungeoncrawl_stage_<n>`). The engine's `/place structure` command drives placement;
`/dungeoncrawl status` reports the registered type, the pools, per-piece models, chest
and spawner positions, the layer stack, each layer's theme pair and the biome mapping
of the player's biome. Applying the biome mapping to the placed theme is
`blocked(no-biome-name-at-generation)` (the structure context reads an opaque biome
identity); the wither-skeleton loot override is also recorded in `notes.md` and is not
claimed.

Build and check:

```sh
cargo test --offline
cargo horizon-mod build
cargo horizon-mod check dungeoncrawl.hmod
```

The slice pipeline is GitHub-hosted by default (`ports/tools/gh-slice.sh` on
`test/github-actions-dungeoncrawl`); this mod has no author repo yet, so the hosted
route records `Tier G skipped (no-repo)` and the in-game leg runs locally against a
launcher native build of the pin.
