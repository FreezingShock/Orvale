# Decision: column sets are cached with chunks; cache writes run on a writer thread

Status: Decided (30 Nov 2026, thread "Cache chunks on disk for instant reloads", follow-up from the coordinator)

## Decisions
- A column set (the 32x32 `Column`s under one chunk footprint) is cached once per (level, x, z), in the same region files as the chunks, with the top bit of the slot set (Decided).
- A cached chunk puts its column set back in the generator's memory, so water depths, ground colour and seabed props do not recompute it (Decided).
- Cache file writes run on a `gencache-writer` thread. Flush hands over serialised regions and returns; `sync` and dropping the cache wait for the writer (Decided). The world thread still serialises each dirty region, a memory copy of about 0.75 MB per dirty region.
- Format version 2. Any cache written by format 1 is deleted on open, as a stale generator version (Decided).
- Column records are run-length coded per column. This compresses poorly: about 9 KB per chunk stored, against 1.5 KB before (Planned: plane-split or delta coding).

**Why:** the warm load still spent about 1.8 s recomputing columns. The coordinator asked for the write to stay off the world thread, so it cannot hitch.
**How to apply:** one `GenCache` per process and folder. Do not read or write its files from another thread.
