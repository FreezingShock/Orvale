# Garden windmills, sheds and well overhaul (19 Dec 2026)

## Made
- New module `garden_layout/farmsteads.rs`: windmill (stone drum, plastered timber tower, floors, ladder, millstone, glass windows, stair-ringed thatch dome, cloth sails on a stand-off hub, yard with lantern posts and stores), shed (plank floor, post-and-beam walls, glass, stair-stepped gable roof, porch, workbench inside), well (curb, posts, windlass beam, chain, gabled roof, flagged apron).
- `buildings.rs` only dispatches these three kinds to the new module; old windmill/shed/well functions removed. Barns and silos untouched (other thread).

## Verified (and how)
- `cargo test --release -p orvale_core garden`: 74 pass.
- snap.sh DIM=garden before and after shots in /mnt/project-files/garden-buildings/{before,after} (lavapipe, not a real GPU).

## Not verified
- Real-GPU look; ladder climbing and stair facing in play; load bench not run.

## Next
- Add more building kinds (huts, stalls, gazebos); tall oaks hide low eyes, use eye y 145+.
