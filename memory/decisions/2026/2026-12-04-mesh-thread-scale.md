# Decision: mesh threads follow the machine (cap 16), batches grow with them

Status: Decided. Supersedes the thread cap (6) in 2026-12-04-parallel-batch-mesh.md. The cap of 16 is a reading, not measured above four cores; the PC's `parbench` run sets it.

## Decisions
- Threads = logical cores - 2, between 1 and 16. `TERRANE_MESH_THREADS` overrides it.
- Batch = max(32, 8 x threads), so each thread has several chunks and a 24-thread PC is not idle at batch ends.
- The shared generator and read-only view mean extra threads add only one batch of chunks in memory.

**Why:** the PC has 24 logical cores and the cap of 6 left most of them idle. The real top needs the PC's numbers.
**How to apply:** change the cap only from `parbench` output on the PC.
