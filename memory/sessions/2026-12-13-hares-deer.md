# Hares and deer (13 Dec 2026)

## Made
- `Kind::Hare` and `Kind::Deer` on the sheep's herd and AI path: species by biome, caps, skittish flee radius, fine-voxel
  models and a hopping pose, `/summon hare|deer`, preset `mob_wild`.
- Drops: Hide, Antler, Raw Venison, Raw Rabbit (materials with models, rarity, source text); furnace cooks the meat.

## Verified
- `cargo test -p orvale_core -p terrane_app` all pass, including new tests for species, caps, flee and drops.
- Headless lavapipe capture `mob_wild` looked at once (project files `hare-deer/mob_wild.png`).

## Not verified
- Not seen on a real GPU; feel of the hare hop and deer flee unseen live. No sounds of their own. Hide and antler have no
  recipes yet. Collections for the new items do not exist.

## Next
- Nate's look at the models, then recipes for hide (leather) and antler, eating cooked meat, Cherry Blossom and Maple
  Spruce herds once those biomes are on main.
