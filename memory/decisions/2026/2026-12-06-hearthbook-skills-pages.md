# Hearthbook Skills pages: seven skills, 50 levels, breadcrumb

Status: Accepted (Nate, 6 Dec 2026, in the "Rebuild the Hearthbook Skills pages" thread).

## Decision

- The Skills page lists seven skills: Combat, Mining, Foraging, Farming, Fishing, Enchanting, Carpentry. Five sit in the top
  row and two are centred below it.
- Each skill has its own page. The page's header slot at the top middle shows the skill, its level and its blurb. A switcher
  opens levels 1 to 25 or 26 to 50. The levels run as a snake of five-slot rows.
- Every Hearthbook page shows a breadcrumb (Hearthbook > Skills > Mining). Parent crumbs are links.
- Each skill has its own icon. Enchanting uses a new tome sprite and Carpentry a new hammer sprite. The other five reuse
  their tools.

## What this does not change, and why

- The pad still has six buttons (`buttons::Skill`: General, Farming, Foraging, Mining, Combat, Fishing). The pad, its chain,
  the save layout and the button models all depend on those six, so widening the enum belongs to the pad's own work.
- General is a pad family, not a skill, so it is not on the Skills page. Its presses still count toward Hearth Level.
- Enchanting and Carpentry have no button and no XP source, so they stay at level 0. Their tooltips say they train once
  their systems exist.

## Open for Nate

- Do Enchanting and Carpentry get their own pad buttons, and in what chain position?
- Does General stay a pad button, or become pad-wide with no skill page?

## Where it lives

- Data: `crates/orvale_core/src/hub/skills.rs` (`HubSkill`, `overview`, `track`, levels).
- Menu: `crates/orvale_game/src/menu/hub.rs` (`header` breadcrumb, `page_rows`, `track_view`).
- Capture presets: `hub_skills`, `hub_track_<skill>` and `hub_track_<skill>_2` (`terrane_app/src/capture.rs` routes `hub_*`
  to the spawn view; the menu reads the page from the name).
