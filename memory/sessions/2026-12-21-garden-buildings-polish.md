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
- Study after the change (the camera ended in a tree). The great barn was seen once (barn.png), the foot change is subtle there; silos and small barns not captured.
- Real GPU look; interior views; furnaces on the hearths (facing names copied from the Study/Cookhouse, not seen from inside).

## Next
- Interiors of the three new hearths from the door. Dormer niche from inside the Weaver. Great barn rear and roof captures.
- Shutters were tried and removed (see BUILDING.md section 10).

## Pass 2 (audit, same day)
Audit captures: /mnt/project-files/garden-buildings-polish/audit/ and pass2/.
- Bland: thatch roofs were one flat brown slab (Weaver, Fletcher, Grower, Cook, small barns). Fixed for the first four with a dark spruce drip-edge course. Small barns and silos left as they are.
- Wrong: Weaver, Fletcher and Cook roof undersides used the same-facing `_top` stair (BUILDING.md mistake 2, a sawtooth ceiling). Now the opposite-facing twin; tests updated.
- Misplaced / cluttered: interiors read clean, no clutter found. Study front and its yard are buried under tree crowns (trees.rs keeps only the Fletcher's yard clear); trees.rs belongs to the grounds thread, so not touched. Asked the coordinator.
- Not fixed: small barn roof still a plain slab; silo is a plain tower; interior walls are bare plank.
- Seen now: Study interior (bookshelves, lectern, enchanting table, rug), Weaver, Cook (hearth, smoker) interiors, silo and small barn exteriors, great barn side.

## Pass 2b (bland parts, same day)
- Small barns: log ridge beam under the thatch cap, dark spruce drip-edge course, timber studs in the back and side walls.
- Silos: darker spruce staves scattered between the hoops.
- Weaver: drip edge changed from dark spruce to birch (the dark course read heavy), tie beams across the roof space.
- Seen (pass3/): Weaver, Fletcher, Grower interiors from the door, small barn, silo, Weaver front. Not seen: Cook and Study interiors at the new camera positions, both silos from the front, the small barns' interiors (camera in a wall).
- Still plain: interior walls are plank with a stone foot; no wall hangings.
