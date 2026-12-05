# W12: Overdraw A/B with cullcount

Wave 3, after #284 (the `cullcount` bin) merges. Goal: measure whether drawing fewer hidden faces or sorting nearest-first
saves GPU time, and decide with numbers.

## Owns
- `crates/terrane_core/src/bin/cullcount.rs` (after #284)
- A toggle in `crates/terrane_app/src/render/` (one new `TERRANE_*` env read, not a new render path)
- Session log only for the numbers. Do not edit `docs/engine/PERFORMANCE.md`; W04 owns speed notes there. Write your
  result in the session log and let the coordinator add it.

## Background
`TERRANE_SORT_OPAQUE` is off by default (#289). #287 added nearest-first sorting, #294 wrote the draw order once. The open
question is whether the sort or the cull saves real GPU time on the PC.

## Steps
1. Run `cullcount` on the standard views (`far_view`, `plaza`, `forest_wide`) at seed 7. Write face and overdraw counts for each.
2. Add an A/B switch (env var) that turns the sort on or off in the same build. Do not change the default.
3. On the PC (W03 checks must be done), run the same views with the switch on and off with `TERRANE_CAPTURE_HOLD` and the frame
   log. Record the median frame time for each.
4. Decide: if sorting saves over 10 percent on the far views, propose turning it on in a decision file. If not, leave it off
   and write the numbers in the session log.

## Tests
- `cargo test --release -p terrane_core`
- `cargo test -p terrane_core --test boundaries`

## Capture
The same presets on and off. The pictures must be the same (the sort does not change what is shown, only the order).

## Done when
Two sets of numbers from the PC, and a decision (turn on, or leave off) written up.

## Not in scope
Changing the default without Nate's OK.
