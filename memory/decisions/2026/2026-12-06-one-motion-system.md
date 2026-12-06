# 6 Dec 2026: One motion system for every open, close and slide

Status: Accepted (Nate, 6 Dec: "make it all one system", every element animated, polished, cheaper).

## Decision
- Every open, close, slide and reveal in the menus and HUD takes its timing from `terrane_ui::motion`: the durations
  (`FAST` 0.12 s, `BASE` 0.24 s, `SLOW` 0.5 s, `CLOSE` 0.16 s, `STAGGER` 0.03 s), the easings (`out_cubic`, `in_cubic`,
  `out_back`, `smooth`), `Tween`, `stagger` and `spring`.
- `Tween` plays forward or back from where it is. A reversed open carries on from its current place, so presses never
  restart a move (spammable, interruptible). A move that is at rest asks for no frames.
- Menus and HUD step their motions once a frame with the real `dt`. Captures pose a motion at a fixed point instead.
- The module is pure maths with no egui and no game names (`terrane_ui`), so it stays inside the engine boundary.

## Consequences
- F3 panel closes in 0.24 s (was 0.35 s). Its open stays 0.5 s.
- The Pack rises and fades on open and closes on the shared close time. Before, it appeared and vanished at once.
- The crafting window slides in on the shared open time. It still closes at once with the Pack.
- Hearthbook open, close, page slide and Hearth ring run on `Tween` (same times as before). The pause morph runs on
  `motion::spring` (same constants).
