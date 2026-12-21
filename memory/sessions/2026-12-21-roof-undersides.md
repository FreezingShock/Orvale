# Roof undersides on the sheds and the well

## Made
- `farmsteads.rs`: the Garden sheds and the well go through `roof::with_undersides`.
- `audit_buildings.rs`: the roof audit now fails on any roof stair above the drip edge with open air under it (it
  used to report only stairs that had another stair on top, so the sheds and well passed). The village has the same
  check in `village.rs` (`roof_audit`).

## Verified
- The new check fails on the old sheds and well (104 cells) and passes with the fix; full `orvale_core` tests pass.
- Software before and after captures of one shed.

## Not verified
- GPU look on the PC or Mac.

## Next
- Nothing open. The bare bottom edge row is deliberate (Nate, 21 Dec).
