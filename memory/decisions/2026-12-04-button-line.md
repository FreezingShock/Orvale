# Button line at the hub

Status: accepted (Nathan, 4 Dec 2026)

- Six buttons: Farming, Foraging, Mining, Combat, Fishing, General (Nathan picked his five skills plus General over
  the old Chop/Mine/Forage/Fish/Fight/Craft actions). The old `gameplay::Action` enum is untouched for now.
- Each press gains its own stat and spends the previous button's stat; General is free; a short press is refused.
- The line stands on a new pad just east of the spawn plaza (dx 14..38, dz 0..6), plinths north, plates south.
- Stats and attributes are separate lists. Buttons only touch stats.
- Right-click, hold, step on the plate and stand on it all press. One shared clock: one press per 0.25 s, total.
- Ledger saved per world seed in the config folder.
Doc: docs/game/BUTTONS.md.
