# 2026-12-03 Unified flight (keeps the body)

- Flying no longer forces a first-person camera or hides the dwarf: it uses the current R view and camera collision.
- One flight system: double-tap Space (or F) toggles in Creative; Space rises; Shift or C sinks; left Ctrl sprint-flies; Tab boosts (6x).
- Momentum: holding a direction builds up to +60% over ~2.5 s; velocity eases in and coasts to a stop when released.
- Flight pose in the animator (Motion.flying): hover with paddling legs, stretched dive at speed, tips up when climbing.
- Verified: core tests (incl. momentum/coast), app tests, release build, `dwarf_flight` capture looked at.
- Not verified: not played live; double-tap timing (0.3 s) and feel untested by Nathan.
