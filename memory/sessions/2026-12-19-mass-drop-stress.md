# Mass item drops while farming (19 Dec 2026)

## Made
- `hud::drop_stress` tests (terrane_app): a player farming 20-60 breaks/s, 30-120 items a break, 20 s; and a full bag.
- Fix: `DROP_CAP` (256) used to delete the oldest drop. Now it goes to `Hud::overflow` (coalesced by material), flushed into
  the sack/bag every 0.25 s in `pick_up`, and kept in saves (`saved_drops`).

## Verified (how)
- Before: ~45% of items vanished (9,596 of 17,600 at 20/s x 40). After: spawned = bag + ground + overflow in every run.
- Cloud box (4 cores, lavapipe-free unit test, CPU only): worst frame step 0.02 ms, pick_up 0.36 ms, draw_drops 1.07 ms;
  peak 256 drops, ~19k verts+boxes (DRAW_CAP 96 bounds it); pickup fx at most 4 entries a frame.
- `cargo test --release -p terrane_app hud::` 134 pass.

## Second part: hundreds of drops drawn (Nate's ask)
- `TERRANE_DROP_LOD` (default on, `0` = old cap): up to 640 drops drawn, nearest 72 keep full/near detail, the rest draw as one
  glowing box (`Detail::Speck`). `DROP_CAP` 256 -> 1024. `merge_drops` groups by item (no O(n^2) over all drops).
- Far stand-ins go through `Frame::boxes_inst` (instanced under `TERRANE_GPU_PARTICLES=1`, same vertices otherwise).
- Bench `hundreds_of_distinct_drops_draw_cheaply` (900 distinct drops, cloud CPU): old cap 96 drawn: 2.83 ms, 698k verts, 21.8 MB;
  new 640 drawn: 2.23 ms, 549k verts, 17.2 MB. A detailed drop is ~7.6k verts (model + clear + two rim shells x3 copies).
- Not done: true per-model GPU instancing of the detailed drops (needs a new pipeline and a real GPU to check; outline/glint
  belongs to the unify-outline thread).

## Not verified
- GPU time, VRAM, real frame pacing (needs PC run). Bag-full overflow stays in memory until space opens.

## Next
- Optional: spatial hash for merge_drops (O(n^2) at 256, 0.1 ms measured, not a hot spot); GPU-instanced drops if DRAW_CAP is raised.
