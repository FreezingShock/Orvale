# Button skills matter in play (4 Dec 2026)

## Made
- `buttons::perks`: Double Ore (+4%/lvl, Mining), Double Crop (+4%, Farming), Foraging Speed (+4%) and Double Log
  (+2%, Foraging), Fishing Speed (+3%, shown only), XP Increase (+2%, Combat, shown only).
- Breaks roll extra main drops by block material (stone/metal, plant, wood); `Hud::broke_n` spawns the stack.
- `Mining::wood_speed` shortens wood break time.
- Hearthbook Profile shows all six attributes; Skills tooltips list each skill's attributes.

## Verified (and how)
- `cargo test -p orvale`: drop math (zero, whole hundreds, average over 20k rolls, replay), perk growth,
  Foraging Speed break timing. Headless captures of Profile and Skills pages.

## Not verified
- Not played: extra drops and faster wood not seen in a real session.

## Next
- Real ore blocks so Double Ore has ores to act on; fishing and enemy systems for the last two attributes.
