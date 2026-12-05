# The Memory setting bounds the chunk budget, and is sized from the machine

Status: Decided (Nathan's request, 3 Dec 2026; numbers measured on the Linux container, not the PC)

- The launcher's Memory setting is sized from the machine: the slider runs from 1024 MiB to the machine's most,
  which is total RAM minus the larger of 4096 MiB and 25 percent of it (`orvale::memory::max_mb`). It shows
  "N MiB (X.X GB)" and a "Recommended" tick.
- Recommended = the larger of (measured peak plus a quarter) and (twice measured idle), rounded up to 512 MiB
  (`orvale::memory::recommended_mb`). Measured on Linux: idle 657 MiB, peak 883 MiB, so Recommended is 1536 MiB.
  A starting point; check it on the PC.
- The game reads TERRANE_MEMORY_MB and bounds its chunk budget: chunks get the setting minus 640 MiB (the rest of
  the game's memory), and never more than the machine's own budget (`terrane_app::memory::world_bytes_for_setting`).
  Without the variable the budget is unchanged.
- The setting is only a cap. Chunk data in view is about 16 MB, far below the 384 to 768 MiB budgets, so in
  practice it does not change memory use. Measured: peak 821 MiB at setting 1024, against 820 to 883 MiB at the
  default. The bound matters only if a future change keeps far more chunks in memory.

Not decided here: the default setting (4096 MiB) is about 2.7 times the Recommended value. Nathan may want the
default to be the Recommended value.
