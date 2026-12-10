# Drop the TRN2 save reader
## Made
Removed the TRN2 branch, `BlockIds::legacy`, `translate_legacy` and its test from region.rs; updated saves.md and ENGINE_NOTES.md.
## Verified
`cargo check --workspace --all-targets`, `cargo test -p terrane_core -p orvale_core`, drift check strict (Linux).
## Not verified
Not run on a real old save; Windows/Mac builds left to CI.
## Next
None.
