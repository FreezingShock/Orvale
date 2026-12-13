# Sound mix audit (12 Dec 2026)

Method: every cached clip (217 sounds, 855 clips) was rendered offline by `cargo run --release -p orvale_core --example sound_levels -- out.csv` (new). It reports peak, RMS over the audible part (within 40 dB of the peak), the loudest 300 ms after a 100 Hz high-pass, and the spectral centroid. All numbers are dBFS of the mono clip before the category slider and before the 0..8% random level spread in playback.
Not done: nobody has listened to this on speakers (Linux box, no audio). The numbers rank sounds against each other; the ears on the PC decide the rest. Reel: `/mnt/project-files/sound-audit/mix_reel_after.wav` (64 s, index in `mix_reel_index.txt`).

## Result
- **No clipping.** No clip reaches full scale. Highest peaks: `zombie_hurt` -3.3, `zombie_death` -3.6, `land_leaves` b3 -1.6, `break_stone` -2.9. Playback has no master limiter, so two loud sounds at once can still sum past 0 dBFS (the voice limits in `limit.rs` cap how many play).
- **Footsteps are the quiet floor** by design: RMS -39 (stone crouch) to -29 (grass sprint). Walk (loud 0.4) is about -33.
- **Blocks:** place -24..-30, break -20..-24, hit -30. Breaks 8 dB over placing; reads right.
- **UI:** mostly -28..-36 RMS; `ui_hurt` -21 and level up/collection -28 are the loudest, which fits.

## Outliers fixed in this PR
| Sound | Before RMS | After | Why |
|---|---|---|---|
| zombie hurt | -19.2 | -26.1 | Loudest sound in the game bar landings; skeleton hurt is -31 |
| zombie groan, death | -23.2, -20.8 | -29.2, -26.9 | An idle groan repeats; it was louder than a stone break |
| sheep call, hurt, death | -23.9, -20.4, -23.2 | -28.3, -24.8, -27.6 | 10 dB over the skeleton and bow |
| ui hover | -46.0 | -40.0 | Quietest sound of all, peak -33; barely audible on a slider below 1 |

Implemented as `creatures::level_trim` (one per-creature multiplier in `clip`) and the hover band gain.

## Findings left for other owners (not changed here)
1. **Ambience beds sit above footsteps, against the stated design.** `ambient::LEVEL` is 0.45 (-6.9 dB), the doc says "well under footsteps and blocks". Bed RMS before LEVEL: wind -25, falls -24, water -28, leaves -33. After LEVEL wind is about -32 and two copies overlap (+3 dB), so about -29, against a walk step of -33. Wind is always on, so it is the loudest steady thing. Suggest `LEVEL` 0.30 to 0.35 (-3 to -5 dB) after Nate's listen. Owner: weather thread (sound/ambient.rs).
2. **Rain and snow beds are not on main** (weather is PR #1123, open), so rain could not be measured. Nate found rain too loud earlier today; when it merges, rerun `sound_levels` and hold rain to about wind's level (-32 after LEVEL) with its peak under -12.
3. **Bed loops:** beds are 3 s clips, 2 variants, a copy every 1.5 s. Short for a constant sound; the wind pattern may be audible as a repeat after a minute. Listen test; if repetitive, add a third variant or lengthen to 6 s (memory cost 2x, about 0.4 MB each).
4. **Quiet and frequent:** `ui_hotbar_switch` -39, `ui_slot_click` -34 (peak -19), `ui_chat_open` -40, `ui_fizzle` -37, `ambient_cricket` -47, `ambient_woodpecker` -42. Judged intentional for frequent sounds; the cricket and woodpecker are 10 to 20 dB under other spots (birds -37) and may never be noticed. Raise only if the listen says so.
5. **Landings:** `land_*` b3 (a long fall) is -18 RMS, louder than breaking. Fine for a big fall; check it is not startling.
6. **Harsh highs:** leaf, plant and brush sounds have centroids of 6 to 7 kHz (`step_leaves`, `body_brush`, `break_leaf`). Listen for hiss on sprint through a forest.
7. **Anvil, pickup, bow:** anvil use -31 RMS (peak -11) and pickup -31 (peak -17) sit with the UI group; bow shoot -29, draw -35, full -33 sit with combat. No change.

## Next
- Nate listens to the reel on the PC (1 min) and says which of 1, 3, 4, 6 to act on.
- After PR #1123 merges, measure rain and snow with the same tool.
