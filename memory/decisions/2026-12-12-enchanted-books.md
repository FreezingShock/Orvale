# Enchanted books and the enchant burst

Status: Decided (my calls in thread "Add enchanted books and enchant burst", 12 Dec 2026; numbers are placeholders)

## Decision
- A book is gear: item `orvale:enchanted_book` on a new `Layer::Book`, with its enchants in `Gear::enchants`. No new
  `Stack` kind, so bag, hotbar, drops, saves and tooltips work unchanged. 16 sites got a `Layer::Book` arm.
- Made at the table by pay-and-bind (`book::bind`): the table's cost plus 2 Wool. No gear needed. Applied at the anvil
  (`book::apply`) by the existing merge rules plus the fit rule. Same price as a merge (`combine_cost`).
- A book can hold several enchants (two books merge like two pieces). Applying skips what does not fit or clashes.
- Cover colour = enchant kind (blue, light purple, red); gem and runes glow. Rarity = best enchant's level colour.
- The burst is three staggered recipes plus a surge ring on `terrane_core::particles`, 168 particles at most. It
  never adds a pool. The sound is the existing `Event::EnchantApply`.
- Icon textures were cached by item key only; a book's key now includes its glint, or every book looked the same.

## Not decided
- Wool as the page cost (Nate may want a real Blank Book recipe). Whether to sell or find books in villages/chests.
- The table and anvil screens: the station thread owns them. The hook functions are in `book.rs`; screens follow its PR.
