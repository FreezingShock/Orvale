# Crash test hook (10 Dec 2026)

## Made
- `terrane_app/src/test_fault.rs`: `TERRANE_TEST_PANIC=1` panics, `=device_lost` destroys the wgpu device then calls it. Fires once at the first "settled" frame (after the world loads). Unset does nothing.

## Verified
- Builds on Linux (release, orvale_game).

## Not verified
- Never seen firing: a 60 s lavapipe run with a seed argument stayed at the menu, so the hook did not trigger. Whether wgpu 30 turns the destroyed-device call into a panic is unknown; a fallback panic fires after 500 ms either way.

## Next
- PC run: start a world with each value and check the launcher's crash card (headline for device_lost should be "The graphics card stopped responding" only if the text contains "device lost" or "is lost"; the fallback text will show as Unknown).
