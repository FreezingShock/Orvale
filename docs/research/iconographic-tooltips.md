# Iconographic vs Orvale tooltips: gap analysis

Status: research only. No code changed. Mockups: `/mnt/project-files/iconographic/mockups_sheet.png` (HTML source `mockups.html` beside it).

## 1. Licence first

Iconographic (github.com/meowdding/iconographic) has a LICENSE.md reading "Copyright © 2025 Meowdding. All Rights Reserved." Nothing in it may be copied into Orvale: no code, no art, no textures. This doc records ideas only. Every idea below is to be reimplemented in Orvale's own Rust, with code-drawn art (CLAUDE.md: no image texture files).

Iconographic is a Minecraft SkyBlock mod (Kotlin/Gradle, per the repo's build files; the page does not name the language). It targets Hypixel SkyBlock item tooltips. I reviewed it read-only from its public page. I could not read its `src` tree (the GitHub API is outside this session's repo scope), so claims about its internals are limited to what the README and public page show.

## 2. Orvale's tooltip pipeline (as it is on main)

- Content: `crates/orvale_core/src/gameplay/tip.rs`. `content(stack)` returns name, `lines`, `stat_lines` (stat, value), optional `set` section, `tags`, and `footer`. Pure text, tested.
- Footer: `gameplay/kind.rs` gives "RARITY KIND" in caps (e.g. "COMMON AXE").
- Rarity: `gameplay/rarity.rs`. Five tiers (Common to Legendary), colours in `theme.rs`.
- Stat rows and sets: `orvale_core/src/stats.rs` (`gear_lines`, `set_section`, `SetRow`), `profile_page.rs::tint` for stat colours.
- Drawing: `crates/terrane_app/src/hud/mod.rs::show_tip` (constants `TIP_WIDTH` 264, `TIP_PAD` 14, `TIP_LINE_H` 20). Plate: `terrane_app/src/menu/plate.rs::tooltip_plate` (chamfered panel, drop shade, outline and inner border in the rarity colour).
- Height: computed up front from line counts, then clamped to the screen.

## 3. What Orvale does well (keep)

- Content and drawing are split. The rules are testable without a GPU (e.g. `no_tooltip_shows_a_stack_count`).
- One plate for every tooltip (hotbar, Pack, creative, Collections, Recipe Book, shrine), so the look is consistent.
- Set bonuses are data (`sets.rs`), not hard-coded text.

## 4. Gap analysis

| Area | Iconographic (idea) | Orvale today | Gap and suggested change |
|---|---|---|---|
| Header | Item preview beside a title, with the rarity tinted | Title at 22 px, no preview | Add a 44 px preview square tinted to rarity, and a smaller 17 px title. |
| Pills | Labelled tags in the header | Caps tags stacked above the footer | Move tier, kind and prefix or set into pills in the header. Keep the footer as rarity and kind. |
| Rarity marks | Stars for top rarities | Colour only | Stars for Legendary only. Do not add more tiers without Nate's call. |
| Stat rows | Icon, name, dotted leader, value | Already close: icon, name, dotted leader, value in cream | Colour the value by stat (+value), not all cream. Keep the dotted leader. |
| Breakdowns | Value with a bracketed split | Not shown | Show base and bonus, e.g. "+34 (+24 base, +10 Swift)". Needs the split from `stats.rs`. |
| Sections | Rules between groups | One rule before stats, one before set | Add a rule before each group (stats, set, tags). |
| Set bonus | Each bonus row with its own icon | Text rows, one icon | Show 2pc and 4pc as separate rows with their stat icon, and a progress bar for worn pieces. |
| Layout process | Width fixed, height from content | Same (`show_tip`) | No change. Orvale already sizes height from line counts. |
| Art | Icon sprites | Code-drawn sprites (`sprites::color`) | Keep. Code-generated art is the project rule. |

## 5. Mockups

`mockups_sheet.png` shows six real Orvale items in the new layout: Oak Axe (Common tool), Sunbrass Sword (Legendary, tier 8, with a Swift prefix), Slate Helmet (Uncommon set piece with 2pc and 4pc rows), Gem Dust (Rare material), Oak Log (Common block), Hearth Cloak (Epic charm). Rarity colours and stat tints come from the code.

Limits, stated plainly:
- The mockups are HTML, not Orvale's egui code. Pixel spacing will differ from the game.
- Values are illustrative. The "+34 (+24 base, +10 Swift)" split and the 2pc/4pc progress bar are my design, not existing code.
- The rarity of tier 4 to 8 items is not in what I read. The sword's "Legendary" label is an assumption.
- Nothing has been seen running in the game. A headless capture through Orvale's own UI is the next step (see section 6).

## 6. Integration list (for the tooltip thread, after Nate approves)

1. Add a rarity-tinted preview square and smaller title to `show_tip` (`hud/mod.rs`).
2. Add tier, kind and prefix or set as header pills; keep the footer.
3. Stars for Legendary in the header (no other tiers).
4. Colour stat values by their stat tint, not cream.
5. Breakdown rows: base and bonus split from `stats.rs`, in brackets.
6. A rule before each group; the set section gets 2pc and 4pc rows with icons and a worn-piece bar.
7. Tests in `tip.rs` for each new line (the content rules), and a headless capture preset for the visual check.

Not for this thread: any change to the tooltip code. The "Add stat attributes with in-text icons" thread owns that code and receives this list.

## 7. Open questions for Nate

- Stars on Legendary only, or on Epic too?
- Breakdown format: brackets as in the mockup, or a second line?
- Set progress bar: wanted, or too busy?
