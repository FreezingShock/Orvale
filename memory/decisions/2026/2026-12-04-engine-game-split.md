# Split the engine from the game, in staged PRs

Status: Decided

**Planned** (4 Dec 2026). Stage 0 is decided and in place; stages 1 to 5 follow in order.

**Why:** CLAUDE.md says Terrane never imports game code or game names, and Orvale uses the engine only through its
public API. Today `terrane_app` depends on `orvale` (about 69 uses in 28 files), and `terrane_core` holds the spawn
village and the other landmark shapes. Every new menu or hub feature makes the split harder, and parallel threads
already edit the same UI files.

**Target layout**

- `terrane_core`: world, chunks, generation mechanism, meshing, LOD, saves. No dependencies, no game names. The
  landmark mechanism stays; landmark content leaves.
- `terrane_ui`, `terrane_props`: already clean. Keep them that way.
- `terrane_app`: window, renderer, frame loop, capture. It becomes a library with a `Game` trait that the game
  implements (menus, Hearthbook, HUD, key bindings, game modes, plant rules). No `orvale` dependency.
- `crates/orvale_game` (new): the game's binary. It depends on `terrane_app`, `terrane_ui` and `orvale`, implements
  `Game`, and holds the menu, hub, switcher, character and chat-key code that moves out of `terrane_app`.
- `orvale`: rules, data, look tokens, hub data, sprites, settings, and now the village and landmark content.

**Stages**

- **S0 (decided, this PR):** `crates/terrane_core/tests/boundaries.rs` is a text guard in `core-tests`. No engine
  file may name the game unless it is in `KNOWN_BREAKS`, and a listed file that is fixed must be removed from it.
  It checks files, not counts, so threads adding lines to a shared file do not collide on the list.
- **S1: landmark content out of `terrane_core`.** Move `village.rs` and the landmark shapes in `gen.rs` into `orvale`.
  The engine gets a content table through `WorldPlan` (passed in, not a global), so generation stays a pure function of
  seed and position. `gencache::SOURCES` hashes the content's version instead of `village.rs`. Check world digests
  (seeds 7, 2026, 1) before and after: they must match. Waits for PRs #55 (touches `village.rs`), #52, #88 and #76
  (touch `terrain.rs`, `plan.rs`, `gen.rs`).
- **S2: the app seam.** `terrane_app` becomes a library with the `Game` trait. Then the menus, Hearthbook, switcher,
  character and chat-key code move to `orvale_game`, in about three PRs (menus, hub, app input and character). Waits for
  PRs #165 and #167 (menus), #118 and #140 (app and menus). Check which binary name `scripts/update_and_run.bat` and the
  launcher run before renaming anything.
- **S3: plant rules.** `mesher.rs` takes its plant decisions from the game through the trait, not `orvale::placement`.
- **S4: remove the dependency.** Drop `orvale` from `terrane_app/Cargo.toml`, then delete each entry from
  `KNOWN_BREAKS`. The guard then holds the line.
- **S5: size and responsibility.** After the moves, split the oversized files by responsibility, not before:
  `terrane_app/src/menu/hub.rs` (1579 lines), `orvale_launcher/src/main.rs` (1563), `orvale/src/sprites.rs` (1346),
  `terrane_core/src/player.rs` (1456), `orvale/src/hub/mod.rs` (1267).

**Rules for every stage:** each stage is green and behaves the same (same world digests, same capture presets). Each PR
is a ready PR with squash auto-merge on at once. Before a move touches a file with an open PR, sequence it with the
coordinator instead of racing.

**Applies to:** every thread that touches engine or game code.

## Guard updates after S0 (4 Dec 2026)

Three engine files landed on main alongside S0 and named the game, so main's `core-tests` went red. They are listed
in `KNOWN_BREAKS` until S2 moves them to the game crate:

- `terrane_app/src/app/sky.rs` (#140, calendar and tint tables; S2 folds it into the game's Calendar injection)
- `terrane_app/src/menu/versions.rs` (#167, title Versions panel)
- `terrane_app/src/menu/hub_storage.rs` (#179, Hearthbook Storage hook). #184 rewrites it to drop the name; when #184
  merges, remove this line from `KNOWN_BREAKS` in the same change, or the guard fails the "no longer names the game"
  check.

## More game-named engine files (4 Dec 2026, after #118)

#118 (hotbar, Pack and craft) landed `terrane_app/src/hud/{craft,mod,model,pack}.rs`, which import `orvale`. They are
listed in `KNOWN_BREAKS` until S2 moves them to the game crate. `terrane_app/src/app/input.rs` no longer names the game,
so it came off the list.

## S1 done (4 Dec 2026)

The spawn village is in `crates/orvale/src/village.rs`. `terrane_core` gets its content through `SpawnContent`
(`content.rs`) via `WorldPlan::with_spawn` and `World::with_plan`. The engine's own `WorldPlan::new` and `World::new` use an
empty plaza, which is what the engine's tests see. Session log: `memory/sessions/archive/2026-12-04-village-to-orvale.md`.
`hub_storage.rs` came off `KNOWN_BREAKS` (#184 fixed it). `capture.rs` went on, for its start pose, until S2.

## Digest baseline after #191 (cairn steps), 4 Dec 2026

The cairn change (#191, `CAIRN_TIERS`) changes blocks, so the S1 baseline moved. Checked: with the #191 hunk reverted,
the digests equal the pre-S1 baseline, so #191 is the only block change. #183 (lantern occlusion) changes no blocks.
New baseline (`cargo run --release -p orvale --bin digest`):

- seed 7: `5dc541ee561c63fc`
- seed 2026: `34de49f0c5a1376a`
- seed 1: `4421469debf37ec2`

## S3 done: plant rules come from the game (4 Dec 2026)

`terrane_app/src/mesher.rs` no longer names the game. The plant candidates come from `terrane_core::content::PlantContent`,
which the game implements (`crates/orvale/src/ground.rs`, `orvale::ground::PLANTS`). The engine still checks each candidate
against the chunk's blocks. `worker.rs` passes the plants into `mesher::build`. `mesher.rs` came off `KNOWN_BREAKS`.

## S2 sketch: small moves, one module per PR

Each move needs only a short freeze on its own files. Order: first the files nobody touches, then the ones behind open work.

1. `terrane_app/src/app/sky.rs` (calendar and tint tables) into orvale, injected as a `SkyContent` in the engine.
2. `terrane_app/src/hud/{model,pack,craft}.rs` (pure data and model code) into orvale.
3. `menu/versions.rs` and `menu/gallery.rs` (game text and cards) into `orvale_game`.
4. `menu/hub*.rs`, `menu/pause.rs`, `menu/title.rs`, `menu/options.rs` into `orvale_game`, behind the `Game` trait.
5. `app/character.rs`, `app/switcher.rs`, `app/input.rs`, `app/chat_keys.rs`, `app/notify.rs`, `app/frame.rs`, `app/hand.rs`
   into `orvale_game`.
6. `terrane_app` becomes a library with `Game`, and the `terrane_app` binary moves to `orvale_game`. `scripts/update_and_run.bat`
   and the launcher are checked before the binary is renamed.

## Game seam, first module (4 Dec 2026)

The dwarf's dust and spark effects are game content. They now produce `orvale::character_fx::Spec` values, and the
engine turns them into its own particles. This is the first module of the seam, and the freeze covered only the
character files; player movement was left alone.
