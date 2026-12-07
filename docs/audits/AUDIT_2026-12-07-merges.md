# Audit of the 7 Dec 2026 merges (#496 to #534)

Status: **Audit.** Read from `origin/main` at `e5b5ef7` (PR #533). Covers the merges from the launcher splash revert (#496)
to the shore-search speed pass (#533), about 27 merges. Nothing was run on a GPU or played. Each finding says whether it
was run, read from code, or measured.

Requested by Nathan through the project coordinator: find duplicated helpers that can be combined, dead code, oversized
files, and docs drift, and list what needs a decision or an owning thread. Small safe changes land in this PR. Changes in
files other threads are editing are listed here only.

## 1. Answer first

- **The build is clean where I could compile it.** `terrane_core` and `orvale_core` compile with no warnings. `terrane_app`
  (Linux, `--no-default-features`) has 3 warnings, all in files owned by other threads (section 4). All 324 `terrane_core`
  tests pass, including the boundary guard. 223 `terrane_app` tests pass.
- **The one safe cleanup here: the easing and smoothstep copies in the HUD.** `hud/mod.rs` and `render/ring.rs` had their
  own copies of ease-out-cubic, ease-out-back and smoothstep. They now call `terrane_ui::motion` and
  `terrane_core::noise::smoothstep`, which already existed. Same formulas, net about 30 lines fewer.
- **The biggest real duplication is colour mixing: about 10 copies in 8 files.** It cannot be merged blindly, because some
  copies round and some truncate. Rounding changes a pixel by one level. Each copy sits in a file owned by the menu, map or
  launcher thread, so it is listed for them (section 3).
- **Oversized files are the main maintenance cost.** `hud/mod.rs` (2402 lines) and `app/character.rs` (2243) are the largest
  in `terrane_app`. Split them when their owners are free (section 5).

## 2. What was run

| Check | Command | Result |
| --- | --- | --- |
| Core and orvale compile | `cargo check -p terrane_core -p orvale_core` | Pass, no warnings |
| App compile, after the HUD and ring edits | `cargo check -p terrane_app --no-default-features` | Pass, 3 warnings (all pre-existing, none in edited lines) |
| Core tests | `cargo test --release -p terrane_core` | 324 passed, 0 failed (includes `tests/boundaries.rs`) |
| App tests | `cargo test -p terrane_app --no-default-features` | 223 passed, 4 ignored, 0 failed |
| Doc paths | Every repo path named in `docs/INDEX.md`, `docs/kb/MODULE_MAP.md`, `PITFALLS.md` | All 71 paths exist |
| Clippy | not run | Unknown. Not claimed |
| Windows and Mac builds | not run here | CI runs them on the PR |

## 3. Duplicated helpers

### 3a. Fixed in this PR

| Was | Now | Why it is the same |
| --- | --- | --- |
| `hud/mod.rs` `smooth01` (used for scatter and merge slides) | `terrane_core::noise::smoothstep(0.0, 1.0, x)` | Same clamp and `t*t*(3-2t)`. Identical for any input |
| `hud/mod.rs` `ease_out_back` (pop scale) | `terrane_ui::motion::out_back` | Same constant (1.70158) and formula. Its only caller clamps `t` first, so the clamp adds nothing |
| `hud/mod.rs` `ease_out_cubic` (lift) | `terrane_ui::motion::out_cubic` | Same formula. The caller passes `.min(1.0)` of a time that starts at 0 and only grows, so the input is never negative. That is read from the code, not run |
| `render/ring.rs` `ease_out_cubic` | `terrane_ui::motion::out_cubic` | Same formula. Its caller clamps first |

### 3b. Colour mixing: 10 copies, two behaviours (not changed)

`a + (b - a) * t` on `[u8; 3]`, once per channel:

| File | Owner (per open-thread list) | Behaviour |
| --- | --- | --- |
| `terrane_app/src/menu/look.rs` `mix` | menu | clamps, rounds |
| `terrane_app/src/menu/sprite.rs` `lerp` | menu | rounds, no clamp |
| `terrane_app/src/menu/liquid.rs` `mix_rgb` | menu | clamps, rounds |
| `orvale_game/src/menu/book.rs` `lerp` | menu | clamps, rounds |
| `orvale_launcher/src/ui.rs` `mix_rgb`, `mix_color` | launcher | rounds |
| `terrane_app/src/hud/craft.rs` `lerp_rgb` | HUD | **Done in this PR** (now `terrane_core::color::mix_rgb`) |
| `orvale_core/src/sprites.rs` `mix` | sprites (free) | rounds, no clamp. Not yet moved |
| `terrane_app/src/app/character.rs` `mix` | character | **Done in this PR** (was truncating, now rounds) |
| `orvale_core/src/buttons/look.rs` `mix` | buttons | **Done in this PR** (was truncating, now rounds) |
| `terrane_core/src/map.rs` `mix` | map thread (avoid) | returns `f32`. Not moved |

Done: `terrane_core::color::mix_rgb(a, b, t) -> [u8; 3]` (clamped, rounded). Callers that truncated now round, so a channel
can move by one level. No before-and-after capture was made: this container has no Vulkan driver. Needs a PC or Mac
capture compare before it is called checked. Still to do, owned by others: menu, launcher and map copies.

### 3c. Easing curves elsewhere

- `terrane_core/src/toast.rs` `ease_out` is the same curve as `motion::out_cubic`. `terrane_core` cannot depend on
  `terrane_ui`, so the clean fix is to move `out_cubic` into `terrane_core::anim` and re-export it from `terrane_ui`.
- `orvale_core/src/biome_entry.rs` `ease_out` is ease-out **quadratic**, not cubic. Different curve, same name as a cubic.
  Rename it to `ease_out_quad` so no one swaps it by mistake.

### 3d. Hash and noise helpers: not merged

`orvale_core/src/sprites.rs` `hash`, `orvale_core/src/item_forge.rs` `hash`, `terrane_core/src/map.rs` `hash`,
`terrane_core/src/noise.rs` `hash`, `orvale_core/src/sea_props.rs` `mix`, `terrane_app/src/water.rs` `mix32`. The names
match but the inputs and outputs differ. Each one changes a generated look or the world if swapped. Compare bit for bit
before any merge. Not done.

## 4. Compiler warnings (terrane_app, Linux)

| Warning | Where | Owner |
| --- | --- | --- |
| unused variable `show_window` | `app/frame.rs` | **Fixed in this PR** (removed). `claude/window-visible-fix` is a separate unmerged branch; check it on rebase |
| unused variable `footprint` | `pool.rs` | **Fixed in this PR** (duplicate line removed) |
| `f64` to `f32` fallback | `map/draw.rs:549` | map thread (avoid). Not fixed |

## 5. Oversized files (lines, from `wc -l`)

| File | Lines | Note |
| --- | --- | --- |
| `terrane_app/src/hud/mod.rs` | 2402 | Split into pop, drops, craft-tip and tooltip modules. HUD owner to decide |
| `terrane_core/src/player.rs` | 1622 | Check the test share before splitting |
| `orvale_core/src/item_forge.rs` | 1443 | Mesh recipes per item class. Split by tier |
| `orvale_core/src/sprites.rs` | 1492 | Split sprites by item family |
| `orvale_game/src/menu/book.rs` | 2215 | Menu thread |
| `orvale_launcher/src/main.rs` | 2112 | Launcher thread |
| `terrane_app/src/app/character.rs` | 2243 | Character owner. Mostly model code: split by body part |
| `orvale_core/src/save/codec.rs` | 1403 | Save format. Split only with a save-round-trip test first |

Nothing is split in this PR. A split is a move, so it needs the owning thread to agree.

## 6. Dead code and docs drift

- **Dead code:** none found by the compiler in `terrane_core` or `orvale_core`. In `terrane_app`, only the three warnings
  above. Clippy was not run, so unused `pub` items are not checked.
- **Docs drift:** every path named in `INDEX.md`, `MODULE_MAP.md` and `PITFALLS.md` exists. Not checked: line numbers and
  the contents of each entry.
- **File naming:** `docs/audits/AUDIT_2026-12-08-overnight.md` is not a typo. Its header says "7 to 8 Dec 2026", so the
  name is correct. Not changed.

## 7. Next

1. Menu, map and launcher threads: take section 3b for their files, using `terrane_core::color::mix_rgb`.
   **Open item:** the HUD, character and button tints moved to `mix_rgb` in #536, and two of them now round instead of
   truncate, so a channel can shift by one level. No before-and-after capture was made (no Vulkan driver in the cloud
   container). Accepted by the coordinator as a one-level shift. The PC's automatic GPU check covers it after merge.
2. Move `out_cubic` into `terrane_core::anim` (section 3c). Its own small PR.
3. HUD owner: split `hud/mod.rs` (section 5).
4. Map thread: swap `map.rs` `smooth01` for `noise::smoothstep` and fix the `f64` warning.
5. Menu and launcher owners: move their colour-mix copies onto `terrane_core::color::mix_rgb`.
