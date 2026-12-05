# 2026-12-04: repo docs and memory brought up to main

Thread: "Update repo docs and knowledge". Docs only: no code, no tests changed. Branch `claude/project-thread-tbi88b`,
based on `origin/main` at bf47ca0 (after #163 and #166).

## Made
- `CLAUDE.md`: PC checkout is `C:\dev\Orvale` (was `C:\dev\Terrane`), MacBook path, `docs/REFERENCE.md` in the read list,
  the crate table (crates/orvale is game code, terrane_ui and terrane_props are listed), the two known breaks of the
  engine/game rule, and "open ready, auto-merge in the same step".
- `docs/WORKFLOW.md`: fetch and branch from `origin/main`; open PRs ready, not draft; REST route for cloud sessions;
  GPU-only bugs need the PC; PC checkout rule with worktrees; machines table.
- `PITFALLS.md`: new entries on timings needing the machine, digest checks for bit-identical speed work, plants from
  seed and column, engine importing the game, draft PRs stalling, GraphQL refusal, checking PR state, the PC checkout,
  GPU-only bugs, headless looks, glass with nothing placed, capture poses moving the world, mode reset per pose,
  title camera.
- `README.md`: crate table (terrane_ui, terrane_props, orvale), controls (break, place, build keys, M, rebinding),
  link to `docs/REFERENCE.md`.
- `docs/REFERENCE.md` (new): every `TERRANE_*` variable on main with the code that reads it, the capture script format,
  the built-in presets grouped by scene, the bench binaries, the test and build commands.
- `docs/engine/*` (six files) and `docs/game/*` (nine files): brought to main. Roadmap status, prop layer, glass pass,
  underwater shafts, smooth lighting, frame log, mesh threads, batch loading, tree-cache shards, bit-identical speedups.
- `memory/HANDOFF.md`, `memory/PROJECT_MEMORY.md`, `memory/PROJECT_INSTRUCTIONS.md`, `memory/README.md`: were stale
  (30 Nov state, `C:\dev\Terrane`, 8 biomes). HANDOFF is now a 4 Dec summary pointing at the newest sessions and
  decisions. `memory/archive/DECISIONS.md` and `memory/archive/SESSION_LOG.md` were not touched.
- `memory/decisions/2026/2026-12-04-ready-prs-auto-merge.md`, `memory/decisions/2026/2026-12-04-pc-checkout-on-main.md`.

## Verified
- Each claim was checked against the source by grep at 7a5296f, and the PR states were checked through the REST API.
  `#163` merged as 76bf45d after the first draft, so the capture-hold text was corrected to say it is on main.
- No model names and no `C:\dev\Terrane` left in the edited docs (grep).
- Docs-only change: no build or test was run for this PR. CI skips the two app jobs for docs-only PRs.

## Not verified
- PC numbers: the 16-thread cap, the 22-thread parbench, the tree-cache shard effect, and the plants' look on the GPU.
- Per-face crack stages, whether breaking removes plants, plant culling, and the grass cover percentages (taken from
  session notes, not re-measured).

## Found in code, not changed here (docs-only thread)
- `crates/orvale/src/lib.rs` says the crate has no dependencies. Its `Cargo.toml` depends on `terrane_core`.
- `crates/orvale_launcher` "How to play" still says "Left click: Dig".
- `crates/terrane_core/src/village.rs` comment puts the spawn camera south-west; the values put it north-west.
- A `mesh.rs` comment gives leaf occlusion as "about 45% more quads"; the decision memo says +10%.
- `TERRANE_CULL_STATS` appears in old notes but not in code. Left out of `docs/REFERENCE.md`.
- Reduced motion exists only as a comment.
- `terrane_app` depends on `orvale` (67 uses in 25 files), and `terrane_core/src/village.rs` is Orvale content.

## Next
- Fix the code items above in a small PR of their own (they touch menu and lib code that other threads own).
- The PC runs the plant presets and `parbench 7 1,2,4,6,8,12,16,22`, then the cap and the look get settled.
