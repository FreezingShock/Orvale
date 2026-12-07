# Lantern light is capped, not summed

Status: Decided (Nathan reported blown-out village at 5 AM, 7 Dec 2026).

- shader.wgsl `lamp_light`: the 16 nearest lanterns saturate (1 - exp(-2.0 * sum)) instead of adding without limit; gain 1.5, saturation 1 - exp(-2.0 * sum), warm orange LAMP_COLOR (1.0, 0.62, 0.30); a lantern lights itself little (was 1.4 uncapped).
- `lamp_shoulder`: on pixels that take lantern light, the brightest channel eases towards 1.0 above 0.9 and the others follow, so the pool stays warm and never clips to white. Unlit pixels are untouched. Figures (actor.wgsl) use the same.
- Cause: new wall, hanging and standing lantern states put many lamps within reach of one spot, and their sum plus baked block light passed 1.0 per channel.
- Not seen on a GPU after the fix: software-render captures only.
