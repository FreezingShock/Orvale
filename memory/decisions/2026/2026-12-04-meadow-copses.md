# Open meadow gets copses: small clumps of trees, not an even scatter

Status: Decided

**Decided** (4 Dec 2026, follow-up to "Scatter lone trees across open meadow").

**Why:** After #237, open meadow had a base scatter of lone trees and bushes, but the spacing was even. The coordinator
asked for clustered trees in meadow, the way real copses stand.

**What was decided**
- A new noise field `copse` (`salt::COPSE`): `smoothstep(0.64, 0.72, fbm(..., xf*0.055, zf*0.055, 2))`, so the blobs are
  about 15 blocks across and cover a small share of meadow.
- Meadow tree density becomes `0.16 + 0.40 * grove + 0.15 * copse + 0.10 * rim`. Inside a copse the density is high,
  so the 7x7 cells there plant close together, and `tree::small_share` gives full trees, not bushes.
- The grove field and the rim boost are unchanged. Everything is a pure function of (x, z) and the seed.

**Revised after coordinator review** (weight 0.28 to 0.15, tighter threshold): share above 0.5 is 0.440, against
0.427 before copses. Mean density 0.423, against 0.400. Share below 0.25 is 0.269, against 0.324.

**Measured** (seed 7, 4-block grid over +-600 blocks, meadow columns only, on origin/main b1cd794, separate build
directories):
- Mean meadow density 0.400 to 0.461. Share of meadow columns above 0.5: 0.427 to 0.490. Share below 0.25: 0.324 to 0.238.
- The copse field was tried at 0.56 to 0.66 with weight 0.35 (mean 0.48, too dense) and at 0.62 to 0.70 with 0.30
  (mean 0.45, copses too sparse to show). (These were the first pass, with weight 0.28 and threshold 0.58 to 0.66.)

**Trade-off to judge on the PC:** half of meadow columns are now above 0.5 density, which reads as woodland. Much of
that was already true inside the grove field. Copses add to it. If the PC look shows open meadow too closed in, the
first knob is the copse weight (now 0.15), then the copse threshold.

**Alternatives considered**
- Copses from the grove field alone (raise the grove multiplier): the grove field is about 110 blocks, so that makes
  big groves, not small clumps.
