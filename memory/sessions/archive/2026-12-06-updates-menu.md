# Session 6 Dec 2026: Updates menu revamp (game and launcher)

## Made
- `orvale_core::history`: the git log now carries the ref decorations, so each commit knows its `vX.Y.Z` tag
  (`Commit.tag`). A bundled snapshot `data/updates.tsv` (386 commits) feeds the game, which has no git.
  `scripts/write_updates.sh` regenerates it.
- `orvale_core::updates` (new): groups commits into milestones (0.2 holds 0.2.0 to 0.2.10), newest first. Each
  tag closes the changes since the one before it. Unreleased changes come first. Each milestone gets a theme (accent
  colour, name, code-drawn motif) by its place in a six-theme list. The motif shapes are plain data (`icon_prims`), so
  both UIs paint the same mark.
- Game: the title screen has an Updates button between Options and Quit (stacked-chevron icon). The version plate
  still opens it. The old one-card-per-release pages are replaced by one scrolling Updates page (`Page::Updates`).
- Game: opening Options or Updates from the title keeps the title's panorama view (`Menu::on_title_backdrop`), so
  the background does not move when either opens.
- Launcher: the Updates sheet draws the same groups, theme and motif, with the same per-change lines (title, hash,
  date, PR).

## Verified (and how)
- `cargo test -p orvale_core --lib`: 348 passed, 1 ignored (includes new tests for tag parsing, grouping, themes, icons,
  and the bundled snapshot).
- `cargo build` of orvale_game and orvale_launcher: clean.
- Headless capture on Xvfb with software GL (`TERRANE_CAPTURE=preset:title,versions,options`): the title shows four
  buttons, and the Updates page groups 0.2.0 with its patch tags. Pictures: `/mnt/project-files/updates-menu/`.

## Not verified
- The launcher UI was built but not run or captured (it needs a window and a GPU; not checked here).
- The title background staying still when Options or Updates opens is set in code (`on_title_backdrop`). The capture
  presets open those pages without a title back, so no capture checks it. Check on the PC.
- Motif shapes were checked only in the capture above. The Anvil and Star shapes are filled as fans from their middle.
- Only a GPU run shows real rendering; a software capture can miss GPU-only faults.

## Next
- Run `scripts/write_updates.sh` after the merge that should show in the game's Updates screen.
- Add a capture preset that opens Options from the title, to check the background does not move.
