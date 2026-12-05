# Session: dropped-item outlines follow the voxels (4 Dec 2026)

## Made
- A drop's rim is drawn from its own voxels: each model box is a shell piece and only its open faces get a rim
  (`open_faces`, the same test the model uses). Notches and gaps show, where the banded rectangle did not.
- A model with more than 160 boxes keeps the old banded outline (`VOXEL_OUTLINE_MAX`), so the cost stays bounded.
- A voxel shell has no clear copy: the model hides the rim's back faces by its own depth. A banded shell keeps the
  banded clear copy.
- The far stand-in (`proxy`) still uses the banded outline, a handful of boxes.

## Verified
- `cargo test --release -p terrane_app` (132 pass). `cargo fmt --check` clean.
- Triangle count per drop copy (`DropMesh::triangles`, measured in a scratch test that was removed):
  grass tuft 1196 before, 3120 after (about 2.6x). Oak log 96 before, 192 after. Stone and axe about the same.
- Headless lavapipe capture (`hud_drops_close`, seed 7): the tuft's rim follows its blades.

## Not verified
- Not on a GPU. Needs the Mac thread's GPU check (this is the open item).
- Visual: the rim draws a line round every open face, so the tuft's gaps show as small outlined squares. It reads
  busier than the old band. Whether to drop the gap rims (outline the silhouette only) is open for Nathan to judge.

## Next
- After #254 merges: Storage/Pack counts and the Pack name tag.
- Decide whether the tuft's gap rims stay.
