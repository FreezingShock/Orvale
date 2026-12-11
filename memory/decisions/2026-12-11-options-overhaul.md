# Options overhaul: tabs, presets, Performance tab, inline search

Status: accepted (Nate asked for it, 11 Dec 2026)

- Five tabs with code-drawn icons: Graphics, Performance, Sound, Controls, Interface. The page header wears the sliders mark, not the cairn.
- Every plain setting is one `Def` in `menu/options.rs` (tab, group, label, search words, tip, `draw`). The tabs and the search draw the same control, so a search result is the setting itself, grouped by tab; only hits from other menus (recipes) stay links.
- Graphics starts with Low, Medium, High from `orvale_core::graphics_preset` (the launcher's own bundles); the row reads Custom when one of the five values is changed by hand.
- Performance holds the cost switches. Read-at-start ones (god rays, half-resolution sky, ground blend, block pixel art, GPU timer, mesh threads) are saved in settings and applied as environment variables by `Settings::perf_env` in `app::run` when the variable is not already set. Cloud quality, frame cap and the battery saver stay live.
- A choice row whose choices do not fit beside the label puts the label on its own line (the "Sh..." cut-off on Minimap shape).
- Not verified: real GPU look (PC/Mac), the Mac and 175/200% scale (the scale thread owns those).
