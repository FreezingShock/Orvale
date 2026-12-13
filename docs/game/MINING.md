# Mining, the Lode and the second world: recommendation

Status: **PARKED (Nate, 12 Dec 2026, answer 2c: park mining for now).** Nothing is built and nothing starts until Nate unparks it. The three calls below are kept for when it is picked up.

Earlier status: proposed, waiting on Nate for the three calls at the end. Nothing is built. Updated 10 Dec 2026 after Nate's
follow-up (surface plus one big mining area; a portal into a mining dimension; regrowing ore; automation). Order of work:
`docs/game/PRIORITIES.md`. Underground is step 4, after the stable gate and creatures. Lore is the draft in `LORE.md`
(not yet approved). Lore changes go to the "Write the Veil and ore lore" thread, not into `LORE.md` from here.

## Answer

Build the surface as the place for building, decorating and automation. Put mining in a second, **bounded** world: the
Lode, reached through a portal the player places as a cairn. The Lode is one per world, its ore regrows, and it is the
only place where you grind. The surface stays endless, as the fixed points require.

Phased, so each step can be stopped without wasting the last:

1. One Lode pocket, entered by a placed portal. Hand mining only. Regrowing ore on a timer.
2. Carry ore home. Storage and a "Lode chest" on the surface pull from the Lode stock.
3. Three automation blocks (harvester, carrier, refinery). Only then the factory layer.

Anything past step 1 waits until Nate has played step 1.

## Where things stand

- No caves, no ore placement, no second world. Ore blocks are block art only (`crates/orvale_core/src/block_art.rs`).
- Terrain is endless and deterministic from the seed (`crates/terrane_core/src/terrain.rs`). A second world means a second
  chunk store, streaming pool and save region. That is the main engine cost.
- Landmarks exist once, and the spawn plaza sits at the origin (fixed points).
- The lore pillar "Lift, never dig out" is a draft. Nate's new direction (portal, dimension, regrowing ore) moves away
  from it. The fix is to keep the pillar but make the portal the lift: you lift the Veil at a thin place to reach the Lode.

## The portal: a Keeper's cairn (my hypothesis)

The lore already has a cairn as "the first stack of stones that marks a thin place" (`LORE.md`, the Premise pillars).
So the portal is a **thin-place cairn**: a placeable item from the Pack, built from stone, lit by a Fold.

- Deploy it on any open ground. The player may place one Lode cairn per Keeper, so the portal is an item, not a
  landmark. The Lode itself still exists once per world. (My recommendation; Nate's call, below.)
- Walking into it loads the Lode as a separate world. Walking back leaves the portal in place.
- Its look reads from afar: a slow sunset glow in the stone, no particles beyond one, so it is cheap.

## The Lode (the mining dimension)

- **Bounded, not endless.** A fixed box, for example 4 by 4 chunks of 64 blocks, generated from the seed. A bounded world
  keeps memory and streaming small. It is an instance, not an endless second surface.
- **Its own look.** Stone palette, a different sky and fog (the Veil is gone, so the sky is a plain dark sunset), and
  palette-only block art, as the fixed points require. No new art type.
- **Ore by Fold ring.** Common ore near the entrance, rarer ore further in, deterministic from the seed.
- **Regrowing ore (Dwarven Mines idea, my take).** Mined ore is gone for a set time, then returns. Ore comes back on a
  timer, not at random, so the player can plan a route. Store only the mined cells and their return time, in the Lode's
  save region, with a cap on entries. This is the one new save data the Lode needs.
- **Why it fits the Veil.** The Lode is the Veil's sleeping body. It "breathes" back the ore you took, so mining is
  restoration, not theft. That is a line for the lore thread, not a rule for the code.

## The map shape: fixed hole or centre?

Options: (a) a hole at the centre of every map, (b) a hole at a fixed ring-2 site chosen by the seed, (c) a hole at the
spawn plaza.

**Recommend (b).** The centre is the spawn plaza, so a hole there breaks "spawn in a landmark plaza at the origin". A
seed-chosen site keeps each world different and keeps "landmarks exist once". The forest-with-a-hole look you describe
can be the Lode site's surface: a clearing of forest around the cairn, placed by the same seed rule.

Nate's worry about maps that are too big to settle: the surface is endless by the fixed points, so it can't be capped
without changing that rule. What you can do without that change is to make the settle-able area the Veil rings (the
distance tiers in `docs/plans/skill-areas.md`), so the player's home sits inside the first rings and everything further is
a trip. I'd not change the endless rule now.

## Automation and factories (scope warning)

Harvesters, teleport paths and factories that refine ore into parts are a second game: item flow, machine state, saves and
UI for each. That is months of solo work, and it competes with the stable gate and creatures. So:

- Step 2 is a single storage and one carrier. Enough to test whether moving ore home feels good.
- Step 3 is three machines. Each one ships behind a toggle and is benched (`PRIORITIES.md` rule).
- Factories after that, if the loop holds. Tell Nate before starting this.

## Cost and order

- The Lode is a second world, so it needs its own streaming and memory budget. Bench load time (cold, 1.8 s today) and
  the portal transition before and after. A transition target should be set by Nate.
- It starts only after the stable gate passes on the PC and creatures are in (`PRIORITIES.md` steps 2 and 3).
- A GPU run is needed for the Lode's lighting, since headless capture misses GPU-only bugs.

## Hypotheses to test (my ideas, around Nate's)

- The Lode's ore could be the **Seven Folds' ore**, one tier per Fold, so mining deeper in the Lode is lifting Folds. This
  links the rarity system to the world, not just to a loot table. Send to the lore thread.
- Each Fold could have a **Warden**, a patron, as Nate suggested ("a god for each rarity"). Send to the lore thread too.
- Cairns as a unifying mechanic: the Lode portal, Vigil seats and waystones are all cairns. One placeable type, three uses.

## Decisions for Nate

1. **Mining world:** the bounded Lode entered by a placed cairn (recommended), or the earlier in-world Deepdelve only.
2. **Hole placement:** a seed-chosen site in ring 2 (recommended), or the centre.
3. **Portal limit:** one Lode cairn per Keeper (recommended), or free placement.

## Weak spots, said plainly

- Nothing is prototyped or measured. The second-world cost is a reasoned estimate, not a bench.
- "Endless surface" and "settle somewhere small" pull against each other. I've picked endless, and the tiers do the rest.
- Factories are the biggest scope risk. I'd cut them until step 1 is proven fun.
- The regrow timer is untested design: too fast removes the grind, too slow makes it feel dead.

## Not verified

- No PC or Mac run. No frame or load numbers for a second world or the portal transition.
- The Warden and Fold-ore ideas are not in `LORE.md` and need the lore thread's review.
