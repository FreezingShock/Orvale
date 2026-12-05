# Button stats in the player save (4 Dec 2026)

## Made
- `save::Snapshot` gains `buttons: Ledger`; the codec writes and reads `button key=value` lines (no version bump).
- The window puts the ledger in and out of the snapshot; the separate per-seed button file is no longer written,
  only read once to carry stats over from #285.

## Verified (and how)
- `cargo test -p orvale` (codec round trip now includes button lines), build of `orvale_game`, clippy clean.

## Not verified
- Not run with a real save on Windows or Mac.

## Next
- Hearthbook Skills XP and Hearth Level from button skills; press sound; tiers.
