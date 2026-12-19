# Crop sweep script and a clearer ripe tell (19 Dec 2026)

## Made
- `docs/workflow/input-scripts/crop_sweep.input`: sweeps the farm lab's big ripe wheat field (3 rows, about 6 cuts each) with
  shots at the burst, the counter climbing, drops flying in and the counter fading. First person, `hold` (flying) just west
  of the field at eye 184.2 so the camera is above the wheat. `# env: TERRANE_FARM_LAB=1` on the first line.
- `farming_crops.input`: its pose `stand -19 56 4` on seed 7 is now inside a maple crown. It now runs in the farm lab on the
  dry tilled row at z = -6 (`stand 1531.5 181 1019.5 -1.5708 -0.95`), with the env line. Not re-run end to end here.
- Ripe tell clearer (PC run: "5-6 tiny gold squares"): sparkle 0.06 -> 0.1 block, 0.9 -> 1.3 s, lighter colour
  (`crop_fx::GLINT`), up to 4 found a call (was 3).

## The farm lab in input-script runs
- It already works with TERRANE_INPUT: the lab is built by the world thread whenever `TERRANE_FARM_LAB` is set (it is not
  capture-only). What a script needs is the `# env: TERRANE_FARM_LAB=1` first line (the GPU check reads it) or the variable
  on the command line, then `stand` to a lab coordinate (LAB_BASE 1536 180 1024). `farming_wetness.input` was the example.
- Traps found: (1) the game starts in first person: do not press R (it goes on to the FRONT view, which looks back at the
  player and, with a down pitch, at the sky). (2) Standing inside the field puts the camera inside a plant; hover above it.
  (3) `expect count orvale:wheat` reads the Pack only, and wheat goes to the sack first, so it stays 0. The counter in the shots
  is the check.

## Verified (how)
- Ran crop_sweep.input on the cloud box (Xvfb + lavapipe, 400-1000 ms frames): 8 shots, the counter reads +28 Wheat then fades;
  cut channel and outlined drops are visible. Shots: /mnt/project-files/crop-break-feel/sweep/.
- Capture `farm_lab_ripe_close` again: the sparkle squares are plainly bigger and lighter
  (/mnt/project-files/crop-break-feel/farm_lab_ripe_close_v2.png).
- `cargo test --release -p orvale_core crop_fx` 5 pass.

## Not verified
- Timings (100 ms waits) are for a real GPU; on lavapipe a frame is longer than a wait. No hit-stop is visible in stills.
- The hand does not appear in the shots (empty hand, `nobody`); the hit-stop is only felt in motion.
- farming_crops.input was run once, before its `wet_tilled_dirt` check was changed; the changed line was not re-run.

## Next
- Run crop_sweep.input on the PC, then A/B with TERRANE_CROP_FX=off.
