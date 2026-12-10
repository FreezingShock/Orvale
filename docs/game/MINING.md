# Mining and going underground: recommendation

Status: **proposed, waiting on Nate.** Written 10 Dec 2026. Nothing here is built. Lore is the draft in `LORE.md` (not yet approved).

## Answer

Keep Orvale a surface game built around landmarks, and add a small number of underground places that the player enters on purpose. Do not make it a dig-anywhere mining game.

Concretely: ore lives in exposed stone on the surface, the Deepdelve is the one big underground landmark (unique, one per world), and mining stays a skill-button loop with pick tiers as gates, not a loop of digging.

## Where things stand

- **No caves and no ore generation exist.** A grep for cave, cavern and tunnel in `crates/terrane_core` and `crates/orvale_core` finds nothing. Ore blocks exist only as block art (`crates/orvale_core/src/block_art.rs`: coal, iron, gold, lapis, redspark, diamond, emerald). Nothing places them in the world.
- `docs/plans/skill-areas.md` section 3.3 already plans tiered caves (M1 to M3) and the Deepdelve (M4), built on the generic cavity primitive Z2. Nate asked for caves and the cavern himself (5 Dec). Caves change every seed's digest, so they need a re-baseline step.
- The lore pillar **"Lift, never dig out: progress is the Veil lifting"** (`LORE.md`) runs against a dig-for-ore loop.

## Options

| | A. Surface only | **B. Surface plus landmark underground (recommended)** | C. Full underground |
|---|---|---|---|
| What it is | Ore in exposed stone and cliffs, ravines on the surface, no caves | Ore on the surface; one unique Deepdelve cavern in ring 2; mining gates on pick tier | Caves in every ring, shafts, natural mineshafts, dig-anywhere mining |
| Lore fit | Weak. Nothing is "lifted" underground | Strong. The Deepdelve is the Lode under the Veil, and you lift toward it | Weak. Digging contradicts "lift, never dig out" |
| Skill fit | Mining has little to do | Mining levels unlock the Deepdelve and its ore bands | Mining becomes a second loop beside the buttons |
| Engine cost | Low. Deterministic ore placement by Fold ring | Medium. One cavity (Z2), its mesh, lighting, one shaft | High. Cave meshing and lighting in every chunk, streaming below ground, a 2x face budget per cave chunk, a save digest change everywhere |
| Solo scope | 1 to 2 PRs | 4 to 6 PRs, the Deepdelve is the largest | Months. Not a solo first step |
| Perf risk | None | The Deepdelve's open cavern (mesh count, lighting) | Every chunk, every seed |

Ravines and natural mineshafts are not part of B's first step. Ravines are surface features and cheap, so they can come later as surface landmarks. Mineshafts only appear as set pieces inside the Deepdelve, so they never become a second cave system.

## Why B

1. It matches the lore. The Veil is lifted to reveal ore, so the Deepdelve is a reveal, not a dig.
2. It keeps the seven-skill button loop central, which is what the game is built on today. Mining levels gate what you can reach. The player does not need to dig to progress.
3. It limits the engine cost to one cavity at first. If the Deepdelve feels right and the numbers hold, tiered caves (M1 to M3 in the plan) can follow. If not, nothing else is built.
4. It still gives Nate the cavern, the forge and the castle that he already asked for (5 Dec).

## Phased first step (if Nate picks B)

1. **Ore placement on the surface.** Deterministic from the seed, by Fold depth ring, in exposed stone only. No caves. Bench chunk gen before and after, since load speed is a fixed point.
2. **Deepdelve prototype.** One unique cavity through Z2, in ring 2, smaller than the plan's 180 by 60 by 180 (start near 60 by 30 by 60). One shaft from a landmark. Gate Mining 30. Headless capture `deepdelve_inside`, then a PC GPU check for lighting, since headless misses GPU-only bugs.
3. **Decide on tiered caves** from the prototype's frame cost and how it plays.

## Decisions for Nate

1. **Underground scope:** B (recommended), A, or C.
2. **How mining works:** buttons plus pick-tier gates (recommended), or a pick you swing at ore. Buttons keep the loop you already have.
3. **Deepdelve size for the prototype:** the smaller start (recommended), or the full 180 by 60 by 180 from the plan.

## Weak spots, said plainly

- Nothing is prototyped or measured. The costs above come from reading the code and the plan, not from a bench.
- The Deepdelve's mesh and lighting cost is the biggest unknown. The face budget (2x a plain chunk) is a placeholder in the plan.
- The lore pillar is only a draft. If Nate drops "lift, never dig out", option C becomes easier to justify.

## Not verified

- No PC or Mac run. No frame-time numbers for caves or for the Deepdelve.
- Whether ore placed in exposed stone reads well from the surface. Needs a capture.
