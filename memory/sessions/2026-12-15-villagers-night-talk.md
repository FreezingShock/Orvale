# Villagers: night, beds, talk (2026-12-15)

## Made
- Bed claims, night walk home or to a roofed cell, sleeping pose, wake on threat or dawn (sim.rs, sites.rs beds).
- Talk topics and lines (talk.rs), right-click talk (`crowd_talk`), name plates and speech cards (crowd::bubbles_ui).
- Preset villagers_talk.

## Verified
- orvale_core villager tests (24 pass, incl. sleep, zombie wakes sleeper, talk), boundary guard, release build.
- Headless capture villagers_talk: plates, typed card, fading card.

## Not verified
- Sleep and night walk live in a generated village; doors (villagers may pass through door cells); GPU look; Mac.

## Next
- Voice events from the sound thread; doors; richer job behaviour; night capture preset.
