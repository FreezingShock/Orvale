# face_crowd by name (20 Dec)
Made: `face_crowd <dist> <name>` matches a villager's first name; the quest highlight log says "N props lit (model variants, not plants)".
Verified: cargo check. The corn names match (ripe corn = 2 sprite variants, so "2 props lit" is correct, not a bug).
Not verified: why the corn field showed no gold on the PC; render path is next suspect.
Next: PC re-run with `face_crowd 3 wenna`.
Update: DIM=garden snap at 14 133 6 at 20 129 0 with hl=ripe_corn_f57846 lights the corn orange (garden_corn_quest_orange.png), so draw side and Garden dimension are fine from a fresh start. Added stderr "highlight draw calls: N" (changes only). Still open: live dimension swap / quest push path in a real game.
