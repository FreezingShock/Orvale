# Crowd models meshed off the main thread (21 Dec 2026)

## Made
- `terrane_app::crowd::{start, collect}`: the creature and villager crowds are meshed on their own threads at start.
  Until one is ready, its figures are not drawn (captures wait for it). `TERRANE_CROWD_BG=0` restores the old lazy build.

## Verified (cloud, software Vulkan, 4 cores, `character_select_play.input`, 3 runs each way)
- Before: `build_character_frame` 63.4, 67.8, 66.7 ms in one title frame. After: no span over 20 ms.
- Screenshots: villagers on the title backdrop, character hall, Play into the plaza. Night script: an arrow in flight.
- The 55-64 ms PC span is this villager mesh build, on the title backdrop. It is not the character figures.

## Not verified
- On a real GPU or the PC's timing. Creatures not inspected up close. Boot time with the two extra threads not benched.

## Next
- PC rerun: expect no `slow character span`.
- Still open: the PC's 120-130 ms menu frame. Cloud shows `slow menu act OpenWorld` of 103-112 ms both ways, about 85 ms of
  it plan wait because the script clicks Play right away (PC runs showed 0.0 ms wait). `Select::create` is unmeasured.
