# Live compare and animated tooltips (12 Dec 2026)

## Made
- `orvale_core::gameplay::tip_compare`: what a hovered piece changes against the held item (tools, swords, bows; else the tool worn for that action), the piece worn in the same slot (armour, trinkets), or the talisman of its family that counts. Nothing to compare, or the same piece, gives no deltas (Nate: "equipped gear, else no deltas"). Stats the compared piece has and this one lacks show as a red loss row.
- `hud_tip_compare.rs`: a "vs Held/Worn/Carried <name>" line and a delta on each stat row: arrow glyph (E062 up, E063 down) and the amount in Micro 5, green or red from the chat palette, flashing white then settling. The tooltip widens by `DELTA_W` only when it compares.
- `hud_tip_motion.rs`: per-hover clock. Fade and rise in, stat rows slide in one after another (`terrane_ui::motion::stagger`), loud rarity frame (Nate's pick): light running round the border, twinkling sparkles, breathing glow from Epic, an arrival ring from Rare.
- Shift is hold-only (Nate): the ability description shows only while Shift is physically held on the item shown. It collapses on release or when the hover moves; the old toggle that stayed open is gone. The cap reads HOLD SHIFT / SHIFT.
- Script `docs/workflow/input-scripts/tooltip_compare.input`.

## Verified (and how)
- `cargo test -p orvale_core tip_compare` (3 pass), `cargo test -p orvale_game hud_tip`, boundary guard. Release build on Linux; the script ran headless on lavapipe (2 fps) and the five shots were read.

## Not verified
- Real GPU look and motion speed (headless is 2 fps, so animation timing was not watched live). Mac and Windows builds are CI. Frame cost of the border animation on the PC.
- Held-item compare for bows and break tools was not shot; talisman compare is covered by a unit test only.

## Next
- PC check of the shimmer strength; tune if it distracts. Icon polish thread owns slots; nothing here touches slot drawing.
