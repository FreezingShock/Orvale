# Session: bottom-right HUD buttons (6 Dec 2026)

## Made
- The bottom-right Hearthbook flame became three clickable buttons: Hearthbook (key M), Pack (E), pause menu (Esc). Each shows its key under it.
- Engine seam: `Game::hud_buttons` replaces `hub_button` and returns a `HudAct` when a button is clicked. The window (`app/input.rs` `hud_clicked`) does what the key does.
- Game side: `orvale_game/src/menu/hub.rs` draws the buttons with the existing raised plate, gold edge on hover, sink on press, and vector icons for Pack and pause.
- Buttons are hidden while menus are open and while the HUD is hidden.

## Verified (and how)
- `cargo build` and `cargo test -p terrane_core -p terrane_app -p orvale_game` pass (Linux).
- Headless capture on Xvfb with software Vulkan (lavapipe): `preset:hud_hotbar,hud_pack`. Screenshots in /mnt/project-files/hud-buttons/.

## Not verified
- Not run on Windows or Mac, and not seen on a real GPU.
- Clicks not tested by hand. Clicks only register when the cursor is free (Pack, pause, hub open); while the mouse is locked for looking, the buttons show but cannot be clicked.
- The Pack icon reads a little like a padlock. It is a placeholder for the inventory overhaul.
- The Esc button's pause menu was not captured.

## Next
- Hearthbook and Pack overhaul (Nate's next step): replace these buttons' icons and actions with the integrated system.
- Decide whether the HUD should free the cursor while the Hearthbook or Pack is shown, so the buttons can be clicked from play.

## Follow-up (same PR)
- Hearthbook and Pack icons are now drawn in code (`pixel_icon` in `orvale_game/src/menu/hub.rs`: a shape test per cell, a rim colour and a fill), not the old sprite and vector shapes. Pause icon unchanged.
- Recaptured headless: /mnt/project-files/hud-buttons/hud_hotbar_v2.png. The flame still reads a little like a flask at this size; a bigger pixel size would help.
