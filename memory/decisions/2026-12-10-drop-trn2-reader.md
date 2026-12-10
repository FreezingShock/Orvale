# Drop the TRN2 save reader
Status: Accepted (coordinator call from Nate's 8 Dec rule: saves may break, no migrations).
`TRN2` region files (blocks by number) are no longer read; `BlockIds::legacy` and `translate_legacy` are gone. A TRN2 file is treated as damaged, so a copy is kept before it is rewritten. `LEGACY_BLOCKS_V1` stays only as the append-only guard for the block table.
