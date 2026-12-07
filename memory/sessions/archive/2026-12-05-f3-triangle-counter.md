# F3 triangle counter: what it counts

## Made
- Checked the F3 `tris=` figure. It is not changed. The counter is correct for what it says.
- Source: `crates/terrane_app/src/render/draw.rs` (~line 266) calls `pool.triangles(frustum)`, which is
  `crates/terrane_app/src/pool.rs` (~line 449): the sum of `ranges.total / 3` over chunks that pass the frustum test
  (or all chunks when culling is off). `ranges.total` is the opaque part plus the leaf part of each chunk.
- So the figure is the triangles of the chunks the frame submits (frustum-visible, both passes), not every meshed
  triangle in memory. Culled chunks and chunks outside the view are not counted.
- The 0.26M to 0.65M rise after the leaf cards (#350, #351) is real geometry in visible chunks, not a miscount. Card
  leaves add quads, so more triangles per visible chunk.

## Verified
- Read the code path only: the counter call, `Pool::triangles`, `Pool::visible`, and `draw_visible`/`draw_indirect`
  inputs. The CPU draw path uses the same frustum, and skips empty ranges, so the count matches it.
- Nothing was built or run. No captures on the PC, as instructed.

## Not verified
- The GPU culler (`gpu_cull`, used when it is on) gets the same frustum (`write_params`), but its own cull test was not
  read. If it is looser, the drawn count could be a little higher than the figure. Needs a GPU run to settle.
- Whether the 0.26M baseline was counted the same way. Not checked against old commits.

## Next
- If the drawn-vs-counted gap matters for the leaf A/B, compare the F3 figure with a GPU timestamp or a draw-count log on
  the PC. Optional: rename the label to "submitted tris" if Nathan wants the wording to be exact.
