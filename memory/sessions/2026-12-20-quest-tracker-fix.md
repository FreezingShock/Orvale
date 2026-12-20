# Quest tracker fix and script verbs (20 Dec 2026)

## Made
- Sidebar tracker now lists a taken (or pinned) Garden errand: its goal is the crop in the bag, so wheat 10 -> 22 shows the rising arrow without a quest pin (`info_side.rs`, `quests_shown`). Unit test added.
- Errand cards on the Quests page are clickable and pin/unpin (flag when pinned). `Errand.key`, `quests::known_key`; `qtrack` restore accepts errand keys.
- Script verbs: `quest track <key>`, `quest open <key>`, `expect pinned <key|none>` (helpers live in `app/mod.rs`, a listed boundary file; script.rs stays free of the game name). Example: `docs/workflow/input-scripts/quests_track.input`.

## Verified
- core 1433, game 42, terrane_app 420 tests pass; boundary guard passes.
- Ran quests_track.input headless (lavapipe): 3 expect checks PASS; sidebar shots show Hallie's Wheat 10/32 then 22/32 with the arrow; quest window opens on the key.

## Not verified
- Real-GPU look. Scripted clicks on chain nodes still lose to slow frames (egui drops a press held over 0.8 s): use the verbs, or mouse move/wait/mouse down/up.
- Taken state with real villagers (headless run pinned the errand instead).

## Next
- PC rerun of the wheat errand with Hallie taking it.
