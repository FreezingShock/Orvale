# 2026-12-04: title button icons move with the hover lift (thread `claude/title-chunks`)

## Made
- `menu/widgets.rs`: `button_lead` stores the face rect (after the hover lift and press) in egui temp data. New
  `face_rect(&Response)` reads it back. Falls back to `resp.rect` if missing.
- `menu/title.rs`: Play, Options and Quit draw their icons (and the shadow) on `face_rect`, not on the unlifted `rect`.
  These are the only three buttons that use `button_icon`.

## Verified
- `cargo build -p terrane_app` clean. Headless capture `preset:title+hover+glass`: the Options icon sits on the lifted face,
  level with its label.

## Not verified
- The lift animation on the PC (the capture is the forced hover pose, which skips the animation).
