# Record/draw-argument readback and stale code safety net (18 Dec 2026)

## Made
- `Pool::verify_records` (`TERRANE_POOL_DUMP=1`, every 5 s): reads records and draw args back from the GPU, compares
  records with `make_record` for every chunk, and draw args with the records; reports "also bad 5 s ago" (persistent).
- `Pool::sync_codes` (default on, `TERRANE_POOL_SYNC=0` off): rewrites the code word (mask/rise/level) of any chunk whose
  records disagree with `Entry::code()`, logs "pool sync: rewrote N". A stale mask in a record shows only on the GPU
  culler path (it draws with the record's code), which matches "wedges only with indirect draws after the select".

## Verified
- Release build; headless seed 9347: 0 bad records, args mismatches are one-frame lag (new chunks), 0-1 persistent. No sync lines.

## Not verified
- Not run through the select on the PC. If the sync fires there and the wedges go, that was the cause.

## Next
- PC: lod_real_world.input default with TERRANE_POOL_DUMP=1; read `pool sync` and `pool verify` lines.

## Later 18 Dec: stopgap
- PC on 93f63df8: wedges unchanged, no stale code words, GPU records and draw args correct while the wedges show. So the
  wrong picture comes from how the GPU executes the indirect draws, not from the data we hand it. Cause still open.
- Stopgap: after a scene (character select) has been up, `Gpu::cpu_draw` makes the world draw on the CPU path (same as
  TERRANE_AB_NO_INDIRECT=1). `TERRANE_CULL_AFTER_SELECT=1` keeps the GPU path for A/B. Perf: PC showed ~135 vs 145 fps once; needs a bench.
- Readback now also flags chunks in view whose culler count is 0 twice in a row ("CULLED IN VIEW").
