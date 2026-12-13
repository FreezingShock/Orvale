# Pouch shift-click flight starts at the Pack's cell (11 Dec 2026)

## Made
- `hud::pouch_shift` found the source slot's rectangle with the first match in `hud.slots`. For a hotbar cell that is
  the HUD hotbar under the glass (drawn before the Pack), so a shift-click from the Pack's hotbar row flew in from the
  bottom of the screen. It now takes the last match, the Pack's own cell (the out-flight already did).
- Test `a_shift_click_into_the_pouch_flies_from_the_packs_cell_not_the_hud_hotbar`.

## Verified (and how)
- The new test fails without the fix and passes with it. `cargo test -p terrane_app --lib -- hud` (121 passed).
- `talisman_pouch.input` on lavapipe: 8 of 8 checks pass (at 1 fps the 10-frame shot shows it already landed).

## Not verified
- The PC shot of `t2_flying` mid-flight: the coordinator reruns it after merge.

## Next
- None for this fix.
