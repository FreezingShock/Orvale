# Liquid glass menus: a switchable prototype, stone stays the default

Status: Decided

**Status:** Temporary. Prototype behind `TERRANE_MENU_THEME=glass` and `+glass` capture presets. Stone is the default.

**Decision:** The menus can be drawn as real liquid glass: the finished frame is copied, blurred with a dual filter, and
drawn again inside each rounded panel with refraction at the rim, a tint from the scene, a rim line and a moving sheen.
The renderer lives in the engine crate (`crates/terrane_ui/src/glass.rs`, generic). The look (tints, radii, refraction
depth) lives in the game's menu code (`crates/terrane_app/src/menu/liquid.rs`).

**Why:** Nathan asked how the whole UI would look as real glass, not CSS-style translucency. A side-by-side needs both
to be playable from the same build, so the theme is a switch.

**How to apply:**
- Engine code never names Orvale. New glass looks go in `menu/liquid.rs`, not in `terrane_ui`.
- A menu element that is a fill or a stone face calls a `liquid::` helper inside an `if liquid::on(ctx)` branch. Glass
  panels are recorded in draw order, so a panel whose size is known late must `reserve` its slot first.
- The surface must allow `COPY_SRC`. Without it the menus fall back to stone and say nothing: check `glass_ok` if the
  glass ever looks flat on a machine.
- Whether glass becomes the default, and whether the switch moves into Options, waits for Nathan's look on the PC and a
  GPU measurement.
