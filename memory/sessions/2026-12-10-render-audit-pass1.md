# Session: render audit, pass 1 (10 Dec 2026)

## Made
- Read the world, water, actor and atmosphere shaders for seams, LOD steps, shadows and fog.
- Findings written to /mnt/project-files/render-audit/audit_1_code_read.md (not on PC or GPU).
- Stale wgpu/egui version comments fixed (terrane_app, terrane_ui, terrane_props Cargo.toml; pipeline.md).

## Verified (and how)
- Comment and doc edits only. Read the diff. Not compiled here.

## Not verified
- Leaf pops at 36, 48, 80, 180, 400 blocks: suspected from code, not seen. Needs a PC capture.
- shadow() is duplicated in shader.wgsl and water.wgsl; identical today, not yet deduplicated.
- terrane_props dev-dependency naga is 24 while wgpu is 30. Not changed: needs a build.
- Centre-screen vertical seam and atmosphere sky/fog match: pass 2.

## Next
- Pass 2: atmosphere.wgsl, the seam view.
- Leaf distance ramp behind a toggle, benched on lavapipe, then PC capture.
- Move naga in terrane_props to 30 and rebuild.
