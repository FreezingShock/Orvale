# Fast loop for tooltip and Hearthbook page tweaks

Use a capture **preset**, not a scripted click-through, and put every shot in one launch.

```sh
cd /tmp/cap   # any scratch folder: pictures go to ./captures
TERRANE_CAPTURE='preset:hud_book_bestiary_undead+tip1,hud_book_reward_tier_zombie_2' \
  xvfb-run -a -s "-screen 0 1280x720x24" /path/to/target/release/terrane_app 7
```

`hud_book_bestiary_undead+tip0` already holds Zombie Tier IV (72 kills) with its tooltip open; `hud_book_reward_tier_zombie_4` is its tier page.
Preset names are in `docs/REFERENCE.md` (Hearthbook row: `hud_book_<page>`, `+tipN` holds slot N's tooltip,
`hud_book_reward_tier_<creature>_<n>` is a tier page). Settings: `XDG_CONFIG_HOME=<dir with orvale/settings.txt: cheats = true>`.

Measured on the Linux container (lavapipe, 15 Dec 2026, same build):
- scripted click-through (`TERRANE_INPUT`, 3 shots incl. a summon and kills): **95 s**.
- preset launch, 2 shots (family-page tooltip + tier page): **about 45 s**, and each extra shot in the same launch costs a few seconds.
- view distance 2 gave 40 s; the default view distance was 45 s, so it is not worth setting. Do not raise it: 12 took 184 s.

What stays slow: the world still loads before the book is drawn (window, shaders, first chunks). A capture mode that draws only the
book without a world is not built; it would take the loop to a few seconds.
Use a script only when the state needs real input (kills, clicks, hover over a slot the presets do not hold).
