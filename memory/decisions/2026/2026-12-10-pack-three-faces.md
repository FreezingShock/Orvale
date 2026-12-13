# The Pack has three faces: Inventory, Hearthbook and Creative, in one panel

Status: Decided (10 Dec 2026, "Rebuild inventory, Hearthbook and creative menus" thread; Nate asked for it: "make it
keep the same menu like inv -> HB ... learn from that and recreate nicely with the searchbar, categories, and results
window"). Not yet seen on a real GPU or a Mac.

## Decision
- The creative menu is no longer a window of its own. It is the Pack's third face, as the Hearthbook is the second:
  one glass panel, one bag and hotbar below, and a well per face above the bag. From the top the wells are the book,
  the creative grid, then gear and crafting. A switch shrinks the face showing toward its edge while the next grows in
  the same panel (`hud::Face`, `Hud::set_face`, `pack::faces`, `pack::weights`). All four creative transitions
  (creative to inventory, inventory to creative, creative to Hearthbook, Hearthbook to creative) are that one morph.
- Each face's share of the room is a `motion::Tween` (`gear_t`, `book_t`, `creative_t`), shared out so the wells
  always fill the room. A press mid-switch turns round from where it is (spammable). The book is taller by
  `BOOK_EXTRA` and the creative face by `CREATIVE_EXTRA` (six grid rows) when the screen has room; at 1280x720 both
  get the gear face's height (three grid rows).
- The header's switch is one row of square icon buttons at the top right, the crafting button's shape: Inventory (bag),
  Hearthbook (flame), and Creative (four colour blocks) in Creative mode. Each has a tooltip (name, key, what it holds)
  and its key in the corner; the face showing is gold, hover warms to orange, and a gold bar glides to the face showing.
  This replaces the "Z Hearthbook" chip, the creative menu's "Pack" text button and the row of tiny category icons that
  sat in the inventory's gear face.
- The creative face: square category tabs with a gold bar that glides between them, the search box beside them (its
  hint names the tab, its right end counts the results), and the grid lined up with the bag columns. The creative
  window's own hotbar row and footer are gone: the Pack's bag and hotbar take clicks, drags and the creative hand.
- Every face comes in on the shared reveal rule (`terrane_ui::reveal::Cascade`): gear's four groups, the creative tabs,
  search and grid rows one after another as the well grows. The book already did.
- The Hearthbook Workbench's 3x3 grid holds real items, like the Pack's 2x2 grid. The HUD keeps all thirteen cells in
  `hud.grid` (Pack 0..4, Workbench from `slots::BENCH`). The slot rules and the recipe cell functions take slices, so
  both grids share them. Right-click on the output clears the grid; cells return to the bag when the Pack closes; a
  save keeps only the Pack's four cells, and anything in the Workbench is saved back into the bag.

## Root cause of the "greyed out" menus
egui moves a layer to the top when the pointer is pressed on it. A press on a bag slot (the Pack's layer) lifted the
Pack above the book's layer, and the wells' dim fill on the Pack's layer then sat over the book: grey, and dead to
clicks because the Pack's layer took the pointer. It stayed so until the book's layer was shown afresh. Fix: the face
layers (`hud_book`, `hud_creative`) are moved to the top every frame after the Pack is drawn.
Repro: `docs/workflow/input-scripts/menu_faces.input` (shot `mo_02_book_after_bag_click`).

## Why
Nate: the creative Pack button "makes a whole new menu pop up instead of transitioning", the category icons in the
inventory were bad, the transitions between the three were all different, and the Workbench took no items.
