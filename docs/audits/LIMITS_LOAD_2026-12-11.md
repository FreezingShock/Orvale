# Load and seed-switch limits: can it be 10x faster? (11 Dec 2026)

Thread "Make loading and seed switches 10x faster". Answer: **not by changing code while the world stays the same.**
The proof is below. What could get there is a world change, which is Nathan's call.

Machine: 4-core Linux cloud box, main at `02a78e9`, release build. Times swing about 5% run to run; instruction
counts come from `AUDIT_CHUNKS_2026-12-11.md` (callgrind, bench 7, 372.4G Ir). PC numbers are from earlier threads, not
re-measured here.

## What one cold load costs

`bench 7` (3,056 chunks, one thread): generation alone 3.7 to 3.9 s; generation plus meshing as the app runs it
5.2 to 5.4 s. So the whole view is about 5.3 CPU-seconds. Spread over the PC's 24 logical threads that is about 0.22 s
if everything were perfectly parallel. The measured PC cold load is about 1.8 s (10 Dec), so most of it is not column
math: it is startup, upload and the streaming order, and they do not shrink with a faster noise function.

## The Amdahl bound (what removing a whole piece buys)

Shares of bench 7 instructions. Speedup if that piece cost nothing at all: 1 / (1 - share).

| Piece | Share | Speedup if it were free |
| --- | --- | --- |
| `noise::fbm` self (all value noise) | 22.5% | 1.29x |
| `rivernet::nearest` | 7.5% | 1.08x |
| `near_ocean` beach rule | 6.5% | 1.07x |
| `Terrain::shape` inclusive (noise, river, climate) | 40.1% | 1.67x |
| `Generator::columns` inclusive (all column math) | 53.0% | 2.13x |
| Meshing (`mesh_from`) | 27.0% | 1.37x |
| Columns and meshing both free | 80% | 5x |

Even deleting all column generation and all meshing leaves 5x. Ten times needs every part gone. So for the same
world, the ceiling from cutting instructions is well under 2x, and realistic pieces (cache rings, vectorise noise)
are 1.05x to 1.3x each. The two attempts that exist agree: `TERRANE_RING_FROM_CACHE` gave -3.3% Ir and no wall change;
the surface memo gave -8.5% Ir and was 4 to 7% slower on the PC.

## Experiment this thread: cheaper hashing in `noise::value`

The four cell corners share their x and z products, so I hoisted them (4 multiplies saved per sample). Digests stayed
identical (seed 7 `713d3068711b6b1a`, 2026 `95f1ce610c770752`, 1 `f85db4b29f84eb34`). Generation time was 3.69 to 4.02 s
against 3.70 to 3.91 s before: no measurable change, because the compiler had already shared them and the cost is the
float work and the four divisions, which cannot change without changing the noise values. Reverted. Not kept.

## Seed switch

Seed switch is 7 to 15 ms (#960, #962), below one frame. There is nothing left to win there; the visible wait after a
switch is the same streaming as a cold load.

## What would give 10x, and what it costs

1. **Cheaper noise for coarse rings (world change).** Far rings sample 1 column per 2^L blocks, but they still evaluate
   the full 20-octave `shape`. A coarse-ring height from a low-octave approximation would cut most of the column work
   in the outer rings. It changes far terrain slightly, so the digest and the look change. Needs Nathan's yes.
2. **Load order, not cost.** Already built. `lod::load_order` builds every chunk within `NEAR_BLOCKS` (208) first,
   nearest first, then the rest coarse-first; the splash lets go at 90% of `NEAR_TARGET` (14 near chunks,
   `splash.rs`), not at `all_done`. So the player already waits only for the near ring, and the 6 s `all_done` tail is
   background streaming. The number to read on the PC is `near_done` against `all_done` (`TERRANE_LOAD_LOG=1`); no
   `near_done` figure was recorded in the audits, so the PC batch should log it.
3. **The near_ocean beach rule** (world change, 6.5%): already in thread "Win back the world load slowdown".

Recommendation: only (1) is left, and it is a world change. Without it, stop at the bounds above.

## Not verified

No PC run. The 1.8 s cold load and the 24-thread estimate are from 10 Dec notes and arithmetic, not a new measurement.

## Look-identical change shipped (Nathan's rule: no visual change)

`class_rows` in `mesh.rs` no longer zero-fills its 46 KB buffer before writing it (rows are built in a local and
pushed). Quads identical (921,276 total, leaf counts equal), digests equal, terrane_core tests pass. Time is inside the
noise on this box (5.3 to 5.9 s before and after); the expected gain is under 1.8% of Ir (the memset share). Not
measured by callgrind. Option 1 (cheaper far-ring noise) is dropped: it changes the look.
