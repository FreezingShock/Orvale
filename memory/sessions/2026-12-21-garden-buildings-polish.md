# Garden buildings polish (21 Dec 2026)

## Made
- New `garden_layout/kit.rs`: weathered stone `foot` and `course`, `flower_box`, `mix` hash.
- Weaver, Study, Cookhouse, Grower homestead, Fletcher lodge, farm barns, great barn and silos: weathered stone feet instead of flat stone brick, birch plaster walls between log posts with a dark spruce band, gable studs on the Study.
- Weaver: glazed dormer over the door, lit hearth and stone chimney, flower boxes under the south windows. Fletcher and Grower: lit hearth and stone chimney through the thatch.
- Cookhouse: flower boxes under the south windows.
- Aqueduct piers (`garden_water.rs`): dressed `stone` course every fifth block, mossy brick near the ground.
- Palettes per building (wall / roof / trim / accent): Weaver birch plaster / thatch / spruce+logs / wool cloth. Study birch+spruce / plank / logs / bookshelves. Cook birch plaster / thatch / spruce band / lanterns. Grower birch / thatch / spruce band / crops. Fletcher spruce / thatch / logs / yard.

## Verified (and how)
- `cargo test --release -p orvale_core garden_layout`: 49 pass (the audit's grounding test caught my first floating shutters).
- Headless snap captures (software GPU) of Weaver, Cook, Grower, Fletcher: /mnt/project-files/garden-buildings-polish/.

## Not verified
- Study and great barn after the change: the study camera ended in a tree, the barn was shot before the last edit. The great barn and silo foot change is untested visually.
- Real GPU look; interior views; furnaces on the hearths (facing names copied from the Study/Cookhouse, not seen from inside).

## Next
- Interiors of the three new hearths from the door. Dormer niche from inside the Weaver. Great barn rear and roof captures.
- Shutters were tried and removed (see BUILDING.md section 10).
