# Menu and HUD CPU cost (11 Dec 2026, cloud, headless)

How: Xvfb + lavapipe, seed 7, view distance 2, 4-core box, `TERRANE_AB_UI_TIMING=1`, mean over 300 frames. Wall time (callgrind does not work under the software renderer), noisy, only comparable on the same box.

| Piece | ms per frame | Verdict |
|---|---|---|
| Creative face, before #1023 | 3.67 | Fixed: rebuilt and sorted the whole catalog about 20 times a frame |
| Creative face, after | 0.52 | Done |
| Hearthbook face | 0.25 | Nothing to gain |
| HUD egui run, Pack closed | 1.5 | See below |
| HUD egui run, Pack open (creative) | 5.3 -> 2.2 | |
| egui paint (UI + under layer) | 0.1-0.2 | Nothing to gain |
| Map, chat, toasts, cards, sky label, HUD buttons, sidebar | under 0.25 together | Nothing to gain |

The rest of "HUD egui run" (about 1.3 ms) is egui's own pass work (input, layout, tessellation of the hotbar and plates), not our widgets. It is about 0.5 ms or less on a 13th-gen desktop core. Cutting it 10x would mean replacing egui for the HUD. That is the limit for CPU-side UI.

Limit statement: the CPU side of the menus is now at most about 2 ms a frame (cloud box) and not the cause of the creative menu's 9-17 fps (60-110 ms frames). That cliff is GPU: the whole world pass redrawn every frame plus a full-frame copy and blur under the glass. The fix that works (frozen backdrop, `TERRANE_MENU_BACKDROP`) changes the look (the world stops moving behind a menu), so it waits for Nathan's yes with captures. A look-neutral part, skipping redundant full-frame copies, needs a GPU measurement first.

Not measured: any GPU time. Needs the PC frame log (VERIFY_PLAN section 7 step 4).
