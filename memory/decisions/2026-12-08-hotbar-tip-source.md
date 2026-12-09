# Hotbar item tooltips come from the game through TipSource

Status: accepted 8 Dec 2026 (coordinator, on Nate's behalf: "a technical call Nate leaves to us").

## Decision
The item tooltip for the hotbar and the empty gear slot is drawn in `crates/orvale_game/src/hud_tip.rs`. The engine HUD
(`terrane_app::hud`) keeps a `TipSource` trait and calls it through `set_tip_source`, which `Builtin::new` sets once.

## Why this shape
The draw needs live text measurement, icon painters and the game's rarity, set and stat types. A plain data panel would
duplicate that layout, so the seam is a draw call, not a `TipPanel` record.

## Consequence
`hud/mod.rs` keeps its KNOWN_BREAKS entry: the bag, creative and sample data still name the game (about 100 references).
The entry goes only when the rest of the HUD moves out.
