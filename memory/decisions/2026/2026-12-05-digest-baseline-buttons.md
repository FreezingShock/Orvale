# Digest baseline: the button pad changed the spawn village (#285)

Status: Decided (5 Dec 2026, the world digests changed on main; the change is intended).

## What changed
- `crates/orvale/src/village.rs` now calls `buttons::layout::block` and `buttons::layout::ground` for the spawn village, so
  the button pad's paving and plinths are part of the world at origin. The spawn content's cache hash includes
  `buttons/layout.rs`.
- Spawn is at origin for every seed, so all three digests changed.

## New baselines (`cargo run --release -p orvale --bin digest`)
| Seed | Old (3ec1eeb and earlier) | New (from #285, fd96307, and current main) |
| --- | --- | --- |
| 7 | `35402dc914b209fc` | `bf4ec869bfab1dc7` |
| 2026 | `344c664462579be9` | `104b20aafe699289` |
| 1 | `b8f13eca0153ca6a` | `d894740e7512fc7c` |

## What did not change the digests
Checked seed by seed at each commit. The ID and registry work did not change them: #319 (c15a76c), #321 (314933b),
#322 (11e706c), #274 (5e66fc0) and #320 all give the old values. The change arrived with #285 (fd96307) and is unchanged
through 812bb7f, 5e66fc0 and 7dc1397.

## Rule from here
A digest changes only with a world change that is on purpose. Record the new baseline in a decision file in the same PR.
