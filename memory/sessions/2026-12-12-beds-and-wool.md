# Beds of all colours and wool (12 Dec 2026)

## Made
- 16 wool blocks with a new `Wool` pattern (CPU twin and shader case 25).
- 16 beds x 8 states (`terrane_core::bed`, `orvale_core::beds`, `bed_edits`): two-cell placement facing the player,
  break both halves for one drop, fine-voxel models (frame, headboard, pillow, quilted blanket per colour), bed item icon.
- Sleeping (`orvale_core::sleep`, app `frame.rs`): refusals (too far, obstructed, not night) as chat lines, respawn point
  (`save/bed_spawn.rs`, `bed.txt`), lie-down camera with breathing, fade, skip to morning, wake beside the bed. Death
  respawns at the bed. Figure and first-person hand hidden while lying.
- Recipes: wool from fibre, coloured wool from pigments (`recipe_sets::DYES`), bed = 3 wool + 3 planks. Bushes drop
  fibre one in three. Creative (Decor), Hearthbook categories and sources.
- Mesher fix: block ids above 255 drew with the wrong art (8-bit read of a 16-bit id).
- Lab: `TERRANE_BED_LAB=1`, preset `bed_lab`, script `docs/workflow/input-scripts/bed_sleep.input`.

## Verified (and how)
- cargo test: orvale_core 823+, terrane_core 425 (with boundaries), terrane_app 324 (incl. a bed place/break worker test
  and the mesher id test). Clippy terrane_core clean. World digests for seeds 7, 2026, 1 unchanged from main.
- Headless lavapipe: preset `bed_lab` (all colours, wool wall, room) and the sleep script: aimed red_bed PASS, day
  refusal, night sleep from 10:31 PM to 6:21 AM, stand cell beside the head, a placed bed aims as white_bed PASS, a break
  removed both halves and left one bed item.
- Load: `beds::sprites` about 1-1.7 ms on the 4-core cloud box after building each colour's grid once and culling each
  half once.

## Not verified
- Real GPU look (PC or Mac), the fade on a normal frame rate, sounds (placeholders: item drop on lying down, item pickup on
  waking), respawn at the bed after a real death, waking with no free cell (stands on the blanket).

## Next
- Sound lane: bed lie-down / wake events to replace the placeholders. Sheep and shearing; dye items; beds in villages.

## Follow-up (bed sounds)
- Lying down and waking now play `Event::BedLieDown` / `Event::BedWake` from the sound lane (#1051) instead of the
  item drop / pickup placeholders. Built; not heard on a real machine.
