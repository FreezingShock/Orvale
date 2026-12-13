# Session: Misc attributes tile (11 Dec 2026)

## Made
- Stat registry: `Group::Misc`; Speed moved from Body to Misc; new stats Magic Find, Respiration, Pressure Resist and
  seven per-skill Wisdom stats. `stats::misc_stats()`. Swing Range colour White.
- Profile page: a Misc slot left of the 3 by 2 grid, centred on the seam between rows (`misc_slot`), sharing
  `slot_face` with the skill slots. Misc subpage through `BookPage::Misc` (`misc_view`), on the generic `attrs_page`.
- `profile_page`: `skill_misc` sprite (sparkle, placeholder art), `misc_hue()` (light purple).

## Verified (and how)
- `cargo test --release -p orvale_core -p orvale_game`: pass. `cargo test --release -p terrane_core --test boundaries`: pass.
- `stats` unit tests: pass, including `every_stat_is_listed_by_exactly_one_category` (now chains `misc_stats()`).
- Captures (headless, Xvfb + lavapipe, seed 7) at gui_scale 1.0, 1.25 and 1.5, in `/mnt/project-files/misc-attributes/`:
  `profile_<scale>.png` and `misc_<scale>.png`. The Misc tile sits on the seam; the Misc page uses 6 columns.

## Not verified
- Real GPU look (lavapipe only). Not checked on the PC or Mac.
- Hover card for the Misc tile (tooltip path) has no capture preset; checked by reading only.
- The drift check reports `painter crates/orvale_game/src/menu/book.rs:tooltip`, which is already on main.

## Next
- Nate to pick: Fishing Speed colour vs Dark Aqua Wisdom; caps (not in code yet); the Enchanting and Carpentry tile
  question; per-material Fortune rows (need the item list).
- Wisdom to be wired into XP gain, if Nate wants it.
