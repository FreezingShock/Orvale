# W04: Cold generation and meshing speed

Wave 1, after #274 and #324 merge. This is the speed work `docs/plans/stability-next.md` (#324) describes. Follow its
steps 1 to 4 and do not repeat its reasoning here.

## Owns
- `crates/terrane_core/src/world.rs`
- `crates/terrane_core/src/mesh.rs`
- `crates/terrane_core/src/terrain.rs` (after #274 lands)

## Steps
1. Run the bench three times, as #324 step 1 says: `cargo run --release -p terrane_core --bin bench -- 7`. Record the spread.
2. Profile on Linux with `perf` (or `cargo flamegraph`). Write the top five self-time functions in `world.rs`, `mesh.rs`
   and `terrain.rs`, with their share.
3. For each hot function, one candidate change, behind a toggle if it is risky. Bench before and after with the same seed.
4. Ship only what gains more than 5 percent. Keep `digest` unchanged for seeds 7, 2026 and 1.
5. Run `parbench` at the default thread counts, and check the faces match (its own check).

## Tests
- `cargo test --release -p terrane_core` (all of it, because generation is shared)
- `cargo test -p terrane_core --test boundaries`

## Bench
`bench 7`, `parbench 7`, and `cachebench` if cache keys change. Write the seed and core count in the session log.

## Capture
None for a speed change that does not change output. If a digest changes, stop: that is a world change and needs Nate.

## Done when
Each candidate has a before and after number in the log. Shipped changes pass the digests.

## Not in scope
The plant stall (W11), overdraw (W12), the leaves code.
