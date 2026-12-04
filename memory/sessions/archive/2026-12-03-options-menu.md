# 2026-12-03 Options menu: working Controls, rebindable keys, more settings

- Options now stack the tabs down the left: Graphics, Sound, Controls, Interface, with Back at the bottom. The old row laid the tabs out sideways, so the Controls tab had no width and could not be clicked.
- Controls: each action has a key button. Click it, press a key, and that key is bound. A key already used by another action moves to the old key, so no two actions share one. Esc cancels. Reset keys restores the defaults. Nine actions: walk forward, left, back and right, jump or fly up, crouch or fly down, run, camera view, fly.
- Controls: Invert vertical look flips mouse Y. Mouse sensitivity is unchanged.
- Sound tab: master, music and effects volume, saved as 0 to 100. The game has no sound system yet, so nothing plays; the tab says so.
- Interface tab: menu and HUD size (75% to 150%), applied through egui's zoom factor each frame.
- Settings file: new keys volume (master_volume, music_volume, effects_volume), invert_y, gui_scale and key_<action>. Unknown key names fall back to the default key.
- Capture presets: options_sound, options_controls, options_keys, options_interface, all with +glass or stone.

Verified:
- orvale and terrane_app unit tests pass (key names round-trip, defaults match the old controls, labels, settings round-trip, clamping).
- Ran the game on Xvfb and clicked through Options, Controls and a key button. Pressing J saved key_forward = KeyJ, and Esc cancelled a pending bind without closing the menu.
- Captures of all four tabs checked.

Not verified:
- Walking with a rebound key in the world. The movement code reads the bound key, but I did not walk with it.
- Invert Y, GUI scale and the volume values in play. Invert Y and GUI scale were not checked on screen.
- Windows and macOS builds.
- Brightness is not in this change. It needs a post-process uniform in the renderer, which belongs to the render thread.
