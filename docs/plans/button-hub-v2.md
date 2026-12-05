# Button hub v2: one-piece shrines, tooltips, stats sidebar

Status: plan, not built. Follows the playtest of the button line (PR #285, #325).
Owner area: `crates/orvale_core/src/buttons/`, button glue in `crates/terrane_app/src/app/character.rs`.

## What the playtest said

1. The buttons work and feel good to press.
2. Each one reads as two things: a flat plate on the paving and a separate spinning model on a plinth behind a gap.
3. The stat panel that pops up when you walk near is weak: small, static, and it covers the view.
4. There are no tooltips.

## 1. One-piece button: the "shrine"

**Choice: the model floats directly above the plate the player stands on, held by a frame that joins them.**
I compared three options:

| Option | Reads as one object | Press feel | Verdict |
| --- | --- | --- | --- |
| A. Model above the plate, joined by a frame (shrine) | Yes: plate, posts and model are one silhouette | Step in, model reacts over your head | **Chosen** |
| B. Big physical button you stand on, no model | Yes | Good, but loses the per-skill identity | No |
| C. Keep plinth, add a carpet strip to the plate | Partly | Same as now | No |

### Shape (per slot, 3 wide, same slots and pad as today)

- **Base**: a raised 3 x 3 stone dais, one fine-voxel step (0.2 block) above the paving, marble rim. The centre
  3 x 3 cells are the plate. It sinks 0.1 block when stood on, as the plate does now.
- **Posts**: two thin posts (fine voxels, 0.3 x 0.3) at the back corners, in the skill's plinth material
  (Marble, Thatch, Trunk, DarkStone, Tile, Birch), rising to 3.2 blocks.
- **Lintel**: a beam across the posts at 3.2, with the skill sigil hanging from its centre.
- **Model**: the existing `look.rs` model, scale 1.2 (down from 1.6), centred over the plate at y 2.3, so its
  bottom clears a player's head (1.8) by about 0.2. It stops spinning freely: it idles with a slow 12 degree sway
  and bob, and turns to face the nearest player within 6 blocks (eased, 0.4 s).
- **Light**: a skill-coloured glow strip (emissive palette colour, no texture) in the dais rim, which fills
  left to right with progress to the next skill level.
- The plinth blocks at `dz` 1..=2 and the gap row go away. The dais takes `dz` 2..=4; `dz` 5 is a paved
  walkway in front.

### Press feedback (all in `look.rs::pose`)

- Plate sinks, model squashes 10% then overshoots, rim light flashes white for 0.12 s.
- A ring of 8 fine-voxel sparks rises from the rim to the model in the skill colour.
- Refused press (cannot afford): model shakes sideways 3 times over 0.2 s, rim turns the blue-purple shade, knock sound.
- Standing on the plate: the rim pulses at the press rate (4 Hz) so the repeat is visible.

### Collision and aiming

- The dais is a fine-voxel prop, not blocks, so terrain editing never touches it. Feet collision: treat the dais
  top as ground at `dy` 1.2 in `layout::standing` (range 1.1..=1.45).
- `hit_box` becomes the dais plus the frame up to y 4.2.
- Chunk cache hash already includes `layout.rs`, so the layout change invalidates old chunks.

## 2. Tooltips

Shown when the crosshair aims at a shrine within 8 blocks (`layout::aimed`), after 0.15 s, fading in over 0.12 s.
Style 2 (chat/command box look): sharp bevelled corners, lined border, gold accents, Marcellus title, Spectral body.
Anchored to the right of the crosshair, 24 px gap, flipped left if it would leave the screen.

```
FORAGING SHRINE                      Tier I
Gain  +1 Knot          Cost  5 Grain
You have 42 Grain  ->  8 presses
---------------------------------------
Foraging 7  [#######.....]  138/200 xp
Foraging Speed  +28%   Double Log +14%
---------------------------------------
Stand on it or hold click: 4 per second
```

- Cost line turns the blue-purple "can't afford" tone when short, with "need 3 more Grain".
- Shown only while aimed and not while a menu is open. Also used by Hearthbook skill rows (same function).

## 3. Stats sidebar (replaces the approach popup)

The floating panel in `buttons_ui` is removed. A left sidebar takes its place.

### When it shows

- Slides in when the player is on the pad (`layout::ground` is Some under the feet) and out 1.5 s after leaving.
- Toggle pin with `K` (rebindable, "Stats sidebar") so it can stay open anywhere.
- Hidden when any menu, chat or the Hearthbook is open.

### Layout (at 1600 x 900; scale with UI scale)

- Width 300 px, full height minus 16 px margins, left edge 16 px. Style 1 glass panel (blurred, as Options).
- **Coexisting with F3**: the F3 overlay is moving to the top left. The sidebar starts below it: its top is
  the F3 plate's bottom + 12 px when F3 is on, otherwise 16 px. The sidebar animates its top with the same
  0.2 s ease when F3 toggles. F3 keeps its own plate and never goes behind the glass.

Sections, top to bottom:

1. **Header**: "Hearth Stats", total skill level, a thin gold line.
2. **Stats chain** (6 rows, chain order General -> Fishing): icon, name, value, a ghost delta that floats
   up and fades ("+1", gold; "-5", muted), and a small arrow linking each row to the next to show what
   feeds what. The row of the shrine you stand on or aim at is highlighted (gold left bar).
3. **Next press**: for the active shrine: gain, cost, presses affordable, and the time to drain at 4/s.
4. **Skills**: 6 rows, level, xp bar with smooth fill (lerp 8/s), tier badges (I, II, III, IV; locked
   ones outlined with the level that opens them).
5. **Attributes from skills**: Double Ore, Double Crop, Foraging Speed, Double Log, Fishing Speed, XP
   Increase, with value and "+4% per Mining level" in small type. Not-yet-live perks are greyed with "soon".
6. **Session**: presses this visit, stats gained, a 30 s sparkline of presses per second.

### Motion

- Slide in from x -320 with ease-out over 0.25 s; out with ease-in over 0.18 s.
- Numbers roll (count up) over 0.3 s when they change by more than 1; small changes just tick.
- Level up: the skill row flashes gold, its bar empties and refills, and a toast fires (existing stack).
- Everything respects the reduced-motion setting if one exists; otherwise add `ui.reduce_motion` later.

## Files

| File | Change |
| --- | --- |
| `crates/orvale_core/src/buttons/layout.rs` | Dais rows, no plinth blocks, new `standing` height, new `hit_box`. |
| `crates/orvale_core/src/buttons/look.rs` | Dais, posts, lintel, sigil, rim light; new pose (sway, face player, sparks, refused shake). |
| `crates/orvale_core/src/buttons/sidebar.rs` (new) | Pure data for the sidebar and tooltip: rows, deltas, affordability, tier badges. Tested. |
| `crates/terrane_app/src/app/character.rs` | Draw tooltip and sidebar from `sidebar.rs`; remove the old panel. Already a known break, so no new break. |
| `crates/orvale_core/src/settings` | "Stats sidebar" key binding (K). |
| `crates/terrane_app/src/app/capture.rs` | Presets `button_shrine`, `button_tooltip`, `button_sidebar`, `button_sidebar_f3`. |
| `docs/game/BUTTONS.md` | Update to the shrine and sidebar. |

## Acceptance

- Each button is seen as one object in `button_shrine` capture: no gap row, no free-floating plinth.
- The model never clips the player's head standing on the plate (test: model bottom > 1.9).
- `standing` still gives one press per 0.25 s, all existing press tests pass, plus a dais height test.
- Tooltip shows within 0.3 s of aiming, matches the numbers in the ledger (test on `sidebar.rs`).
- Sidebar never overlaps the F3 plate (capture `button_sidebar_f3`), stays readable at 960 x 640.
- No frame-time cost over 0.2 ms on the PC bench with the sidebar open.
- Real GPU check on the Mac or PC before calling it done.

## Build order (3 small PRs)

1. Shrine model and layout (+ captures).
2. `sidebar.rs` data + tooltip.
3. Sidebar drawing, motion, F3 coexistence, key binding.
