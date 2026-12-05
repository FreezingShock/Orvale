# 2026-12-04: prepare the next batch while the last one meshes

Thread: "Use more threads when loading" (coordinator: overlap after the World split, #286).

## Made
- `par::spawn_map` and `par::Pending`: owned items, run on the pool, returned at once. `Pending::wait` returns the results in order. Its job body is owned (`Body::Owned`), so it needs no unsafe; `par_map` keeps the borrowed body (`Body::Borrowed`) and its unsafe as before.
- `mesher::start`: prepares a batch on the world thread (`World::prepare`), takes an owned view (`World::shared_for`), and starts the meshing on the pool. It returns a `Pending`. `mesher::build` is gone.
- `worker.rs`: a batch in flight is sent after the next batch is prepared, so the world thread's serial prepare overlaps the mesh. Commands and the housekeeping (stale drops, rings, sync) wait until the batch in flight has been sent, so a break, a place or a camera move never sees a stale batch, and `Synced` never goes out before the last mesh.

## Verified
- `cargo test --release -p terrane_core`: 238 pass (includes three `spawn_map` tests).
- `cargo test --release -p terrane_app --no-default-features`: 126 pass.
- World digests for seeds 7, 2026 and 1 match a fresh build of origin/main.
- The game built and ran headless under Xvfb with software Vulkan (Mesa lavapipe): `TERRANE_CAPTURE=preset:spawn`, seed 7. The spawn frame rendered (cairn, village, leaves, HUD). Software renderer only.

## Not verified
- The speed effect. Not measured: the 4-core box is the only place this runs, and overlap has nothing to gain there beyond the pool's idle tails. The real measurement is the Mac thread's `parbench` plus a timed game load.
- The PC's GPU. Nobody has seen the overlap run on it. The capture above is lavapipe.

## Next
- Measure load time with `TERRANE_FRAME_LOG` (settled) on the PC and the Mac, with and without the overlap.
- Move `gen.columns` and `put_columns` out of the serial cold store (see 2026-12-04-loading-thread-scaling).
