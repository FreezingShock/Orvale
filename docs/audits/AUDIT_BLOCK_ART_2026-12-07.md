# Block art performance audit (7 Dec 2026)

Base: `origin/main` at 8c582b7 (#516). Scope: the block art table, the per-face pattern in the block shader, and the
mesher path that carries block ids and baked light (#505, #510, #511). No look change was made.

Machine: Linux cloud box, 4 cores, **no GPU and no Vulkan driver** (only the loader is installed, so wgpu cannot
open an adapter here). Every GPU number below is therefore **not measured**. Nothing here is a frame time.

## What was measured

| Item | Result | Source |
| --- | --- | --- |
| `block_art::art(id)` lookup, 400k calls, release, 4 cores | 1.7 ms per 400k, about 4 ns per call | temporary test, removed after the run |
| `block_art::table()` (builds the 4 KiB GPU table once at start) | 1.5 us | same |
| GPU table size | 256 entries x 16 bytes = 4 KiB uniform | `terrane_app/src/block_art.rs` |
| CPU cost of the art toggle (`TERRANE_BLOCK_ART=0`) | zero by construction: it only clears bit 24 of the air entry (`words()`); the mesher, the vertex count and the vertex size (16 bytes) do not change | code read |

Expected cost of a lookup at runtime: a few calls per frame (the held block, a HUD icon). That is nanoseconds per frame.
A memoised table would save that and nothing measurable, so it was **not landed**.

## Where the art cost is (GPU, unmeasured)

The art runs in `fs_main` through `surface()` and `pattern()` in `terrane_app/src/shader.wgsl`, once per fragment of a
block face. Ranked by what I expect to cost most, from the code:

1. **`cells()` (Voronoi, 9 neighbours x 2 to 3 hashes each).** Used by the rounded and loose patterns. Heaviest
   per-texel work in the shader. Only runs on pixels where a texel is at least about a pixel on screen
   (`fade > 0`).
2. **`pattern()` on every near fragment.** Every visible texel is recomputed per pixel. A 16-texel block face at
   1080p near the camera covers many pixels per texel, so this repeats the same texel's work many times. It is
   inherent to the per-pixel design; the fix is a different design, not a toggle.
3. **`rock()`, `soil()`, `turf()`:** each 2 to 4 hashes plus a `lean()`; cheap next to `cells()`.
4. **`pattern_mean()`, `normals` array, `art_rgb` unpacking:** a few ALU ops; negligible.

The fade band (`smoothstep(0.55, 1.4, px)`) already skips the pattern on far faces, which is the cheap case.

Not a cost, checked: the art flag is read from one uniform per fragment (`art_on()`), and `TINT_ART` (biome grass)
does one table read.

## Merge with baked block light (#510, #511)

- With `TERRANE_BLOCK_LIGHT=1` (off by default) the light is multiplied into `in.bake` in the vertex stage, and
  `surface()` uses it for the base and both pattern colours. The per-pixel lantern path in `frame.rs` is disabled when
  it is on, so the light is not applied twice.
- No double-lighting found on read. Not run on a GPU, so the look is unverified.

## Recommendations (not landed)

1. **Mac GPU run, art on vs off** at `village_windows` and `stand_plaza` with the frame log settled
   (`TERRANE_FRAME_LOG_SETTLED`), 3 runs each, and `TERRANE_BLOCK_LIGHT=1` once. That gives the shader cost of the
   patterns. This is the number that decides whether any further work is worth doing.
2. If the patterns cost more than about 1 ms at the capture views, the first candidate is `cells()`: keep the 3x3
   search but skip the two far neighbours when `d1` is already below the cell's radius. That is bit-identical only if
   checked against a dump of the texels, so it needs an exact-match test before it lands.
3. Do not change the pattern look to save cost. Nathan approved the look on 7 Dec.

## Not verified

- Any frame time, GPU time, memory figure, or visual difference from the toggle.
- The bit-identical claim for any future `cells()` change (only a proposal).
