# Reap script follow-up (21 Dec 2026)

## Made
- `reap_field.input`: pictures from above the two small fields, each after `wait_settled` (the PC's showed sky or the
  inside of the stalks). Dropped a stray `R` press.
- `reap_sweep_perf.input`: one break of the lab's 400-crop field, no shots, for `TERRANE_FRAME_LOG`.
- Script check `expect aimed_not <block>`: cut soil reads wet, tilled or plain dirt depending on the moment.

## Verified
- Both scripts pass in the cloud (software Vulkan); the three field pictures looked at. `cargo test -p terrane_app` passes.

## Not verified
- Frame time of the 400-crop sweep on a real GPU.

## Next
- PC run of `reap_sweep_perf.input` with `TERRANE_FRAME_LOG`: compare the sweep window's `cpu_max` with the quiet ones.
