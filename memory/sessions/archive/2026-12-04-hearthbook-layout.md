# 2026-12-04 Hearthbook main screen layout

- Main screen reorganised into centred rows (Nathan): Hearth Level wide slot alone on top; Profile, Skills, Collections, Recipe Book, Quests, Storage; Companions, Talismans, Workbench (centre), Heirlooms, Calendar; a blank row; Resume, Options, Waystones.
- Layout lives in `hub_cell_mins`, shared by drawing and tests.
- "M close Esc back" replaced by keycap hints (current binding, hover/press states, click closes).
- Verified: cargo test (66 pass incl. every tile opens at 1280x720, 1920x1080, 1024x768); lavapipe capture at 1280x720. Not yet seen on the GPU.
