# 2026-12-03 Mode toast on the notice stack

- `App::set_mode` now calls `notify(Kind::ModeChange, <mode name>)` once per real change; the switcher's own toast
  is removed (no double toast). The `mode_toast` capture backdates the notice 0.5 s (`notify_at`, now pub(super))
  because a fresh toast is still fading in at the shot.
- Removed the `#[allow(dead_code)]` on `notify` (first caller landed, as TOASTS.md asked).
- Verified: build, app tests, `mode_toast` capture looked at. Not played live.
