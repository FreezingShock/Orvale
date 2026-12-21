# 2026-12-20 Garden villagers and the talk box

## Made
- `orvale_core::villagers::dialogue`: conversation rules (pages, typing, Shift skip, 3 choices, goodbye, hand-in outcome).
- `orvale_core::villagers::garden`: five fixed posts, three repeatable crop quests (wheat, barley, corn), questline
  opening (Old Fennick), market (Isabel), `Temper` (Roam, Still, Potter).
- `sim.rs`: `Villagers::at_posts`, `populate_posts`, `listen`, `set_progress`; Still/Potter idle branch; progress kept
  while the people unload.
- App: `Hud::talk`, `talk_frame`, `talk_key` (1-3, Shift, Esc), `talk_outcome` (take crops, pay Marks, open shop),
  Garden senses (no stations/beds/barrels), Garden Growers trade without a barrel. `Game::talk_ui` draws it.
- Script `docs/workflow/input-scripts/garden_talk.input`.

## Verified (and how)
- `cargo test -p orvale_core --lib villagers` (dialogue, garden posts on Plaza/Path ground, quests), boundary guard.
- `cargo check -p orvale_game`.

## Not verified
- Real-GPU look of the talk box and the villagers standing in the Garden (headless lavapipe shots in the home village show the box working; the Garden walk-in did not swap headless, so the Garden posts were not seen).
- Quest state is not saved (memory only).

## Next
- Quest menu and system upgrade; Old Fennick's questline continues there and quests get a save.
- Voice lines per choice from the sound thread.

## Fix (same day)
- PC GPU check found no Garden villagers: `World::surface` reads the home world's generated height (~y 60), far below
  the Garden island (~y 131), so `populate_posts` never found ground and waited forever. Posts now take their height
  from `garden_layout::column` (`post_ground`), also for potterers' short walks.
