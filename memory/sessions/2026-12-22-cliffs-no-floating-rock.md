# Continents: no floating cliff rock

## Made
- `cliffs::joined`: rock not held up within 31 steps of its column's ground is removed, in both styles.
- Tests `cliffs_joined_default` and `cliffs_joined_detailed`: no loose ground block round two seed 7 cliffs.

## Verified (and how)
- Both tests failed first (13,000 to 22,000 loose blocks) and pass now; with cliffs off they passed already.
- `cargo test --release -p terrane_core -p orvale_core`, clippy `-D warnings`, `check_drift.sh --strict`.
- Headless renders at five seed 7 spots show no detached block.
- Timing, 864 chunks at three cliff sites: cliffs off 1.1-1.4 s, before this 2.2-2.7 s, after 3.0-3.9 s.

## Not verified
- Not seen on a real GPU. Seeds 1 and 2026 are not in the test.

## Next
- Nathan's style pick. Make the cliff pass cheaper.

## Lessons
- Block-by-block 3D shapes float
- Count what a removal pass removes: the first version deleted mountainsides.
