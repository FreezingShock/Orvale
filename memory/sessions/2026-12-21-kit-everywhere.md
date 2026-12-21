# Apply the building kit to the rest of the Garden and the village (21 Dec 2026)

## Made
- Study, cookhouse, farm barn, great barn: roof surface and chimney from `building_kit` (study and cookhouse undersides too).
- Village gabled houses: roof stairs, underside stairs and chimney from the kit.
- Village underside stairs now face opposite to the roof stair above (they faced the same way, the sawtooth mistake of
  BUILDING.md section 3), hip roofs included. The drip edge and gable overhang of gabled houses are lined too, except
  over the door where the lantern hangs.
- Windows, doors, silo cone, hip roofs, lean-to and porch drip row stay hand-built. No sites moved.

## Verified (and how)
- Cell dump of the five Garden structures before and after: 5 cells differ, all chimney blocks now mossy stone brick.
- Village dump (seeds 7, 2026, 1): no block-layer cell changed; 1824 state cells swapped, 348 added (undersides,
  drip lining, chimney weathering).
- `cargo test --release -p orvale_core` passes.
- Cloud before/after captures of the farmhouse, cottage and tavern: `/mnt/project-files/kit-everywhere/village_before_after.png`.
  The lined eave reads heavier from outside.
- The `house_*` capture presets miss the village on seed 7: the plaza is at (-95, 16) there, not the origin.

## Not verified
- No PC or Mac GPU run. No Garden captures (the Garden diff is 5 chimney blocks).

## Next
- Kit panes (`window_set`) on houses would change the look: Nate's call.
