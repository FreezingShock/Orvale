# 2026-12-19 Level-up cards and compact milestone layout

## Made
- Compact card row (slot, name, live rarity-coloured pixel-font count), frame colour on every accent, one-line tier/next row.
- Skill and Hearth level-ups use the shared card; Hearth toast removed (chat line kept). Hooks `Game::skill_level_card`, `profile_level_card`; `tier_card_ui` now takes the profile for the live count.
- PC findings from #1698: plate fades in with the unfold; swap hands over at the folded line.

## Verified
- orvale_core tier_card tests, boundaries test, release build; headless captures of iron, hearth, skill cards.

## Not verified
- Real GPU look and the swap hand-over (PC run needed); `collection_unlock_card.input` not re-run after the layout change; skill cards from real play; beast card count.

## Next
- PC run; consider counts for skill XP and Bestiary kills on the count slot.
