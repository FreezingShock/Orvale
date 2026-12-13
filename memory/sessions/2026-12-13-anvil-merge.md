# Anvil merge (book or twin) for XP levels, and /xp

## Made
- `station::merge_quote/merge/merge_levels` (`MergeQuote`, `MergeError`): a book onto gear (`book::preview/apply`)
  or two of the same piece (`enchant::combine*`), costing `combine_cost` items plus XP levels (one per enchant level
  raised, at least one). Used piece is consumed.
- Anvil menu: with a piece picked, clicking a book or its twin marks it as the merge piece (ember "+"); the column
  turns into Combine/Apply with both slots, the raised enchants, cost row, XP levels, burst + AnvilUse/EnchantApply.
  `Hud::station_other` holds the second slot.
- Cheat `/xp <level>`. Script `anvil_merge.input`.

## Verified (and how)
- `cargo test -p orvale_core` (new merge test), boundary test; headless scripted run of anvil_merge.input:
  quote and result shots, /mnt/project-files/xp-system/anvil_merge_before_after.png.

## Not verified
- Real GPU; the book path only by unit tests in book.rs (not scripted).

## Next
- Enchanting table UI feel.

## Enchanting table feel (same PR)
- Made: table plays its open knock (Event::TableOpen from hud::use_block); offer description renders its colour tags via hud_tip::tagged_galley instead of raw "&7" codes. Script enchant_table_xp.input.
- Verified: headless scripted run, Enchant returns Ok and spends levels; shots in /mnt/project-files/xp-system/.
- Not verified: GPU look, sound by ear.
