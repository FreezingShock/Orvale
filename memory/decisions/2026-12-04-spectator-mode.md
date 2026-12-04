# Spectator mode (2026-12-04)

Status: Decided (Nathan, 4 Dec 2026: "add spectator mode that can go through walls").

- Spectator is the fourth game mode, after Survival, Creative and Adventure. It is in the G switcher (last card) and
  `/gamemode spectator`.
- It flies with no collision (through blocks), first person only, with no player body, no hand and no hotbar.
- It cannot break, place, pick up drops, open the Pack, drop items, or switch camera views. F and a double tap of
  jump do nothing, since flight is fixed on.
- Engine side: `terrane_core::player::Player::noclip` (existing free-flight flag, previously test-only) is now set by
  the app for Spectator. The engine has no game names; the mode rules live in `crates/orvale/src/mode.rs`.
- Rules are on `GameMode`: `can_fly`, `flight_locked`, `no_clip`, `can_interact`, `shows_body`, `uses_stamina`.
  The app applies them in `App::apply_mode_body` (`app/switcher.rs`) on every mode change and on capture poses.
- Capture preset `spectator_inside`: the eye 2.5 blocks under the plaza paving, inside the terrain (seed 7).
