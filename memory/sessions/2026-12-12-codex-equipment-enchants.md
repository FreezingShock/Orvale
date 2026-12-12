# Codex: Equipment, Companions, Enchants, Reforges, World pages (12 Dec 2026)

## Made
- codexdump: every tooltip section the game draws (tip_blocks Block, enchant chips, ability, lore, gems, set tiers, stat max); new tables enchants (per level text, badge rarity, cost, unlock), prefixes (grade, weight, bonus by rarity), talismans, equipment, companions; three demo pieces with forced enchants and a prefix.
- template: tooltip body in Chakra Petch (as #1090), renders all rich sections; new pages Equipment (talisman families + equipment ladder), Companions, Enchants (kind filter, roman badges, books), Reforges (grade filter, roll share), World (sheep, zombie, skeleton, beds/wool, stations, sword abilities, water, animated damage numbers); Tooltips page shows real sections instead of a proposal; nav labels shortened so 14 pages fit.
- Published to the Codex artifact.

## Verified
- codexdump builds and runs; Playwright load of every new page with no console errors; screenshots checked (desktop + phone).

## Not verified
- World page text is hand-written from PRs and memory, not generated; it will not follow balance changes by itself.

## Next
- Generate the World facts (creature numbers, ability numbers) from orvale_core tables when they are reachable.
