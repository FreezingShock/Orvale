# Label tooltips share the item tooltips' look

Status: accepted (Nate, 10 Dec 2026: "fold it into it ... follow the cursor and be more colorful")

- Engine seam `terrane_app::hud::{LabelTip, LabelTips, set_label_tips, show_label_tip}`; the game draws them in
  `orvale_game/src/hud_label_tip.rs` with the item tip's plate, `tagged_galley` (chat palette tags) and `follow_pos`.
- A label tip: title in its own colour, optional key pill (yellow on the accent), an accent rule fading right, tagged
  lines. Used by the Pack face buttons (Inventory ember, Hearthbook gold, Creative aqua), the crafting button and the
  creative tabs (category colour, item count in yellow). hud_tip.rs stays the tooltip thread's file.
