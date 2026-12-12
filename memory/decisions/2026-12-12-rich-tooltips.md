# Rich tooltips: sections as data, one painter (12 Dec 2026)

Status: Decided

Nate (12 Dec, mockups at claude.ai/artifact/J4dB39uJiLdrJP7C7gKmAe): more divisions, centred sections, chat-palette colour and
inline icons on every tooltip that was plain text, keeping the existing look.

- Sections are data: `orvale_core::gameplay::tip_blocks::Block` (Title, Text, Plate, Bar, Cells, Pips, Chips, Hint, Swatches,
  Tier). `Content` gains `top` (above the stats), `blocks` (under stats and enchants), `set_blocks` and `stat_max`.
  One painter, `orvale_game::hud_tip_blocks`, lays out and draws them. A new item kind adds a builder in `tip_blocks.rs`,
  never a new painter.
- 1PC set tier (Nate: "1pc twice, 2pc once"): the 1PC row is the piece's own stat (`sets::piece_effect`), so every worn piece
  adds its own; 2PC and 4PC apply once. It replaces the old "Piece:" line. Display is the compact option B (tier rows, lit
  by pieces worn, locked ones dim with a lock). No new set data.
- Companions: the Collections progress bar (`hud_tip_bar`, label LEVEL n), no next-perk bar (Nate), stat rows with a dim `[max +N]`, a titled section per perk (gold open,
  dark grey locked), an at-your-side chip. Lore is centred.
- Enchants: collapsed view keeps the chips and gets a `[SHIFT] enchant details` caption; Shift groups them under Gilded,
  Pact and Enchants titles with level pips and the effect (Pact price already in the effect text).
- Abilities keep the settled title row (gold icon, PRESS X) and the original one-line costs (Nate rejected cost cells, 12 Dec);
  the description is unchanged.
- Plain blocks (beds, wool, stations) show rules and a dye swatch row; the tooltip is 312 wide when it has sections.
