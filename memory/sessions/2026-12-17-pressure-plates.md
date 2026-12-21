# Pressure plates (2026-12-17)
## Made
`orvale_core/src/plates.rs`: 44 plates (9 woods, 33 stones, gold, iron) in an up and a pressed state, code art, rules (`Kind`, `Who`, `Tracker`, `Live`), recipes, a lab (`TERRANE_PLATE_LAB`, preset `plate_lab`). Worker `Cmd::Steppers` and `App::plates_frame` feed who stands where. Script `docs/workflow/input-scripts/plate_step.input`.
## Verified
Unit tests (rules with a mock world, every state, recipes, id layout) and `cargo test --release -p terrane_core -p orvale_core`. Headless: `plate_step.input` passed twice (door shut, open on the plate, shut after stepping off), shots in /mnt/project-files/pressure-plates/. Lab shots of woods, stones, metals.
## Not verified
Real GPU look. Villagers, animals and hostiles stepping on plates in the real game (only the player was run). Trapdoor and fence gate opening in the real world (unit-tested through a mock, same call as a use). No click sound. A saved world with a pressed plate keeps it down until something steps on it again.
## Next
Village placement (plates inside and outside each house door, in the village's wood): needs `village.rs` (house door at lz 0, lx w/2; plate cells lz -1 and lz 1, dy 1), owned by the village threads. A click sound; Hearthbook source text.
