# 6 Dec 2026: One Pack header, and the hotbar's slot everywhere

Status: Accepted (Nate, 6 Dec: "make it either say Inventory or Hearthbook, get rid of Pack", "refine the entire inventory based off the hotbar redesign").

## Decision
- The Pack's header is one title and one 36 pt code-drawn icon: "Inventory" with the bag, or "Hearthbook" with the flame. A
  swap slides the old pair up and fades it while the new pair rises in from below, both on the swap's own progress and
  never visible together. A chip at the right names the other face and its key (M or E) and is the click target.
- Every Pack slot is drawn by the hotbar's `paint_cell` (bevel, lit top edge, lined border, rarity edge, gold ticks, the
  inset selection outline `hotbar::paint_outline`, hover brighten and a 2 pt rise). `paint_slot_scaled` calls it, so the
  bag, gear, crafting and the crafting window match the bar.
- Spacing: one 16 pt gutter between gear, the dwarf's frame, the crafting grid, the arrow and the result; the same 24 pt
  margin at the sides, top of the band and bottom of the hotbar row; the crafting block is centred on the frame's height.
- The book's main page has no header of its own (the Pack's names it), so its rows use the room.
