# Indexed leaf quads on by default (12 Dec 2026)

Decision: `TERRANE_LEAF_INDEXED` now defaults to on; `TERRANE_LEAF_INDEXED=0` restores the six-vertex layout. Look-neutral
memory work, so no sign-off needed (standing rule). The code was merged in stages 1 and 2 (11 Dec); this change flips the default.

## What it does
Leaf quads were stored as two triangles, six 16-byte vertices. Leaves are about three quarters of the pool. Stored as four
vertices and drawn through one shared index buffer, a leaf quad takes 64 bytes instead of 96. The opaque part is untouched.
`Ranges` stay counted in the six-vertex stream, so trim distances and the triangle counter are unchanged.

## Measured (cloud box: 4 cores, lavapipe, seed 7, captures leaves, leaves_close, leaves_30, forest_edge, 1280x720)

| `TERRANE_MEM_LOG`, last line | Off | On | Change |
| --- | --- | --- | --- |
| `pool_gpu_mb` | 568.0 | 416.7 | -151 MB (-27%) |
| `pool_used_mb` | 423.8 | 317.6 | -106 MB (-25%) |
| `pool_leaf_mb` | 318.9 | 212.7 | -106 MB (-33%) |
| `rss_mb` | 1706 | 1538 | -168 MB |
| chunks | 5789 | 5789 | same |

Draw path on: GPU culler (stderr line `indexed leaf quads on: GPU culler draw path`).

## Look check (pixel diff, PIL)
Same binary, same seed, toggle only.

| Picture | Default shader, px differing of 921,600 | Thinning off (`CARD_LOD` 1e6, test only), off vs on | Off vs off, same build (noise floor) |
| --- | --- | --- | --- |
| leaves | 10,550 | 1,228 | 810 |
| leaves_close | 3,075 | 1,841 | 1,140 |
| forest_edge | 4,826 | 772 | 1,656 |
| leaves_30 | 0 | 0 | not run |

Reading: with far-card thinning disabled, off against on differs no more than two runs of the same build do (lavapipe
captures are not repeatable: animated leaves and sky). So the geometry and shading are the same. With the shipped shader a
few thousand pixels differ more, from one cause: `vs_main` hashes the card number from `vertex_index`, which depends on
where the chunk sits in the pool and on the layout (`vi / 6` against `vi / 4`). The same far cards are thinned in share,
but a different subset. That subset already changes with pool placement between sessions, so it is not a stable look. A
layout-independent hash needs the card's own id in the vertex or instance data (not done; it would change the default look
of every session once).

## Limits
- Indexed leaf quads are the floor for stored leaf geometry in this vertex format. 4 vertices of 16 bytes is minimal until
  vertices are packed (second pipeline and pool layout, about 1.5x more; see AUDIT_LEAVES_2026-12-11 section 4).
- A leaf part that cannot be written as quads stays six-vertex and is drawn by `draw_plain_leaves`. None seen on seeds
  tried (7).
- Opaque geometry is not compacted (about a fifth of the pool).

## Not verified
- Frame time and load time: lavapipe is software, so its numbers say nothing about the 3060 Ti. Needs the PC bench
  (`Run-Pose leaves_close` off and on, p50 and p99, plus `TERRANE_MEM_LOG` and a cold-load run).
- Real GPU picture check and any Mac run (8 GB MacBook Air is where the saving matters most).
- The plain-leaf fallback path was not exercised.
