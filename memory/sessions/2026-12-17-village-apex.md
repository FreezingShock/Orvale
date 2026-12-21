# Miller roof apex (2026-12-17)
## Made
A one-block hip apex over an odd square plan gets a roof block under it so it no longer floats (audit finding at the miller).
## Verified
cargo test -p orvale_core -p terrane_core passes (1259).
## Not verified
Not seen on screen; the audit's snow cell at (20,14,-49) (a snow drift on a tree) is not a house block.
## Next
Re-run the audit after merge; keep double-checking interiors.
