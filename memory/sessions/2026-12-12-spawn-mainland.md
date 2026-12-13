# Session: spawn off sea islets (11-12 Dec 2026)

## Made
- `plan::spawn_site` and the spawn landmark / trail ordering use it. `spawn_view` takes the plaza centre.
- Route search checks quarter points; smoothed trails that touch the sea keep their raw path.
- Terrain passes plaza-relative offsets to spawn ground. Village apron inner band solid. Desert ground is Sand.
- Tests: `spawn_site.rs` (mainland test), `spawn_biome` samples round the plaza, `village_fit` centred on plaza,
  village test world-grid alignment (LOD thread's patch, approved by coordinator).
- `villagesheet` centres on the plaza and tolerates ids past `COLORS`.

## Verified
- `cargo test --release -p terrane_core` and `-p orvale_core` green on the rebased branch (Linux).
- Game builds (`orvale_game --no-default-features`) on the rebased branch.
- Crops: /mnt/project-files/spawn-mainland/ (before = origin/main, after = branch), seeds 7 and 2.
- Spawn search: 0.6 ms on origin seeds, 14-42 ms on moved seeds; `WorldPlan::new` 84-180 ms (not caching the search).

## Not verified
- Not seen running in the game or on a GPU. Windows and Mac builds: CI only.
- Snapping the paving edge to the 2x2 grid was tried and reverted (broke roses and gates). Not done.
- Spawn moved on 5 of 7 test seeds; no playthrough at the new spawns.

## Next
- Desert ground look: check the crops on a GPU run.
- Cache `spawn_site` if the 14-42 ms matters at load.
- Rebase again before merge if main moves.
