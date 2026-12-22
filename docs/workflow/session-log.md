# Session log template

Copy into `memory/sessions/<YYYY-MM-DD>-<slug>.md` (CLAUDE.md). Keep it short; the index command lists it by title.

```
# <Title> (<date>)

## Brief            <- building or layout work only; see docs/world/BUILDING.md section 0
- History: one sentence.
- Palette: 3 wall, 2 roof, 2 trim, 1 accent (block names).
- Silhouette: roof shape, outline breakers, the one asymmetry.
- Interior: the job and 4 to 6 named pieces with facing.
- Approach: facing, path to the door, clear yard.

## Made
## Verified (and how)      <- tests run, captures taken (paths in /mnt/project-files/<slug>/), what each showed
## Not verified            <- say plainly: not seen, not on a GPU, camera in a tree, and so on
## Next
## Lessons          <- required on code PRs: "- <lesson added or doc fixed>" or "- none: <why>"
```

For a building: the Verified section lists the `tools/snap_site.sh` views seen and any "skipped" views. A site with a skipped view is not finished.
