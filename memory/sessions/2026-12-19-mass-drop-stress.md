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

## Not verified
- GPU time, VRAM, real frame pacing (needs PC run). Bag-full overflow stays in memory until space opens.

## Next
- Optional: spatial hash for merge_drops (O(n^2) at 256, 0.1 ms measured, not a hot spot); GPU-instanced drops if DRAW_CAP is raised.
