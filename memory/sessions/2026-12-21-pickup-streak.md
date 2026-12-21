# Pickup streak and burst (21 Dec 2026)

## Made
- `terrane_app/src/hud/streak.rs` replaces `hud/fly_in.rs` and the `Gains` tally in `crop_fx.rs`. A streak ends 1 s after its last
  gain, winds up for 0.28 s (a gain still saves it), then bursts. `gain_feed.rs` keeps only the outlined number.
- `Hud::pick_up` records which hotbar slot, bag or sack took how many (`streak::Dest`); `share` splits the icons by largest
  remainder, at least one for each place. Slots pop as icons land; the bag and sack buttons knock.
- A cap on icons in the air (setting `pickup_icons`, Options, Interface, "Pickup burst icons": Off, 16, 32, 48, 64). Streaks ending
  together share the room; one with no room holds its wind-up until icons land.
- Opening the Pack clears the streaks. A streak hidden for 3 s is dropped.
- Preset `hud_pickup_t<ms>` replays a fixed run, so stills are exact on a slow machine.

## Verified
- Unit tests: shares, landing places, cap never passed, six streaks at once, wind-up rescue, cap 0, hidden HUD, settings round trip.
- Looked at stills on lavapipe at 0, 1230, 1420, 1700, 2000 and 2250 ms: count, wind-up, burst, flight, slot pop, bag knock.
- CPU a frame, 64 icons, 4-core cloud box, release: 0.0036 ms against 0.0163 ms for the old flight (run and paint only,
  no tessellation). The old code looked its texture up by a built string for every icon; a burst is now one mesh and one lookup.
- Follow-up: `pickup_streak.input` throws and picks up 64 real chests; seen on lavapipe: +64, shake, 64-icon burst, flight to key 9 and the
  bag button, no items lost. The streak now reads the app clock, so `TERRANE_FIXED_CLOCK=1` works for it.

- PC (RTX 3060 Ti, real GPU, stills): count, shake, burst, flight and landing look right and sharp. Streak code 0.001 ms a frame; bench 0.0029 ms.
- The village moved (#1843) and put trees on the scripts' spot, so both scripts and the preset now use the drop lab plate.

## Not verified
- Whole-frame time of a burst on the PC: `pickup_streak_time.input` prints it; not run there yet.
- Never watched live; judged from stills.

## Next
- Ctrl+Q never throws a stack: `mods_match` in `keys.rs` wants Ctrl to match the bind exactly, and Drop is bound to plain Q. Not fixed here.
- Nate's feel pass: `HOLD`, `RELEASE`, `FLIGHT`, `SIDE` in `streak.rs`. No sound on the burst or the landings yet.
