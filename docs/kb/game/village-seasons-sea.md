# Spawn landmark, calendar and seasons, sea props (game content)

## Purpose

The game's content for the world's fixed points: the spawn landmark (the village and its plaza, which the engine gives
flat ground and then fills with blocks the game supplies), the calendar that gives the engine's clock its season names and
day length, the clock's words, the per-biome sky tint, and the seabed props' shapes. Everything here is a pure function of
the seed and an offset, so chunks stay independent.

## Key files and entry points

Spawn landmark (`crates/orvale_core/src/village.rs`, about 1,130 lines):
- Module doc: a stone disc with a cairn and a well, nine buildings of five kinds, a market, three wheat fields, an orchard, a
  pasture with haystacks, a pond, roads out to the fields, lanterns, fences and hedges. Coordinates: `dx` east, `dz` south,
  `dy` up from the plaza ground, where `dy` 0 is the top block of the ground.
- `SPAWN` (a static `Spawn`) is what the game gives the engine through `terrane_core::content::SpawnContent`
  (`WorldPlan::with_spawn`), so the engine never names the village.
- `surface(dx, dz, seed)`: the ground block at an offset (`Option<B>`). `block(dx, dy, dz, seed)`: any block of the village
  at an offset. `spawn_view(ground)`: the first camera position and angles.
- `buttons::layout` is called from here, so the button pad is part of the spawn content.
- Village helper files in the same folder: `placement.rs` (ground plants, see `rendering/props-grass-leaves.md`) and
  `ground.rs` (sprite ids).

Calendar and seasons (`crates/orvale_shell/src/seasons.rs`):
- `NAMES` (Spring, Summer, Autumn, Winter), `COLOURS`, `START_SEASON` = 2 (Autumn), `START_HOUR` = 8.5 (a morning). A new
  world starts in autumn in the morning, so the first sight is the village (decision 2026-12-05).
- `calendar()`: the engine's `Calendar` with this game's day and season lengths. `start()`: the first `WorldTime`.
- `by_name` (a season name to its index), `clock(hour)` (the clock text and period), `period(hour)`, `choice(hour)` with
  `CHOICES` (the time picker's six entries) and `QUICK` (the quick-set buttons). `season_name`, `date`, `reading`,
  `saved_reading` (the clock text written to `time.txt`).

Sky and sea:
- `crates/orvale_core/src/sky_look.rs`: the Orvale look's sky per biome: a tint, the fog and ambient colour, and haze density.
  Kept small so the sky reads as one world.
- `crates/orvale_core/src/sea_props.rs`: seabed rocks and seagrass as fine-voxel props. A fixed pool of forms per kind
  (`FORMS`), built once from `terrane_core::seabed::shape`, each prop picking its form, turn, mirror and size from its own
  seed. Each form is a 24 x 24 x 24 box on the tenth-block grid. Forms are added after the world's sprites, so no plant id
  moves.
- The engine side of the seabed is `crates/terrane_core/src/seabed.rs` (depth, which columns get props).

## Data flow

Chunk build (game hooks) -> `SpawnContent` asks `village::block` for each block in the landmark's footprint; `PlantContent`
asks `placement` for ground plants; `seabed::props` (engine) gives the sea-floor prop positions, and `sea_props` draws them.
Clock: the window calls the engine's `WorldTime::advance`; the game's `seasons::clock` gives the words; `WorldTime::to_text`
saves the time to `saves/seed_<n>/time.txt`.

## Invariants and gotchas

- Village blocks are a pure function of offset and seed. A chunk draws only its own part and never reads a neighbour (module
  doc). The landmark must not read the next chunk.
- Coarse levels sample landmark blocks at cell centres. A plaza ground layer at an odd height can vanish at levels 2 and up.
  Set paving on the column (`terrain::column_with`, via `village::surface`) instead (`docs/pitfalls/worldgen.md`).
- A square cut into a ramp reads as a pit. Use the same circle for the flat area and the paving (`Kind::blend_flat`,
  `terrain::village_top`) (`docs/pitfalls/worldgen.md`).
- The spawn ground is forced to at least `SEA + 6` (`docs/pitfalls/worldgen.md`). The plateau sits on the plan's blend.
- The village will change heavily (Nate, 5 Dec). Do not plan village life yet.
- Digest baselines move when the spawn village moves (decision 2026-12-05, digest baseline buttons). Note it in the PR.
- Season and clock names are game text. Keep them in `seasons.rs`, not in the engine.

## Performance mechanisms and toggles

- The village is a set of small pure functions; cost is per block in the landmark footprint, which the generator limits to
  the chunks near spawn.
- Sea prop forms are built once and shared as library entries; each prop costs an instance, not a new mesh.
- Use `placebench` and `villagesheet` (`crates/orvale_core/src/bin/`) to measure and to picture the village offline.

## How to test

- `cargo test --release -p orvale_core` runs `tests/village.rs` (village layout and blocks) and `tests/village_windows.rs`
  (window tests, by name), plus the seasons and sea prop unit tests in their modules.
- `cargo run --release -p orvale_core --bin digest` after a village change: expect a changed line, and say why in the PR.
- `cargo run --release -p orvale_core --bin villagesheet -- <out>` for a picture; `treesheet` for trees near spawn.
- Look: `spawn`, `plaza`, `stand_plaza`, `village_aerial`, `village_fields`, `village_orchard`, `village_windows`,
  `night_village`, `spawn_relief`, `spawn_relief_west` presets.

## Related decisions

- `memory/decisions/2026/2026-11-30-spawn-pad-coarse-cells.md`: the plaza is a circular flat pad.
- `memory/decisions/2026/2026-12-04-spawn-village-farms.md`, `2026-12-04-village-roofs-plaza.md`
- `memory/decisions/2026/2026-12-04-spawn-ring-relief-on-main.md`
- `memory/decisions/2026/2026-12-05-village-autumn-biome.md`: the village takes the autumn biome for every seed.
- `memory/decisions/2026/2026-12-03-sky-day-night-seasons.md`
- `memory/decisions/2026/2026-12-04-seabed-on-prop-layer.md` (status not set in the file)
- `docs/game/VILLAGE.md`, `docs/game/GAME.md` (game design notes)
