# HUD declutter at 1280x720, 1920x1080 and a MacBook Air size

## Made
- Audit of the full HUD (info sidebar #1195, Capsule nameplates #1194, N/M/E/Esc buttons, toasts, XP bar, vitals, level-up
  popup, chat) at 1280x720, 1920x1080 and 1470x956 (Air logical size). Taken on a local merge of main + #1195 + #1196 with a
  throwaway `hud_full` preset (patch in /mnt/project-files/hud-declutter/hud_full_preset.patch; it needs #1195 to land).
- One real overlap found and fixed: from about 1330 to 1700 points wide (every Mac size) the chat lines sat on the vitals
  row (health, stamina, armour) because the stack only cleared the hotbar plate. `chat.rs`: `status_top`, `line_foot`
  lift the stack onto the row when a full-width line could reach it; in the narrow mode the box now rests above the row
  too (it overlapped it before). Test `lines_and_box_clear_the_vitals_row_at_common_sizes` covers 11 window sizes.
- `toast.rs`: under 800 pt tall the stack shows the newest two toasts (older one fades as it glides up), so it stops covering
  the creature nameplate zone. Shot: /mnt/project-files/hud-declutter/toast_cap_1280x720.png (`toast_stack` preset).

## Verified (and how)
- `cargo test --release -p terrane_app chat::` (5 pass). Headless lavapipe captures before and after at 1470x956: lines no
  longer touch the health plate. Shots: /mnt/project-files/hud-declutter/after_*.png.

## Not verified
- Not seen on a real GPU or Mac. Creative and hidden-HUD modes keep the lift (a 42 pt gap in narrow windows).

## Next
- Proposals for the owners of the sidebar and the buttons are in the thread (sidebar height cap on short windows, toast
  stack vs nameplate zone). Land `hud_full` once #1195 and #1196 merge.
