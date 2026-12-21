# Door shading while it closes (21 Dec 2026)

## Made
- `actor.wgsl`: a turning block reads sun shadow and lamps at the point the standing prop does, rebuilt with `floor`.
  The interpolated cell centre sat on a shadow-grid line, so a closing door speckled and went darker.

## Verified
- Lavapipe plate lab, with the swing held at rest as a temporary hack: open door matches the standing one within 1
  level; no speckle closed; with contact shading off in both shaders, closed matches within 2 levels.

## Not verified
- GPU check on the PC: pending.

## Next
- With contact shading on, a closed door at rest is still smoother and up to about 22 levels lighter in its middle than
  the standing one: `fine.wgsl` works contact shading out per vertex on merged faces, the swing per pixel. Changing
  either is a look change for Nate.
