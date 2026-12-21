# 2026-12-21 Guided first hour

## Made
`hub::first_hour` (steps, gifts, gate), First Steps chapter and `Goal::Guide`, village elder (`garden::ELDER`,
`ensure_elder`), elder talk choices, step notices with bound keys, sidebar lead, Hemwheel lock, `guide` save line.

## Verified
`cargo test --release` for `terrane_core` and `orvale_core`. Headless run of `first_hour.input` on lavapipe: elder
stands, talk moves to step 2, notices, sidebar, quest window, wheel shows the Garden locked. Chapter page by capture.

## Not verified
Nothing on a real GPU. Not played through: steps 3 to 10, the practice zombie, skip and resume, save and reload in
the running app, the locked-Garden notice. The hour's timing is a guess. Whether the village has enough ripe crops
for Farming 5.

## Next
Play it on the PC after #1809 merges; tune counts and timing; add village crops if step 9 runs dry.
