# Pack trinket column and profile figure (2026-12-07)

## Made
- Pack gear face (terrane_app hud/pack.rs): second column of four for trinkets (Gear slots 4 to 7), beside armour. Preview cutout moved right to keep the gutters even.
- Hearthbook Your Profile (orvale_game menu/book/profile.rs): a sharp figure frame between the gear and the skills. Book sets hud.preview_rect on that page only, so the 3D dwarf stands there (liquid glass only).
- Skills are now a 3 by 2 grid under ATTRIBUTES (was one row of six), to make room for the figure. This departs from the approved mockup3 layout; check on the PC.
- inventory_fuzz: gear picks range over 0 to 7.
- Attribute values untouched.

## Verified
- cargo build -p orvale_game -p terrane_app: ok.
- cargo test -p orvale_core -p terrane_app -p orvale_game: all pass (416 core, plus app and game).
- Headless captures hud_pack and hud_book_profile: trinket column and figure frame visible; dwarf draws in the profile frame.

## Not verified
- Real pointer interaction with trinket slots (drag/equip) on the PC.
- Glass-off appearance.
- PR 455 (creative menu) not landed; rebase needed when it does.

## Next
- Confirm the 3 by 2 skills grid with Nate, or restore one row if the figure can be narrower.
