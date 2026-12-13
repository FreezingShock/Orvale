# Talismans: their own item type, a slotless bag, families

Status: Decided (Nate, 11 Dec 2026, thread "Build talismans and equipment")

Supersedes the talisman lines of `2026/2026-12-05-skill-unlocks-and-caps.md` (no slot limit, counted from anywhere)
and the "Talisman" naming of the four trinket slots in `2026-12-07-gear-and-trinket-slots.md`.

## Decision
- Talismans are their own item layer (`Layer::Talisman`), split from the four Equipment slots. Necklace, Cloak, Belt
  and Gloves stay worn gear, shown as "Equipment". The Seedling Charm is a talisman now.
- A talisman counts while it is in the Talismans bag, anywhere in the Pack's bag, or in the hand.
- Families: each talisman has a family and a rank. Only the best rank of a family counts; the same talisman twice
  counts once.
- The Talismans bag has no slots. It keeps its talismans sorted (rarest first, then family, then rank) and holds 12 to
  start. Later upgrades add 3 at a time (not built yet).
- Two models are shared on purpose and tinted: the Sigil (one per attribute, the attribute's glyph in its colour) and
  the Crest (one per skill, a shield in the skill's colour). Every other family has its own model; ranks add metal
  and glow to the same shape.
- Heirlooms are not reworked yet.

## Where
- Data and rules: `crates/orvale_core/src/gameplay/talisman.rs`. Items: `data::ITEMS` (`talisman(...)` rows).
- Models: `crates/orvale_core/src/talisman_forge.rs`.
- Stats: `stats::talisman_parts`, `Source::Talisman` in breakdowns.
- Save: `talisman <item> <prefix|->` and `talisman_room <n>` lines (no version bump; older builds skip them).
