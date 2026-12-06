# Pack header and inventory refinement (6 Dec 2026)

## Made
- Pack header now reads "Inventory" or "Hearthbook" with a larger code-drawn icon (bag, flame; `hud/icons.rs`). Titles slide out/in with the vertical swap on the shared motion module. A switch chip (E / M) is the click target. The "Pack" word, Gear/Hearthbook tab row and duplicate Hearthbook line are gone.
- Every Pack slot is drawn with the hotbar's `paint_cell` (bevel, lit top, lined border, rarity edge), inset gold outline via `hotbar::paint_outline`, 2pt hover lift.
- Even 16pt gutters between Gear, preview, Crafting, arrow and result; crafting block centred on the preview.
- Book main page: own header removed, rows reclaimed.

## Verified
- cargo fmt, cargo test --release for terrane_app and orvale_game pass.
- Headless lavapipe captures: hud_grid, hud_book_swap_35/50/58/65/72, hud_book.

## Not verified
- Real GPU feel and timing of the slide; windows shorter than 800pt; Mac build (CI only).

## Next
- PC look at the header slide and slot hover.

## Follow-up (same day)
- Book pages: Esc/Back row removed from the header; breadcrumb stays clean. Back (up one page) and Close (shuts the Pack) are buttons centred at the foot of every page and track. Esc still goes back.
- Skills page: Trained/Top chips moved into the Total Level banner; the seven skills spread across the full width with name and level under each.
- Switch chip sits at the far right on the Hearthbook face (no crafting button there).
