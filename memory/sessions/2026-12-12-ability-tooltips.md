# Ability tooltips: inline icons and Shift expand (12 Dec 2026)

## Made
- `orvale_game/src/hud_tip_rich.rs`: reusable rich tooltip text. Attribute words (Strength, Damage, Intelligence, Mana, Defense, Health, Crit Damage, Cooldown, ...) get their 14x14 icon just before them, word and icon in the same chat colour. Damage = red Strength icon, Mana = aqua Intelligence icon. `reveal` hides the tail without reflow (typing effect). Enchant rows should use `rich`/`paint`/`paint_line`.
- `tip::Ability`: `cost` replaced by `mana: Option<u32>`, new `damage: Option<f32>`.
- Ability section: title row with `[Shift] more/less` hint. Shift toggles open/closed (state persists between tooltips); opening types in the body at 420 chars/s: cooldown + mana on one line, damage line, description.
- Capture hooks: `TERRANE_TIP_EXPAND=1` (start open), `TERRANE_TIP_REVEAL=N` (freeze typing).

## Verified (and how)
- Release build, `cargo test -p orvale_core tip`, boundary test.
- Headless lavapipe captures of preset `hud_tip_sword` with `TERRANE_TIP_DEMO=1`: collapsed, mid-type (40 chars), expanded. Icons land just left of their words.

## Not verified
- Live Shift toggling and typing speed by hand (captures only); real GPU look.
- Shift is also the shift-click modifier, so shift-clicking toggles the section too.

## Next
- Swords thread exposes `orvale_core::sword_ability::of(key)`; whichever PR lands second adds the `ability:` line in `gear_content` and relaxes the `no_item_has_sockets_abilities_or_lore_yet` test.

## Part 2 (Nate, 02:05 UTC)
- Ability title: icon (per-ability glyph via `tip::Ability.icon`) always in the name's gold; trigger is a key cap in the pixel font showing the live bind of `Action::SwordAbility` (`keys::live_label`, published by `Map::publish` at start and on settings apply).
- Shift toggle moved onto the ability divider, centred: `[+]/[-] [SHIFT]` key caps in the pixel font.
- Values (digits, %, s, commas, +/-) in rich text draw in Micro 5 (`number_at`).
- Description highlights never white; colour mockup tags live in TERRANE_TIP_DEMO=2/3/4. Swords thread adds the tags and icon codes to `sword_ability`.
- Verified: build, boundary test, lavapipe captures (/mnt/project-files/ability-tooltips/v2_*.png). Not verified: live rebinding shown in a tooltip.

## Part 3 (Nate, 02:28 UTC)
- Ability section header is a labelled rule like Gemstones ("Ability", "Abilities" when more than one). Shift caps back at the right of the title row. Key cap reads "PRESS X". Icon, name and caps centred on one middle line (ABILITY_ROW_H).
- Verified: build, boundary test, captures v3_states.png.

## Part 4: vertical centring sweep (coordinator, 02:33 UTC)
- Captured hud_tip_ability, hud_tip_stats, hud_tip_enchant, hud_hotbar, hud_pack, hud_book, hud_creative, hud_storage, hud_health_full, hud_title, hud_drops and measured ink against plate rows in pixels (3x zooms mislead the eye).
- Only offender: the ability key cap text sat 1 px high (a -1 nudge); removed. Enchant badges, stat rows, bars, season pill, key pills and the Hearthbook profile card measure centred within 1 px.
