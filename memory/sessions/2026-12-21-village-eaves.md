# Village eaves: no upside-down row under the drip edge (21 Dec 2026)

## Made
- Removed the underside stairs under the village gable drip edge (front and back), added by #1805. Nate's pinned comment.
- Gable-end overhang lining inside the walls' depth stays, as before #1805.

## Verified (and how)
- `cargo test --release -p orvale_core`; cloud capture of the farmhouse from the pinned view.

## Not verified
- No PC or Mac GPU run.

## Follow-up (same day, Nate)
- No upside-down row under any Garden drip edge either: the kit skips it, and `with_undersides` skips a stair with no
  next stair down the slope (barns, grower home, festival stage).
- `Gable::bracket_at`: an upside-down stair under each overhanging ridge-beam end, in the village and the Garden.
  Four tests that asserted drip-row twins now assert the new rule.
- Before and after close-ups: `/mnt/project-files/kit-everywhere/gable_bracket_before_after.png`.
- Audit covers kit gables only, not hand-built roofs.
