# Enchanting: pick-your-enchant table, Pact and Gilded kinds, Ward and Fall Guard

Status: Decided (my calls in thread "Design and add enchantments", 12 Dec 2026, on Nate's ask for "innovative decisions
like adding stats, making certain enchants reduce damage"; numbers are placeholders for a playtest)

## Decision
- 28 enchants with Orvale names (`gameplay/enchant.rs`, table in `docs/game/ENCHANTING.md`). Most add stats through
  the existing stat lines as a new source, `stats::Source::Enchant`.
- The table lists every enchant that fits; the player picks enchant and level (SkyBlock style), no random offers.
- Three kinds: Normal (stack; anvil can reach one past the table cap), Pact (one per piece, a bonus with a minus),
  Gilded (one per piece, Enchanting 35, the skill's existing milestone). Groups replace each other (Bulwark/Sanctum).
- Two new stats cut damage and are live now: Ward (percent off every hit, cap 60%) and Fall Guard (percent off falls,
  cap 80%), applied in `health::fall_loss` / `health::warded`.
- Enchanting trains at the table: XP per enchant, scaled by Enchanting Wisdom, stored on `Profile::enchanting`
  (`enchanting <xp>` save line). Skill level opens enchant levels (+4 per level, Gilded +3) and gives 1% surge chance
  per level (lands one level higher). The skill's bonus text is now "+1% surge chance".
- Costs use materials that drop now: Lapis always, Gem Dust from IV, Diamond for Gilded, Redspark Dust for Pacts.
- Saves: a gear line may end in one enchant word (`orvale:keenedge*5,orvale:siphon*2`). No version bump.
- The table and anvil UI belong to the thread "Add crafting table, anvil and enchanting table"; they call
  `table_rows`, `cost`, `can_apply`, `apply`, `combine_preview`, `combine`, `combine_cost`, `glint`.

## Not decided
- Enchanted books (anvil merges need two of the same item until then). Fishing-rod enchant waits for a rod item.
- Enchant particle bursts wait for the shared particle system (swords thread) to land on main.
