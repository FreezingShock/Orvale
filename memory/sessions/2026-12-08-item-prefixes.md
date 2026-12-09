# Item prefixes: more reforges with rarity-scaled stats (8 Dec 2026)

## Made
- `gameplay/reforge.rs`: `Category` (Weapon, Tool, Armour, Accessory), `Bonus`, and `PrefixKind::Attribute`.
  `Prefix::applies_to` replaces the old per-kind filter. Break tools can now reforge.
- `gameplay/data.rs`: 20 attribute prefixes after Swift and Keen (Cinder, Ardent, Flintedge, Quick, Hearty,
  Stoneheart, Ironbark, Mossy, Sunlit, Thrifty, Brassleaf, Trefoil, Dusk, Wildwood, Cragged, Verge, Furrowed,
  Tidewise, Greenway, Glimmer). The values are placeholders, not Nathan's numbers.
- `gameplay/rarity.rs`: `of_gear(&Gear)`, used by `of` and by the bonus lookup.
- `stats.rs`: `piece_parts` adds one reforge part per bonus, valued at the piece's rarity.
- `terrane_app`: `hud_tip_prefix` preset plus `_helmet`, `_tool` and `_cloak` variants (`hud::prefix_demo`).
- Captures in /mnt/project-files/prefixes/.

## Verified
- `cargo test --release -p orvale_core`: 584 pass, including new tests for categories, rarity scaling and the
  monotone-by-rarity table check.
- `cargo check -p orvale_game -p orvale_launcher --locked` and `cargo build --release -p orvale_game --locked`: pass.
  The 12 warnings were there before this change.
- Headless capture (Xvfb + lavapipe, Linux box): four PNGs. Health 20 + 15 on an Epic helmet, Mining Speed 15 + 9
  on an Epic pickaxe, Intelligence +10 on an Uncommon cloak, Strength 25 + 18 on a Mythic sword. Read by eye.

## Not verified
- The numbers are placeholders. Nothing is balanced.
- No GPU check: the change is UI text and stat rows, not a render change. Captures are Linux lavapipe only.
- The prefix bonuses do not change gameplay (Strength, Speed and the rest are display for now).

## Next
- Nathan: confirm the numbers and the weights, and whether break tools should cost reforge materials.
- Give the bonuses gameplay effect once the stats have it.
