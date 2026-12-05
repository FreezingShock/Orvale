# Content catalogue, stage A: one list of named content, with ids and lookup

## Made
- `crates/orvale/src/catalog.rs` (new): `Kind` (block, material, gear, stat, prefix, action, sprite), `Entry` (kind,
  name, `id()` = `orvale:<name>`), `all()` (built once), `find(text)`, `describe(text)`, `SHARED` (declared cross-kind
  names), `clashes()` (the check). Reads the existing tables; no table changed.
- `crates/orvale/src/lib.rs`: `pub mod catalog;`.
- Decision: `memory/decisions/2026-12-05-content-catalog.md`.

## Verified (how)
- Linux, 4 cores (not the PC): `cargo test --release -p orvale` passes, including 6 new catalogue tests: no clashes, every
  kind has entries, bare and canonical lookup, the namespace is checked, `describe`, every recipe name and ingredient is
  in the catalogue.
- The first run of the clash test found one real repeat: `wheat` is a block and a sprite. Declared in `SHARED` with the
  reason (`ground.rs` maps the wheat block to the wheat sprite).
- `cargo clippy --release -p orvale --all-targets`: no warning in `catalog.rs`. `cargo fmt` clean.
- Digests unchanged: seed 7 `35402dc914b209fc`, seed 2026 `344c664462579be9`, seed 1 `b8f13eca0153ca6a`.

## Not verified
- Not run in the game. The catalogue is read-only: no save, render or gameplay path changed.
- Building the sprite list in `all()` costs one `sprites::all()` on first use (once per process). Not timed.

## Stage B (same branch, after stage A merges)
- Sounds have names (`Sound::name`, 32 names, `sound::names()`). Sprites split into `prop` and `critter` by template kind.
- Tests: sound names are unique and cover every sound (9 + 9 + 7 + 7). The catalogue test still finds no clashes.
- Verified: `cargo test --release -p orvale` passes; clippy clean on both files; digests unchanged.

## Next
- Stage C: the literal rename of table keys to `orvale:*`, once the open PRs that own those files merge (a save version step
  with it).
- Skills and attributes: last (#285 owns the skill files).
