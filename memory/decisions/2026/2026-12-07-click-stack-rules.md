# Click moves in the Pack: left takes or places all, right takes or places one

Status: Accepted (Nate, 7 Dec 2026, in the thread "Add right-click single-item inventory moves").

With an empty hand, a left click takes the whole stack and a right click takes one item. With a stack held by click,
a left click places the whole stack and a right click places one. A held stack has left its slot, so the bag plus the
hand always hold the same items.

Edge cases, decided here:
- One item never swaps with a different item (refused, hand unchanged). A whole stack swaps.
- A merge stops at the 99 stack limit; the rest stays in the hand.
- Gear goes only into the gear slot it fits; the piece it replaces comes into the hand.
- A crafting cell takes a material's kind and never a piece of gear. The hand keeps the material.
- Closing the Pack returns the held stack to the bag, merging first. If the bag has no room, it stays held.
- A right click on worn or bag gear still equips it when the hand is empty (kept from before).
- Creative: a left click still takes a whole stack into the bag; a right click takes one item.
- Shift-click is unchanged.
