# Lighting and colour audit, 12 Dec 2026

Scope: time of day, season and weather against the Orvale look (sunset palette, fog into sky colour, blue-purple shade never black, leaves and grass sharing one colour per biome).
Method: 52 headless captures (960x540, seed 7, Mesa lavapipe, so **not seen on a real GPU**), four scenes, plus a pixel scan of every frame.
Build: main at 469b772 plus the open weather PR #1123 merged locally (one trivial conflict in `frame.rs`, not pushed), because weather is not on main yet.
Contact sheets (not in the repo, public): `/mnt/project-files/lighting-audit/` (`times.jpg`, `seasons.jpg`, `weather.jpg`; columns are meadow aerial, forest edge, village plaza, underwater).
Presets: `plants_meadow`, `forest_edge`, `spawn`, `underwater`, with `+d=` (12 spring, 36 summer, 60 autumn, 84 winter) `+h=` and `+wx=`.

## Verdict

No outright bugs. Across all 52 frames: pure black pixels (luma under 6) 0.0%, no NaN or hot pixels, no visible banding in sky gradients (about 75 distinct steps per 100 rows). Highlights only clip in the village summer noon (0.7%). The look holds in the village and forest at every time and weather. The weak spots are taste calls, listed below as choices.

## Findings (all need Nate's choice; none fixed)

| # | Where | What I saw | Numbers |
| --- | --- | --- | --- |
| 1 | Meadow aerial, summer, 17:30 to 23:00 | Ground goes dull olive-green and murky. No golden light on the grass at golden hour, and the night shade is green, not blue-purple (the village at the same hour is a lovely purple). | mean luma 58 at 17:30, 35 at 23:00; 10.7% of pixels under luma 20 at night; darkest 5% is (10,16,25) |
| 2 | Underwater, dusk and night | The view is one flat teal; seabed and caustics vanish. Not black, but nothing to read. | 19:30 and 23:00: red-channel std 1.3, mean (14,40,53) |
| 3 | Forest edge, big oak crown, every season | Crown is olive-brown while nearby grass is yellow-green and the left trees dark green. Spring and summer look the same. Possible break of "leaves and grass share one colour per biome". | Not proven: the crown may be a different biome tint. Needs a block-level check |
| 4 | Village plaza ground, every season | Ground reads near white and speckled at noon, so the plaza looks washed-out and snowy even in summer. | 0.7% of pixels above luma 245 (the only clipping in the set) |
| 5 | Rain and storm | Sky and fog are grey-lavender: on palette but flat. Village saturation falls 0.25 to 0.23, storm mean luma 100 vs 129 clear. Not the warm sunset feel. | rain luma 112, storm 100 |
| 6 | Winter, meadow aerial | Everything is one pale lavender, little form. Shade is blue-purple as wanted, but contrast is low. | sat 0.29, mean luma 109 |
| 7 | Forest edge noon | Darkest shade is warm brown (36,25,26), not blue-purple. Likely dirt and trunk colour, not the shade pass. | dark5 (36,25,26) |

Good: dawn and dusk sky in forest and village, village night (lanterns and stars), autumn leaves, snow in the village, underwater by day, rainbow-free storm sky still readable.

## Choices for Nate

1. Meadow evening and night: (a) warm the ground at golden hour and tint night shade blue-purple, same as the village (recommended); (b) leave it, as an aerial view is not the normal view; (c) only fix night.
2. Underwater night: (a) add a faint lift (minimum light) so the seabed shows (recommended); (b) leave dark for mood.
3. Oak crown colour: (a) first find out if it is a different biome tint (cheap check), then match grass to leaves (recommended); (b) leave.
4. Plaza ground: (a) darken and warm the plaza stone so it stops reading as snow (recommended); (b) leave.
5. Rain and storm: (a) keep the grey but add a warm-lavender tint to the fog and a little more saturation (recommended); (b) leave.

Before and after images will come with whichever fixes Nate picks; each is a look change, so none was made here.

## Not verified

Real GPU (PC) look; seeds other than 7; other biomes (desert, steppe, snow); the golden-hour sun angle at other latitudes of the year; gamma on a real monitor; a block-level leaf and grass colour comparison.
