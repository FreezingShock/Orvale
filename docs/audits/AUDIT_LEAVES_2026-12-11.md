# Leaf cost audit: where the 10x is, and where the limit is (11 Dec 2026)

Nathan asked (11 Dec, 21:43 UTC) for leaves to be made 10x faster or the limit proved, and for every perf change that
leaves the pictures unchanged to be made without asking. Cloud box only (4 cores, valgrind, lavapipe); no GPU timing.
Scope: leaves and the world pass. Sky and godrays, loading and seed switches, and the menus have their own threads.

## 1. The finding: cards are most of the quads, and the old budget did not count them

`bench` (terrane_core) counts leaf faces and inner planes but not the cards, because `expand` in terrane_app makes the
cards. `leaf_budget.rs` (`cargo test --release -p terrane_app leaf_budget -- --ignored --nocapture`) runs the real
`expand` over the bench view (seed 7, radius 6, 5 levels, 3,056 chunks, 96 bytes a quad):

| List | Quads | Share of all | MB |
| --- | --- | --- | --- |
| Solid (terrain, water-free) | 921,276 | 19% | 88 |
| Leaf faces (cutout, all levels) | 716,103 | 15% | 69 |
| Leaf cards (finest ring, 4 a leaf cell) | 2,988,848 | 62% | 287 |
| Inner planes (finest ring) | 209,158 | 4% | 20 |
| Total | 4,835,385 | | 464 |

Leaves are 81% of the quads, not 53% (`AUDIT_RENDER_2026-12-11.md` counted fancy quads without the cards). This matches
the cloud pool log (382 of 480 MB in leaves). `expand` takes 3.44 s for the view, 2.63 s of it for cards and inner planes
(holes only: 0.81 s).

## 2. What the GPU draws, and why it is already bounded

- A card is drawn only when its chunk box is within `CARD_RANGE` 49 blocks of the eye (`gpu_cull.wgsl`), and `vs_main`
  collapses a card past 48 blocks and half the cards past 20 to 30. Inner planes: 29 blocks.
- So the cards on screen are the exposed leaf cells within a 49-block ball, times 4, not the 2.99M that are stored.
  Inside that ball the cost is vertex work (6 vertices a card, 16 bytes each) and fragment work (alpha-hole discard).
- The card quads that are stored but cannot be drawn from where the eye is (76% of them at spawn, by the table in section 3) are pure cost in memory, in
  upload, in the CPU time of `push_cards`, and in the pool's paging.

## 3. Change made: lazy cards (`TERRANE_LAZY_CARDS=1`, default off)

`lazy_cards.rs`, `mesh.rs` (`expand` takes `near`), `mesher.rs`, `worker.rs`. A finest chunk is built with cards and inner
planes only while its box is within `ADD` = 88 blocks of the eye (box distance, the same measure as the culler). It is
meshed again (the edit path) when it crosses 88 inward or 112 outward, so a chunk on the line does not flip. 88 is 39
blocks past the 49 the culler needs: the cards are built over a second of walking before they can be drawn.

| Measure (bench view, camera at spawn) | Off | On | Change |
| --- | --- | --- | --- |
| Card + inner planes stored | 3,198,006 quads | 757,719 | 4.2x fewer (23.7% kept) |
| All quads | 4,835,385 | 2,395,098 | 2.0x fewer |
| Quad memory (96 B) | 464 MB | 230 MB | 234 MB less |
| `expand` for the finest ring | | 0.25 s | cards are not built for the rest |

Why not 10x: the finest ring reaches about 190 blocks and the cards need 49 plus a lead. A 10x cut of the cards needs the
lead at about 60 blocks; below about 39 blocks of lead a fast flight would outrun the remesh and cards would pop in late,
which is a look change. 88 was chosen so the pictures stay the same at any speed the game reaches walking and sprinting.

Check that the pictures are the same: headless captures `leaves`, `leaves_close`, `forest_edge`, `forest_edge_wide`
(seed 7, lavapipe), toggle off against on. The card thinning hash in `vs_main` uses the absolute vertex index
(`card = vi / 6`), so any change to the pool layout moves which far cards thin: lazy cards give 1,000 to 9,900 differing
pixels per picture, as `TERRANE_LEAF_INDEXED=1` already does (9,565 on `leaves`). With `CARD_LOD` set to 1e6 for the
test only (shader restored), off against on gives 0 differing pixels in all four. With `ADD` set to 1e6 the toggle on is
bit-identical to off at the default. Unit assertion in `leaf_budget`: for every chunk built without cards, the vertices
up to the card range equal the ones built with cards, byte for byte.

Not verified: any GPU time; a fast-flight run for card pop-in (plan section 7, step 9); the remesh load while walking.

## 4. Limits, with the proof

| Idea | Verdict | Why |
| --- | --- | --- |
| Draw fewer leaf quads on screen | Closed | Cards past 48 and inner planes past 28 are already collapsed in `vs_main` and trimmed in the culler; faces are the cutout's minimum (one per exposed cell face, greedy-merged). Anything fewer changes the look. |
| Cheaper fragment shader (`fs_leaf`) | Closed | The distance discards come before the hash; the hole test needs the hash. `AUDIT_RENDER` finding 6. |
| Smaller vertices | Limit reached for stored geometry | 16 bytes (3 floats + 4 bytes) is the pool layout of every list. The indexed path (`TERRANE_LEAF_INDEXED`) already takes 6 to 4 vertices. A packed 8-byte vertex would need a second pipeline and a second pool layout for 1.5x. |
| Generate cards on the GPU (one instance per leaf cell face, the vertex shader derives the 4 cards from the cell hash) | The real bound, not built | A card is a pure function of (cell, k): `unit_hash` of the cell's world coordinates. 8 bytes per cell face replace 4 cards x 4 to 6 vertices x 16 bytes (256 to 384 bytes): 32x to 48x less card memory and upload, and no `push_cards` on the CPU. It needs a second leaf pipeline, a culler that writes instance draws, and a WGSL port of `unit_hash` that must match the CPU bit for bit. Not done: it cannot be checked here against a GPU, and it moves card work to the vertex shader every frame. Needs the PC. |
| Move the drawn cards to an on-demand pool | Equivalent to lazy cards | Done as lazy cards. |
| Frame time 10x | Cannot be proved or disproved on this box | No GPU. Frame cost is vertex and fragment work inside 49 blocks; stored quads outside it cost no draw time, so memory and CPU shrink by the numbers above and the frame time is expected to move little. The PC run decides. |

## 5. Pitfall found

The card thinning (`CARD_LOD`, `vs_main`) hashes the vertex index, which includes the draw's first vertex, so a card's
thinning depends on where the pool put the chunk. Pictures are not reproducible across pool layouts. The fix would
hash the card's cell instead (a look change, so Nathan's call).

## 6. PC checks

Section 7 of `VERIFY_PLAN_2026-12-11.md`, step 9: lazy cards on against off on `forest_edge` and a fast flight over
forest (`stream_fast_flight`), with `TERRANE_MEM_LOG`.
