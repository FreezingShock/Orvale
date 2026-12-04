# Hearthbook: the central game menu

Status: built (first pass, 4 Dec 2026). M opens it in the world; Esc steps back a page, then closes.

One hub screen, organised the way a hub menu in this genre is (structure only; names, art and look are Orvale's):

- **Profile banner** at the top: Hearth Level, its bar, season and time.
- **Journey:** Skills, Collections, Recipe Book, Hearth Level, Quests, Calendar.
- **Belongings:** Workbench (crafting and reforges), Storage, Companions (pets), Talismans.
- **Roads:** Waystones (warps), Heirlooms (prestige).

Every tile has its own 12×12 pixel icon in the Orvale palette, a badge with live progress, and a bevelled
plate tooltip that unrolls, fades and slides in (0.18 s). Every tile opens the same page template: back chip,
icon, title, chips, then sections of cards (title, tag, text, optional progress bar; locked cards dim with a lock).

Look: the sheet is liquid glass (style 1); everything on it is the plate style (style 2).

**Hearth Level** is the one level across the game: Hearth XP from stat levels (10 each), new materials (5),
collection tiers (15) and gear worn (20); 100 XP per level. Numbers are placeholders.

Code: data and page content in `crates/orvale/src/hub.rs` (no drawing, tested); drawing in
`crates/terrane_app/src/menu/hub.rs`. Systems that are not built (quests, pets, warps, prestige, calendar clock)
show their designed content as locked cards. The game has no live player profile yet, so the hub shows a fresh
one in play; capture presets (`spawn+hub`, `spawn+hub+hub_tip`, `spawn+hub_<page>`) use a sample profile.
