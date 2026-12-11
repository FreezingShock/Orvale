# In-memory stat XP in milli-XP (7 Dec 2026)

## Made
- `Profile.stat_xp` is `Vec<u64>` in milli-XP (1 XP = 1000). `XP_SCALE` and `to_milli` live in `gameplay/profile.rs`; the codec re-exports `XP_SCALE`.
- `Profile::xp(key)` still returns `f64` (XP), so every UI read compiles unchanged.
- `xp_by_index()` returns a `Vec<f64>` copy (XP); `xp_milli_by_index()` returns the exact `&[u64]`, which the save writes.
- Gains (`+=`), `set_level` and `restore_progress` round to milli-XP at the point they are added, and add with saturation.
- `hub/mod.rs` one closure adjusted for the owned `f64` from `xp_by_index()`.

## Verified
- `tools/quiet.sh core-tests cargo test --release -p orvale_core`: all pass, 0 warnings.
- `cargo fmt --all -- --check`: clean.
- `cargo check --release -p terrane_app --no-default-features`: passes.
- `savebench` (4-core Linux box): encode file 38-41 us, decode 50-53 us, against 44 and 46 us before. Within run-to-run noise.

## Not verified
- Game build on Windows and Mac (CI will build them). `orvale_game` does not build in the sandbox (no ALSA headers).
- Real saves: a v4 save's XP reads back the same, checked by the existing round-trip tests only.

## Not done
- Dirty tracking: not done, on purpose. A full encode costs about 40 us every 30 s, so the gain is negligible, while a missed mutation path would silently lose progress. See the plan doc section 4.
