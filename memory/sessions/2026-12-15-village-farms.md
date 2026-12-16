# Village farms (15 Dec 2026)

## Made
- `orvale_core/src/village_farm.rs`: each furrow field is now sown. Rows of wet tilled dirt, two one-block water channels (three rows north and two south of the gate row), a bare path row on the gate's row. Wheat in the first field, barley in the second, wheat north and barley south in the third. Crops start at mixed stages (patches 3 blocks wide plus one stage of jitter), pure function of seed and cell.
- Hook in `village.rs`: `crop_fields` in `state_block` for dy 0 and 1, and the new file in `source()` so the world cache hash changes.
- `village_lanterns` test exempts field ground (tilled, water) from the "state block sits in air" rule.

## Verified
- `cargo test --release -p orvale_core --no-default-features`: 1172 passed, including new tests that every crop cell has water within 4 blocks and that fields are mixed and deterministic.

## Not verified
- Not seen running: no capture, no GPU check. Crop vertex cost of three full fields not benched.
- terrane_core tests not run to the end here (CI runs them).

## Next
- Farmers tending crops: Grower job exists but has no field work. Needs the villager thread.
- Layout thread may move rects; `crop_fields` reads `FIELDS`, so it follows. A field deeper than 8 rows needs more channels.
- Capture preset and PC GPU A/B for frame cost.

## Round 2 (fences)
- `village_farm::ring`: fence in the village wood all round each crop plot, a two-high log post at each corner with a lantern on top. State blocks, so full detail only (like lampposts). Cells already holding a tree keep it. The old plank/birch ring is skipped for crop plots.
- The gate cell is an open gap until fence gates exist (`village_farm::gate_cell`). Verified: orvale_core tests pass. Not seen running.

## Round 3 (gates)
- Each crop plot's entrance is now a closed fence gate in the village wood, set along the fence line (`village_farm::gate_cell`). Fence posts stand either side. Verified: orvale_core tests pass. Not seen running; gate wood index assumed equal to the fence wood index.

## Round 4 (scarecrows)
- One scarecrow per crop plot on the middle of its path row: fence post two high, fence arms at the top, hay bale head. Orvale tests pass. Not seen running. Still open: compost bins, Growers harvesting and replanting (needs a capture), hay stacks by the barns.

## Round 5 (yard)
- Outside each crop plot's gate side, 3 blocks off the ring: a compost bin (Grower job block) three rows north of the gate row and a three-bale hay stack three rows south (`village_farm::yard`). Tests pass; not seen running. The Grower thread owns what Growers do there; barrels it adds should avoid these cells.

## Round 6 (barrels)
- A barrel stands beside each compost bin, one row further from the gate, facing the field (for the Growers' deposit). Tests pass; not seen running.
