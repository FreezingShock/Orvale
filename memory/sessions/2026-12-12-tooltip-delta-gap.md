# Tooltip delta gap and red arrows (12 Dec 2026)

## Made
- The delta column now starts 4 pt after the row's amount (arrows line up in one column), arrow then number 3 pt apart. Column width = widest number, so the tooltip no longer carries dead space on the right.
- Only the delta number flashes at arrival; the arrow stays pure chat green or red (PC check saw a pale loss arrow).

## Verified (and how)
- Release build, headless script `tooltip_compare.input` on lavapipe; before and after of the armour compare read side by side.

## Not verified
- Real-GPU look of the red arrow; Mac and Windows builds are CI.

## Next
- None.
