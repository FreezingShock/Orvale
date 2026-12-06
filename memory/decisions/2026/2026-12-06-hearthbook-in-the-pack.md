# 6 Dec 2026: The Hearthbook lives in the Pack

Status: Accepted (Nate, 6 Dec: "hearthbook where the Gear and Crafting menu currently are in the Pack").

## Decision
- The full-screen Hearthbook menu is gone. The Pack has two faces over the same bag and hotbar: gear and crafting (E)
  and the Hearthbook (M). M opens the Pack on the book, E on gear. With the Pack open, E or M swaps faces; the face's
  own key (or Esc, on the book's first page) closes the Pack. Esc inside the book steps back a page first.
- The swap is vertical only. The gear well shrinks toward the bag from its top edge (its contents sink and fade) while
  the book's well grows down from the sheet's top, and the sheet grows up to 44 pt taller, upward, so the bag and hotbar
  never move. The two wells always fill the room with no gap. It uses `motion::smooth`, 0.42 s open and 0.32 s back.
- One slot size everywhere: the Pack's 50 pt slot with a 6 pt gap, nine across. The book's tiles, pages and level snake
  use it. A slot shows its icon and a short tag; names and numbers moved to tooltips. A skill's track is a snake of
  nine to a row (25 levels in three rows).
- Pages change vertically (the new page rises in). The Storage tile is dropped (the bag is always below). The main page
  is the wide Your Profile slot, then rows of 7 (Hearth Level ring in the middle), 3, and 3 (Options, Resume, Waystones).
- The book is drawn by the game through the `Game::book` seam; the Pack owns the panel, glass and swap.

## Not decided
- Whether the book's rows should spread across the full width (they now sit centred in 386 pt of 498).
- Gear and crafting tooltips and the crafting window are unchanged.
