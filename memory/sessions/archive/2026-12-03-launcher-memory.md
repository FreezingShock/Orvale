# 2026-12-03: launcher memory setting sized from the machine, and bounds the game (branch `claude/launcher-memory`)

## Made
- `crates/orvale/src/memory.rs` (new, pure, no OS calls): `max_mb` (total minus max(4096 MiB, 25%)), `recommended_mb`
  (max of peak plus a quarter and twice idle, rounded up to 512 MiB, kept in range), `label_mb` ("N MiB (X.X GB)"),
  `gb_text`, and the measured constants `MEASURED_IDLE_MB` (657) and `MEASURED_PEAK_MB` (883).
- `crates/orvale_launcher`: `sysinfo` 0.40.4 (with `system` feature only) reads total and free RAM at start and each
  time the Settings sheet opens. The Performance card shows the RAM, the Recommended value and the most allowed; the
  Memory slider runs to the most and shows "N MiB (X.X GB)" with a Recommended tick (`ui::stone_slider_marked`).
  Play passes TERRANE_MEMORY_MB capped at the machine's most.
- `crates/terrane_app/src/memory.rs`: `world_bytes_for_setting` (setting minus 640 MiB, never above the machine
  budget) and `memory_mb_from_env`. `budget()` uses it when TERRANE_MEMORY_MB is set. Without it, unchanged.
- `crates/orvale/src/settings.rs`: the memory clamp uses the new constants (one line). `lib.rs`: `pub mod memory`.
- Cargo.lock: sysinfo 0.40.4 pinned (cargo would take 0.40.5, published three days before this change).
- Decision: `memory/decisions/2026/2026-12-03-memory-setting-bounds-chunks.md`.

## Measured (Linux container, 4 vCPU, 16 GB, headless, `TERRANE_CAPTURE` presets with NOIMAGE, software Vulkan)
- Idle (`spawn` preset, settled): 633 and 657 MiB RSS over two runs. Recorded 657.
- Peak (`spawn` plus six views and back, cold cache): 820 and 883 MiB (VmHWM). Recorded 883.
- Setting 1024 MiB on the same route: peak 821 MiB. No measurable change, so chunk data is not what sets RSS.

## Verified
- `cargo test -p orvale -p terrane_core -p terrane_app`: all pass, including the new sizing and budget tests.
- `cargo build -p orvale_launcher -p terrane_app` and `cargo build --locked ...`: pass.
- `cargo fmt --all`: clean. Clippy on the new code: no warnings.
- Launcher run under Xvfb with a screenshot: the Performance card and the marked slider draw as intended. It read
  15.7 GB total and 14.4 GB free on this container.

## Not verified
- Windows and macOS: builds and runs are not checked here. CI builds both. sysinfo's Windows path (windows 0.62)
  and macOS path (objc2-io-kit) are untested in this change.
- The PC's numbers. Recommended is a Linux starting point; RSS on the PC (D3D12 or Metal) may differ.
- The bound's effect on the PC. Chunk data is about 16 MB in view, far under budget, so the setting does not change
  normal play.

## Not done, on purpose
- Pool pages (`pool.rs`), the gen cache (`terrane_core/gencache.rs`, a constant) and the column cache are not bounded
  by the setting. They sit in terrane_core or need eviction work. A future change if measurement shows they grow.
- The old macOS-only `total_ram_bytes` FFI in `terrane_app/src/memory.rs` is kept. Switching it to sysinfo would
  also make Windows and Linux PCs with 9 GB or less take the low budget, which changes defaults.
- Menu files (`terrane_app/src/menu/*`, `look.rs`) untouched, as asked.

## Next
- Nathan: check Recommended on the PC. Decide whether the default (4096) should become the Recommended value.
- If a PC run shows higher peak RSS, change `MEASURED_PEAK_MB` and `MEASURED_IDLE_MB` in `orvale::memory` only.

## Follow-up: default is Recommended
- `memory_mb` defaults to 0, which means the Recommended value for the machine (`orvale::memory::setting_for`).
  The launcher resolves it for the slider and for the game's `TERRANE_MEMORY_MB`. Any other value is kept within the
  machine's most. The test `zero_setting_means_the_recommended_value_for_the_machine` covers it.
- Not done: bounding the pool pages, the generation cache and the column cache by the setting. Measuring idle and peak
  on the PC through the capture station is also still to do.
