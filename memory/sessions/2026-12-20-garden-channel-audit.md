# Garden channel audit (20 Dec 2026)

## Made
- Survey (ignored test `survey_channel_runs`): 1371 field-channel cells, 12 stub runs of 1-3 cells, 257 cells touching a path, 97 columns of feeder ditches running out to lakes, rivers and the aqueduct.
- Removed the feeder ditches (`garden_layout/feeders.rs`) entirely: channels no longer run out to water sources.
- Field channels now exist only as runs of 8+ cells (`fields::channel_at`) and keep a wider margin from the field edge (+1.5), so no stub and far fewer rows ending against a path. Crop watering uses the same rule, so every crop stays within reach of a real channel.
- Result: 718 channel cells in 17 run lengths from 8 up, 18 touching a path (was 257).
- New test `channels_are_only_in_fields_in_real_runs_and_off_the_paths`; wet-channel threshold lowered to 300; corn still above 600.

## Verified
- cargo test --release -p orvale_core garden: 75 passed.

## Not verified
- Not seen in game; cropland at row ends shrinks a little (corn stayed above its 600 floor). The 18 touching cells are not located. Generation time of fields not benched (each channel-row cell now checks up to 14 neighbours).
