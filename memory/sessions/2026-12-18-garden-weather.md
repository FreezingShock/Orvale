# Garden-only weather (18 Dec)
## Made
- Weather::set_realm: inside a realm sky (the Garden) weather uses its own seed, gentle showers only (precip x0.6, max 0.55), no snow, storm or lightning, half wind, and snaps on entry and exit so nothing carries over.
- garden_rules::set_showers / ticks_per_stage_now: while it showers (rain > 0.25) rich-soil crops need 0.6x the ticks per stage. Worker reads it in grow_crops.
- Toggle TERRANE_REALM_WEATHER=off keeps realm skies clear.
## Verified
- cargo test -p orvale_core showers passes.
## Not verified
- terrane_app was NOT compiled (no alsa in the cloud container); CI will. Not seen running; no capture or bench taken.
## Next
- Capture with snap.sh DIM=garden +wx=rain, bench before/after, check mist and pollen ideas.
