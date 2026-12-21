# Garden animals (21 Dec 2026)

## Made
- `creatures/livestock.rs`: data table of farm kinds (food, produce). `Creatures::feed`, `Event::Laid`, pens (`PenSpec`,
  `set_pens`, `spawn_pens`, `Creature::home`), penned animals wander about the pen's middle.
- `garden_layout/livestock.rs`: `Kind::Paddock` site at (-60, 92) with fence, gate, hay, trough, pool; `PADDOCKS` lists
  who lives in it (3 sheep, 3 hens, 2 pigs); `pens()` hands them to the creatures.
- App: right-click with wheat feeds, eggs drop as items, Garden pens set only in the Garden; `pens*` capture views run live.

## Verified
- `cargo test --release -p orvale_core --lib` (1458) and `-p terrane_core` pass, including 2 new pen/feed tests and the
  Garden audits with the new site. Headless capture (`pens_a`, `pens_c`, /mnt/project-files/garden-animals/) shows the
  paddock stocked with sheep, hens and a pig inside the fence.

## Not verified
- Feeding by hand and egg drops in play (no live input run); no GPU run; animals leaving through the gate (the gate is
  shut; they cannot open it, but the fence height vs hare/deer was not tested).
- The Garden site plan (PR 1789) puts an animals box at (-62, 72); there was no free level ground inside it for a
  paddock (water bank west, barn blend), so the paddock sits just south of the box. Rebase on 1789 and check.

## Next
- Cows and goats (new `Kind`, model, milk/bucket); pig produce; a second paddock; a Hearthbook line for feeding.
