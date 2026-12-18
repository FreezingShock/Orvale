# Garden placeholder had no ground

## Made
- PC run (18 Dec, main 1a85503a): swap 1.5 ms in / 0.5 ms home, all expects PASS, but no ground in the Garden. The
  placeholder plaza on GARDEN_SEED sits near x 179, past the 160 border, so the spawn was in air. Border removed
  until the Garden map (with its own border) replaces the placeholder.

## Verified
- `cargo check -p orvale_core`.

## Not verified
- Not re-run on the PC. Lesson: `wait_near` passes on empty air; a dimension script needs a ground check.

## Next
- Hook garden_layout (#1587) through World::with_blocks (#1589), border back to 160 then.
