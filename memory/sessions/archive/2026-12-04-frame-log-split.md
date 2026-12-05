# 2026-12-04: frame log splits CPU and GPU waits, waits for settle

Why: PC reran the plant presets after #155 and got p99 226-240 ms, tris swinging 0.04M-0.44M between windows, so the windows probably still caught chunk streaming.

Changed (frame_stats.rs, app/frame.rs, render/draw.rs, render/mod.rs, render/setup.rs)
- Each TERRANE_FRAME_LOG line now ends with: cpu_p99, cpu_max (frame work without display waits), recv_max (world-message loop), pump_max (prop uploads), submit_max, acquire_max, present_max, msgs, props_pending, quiet.
- `quiet=1` means no world messages, unchanged chunk count and no pending props for the whole window.
- TERRANE_FRAME_LOG_SETTLED=1: nothing is written until the first quiet window, so measurements start after loading.
- Read it as: high cpu_max with high recv_max/pump_max = main-thread streaming work; high present_max or submit_max with low cpu_max = GPU/driver.
- Removed unused S_PATCH.

Verified: build and terrane_app tests pass; under lavapipe the log prints all fields and gating works (first line at t=18 s, after loading). Real hitch NOT found: no GPU here. PC: run a plant preset pose with TERRANE_FRAME_LOG=... TERRANE_FRAME_LOG_SETTLED=1 TERRANE_GPU_TIME=1 and report the settled lines (compare cpu_max, recv_max, pump_max, present_max).
