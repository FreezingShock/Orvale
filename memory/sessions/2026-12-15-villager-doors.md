# Villagers: doors, motion clip (2026-12-15)

## Made
- Villagers open doors across their path and shut them behind (sim::doors, creatures::World::door, Cmd::SwingDoor).
- Talk aim box padded 0.25 so a villager stepping aside still hears the click.
- Script verb face_crowd; script villagers_motion.input (walk, wave, talk frames).

## Verified
- Unit test a_door_on_the_way_is_opened_and_shut_behind; villager tests; boundary guard; headless clip shows walk, wave, talk card.

## Not verified
- Doors in a generated village house, live; job-claim shot in the clip (the bin placement in the script missed).

## Next
- Job work at blocks; redo claim shot.
