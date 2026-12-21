# Sign editor and sign text polish (17 Dec)

## Made
- Board text: Spectral Bold (the UI's bold face) instead of Marcellus, centred, 8-way outline plus drop shadow in the opposite ink so it reads in sun and shade (`terrane_app/src/sign_view.rs`).
- Editor: centred glass modal over a blurred, cooled world (liquid scrim + sheet), rounded centred line fields, no per-line count (the 15-char limit stays inside `SignEdit`), HUD-style key caps for the hints. `editor_ui` now returns the glass panels; glue in `app/chat_keys.rs`.
- Board writing is not drawn while the box is open (it would sit over the glass).

## Verified (and how)
- `cargo build --release -p orvale_game`; headless Xvfb + lavapipe run of `sign_text.input` (waits stretched): modal and board shots in /mnt/project-files/sign-polish/.

## Not verified
- Real GPU look (blur, outline edges), other woods' ink, wall signs. The script's aim checks fail at software speed (camera drift), not from this change.

## Next
- PC/Mac look check; the key cap is a small copy of the HUD one (game crate owns that one).
