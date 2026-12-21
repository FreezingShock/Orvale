# Pressure plates (2026-12-17)
Status: accepted (Nate's ask, my calls where he left it open)

- One item per material, two blocks each (up, `_down`). Nine woods, the 33 stones of `blocks::WALLS`, gold, iron. New ids are last of all (`plates::COUNT`).
- Who sets them off: wood = player, villagers, non-hostile animals; stone = anyone; iron = player and villagers only; gold = anyone and holds 4 s (others 1 s). Nate named wood and stone only; gold and iron rules are mine.
- A plate opens the shut door, trapdoor or fence gate on its four sides, and shuts them again after the hold, unless a hand turned them meanwhile. Two plates beside one door keep it open until both let go (`plates::Tracker`).
- A door's shape does not say open or shut, so a plate takes every door beside it to be shut (a door left open by hand gets shut by the plate).
- Recipes: wood 3 planks + 1 stick, stone 2 blocks + 1 stick, gold/iron 2 ingots (all one plate). Plain 2 or 3 of a block clash with sticks and slabs (`recipe_sets::build` drops recipes with equal ingredients).
- The world is fed by the app about 10 times a second (`Cmd::Steppers`), the rules live in orvale_core so tests run with no world.
