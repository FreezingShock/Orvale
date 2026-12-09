# Session: compressed rendered-tile cache for the map (9 Dec 2026)

## Made
- `terrane_app/src/map/render_cache.rs`: each drawn tile (256 px RGBA) written to `<world>/render/r<lod>_<x>_<z>.tile`,
  LZ4-compressed (`lz4_flex` 0.14.2, pure Rust, latest on crates.io 9 Dec 2026). Header: magic, look key, then the block.
- Map thread: a tile is looked up in pending writes, then on disk, before it is drawn. Drawn tiles are compressed into
  `pending` and written at the next save, after the cell store (never ahead of it). Changed tiles (and their
  neighbours at every level) lose their file at the next save.
- Toggle: `TERRANE_MAP_RENDER_CACHE=0` turns the cache off. The key changes with the look, so a look change redraws.
- terrane_core is unchanged and still dependency-free.

## Verified (and how)
- Unit tests (`cargo test --release -p terrane_app render_cache`): round trip, look mismatch ignored, damaged file ignored.
- Synthetic bench (`... render_cache -- --ignored --nocapture`, cloud box, 144 tiles): draw 3.22 ms per tile, load 0.17 ms per
  tile, 49.7 KB per tile packed (5.2x smaller than RGBA). Real art may pack differently: not measured on real art.

## Not verified
- Not run in the game and not on a real explored save. Reopen time on a real world is unmeasured (PC job pending).
- Crash-consistency order (stale delete, store save, then pending writes) is by reading, not by a kill test.
- Cache size on disk for a whole explored world is unmeasured (estimate: about 50 KB per tile x tile count).

## Next
- PC: cold open vs reopen with TERRANE_MAP_RENDER_CACHE=0 and the default, on a saved world with explored ground.
- Rebase on main once #742 merges.

## Later the same day: audit and stress (see docs/audits/AUDIT_MAP_2026-12-09.md)
- Stress test `map::stress` (ignored) runs the real map thread on a saved store: zoom sweep, pan sweep, reopen.
- Fixed: map-thread panic when cache eviction dropped the tile just drawn (keep + limit grows with shown tiles).
- Fixed: coarse prefetch livelock on main (#742) with the cache off: prefetch now builds each requested tile's children
  bottom-up in one round. Reopen with the cache: 12 to 48 ms per level.
- Not fixed: coarse levels still draw every underlying tile on a cold zoom out (needs stored summaries, next PR).
