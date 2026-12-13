# Tooltip and UI consistency audit (13 Dec 2026)

Method: `cargo run --release -p orvale_core --bin codexdump` exports the real `tip::Content` of all 563 creative items.
Read for wording, tags, footers and sections. Not seen on a GPU; the painters were not audited by eye.

## Fixed in this PR (data and wording)

| Finding | Fix |
| --- | --- |
| 27 materials wore a wrong family tag: every dye, Hide, Antler, Bone Meal and the meats said WOOL; every fish said PEARL; Arrow, Fertilizer, Sap, Seeds, Fishing Rod said OAK; Bucket, Shears said IRON; XP bottle said GEMS | `tip::material_tag`: DYE, FOOD, DROP, FERTILIZER, TOOL, AMMO, XP; others keep their family |
| Spears said "SWORD" in the footer | `kind::kind` says SPEAR |
| Talisman family title was in a different word order from the item: "Crest Combat", "Crest General" (the item is Hearth Crest), "Sigil Speed" | `tip_blocks::family_name`: "Combat Crest", "Hearth Crest", "Speed Sigil" |
| Single-rank families (Sigils, Seedling Charm) said "Only your best rank in the family counts" with no ranks | Say "A duplicate counts once." |
| Oak Bow had no tag and no line; Arrow had no line | Bow: RANGED tag and a damage-by-stage line from `bow::BOWS`; Arrow: AMMO and "Ammo for any bow." |

## Open, not fixed (needs Nate or a thread that owns the file)

1. Oak Axe (a Chop-action item wired into the parked press system, ChopPower and ~30 test sites; it breaks nothing, see `breaking.rs`) beside Wood Axe (the real break tool). Not unified yet: needs the press system decision first.
2. Done in this PR: raw food says how to cook it, cooked food says nothing eats it yet.
3. Spears show Reach as a stat but no line says "first poke reaches further"; swords and spears read the same.
4. The Enchanted Book hint has no key pill while the station hints say RIGHT CLICK. Beds use the same plain hint, so left as is.
5. Dyes, Hide, Antler, Bone Meal have no lore or use line. Wait for the bestiary and dye threads (PRs #1294, #1297 add more materials; they fall back to their family tag until they add a `material_tag` row).
6. Banners are not in the creative catalogue export (check whether that is intended).
7. `menu/book.rs` `tooltip` is still the one painter kept in `drift-baseline.txt`.
8. Painters (hud_tip*.rs) were not checked on a real GPU. Needs one PC capture of: spear, bow, arrow, dye, sigil and crest tips.
