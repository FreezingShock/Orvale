# Game modes, G switcher, Ctrl slide

## Made
- `orvale/mode.rs`: `GameMode` (Survival, Creative, Adventure) with rules (`can_break`, `instant_break`, `can_place`,
  `can_fly`, `uses_stamina`), `ModeLog` and `ModeChanged::message()` for chat system lines.
- App: `App::mode` (read `self.mode.mode()`), `set_mode`, `take_mode_events()` for the chat thread. G opens the quick
  switcher on the next mode; G again moves along; it applies after 1.1 s; Escape cancels. Animated rise, gliding
  highlight, countdown bar, toast. F flies only in Creative (landing always allowed); leaving Creative stops flight.
  Creative sprint costs no stamina.
- `pixel_font.rs`: 5x7 pixel font as HUD quads.
- Movement: Ctrl/C slides from a walk too (threshold 0.6 x sprint speed), and crouch-walks at 40% when not sliding.
  Crouch pose in anim.
- Capture preset `mode_switcher`.

## Verified
- Tests: core, app, orvale pass (new: crouch and walk-slide, mode rules, switcher press/apply/cancel, font).
- Capture of the switcher under Xvfb.

## Not verified
- Not played. Why Ctrl "did not work" was not reproduced; the likely cause was that a slide needed a sprint first.
  If Ctrl still does nothing on the PC, the key itself is not reaching the app (check with C).
- Block breaking does not read the mode yet; the block-edit thread should gate on `self.mode.mode()`.
