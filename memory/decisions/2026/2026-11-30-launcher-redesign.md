# Launcher redesign: one round button, sheets, cached feed

Status: Decided

**Decision:** The launcher is a borderless egui (glow) window with one round button in the centre. It shows
Play when origin/main is not ahead (or the check is offline), and Update in the same place when it is behind.
Play is locked while behind. Settings and the update feed open as side sheets that slide in from the right.

**Why:** Nathan asked for something more professional and less light: a circular Play, animations, a sleeker
cairn that matches the Marcellus title, settings hidden behind a panel, and an Updates section with the latest
update on the main screen and a full feed that loads as the user scrolls.

**How to apply:**
- Keep the feed cache (`history.tsv` in the config folder) so the list shows offline.
- The feed loads 20 entries at a time, when the view comes within 120 px of the end.
- Keep the V-sync explanation line out. The setting is wired now.
- Only the launcher uses egui. The game's in-game text decision belongs to the pause-menu thread.
