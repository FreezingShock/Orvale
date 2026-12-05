# 2026-12-04: loading on more threads: measurements, and one small change

Thread: "Use more threads when loading" (branch `claude/project-thread-j52v2g`, from main c4ea348).
Ask (coordinator, approved by Nate): improve scaling past 4 to 8 threads. Generation noise is owned by another thread.

## Made
- `GenCache::encode_chunk` (free fn) and `GenCache::put_encoded`: the cold path encodes each generated chunk on
  the generation threads, so the world thread only stores bytes. `put` is unchanged for callers (tests).
- `World::prepare`: the generated chunks are encoded inside the existing generation `par_map` (no new threads).
- `parbench`: prints a cold load at each thread count (a new cache folder, so every chunk is generated and encoded)
  and the warm prepare time. Its faces check now covers cold and warm loads at every count.

## Verified
- `cargo test --release -p terrane_core`: all pass (152 unit, plus integration, gencache and boundaries).
- `cargo run --release -p orvale --bin digest`: seeds 7, 2026, 1 unchanged (35402dc914b209fc, 344c664462579be9,
  b8f13eca0153ca6a).
- `cargo check --release -p terrane_app --no-default-features`: compiles.
- `parbench 7 1,2,4,8,16,22` on a 4-core Xeon 2.1 GHz cloud VM (no GPU). Faces identical at every count.
  Mesh and prepare each scale about 3.3x from 1 to 4 threads, then stop. Above 4 threads this box is oversubscribed,
  so those rows say nothing about 8 to 22 cores.
- Not seen running. No GPU or game run on this box.

## Measured (4-core VM, seconds, one run each; the VM's noise is about 5 to 10 percent)
- 1 thread: total 2.95, prepare 1.83, mesh 1.12, warm prepare 0.055. 4 threads: total 0.90, warm prepare 0.059.
- Warm prepare stays about 0.05 s at every thread count. It is serial work on the world thread (cache reads and
  decode of the column sets), so it is the floor for a warm load.
- Thread spawn costs about 33 microseconds per thread on this VM (`std::thread::scope`, spawn and join; 22 threads
  about 0.7 ms per scope). `par_map` makes one scope per call, so a batch of 22 threads pays about 1.5 ms before work.
- Cold path: the serial store loop on the world thread took 91 ms in 384 calls before this change and 83 ms after
  (about 8 ms of that was encoding). The rest is the per-chunk column set bookkeeping, not yet looked at.

## Tried and dropped
- Decoding the cached chunks and column sets on the threads (one pass, `Raw` and `Decoded`). Output identical, but
  the warm prepare stayed at about 0.05 s here: the per-batch spawn cost cancelled the gain. On a machine where a
  spawn costs more (Windows), it may be a loss. Not shipped.
- Batched noise and shared height borders: already dropped in 2026-12-04-loading-wrap-up.

## Not verified
- Any speed-up above 4 threads. The PC (24 logical cores) and the Mac are the only places this can be measured.
- The column cache is one `Mutex` (`gen.rs`, `columns`). Lock contention at 8 to 22 threads is a reading, not measured.
- Whether a persistent worker pool would help: it would remove the spawn cost, but needs non-`'static` jobs
  (scoped lifetimes), which safe `std` does not allow across calls.

## Next
1. Run `parbench 7 1,2,4,6,8,12,16,22` on the PC and the Mac and paste the table here (set `mesher::threads` from it).
2. If spawn cost shows at 16 to 22 threads: a pool that outlives one batch (needs a small, reviewed `unsafe` or a
   restructure of who owns `World`), then move the warm decode onto it.
3. The cold serial loop: move `gen.columns` and `put_columns` encoding onto the generation threads.
4. Overlap the prepare of batch k+1 with the mesh of batch k (the largest remaining serial gap at high core counts).
