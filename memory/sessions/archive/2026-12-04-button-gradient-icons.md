# 2026-12-04: Menu buttons: gold icons, clear label rules, diagonal gradient

**Changed**
- `crates/terrane_app/src/menu/widgets.rs`: a button's face and outline take a diagonal gradient from the top left. The face starts clear there and reaches about half the orange overlay at the bottom right (more on hover). The outline ring goes from the edge colour to halfway into the orange. The gradient is drawn on top of the face in both glass and stone, under the label. Disabled buttons get none. `button_lead` takes a left (and right) inset for the label rules; `ICON_LEAD` is 50 points.
- `crates/terrane_app/src/menu/title.rs`: title button icons sit 26 points in (was 30) and are drawn in the theme's gold (`EMBER`) for Options and Quit. Play keeps its dark icon on the orange face. Title buttons use `button_lead` with `ICON_LEAD`, so the hover rules stop short of the icon.

**Verified**
- `cargo fmt --check`, `cargo build -p terrane_app`, `cargo test -p terrane_app`, and the boundary test.
- Captures `title+glass` (at rest) and `gallery+glass` (every button state): the gradient, gold icons and the Play/Options/Quit layout render; no crash.
- Icon clearance by arithmetic: the icon spans about 17 to 35 points from the edge; the label rules start at 50 points.

**Not verified**
- A hovered icon button in a capture: no preset forces hover on the title buttons, so the rules' clearance of the icon is by calculation only.
- The PC GPU look of the gradient on glass.
