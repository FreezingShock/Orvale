# 2026-12-13 Bows overhaul, part 1

## Made
- Full-draw jitter: the 10 Hz string-only shake (aliased into flicker at 60 fps) is gone. `bow::tremble` sways the whole
  bow and arrow together through the bow kick: under 0.0045 blocks, slow sines, eased in.
- Arrows stick in creatures (`Arrow::on`), ride with them, drop on death (`drop_loose`), fall and stick in the ground.
  All landed player arrows can be picked up (`SURVIVE` 0.5 -> 1.0), stuck time 45 -> 90 s.
- Seamless release: `item_forge::bow_loosed` draws the arrow sliding off the string for `HANDOFF` (35 ms), then the
  world arrow starts on the nocked line and eases onto its flight (`MERGE_TIME` 0.16 s). Its start size no longer halves.
- Third-person bow turned half about the fist's x (string toward the archer).
- Presets `mob_bow_stuck`, `combat_bow_side`; the bow strips look out level so the arrow is not lost in the paving.

## Verified (and how)
- `cargo test -p orvale_core -p terrane_core -p terrane_app` pass; new tests for the tremble and for an arrow riding,
  dropping and landing.
- Headless lavapipe captures (seed 7): release filmstrip r0-r25, the stuck scene, seven third-person turns compared
  side-on. Shots in /mnt/project-files/bows-overhaul/.

## Not verified
- No GPU or live play: the tremble feel and the release at real frame rates are judged from pinned frames only.
- Arrows in a creature keep a world offset; they do not turn when the creature turns.
- The third-person draw pose still holds the bow close to the chest.

## Next
- Part 2: skeletons draw through the same three stages with the player's string and nocked arrow, visible; better
  third-person draw pose (bow arm out); stuck arrows follow the creature's facing.
