# Engine and game boundary

Moved here from `CLAUDE.md` (7 Dec 2026) so every thread's start reads less. The rule is still in
`CLAUDE.md`: engine code stays generic.

## Which crate and which doc

| | Terrane (engine) | Orvale (game) |
| --- | --- | --- |
| Code | `crates/terrane_core` (world, no deps), `crates/terrane_app` (window, renderer, frame loop, capture), `crates/terrane_ui` (egui layer), `crates/terrane_props` (instanced props) | `crates/orvale_core` (game rules and data: village, palette, breaking, placement, Hearthbook data, sound, game modes), `crates/orvale_shell` (version, settings file, update history, Orvale look tokens; all the launcher uses), `crates/orvale_game` (the game binary and its menus, HUD and character code), `crates/orvale_launcher` (the launcher) |
| Docs | `docs/engine/` | `docs/game/`, `brand/` |
| Knows about | Blocks, chunks, meshes, LOD, saves, rendering | Landmarks as story, journal, HUD, menus, Orvale look, critters' behaviour |
| Rule | Never imports game code or game names | Uses the engine through its public API only |

Engine code stays generic: no Orvale names, UI text or story in `terrane_*` crates.

**Known breaks of the rule.** `crates/terrane_core/tests/boundaries.rs` lists every engine file that still names the game
in `KNOWN_BREAKS`. The guard runs in `core-tests`. The list may only shrink: a new engine file that names the game fails
CI, and a listed file that stops naming it must come off the list. The count changes with every move, so read the list,
not a number in a doc. The move plan is `memory/decisions/2026/2026-12-04-engine-game-split.md` (stages S0 to S5). Do not add
a break. Make the file generic instead, or put the code in the game crate.
