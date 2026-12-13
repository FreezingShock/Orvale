# Bows and arrows: one data table, shared by the player and skeletons (12 Dec 2026)

Status: Decided (scope questions to Nate still open; defaults below, change by editing the `bow.rs` table)

- Nate (12 Dec): the player draws a bow with right-click, three stages set how far and how hard the arrow flies; arrows
  are ammo; the arrow is a 3D model with a trail, flies smoothly with real gravity; skeletons use the same bow item
  with unlimited arrows; one bow now, many soon.
- A bow is one row of `orvale_core::bow::BOWS` (stage times, speeds, damage, knockback, gravity, colours, recipe).
  `gameplay::data::bow_item` files it as gear (`Layer::Bow`), the forge draws it from its colours, the skeleton's bow
  takes the same colours and its shot is the row's `skeleton_stage` (stage 2 = 24 b/s, 10 damage: unchanged balance).
  Arrow kinds are rows of `bow::ARROWS`, one material each.
- Player arrows are `creatures::arrow::Arrow` with `Owner::Player`, on the creature world's 1/30 s tick and drawn
  between the last two ticks, so flight is smooth at any frame rate. They pass the player and stop at the first
  creature (`Event::ArrowStrike`); the app lands the hit with Strength scaling.
- Numbers (my defaults): stages at 0.35, 0.75, 1.2 s; speed 18, 24, 34; damage 6, 10, 14; full draw crits (x1.5) and
  knocks back 4.5; draw slows walking to 55%. A release before stage 1 keeps the arrow.
- Ammo: Survival spends one arrow; Creative is free. Half of the arrows that stick in a block or a creature survive and
  can be picked up by walking over them (45 s). Skeleton arrows are never picked up.
- Recipes (no string or feather exist): Oak Bow = 3 sticks + 2 wool; 4 Arrows = stick + cobble + wool.
- Combat XP only from kills, as for melee. No new skill.
