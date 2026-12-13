# Inland fill cost (13 Dec 2026)

## Made
- `open_sea_at`: answers shared by all generation threads (64 sharded maps) instead of a thread-local memo, and each
  thread tries the ray that was open last time first. Answers unchanged (the test is "any ray open").
- `TERRANE_INLAND_FILL` is now opt-in (`=on`): still costs instructions, see below.
- `gencache` keys world toggles by their whole value, so opt-in toggles key the cache too.

## Verified (and how)
- PC (coordinator, main c72d/#1301, seed 7 spawn VD 12, 3 cold launches): all_done 11.7-12.6 s on vs 10.7-10.9 off (+9%).
- Bench quick base_parts calls: 5.50M off, 6.21M on before (706k from rays), 5.80M after (324k).
- callgrind bench quick (4-core cloud): on 109.03G vs off 106.38G Ir (+2.5%): inland_fill 1.96G, rivernet::sample
  +1.87G (the river network it creates is larger, which is the look itself).
- Digests with `TERRANE_INLAND_FILL=on` equal main's (859e7726f1659c73, 31ab8b61c77c597c, 9a5f1670f5f12d3c).
- `cargo test --release -p terrane_core -p orvale_core` all pass (default off). lod_match 631/2815/634.

## Not verified
- PC load with it off (should equal pre-#1301).

## Next
- A cheaper form: decide open sea once per drainage node (32 blocks) instead of per 8-block point (about 16x fewer
  rays; changes the fill's edge), and accept the river-network cost as the feature's price only if Nate wants it.
