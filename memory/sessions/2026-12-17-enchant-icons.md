# Enchant look on icons (17 Dec 2026)

## Made
- Hotbar, inventory and every other `paint_icon` slot now show the held enchant look on enchanted gear: a rarity-coloured outline round the icon's shape (mask drawn at eight offsets under the icon) and the fill glint (the old sweeping shimmer, now in rarity colour, replacing the single violet).
- Both follow the two Options toggles (Enchant outline, Enchant glint). `model::set_shine_parts` now stores them in an atomic (`shine_parts()`), read by held items and icons.
- Rarity sparkles are unchanged.

## Verified
- Release build, fx tests; UI captures `hud_iconfx_hotbar_t300`, `hud_iconfx_pack_t300/t1500` (zoom in /mnt/project-files/held-enchant-glint/icons_zoom.png).

## Not verified
- Real GPU; toggles flipped off on screen; other icon surfaces (Hearthbook pages, tier cards) beyond the shared `paint_icon`.

## Next
- Outline width is `rect.width()*0.05` clamped to 1..2.6 pt; tune if it crowds small slots.
