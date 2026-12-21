# Crop break feel, tier 1 (19 Dec 2026)

## Made
- `orvale_core::crop_fx`: `burst` (leaf bits in the block colour plus seed specks, gold on a ripe crop, at most 14 particles on
  the one particle system), `ripe_glint`, `sample` (ripe crops in front of the player), `Gains` (stacked "+N Item" counter).
- Break (`Msg::Broke` in `app/frame.rs`): a crop or cherry bush gets `crop_fx::burst` instead of the stone-like debris; a
  ripe one also freezes the first-person hand for 0.032 s (`Hand::hit_stop`, about two frames). No screen shake.
- Ripe tell: `Cmd::Ripe` / `Msg::Ripe` (worker), asked four times a second from `App::ripe_tell`, up to 3 pale gold
  sparkles a call over ripe crops 1.5-11 blocks ahead.
- Drop stream (`hud/mod.rs`): drops that start flying in one frame leave 22 ms apart (up to 0.22 s), and each path swings out
  sideways by up to 0.45 blocks (`Flight::bend`, from the drop's phase). Motion logic only; `draw_drops` untouched.
- Gain counter: `Hud::gains` fed from `pick_up` (what really reached the sack or bag, so a full bag adds nothing);
  `hud/gain_feed.rs` paints up to 3 lines right of the crosshair, held 1.4 s after the last gain, fade 0.5 s.
- Toggle `TERRANE_CROP_FX=off` (burst, hit-stop, sparkle). Pickup tick that climbs in pitch already existed
  (`pickup_fx::Chain`, `ItemPickupRise`, three steps); it now fires per drop of a stream.

## Verified (how)
- `cargo test --release -p orvale_core crop_fx` (5 pass); `cargo test --release -p terrane_app hud::` 136 pass, including
  `drop_stress`: spawned = bag + ground + overflow, worst frame step/pick/draw ms equal to main within noise
  (20/s x 40: pick 0.06 vs 0.09, draw 0.44 vs 0.33; run to run noise on the cloud box).
- `cargo build --release -p orvale_game` compiles on Linux.

## Added after the first push: sound and a preset
- `Sound::Crop(0..8)` (grain, root, tall corn, bush, each young and ripe; keys 244-251, `limit::KEYS` 252):
  `voices::crop` rustle + pop + snap on the existing synth parts, ripe ones fuller (seed rattle, tail, gain x1.3).
  `sound::crop_cut(block)` picks it; `app/frame.rs` plays it instead of `Break(Plant)` when `TERRANE_CROP_FX` is on.
- Capture preset `farm_lab_ripe_close` (ripe wheat at arm's length). In a capture the ripe look runs every 0.08 s so one still
  frame shows the tell busy; play stays at 0.25 s. The tell is visible there as small pale gold squares among the stalks:
  /mnt/project-files/crop-break-feel/farm_lab_ripe_close.png (lavapipe, not a real GPU).
- Tests: `cargo test --release -p orvale_core sound::` 42 pass (names, keys, no clipping, ripe fuller than young).

## Not verified
- The sparkle is faint and small on lavapipe; its look on a real GPU is unchecked. Burst, hit-stop and counter were never seen in play (a break needs input). Needs a PC run:
  `TERRANE_INPUT` script that cuts a ripe row, plus a look at gold sparkle size and counter position.
- Windows and Mac builds only by CI. The new break sounds were never heard (synthesised, only tested for shape, level and keys).

## Next
- If the sparkle is too faint or too busy on the GPU, tune `ripe_glint` size/opacity and `TRIES`.
- Tier 2 (sweep combo, wider hoe swing, instant replant) is a separate ask.
