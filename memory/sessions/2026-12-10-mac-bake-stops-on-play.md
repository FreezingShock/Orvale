# Session: Mac slowdown and crash, panorama bake beside the game

**Made**
- The launcher starts a panorama bake on every launch while the current version's set is incomplete. The bake runs the
  game in capture mode at 1320x900 for five presets, for up to 15 minutes, while the launcher is open. Nothing stopped
  it when the player pressed Play, so two game processes ran at once.
- Play now calls `panorama::stop_for_play()`, which stops a running bake. The next launch bakes again.

**Evidence (Nate's MacBook Air, M2, 8 GB, 10 Dec)**
- `target/panoramas/bake-0.7` is left over with no finished set, so the bake for 0.7 never completed.
- `crash_log.txt` has a winit panic at 10:24, the same time as that bake folder. The machine probably crashed during it,
  so the bake's cleanup never ran.
- The settings file has `auto_update = false`. Updates still happen on each launch, because `update_and_run.sh` runs
  `git switch main` and `git pull --ff-only`.

**Verified**
- `cargo fmt --check` passes. `cargo test -p orvale_launcher` passes (6 tests).
- Not run on the Mac with the game. The stop path is not covered by a test.

**Not verified**
- That this is the whole cause of 0-5 fps or the crash. The 8 GB memory budget and integrated-GPU settings may also matter.
- A stop may take up to 0.5 s to land, so the game can start a moment before the bake is killed.

**Next**
- On the Mac, confirm the bake stops when Play is pressed, and that one game window runs at a time.
- Decide whether 8 GB Macs should skip the automatic bake entirely.
