# 2026-12-20 Talk box comes to life (Nate: item 2, low effort)

## Made
- Portrait tab beside the talk box (`talk_box.rs`): the speaker's head and shoulders from `look::portrait`, tinted by trade, breathing, nodding while words type. `Talk.face` carries the face.
- Murmur voice blip once per new page (`Talk::take_blip`, played in `talk_frame` with `villager_voice(1, id)`).
- Lines vary with weather, hour and season (`talk::Sky`, `talk::sky_line`, `Facts.sky`): greeting and every third small talk.
- Capture presets `hud_talk_box_rain|snow|autumn` (use `tools/shot.sh ui`). Pictures in /mnt/project-files/talk-box-life/.

## Verified
- `cargo test -p orvale_core villagers` (51 pass, incl. new sky and blip tests); release build; UI-mode captures looked at (rain).

## Not verified
- Voice blip heard, portrait motion, live weather values on a GPU/PC. Snow and autumn shots taken, not inspected. Scripted walk-in run never got past the title screen headless.

## Next
- Whether the blip should be quieter than the opening voice; portrait blink.
