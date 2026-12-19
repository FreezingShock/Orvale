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

## Not verified
- Not seen running: the farm lab capture (`farm_lab_big_field_close`) showed no sparkle on lavapipe, so the ripe tell's look
  is unchecked. Burst, hit-stop and counter were never seen in play (a break needs input). Needs a PC run:
  `TERRANE_INPUT` script that cuts a ripe row, plus a look at gold sparkle size and counter position.
- Windows and Mac builds only by CI. The gameplay "pop" is the existing pickup tick; no new sound asset was added.

## Next
- If the sparkle is too faint or too busy on the GPU, tune `ripe_glint` size/opacity and `TRIES`.
- Tier 2 (sweep combo, wider hoe swing, instant replant) is a separate ask.
