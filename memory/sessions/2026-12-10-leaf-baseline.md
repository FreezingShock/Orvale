# Leaf baseline: cards back, no shells (10 Dec 2026)

## Made
- Nate felt the leaves got worse with each PR. A fixed comparison sheet (leaves_close, leaves_30, leaves_80, every leaf
  PR of the day) showed the dense cube face under fins (#837 onward) read as a wall up close.
- Nate picked "cards back, no shells": mesh.rs and shader.wgsl restored to the pre-#837 leaf cards; quality-3 inner faces
  and offset shells now only with TERRANE_LEAF_SHELLS=1 (worker.rs, mesh::legacy_layers).
- Crown shapes (#845, #882) kept.

## Rule from now on
- Every leaf PR posts the three-view sheet against the current baseline and merges only if it scores better.
  Sheets: /mnt/project-files/bushy-leaves/sheet/.

## Not verified
- No GPU run yet. Cards at the camera still show big flat squares: the next candidate.
