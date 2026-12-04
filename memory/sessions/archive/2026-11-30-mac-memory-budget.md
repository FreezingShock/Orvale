# Session: low-memory chunk budget on 8 GB Macs

**What changed**
- New `crates/terrane_app/src/memory.rs`: on macOS reads `hw.memsize`. At or under 9 GiB the world keeps 192 MB of chunks in memory (was 768 MB). Other machines and other OSes keep 768 MB. Logs one line when the low budget is on.
- `main.rs`: the world thread takes its budget from `memory::budget()`.

**Measured on the Mac (M2 MacBook Air, 8 GB, seed 7)**
- The game's own footprint at 40 s (before the change): 518 MB total. Graphics owned 208 MB, unmapped 115 MB, malloc small 96 MB, IOSurface 56 MB.
- Low budget, 30 s run: 1135 chunks held steady (no thrash), 86 to 92 fps, p50 8.3 ms, p95 26 ms.
- Full budget, 60 s run earlier: 120 fps, p50 8.3 ms, p95 10 ms, until a stall phase from about 33 s (p95 67 ms, max up to 570 ms; one run max 7.1 s).

**Not verified**
- Whether the stall phase goes away with the low budget. The stall came and went between runs, and the baseline has 1135 chunks in both runs, so the budget was never reached and it did not change what was kept. Expect little or no effect on the stalls. This is a memory limit, not a fix.
- Shadow map size (4096, about 64 MB) and cloud and leaf quality on 8 GB machines: unchanged. Not on main yet (clouds are in PR 81).
- Windows: `total_ram_bytes` returns None, so Windows keeps the full budget. Not compiled for Windows here.

**Open**
- One run stopped writing frame lines after 6 s and did not reproduce. Not explained. Possibly window occlusion. Needs a look.
- The stalls are the real problem. The main thread is blocked in presentation and driver waits, while swap on this Mac is heavy. Next step is to measure the stall with the other apps closed.
