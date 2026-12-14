# 2026-12-14 Right-click equip for talismans and companions

## Made
- `orvale_core::gameplay::quick_equip`: right-click with a talisman or companion in the selected hotbar slot puts it in the Talismans bag or Companions pen. Same family: a higher rank swaps in and the old one returns to the hand slot; same piece or lower rank is refused. Full bag/pen refuses (nothing moves). Companions: duplicates refused, the new one comes to your side. Creative keeps the hand and hands nothing back. 8 unit tests.
- Toast figures: `terrane_core::toast::Chip` (generic icon code, colour, text) via `Stack::push_chips`; `terrane_app::toast` draws the stat glyph in its colour and the amount in green/red. Kinds `Equipped` and `EquipRefused` in `notice.rs`. A swap adds a chat line ("details in chat").
- App glue: `App::quick_equip` (notify.rs), called from `on_place` before the door/bed/place logic (a door or bed under the aim keeps its click). Equip sound.
- Script `quick_equip.input` and `expect bag talismans|companions <n>`.

## Verified
- Core tests: 1082 pass; terrane_core 363 pass.
- `quick_equip.input` under xvfb + lavapipe: 9/9 checks pass; toast shots in /mnt/project-files/quick-equip/.

## Not verified
- Real GPU look (toast width, chip alignment at other resolutions).
- Mac build (not run here). CI covers it.

## Next
- Deltas read "what the piece adds", not a net change: a talisman already in the Pack counts, so equipping does not change totals by itself.
- Wire a bag-upgrade toast if Nate wants one.
