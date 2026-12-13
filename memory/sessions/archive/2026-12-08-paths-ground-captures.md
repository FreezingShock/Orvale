# Trail ground-level captures (8 Dec 2026)

## Made
- Three capture presets in `crates/terrane_app/src/capture.rs`: `trail_s7`, `trail_s2026`, `trail_s1`. Each sets its own
  seed on the pose and stands on a trail centre line at eye height, looking along it.
- Lessons added: `look` (capture exits 101 after its last shot) and `build` (run `tools/setup_linux.sh` first).

## Verified
- Built `orvale_game` on Linux (release). Ran the three presets headless (xvfb, lavapipe) on the post-#690 build
  and on the pre-#690 build. Six PNGs in /mnt/project-files/paths-natural/ (ground_before_* and ground_after_*).
- By eye: after-change path has a dirt fringe and varies width; before-change edge is a hard line.
- Seed 2026 shows stepped terraces across the trail in both builds. That is terrain, not the trail edge.

## Not verified
- GPU look (headless lavapipe only). The PC run is queued by the coordinator.
- Other trails and seeds beyond these three.

## Next
- Steep trail sections still step down in 1-block walls (seed 2026). Needs stairs or slabs, or a grade limit on the
  shared levelling. Not started.
