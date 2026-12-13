# Orvale release notes: draft for the next release

Status: DRAFT. Not tagged or published. Covers 13 Dec 2026 merges (#1253 to #1306, about 50). Pick the tag and date when Nate publishes.
Not seen running on a real GPU unless a line says so; green CI means it compiles.

## New things to find
- **Foxes** roam the world (#1278).
- **Leather armour and spears** (#1280). Sugarcane, paper and leather books (#1297). Bone meal and bone blocks (#1296).
- **Enemy levels**: hostile mobs scale by distance from spawn, with level-gated drops (#1283).
- **Talismans**: Compass and Bell talismans, second families for Foraging, Mining and Fishing, a War Horn and Skep family, a recipe for every talisman, and each sigil family and crest has its own 3D shape (#1286, #1292, #1290, #1276). The Talismans bag grows with Enchanting.
- **Enchanting**: the table now trains the Enchanting skill with XP feedback and a level bar (#1274), and can bind enchants to a book (#1300).
- **Dye bottles** and a redrawn bluebell (#1275).
- **Game mode switcher** overhaul: glyph cards, more keys, a G button (#1285).
- **Collections**: 39 more entries (stones, woods, flowers, farm) (#1293). Collection stat rewards now really apply (#1295).

## World and water
- Mountain knolls break up terraced valley sides; deltas need open sea (#1273). Delta fans, cascading steep reaches, ragged valley sides (#1259).
- Stream heads start as a trickle (#1289). Inland ground below sea level is filled (#1301). Forest floor only where trees can stand (#1284).
- Waterfalls ("Falls v2"): softer see-through foam, fuller foam at small drops, farther drops foam, no white sheet from low angles (#1265, #1269, #1261, #1299). No hair-lines (#1282). Blurry swell-crest dots removed from still water (#1287).
- Thin fog banks for high and distant views (#1264); aerial haze steps back under a morning fog bank (#1262).

## Fixes
- Ground streaks when flying up (#1255, #1257).
- Cactus: breaking one breaks every cactus stacked above it (#1279).
- Sign writing has a shadow so it reads in sun and shade (#1281).
- Player model hides when the camera is inside it (#1270).
- Tooltip tags, spear kind and talisman family titles fixed (#1306). Wood armour recipes and item sources audited (#1291).

## Speed (picture unchanged unless noted)
- World generation shares computed surfaces across threads: -17% work, identical output (#1268). Ground corners memoised, 2.9x faster (#1253). World plan built once at launch (#1256).
- GPU skinning for figures is now on by default after the PC check (#1254, #1271). Instanced particles, about 7x less CPU (#1267, toggle). Drops draw 5x cheaper (#1263). Cloud cache on by default (#1266). Particle pool trimmed every frame (#1258).
- Toggle to run world and pool threads below normal priority (#1288).
- Most merges no longer restart the launcher (orvale_shell split, #1260).

## Internal (omit from public notes if you like)
- Thread start docs trimmed (#1302). HUD pass timers (#1272, #1277). Codex World page refreshed (#1304).
