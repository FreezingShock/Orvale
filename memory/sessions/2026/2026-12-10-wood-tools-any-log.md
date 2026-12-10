# Session: merge wood tool recipes

## Made
- Wood pickaxe, axe and shovel: one recipe each, taking `ANY_LOG` (any log kind). Per-log copies removed.
- Group support in inventory count/take, recipe grid matching, fill, craftable and unlocks.

## Verified (and how)
- `tools/quiet.sh core-test cargo test -p orvale_core`: 747 passed, 0 failed, 1 ignored (Linux container).
- New tests: one recipe per wood tool that takes any log; mixed log kinds in the grid make a pickaxe; a shovel takes
  logs of two kinds; a grid fill picks the kind the bag holds most.

## Not verified
- The game binary (`orvale_game`) does not build in this Linux container (alsa-sys build script fails). Windows and
  Mac CI are the first build check. No screenshot of the Hearthbook recipe page with "Any Log" yet.

## Next
- Look at the wood tool card in the Hearthbook viewer on the PC. The ingredient shows the oak log icon, labelled "Any Log".
