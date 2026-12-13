# Seed switch prefetch (10 Dec)
## Made
- `TERRANE_SWITCH_PREFETCH` (default on, `=0` swaps as soon as the plan is ready, as #960 did): when the plan is built the new world thread starts at once (`stage_world`, camera at the spawn) while the old world keeps drawing. The swap waits until the staged world has 64 mesh/solid/prop messages ready (`PREFETCH_READY_MSGS`) or 2.5 s (`PREFETCH_MAX_WAIT`), then `finish_switch` takes the staged channels instead of starting a world.
- A newer plan replaces a staged world (it is told to quit and joined at exit); a synchronous switch drops it; exit joins it.
- `expect switch_idle` also waits for the staged world.
## Verified
- `cargo check -p orvale_game` on Linux only.
## Not verified
- Not run. Check on the PC: seed_switch_twice and seed_switch_spam, PREFETCH 0 vs 1: frame hitches at the swap (the first frames after it take many messages), time from click to a filled plaza, chunk counts, memory with two worlds alive for up to 2.5 s (8 GB Macs).
## Next
- Tune PREFETCH_READY_MSGS from the PC logs. Unload and reveal animation are in the "Overhaul chunk reveal animations" thread.
