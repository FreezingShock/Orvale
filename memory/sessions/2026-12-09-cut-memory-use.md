# Session: cut memory use and leaks (9 Dec 2026)

## Made
- `TERRANE_MEM_LOG=<path>`: a memory breakdown line about every two seconds (`crates/terrane_app/src/mem_log.rs`), wired
  into the frame loop next to the frame log. Reads only.
- `Generator::cache_counts` (`crates/terrane_core/src/gen.rs`): entry counts of the column and tree caches.
- `WorldStats` carries the chunk count and cache counts (`crates/terrane_app/src/worker.rs`).
- Audit: `docs/audits/AUDIT_MEMORY_2026-12-09.md`.

## Verified
- `cargo build --release -p orvale_game` passes on Linux; 24 warnings, the same count as main.
- `cargo test --release -p terrane_app mem_log` passes (one unit test on the line format).
- `cargo fmt --all -- --check` clean.
- Headless capture `preset:fps_ram` with `TERRANE_MEM_LOG` writes lines through the run (software GPU, 4 cores).

## Not verified
- Nothing on the PC or Mac. No GPU-only behaviour checked. No change to rendering or to what the game shows.
- The resident memory on Linux is mostly unexplained (about 900 MB); see the audit.

## Next
- PC run with the log on main, queued through the coordinator; then one cut, measured before and after.
