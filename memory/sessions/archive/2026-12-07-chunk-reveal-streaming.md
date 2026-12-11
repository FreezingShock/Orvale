# Session: chunk reveal for streaming and teleports (2026-12-07)

## Made
- Every chunk reveals (front style with a rim glow), not only after a seed switch. The reveal is timed from the
  player (`pool.set_origin` each frame). Captures run with `pool.instant` (no reveal).
- A footprint's reveal start is set once, when it first arrives, and kept for the world's life. Remesh, LOD change and
  unload/reload never replay it. A seed switch clears it (`begin_front`, `begin_assembly`).
- Reveal starts never go back: a new footprint starts no earlier than the last start given out (`last_start`).
- Worker builds nearest-first for every load (no separate near-first flag any more).

## Verified (and how)
- `cargo test -p terrane_app --lib pool` (10 pass) and `--lib ring` (8 pass). Release build of orvale_game passes.
- Headless walk plus two teleports (`say /tp`, cheats on via XDG_CONFIG_HOME settings), seed 7, 1334 chunk inserts:
  0 footprints changed reveal start; reveal starts never decreased in arrival order.

## Not verified
- On a GPU: the look of the rim, the pace, and whether the 3 s spread (SPREAD_SECS over 160 blocks) feels right.
- Frame time cost with reveals on everywhere (bench not rerun).
- Strict rule "hold until every closer chunk is revealed": the gate is arrival order plus nearest-first build, not a
  check of chunks still in flight. A near chunk still in the worker can arrive after a far chunk has revealed.
- `reveals` grows with every footprint in a session (about 16 bytes each). No eviction yet.

## Next
- PC run with the chunk log (`TERRANE_CHUNK_LOG`) and the spike measurement.
- If the gate needs to be strict: the worker reports the pending set so the pool can hold reveals.
