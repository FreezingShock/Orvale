# 2026-12-04: TERRANE_CAPTURE_HOLD for headless timing

Why: the settle gate (#160) never fired in capture mode, because each pose resyncs and moves on quickly.
Changed: TERRANE_CAPTURE_HOLD=<seconds> keeps drawing each pose that long after the world answers its sync, with no new resync, before the shot or skip (capture.rs, app/frame.rs). Works with TERRANE_CAPTURE_NOIMAGE.
Run: TERRANE_CAPTURE=preset:plants_forest TERRANE_CAPTURE_NOIMAGE=1 TERRANE_CAPTURE_HOLD=10 TERRANE_FRAME_LOG=f.log TERRANE_FRAME_LOG_SETTLED=1 TERRANE_GPU_TIME=1 terrane_app
Verified: under lavapipe the log wrote quiet=1 lines during the hold (times are software-GPU, meaningless). Real hitch still not found; PC must run it.
