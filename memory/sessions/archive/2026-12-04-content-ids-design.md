# Content ids: survey and design (S0)

## Made
- `memory/decisions/2026/2026-12-04-content-ids.md`: the design. Canonical ids `namespace:name` (game = `orvale`), bare keys
  as aliases, u8 block ids kept as table indices, saves hold names (a per-file palette for region edits), caches are
  rebuilt and saves are migrated, a frozen legacy block list guards the order, and reference checks in tests.
  Stages S1 to S6 with the files each one touches, checked against the open PRs on 4 Dec.

## Verified (how)
- Survey by reading and grep at `origin/main` b26cd65 (no build, no code change in this PR):
  - Block ids: `orvale/src/blocks.rs` `DEFS` (66 entries, `FIRST_NEW_ID` 42), `terrane_core/src/registry.rs`.
  - Raw block bytes in saves: `terrane_core/src/edit.rs` `Overrides::encode` (3 bytes per entry), `region.rs` `TRN2`.
  - Gencache version: `terrane_core/src/gencache.rs` `generator_version` hashes `SOURCES` and `spawn_source` only, not
    `orvale/src/blocks.rs`. Confirmed in `terrane_app/src/worker.rs` (`GenCache::open_default` gets only the spawn source).
  - Player save keys are strings: `orvale/src/save/codec.rs` header, `MIGRATIONS` empty, `VERSION` 1.
  - Open PRs and the files they touch: #295, #290, #284, #254, #277, #274 (`gh api .../pulls/<n>/files`).

## Not verified
- Nothing compiled or run for this PR; it is a design file. Digests and bench are for the code stages.
- The 66-name legacy list is not yet written into code (S2 writes it and a test checks it against `DEFS`).
- Not checked: whether any other saved file (`docs/game/SAVES.md`, the launcher's world list) stores block numbers.
  S4 checks that first.

## Next
- S1 (`terrane_core::ids`), then S2 (guards), S3 (gencache version), S4 (`TRN3` region files). Each is its own PR from a
  fresh `origin/main`, merged before the next starts. S4 needs a bench run on the PC or this box, with the core count
  written down.
- The player's F3 overlay and the speed, stability and audit work in the same request are other threads' work.
