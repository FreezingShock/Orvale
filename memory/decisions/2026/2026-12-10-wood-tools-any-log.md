# Wood tools take any log, one recipe each

Status: decided (10 Dec 2026, thread "Merge wood tool recipes into one", Nate). Supersedes the per-log wood tool
recipes in `2026-12-10-recipe-links-and-sets.md` (the "Every log makes the wood tools" bullet).

## Decisions

- **One recipe per wood tool.** The wood pickaxe, axe and shovel each have one book entry. Its log ingredient is
  `inventory::ANY_LOG` (`orvale:any_log`), not a single log kind.
- **Any log is a group, not a stored item.** `inventory::LOG_KINDS` lists the seven log kinds (oak first). The bag's
  `count` and `take_material` expand `ANY_LOG` over them, so `has_all`, `take_all`, `craftable` and the suggestions
  all work unchanged. `ANY_LOG` can never be added to the bag.
- **Grid matching.** `recipe::accepts(ingredient, held)` lets an `ANY_LOG` ingredient take any log kind. The Pack grid
  adds different log kinds into one count, so a birch log and an oak log together make a wood pickaxe. A grid fill
  puts the log kind the bag holds most of into its cell.
- **Scope.** Only the three wood tools use the group. Stone and iron tools still ask for `orvale:oak_log`, as before.
  The wood sword and hoe still take sticks.
- **Family removed.** `recipe_sets` no longer makes per-log copies of the wood tools (`OTHER_LOGS` and the loop are
  gone). The "no two recipes share an ingredient set" test still holds.
- **Display.** `kind_name(ANY_LOG)` is "Any Log". The viewer shows the oak log icon for the group.
