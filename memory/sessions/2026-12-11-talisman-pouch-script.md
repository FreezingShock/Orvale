# Talisman pouch script: shoot the flights mid-air (11 Dec 2026)

## Made
- `talisman_pouch.input`: the two flight shots (`t2_flying`, `t6_out_flying`) are taken 10 frames after the click
  instead of 1. On the PC the first shot showed the die already landed.
- Two retro lessons from #990: frame waits for drag flights on lavapipe, and the HUD hotbar being the first
  `Slot::Hotbar` in `hud.slots`.

## Verified (and how)
- Script parses (same commands as before). The checks are unchanged.

## Not verified
- That 10 frames lands mid-flight on the PC: the landing spring settles in about 0.2 s of game time, so 10 frames is
  mid-flight above about 50 fps. The PC rerun goes through the coordinator.

## Next
- PR 3: Equipment in the Pack and Your Profile.
