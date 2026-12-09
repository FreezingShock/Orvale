# Increase player reach and attribute tooltips: session log (8 Dec 2026)

## Made
- Reach is a stat now (`Stat::Reach`, base 7.5 blocks, red, own icon). Break, place, use and the aim outline all read one
  value, sent to the world thread as `Cmd::Reach` each frame. The old constant `REACH = 6.0` in `worker.rs` is gone.
- One category list, `stats::page_stats(skill)`, feeds the Your Profile slot card, its attribute subpage and the header card.
  The General slot used to show a separate four-line list; it now shows the same stats as its subpage.
- Category cards list every stat in their category with its total. Totals replace the old per-level preview on those cards.
- The Your Profile header icon has a card listing every category, in two columns. Its rows are cached in egui memory and
  rebuilt only when the totals' fingerprint changes.
- The attribute grid is five columns wide (was four). With nine General stats, four columns needed three rows, and the third
  row fell off the bottom of the panel and overlapped the header.

## Verified (and how)
- `cargo test -p orvale_core` (583 pass), `cargo test --release -p orvale_game --lib` (12 pass), `cargo test -p terrane_app --lib`
  (259 pass), `cargo test --release -p terrane_core` (boundary guard passes), `cargo fmt --all -- --check` clean.
- Captures on Linux (Xvfb, software GL), in /mnt/project-files/reach-attributes/: the General category card lists all nine
  stats with Reach 7.5; the header card lists every category; the General subpage shows all nine icons.

## Not verified
- Not run on Windows or Mac, and not on a GPU. These captures are software GL only.
- No in-game test of breaking or placing at 7.5 blocks; the reach tests use the stat's base value, not a play session.
- The header card is only seen in a capture; hover on a real pointer is untested.
- Creative mode uses the same reach as survival.

## Next
- Nate decides whether creative gets a longer reach.
- Gear and prefixes that give Reach: none yet.
