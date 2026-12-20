# Sack of Sacks button and pickups flying in (20 Dec 2026)

## Made
- A seventh HUD button (bottom right, after Conjure) with the Sack of Sacks glyph E0B2. It has no key; click opens the Pack on the book and turns it to the Sack of Sacks page (`HudAct::Sacks`, `Game::book_open_sacks`, `Book::open_sacks`). Plates went 38 to 34 points so the row is no wider than before.
- Pickup flight (`terrane_app/src/hud/fly_in.rs`, generic over the icon key): `Hud::pick_up` records, per drop, how many items a sack took and how many the Pack took. Each pickup throws at most 64 icons, split by that share (a place that took anything gets at least one icon), 160 in the air at most. Icons start under the crosshair, start slow, sag and swing in on a bend, shrink and fade as they slip behind the sack button or the hotbar panel. They draw on the Background layer so the HUD plates sit over them. Landings knock the sack button down 2 points and light it (`KNOCK_ID`, read back next frame).
- Toggle `TERRANE_PICKUP_FLY=off`. Script `docs/workflow/input-scripts/sack_fly.input`.

## Verified
- Builds (debug and release), `cargo test -p terrane_app fly_in` (2 tests: split shares, caps), boundary guard, fmt.
- Capture: the button row shows seven plates, the new one with no key cap.

## Not verified
- The flight itself was never seen: lavapipe runs 600 to 1250 ms a frame, too slow to catch the 0.6 s flight. Needs the PC GPU check. Unchecked: whether icons read as heavy, whether the hotbar covers them, the click opening the Sack of Sacks page.
- At 1280 wide the Map button already overlapped the level strip beside the hotbar before this change; it still does.
- Perf not benched (at most 160 small quads while flying).

## Next
- PC look at the flight, tune stagger, swing and landing size. Maybe give the sack button a key.
