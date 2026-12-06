# The boundary guard scans shader files, and shader.wgsl is a tolerated break

**Decided** (6 Dec 2026). Coordinator's direction, with the audit `docs/audits/AUDIT_2026-12-06.md` (section 3).

**Why:** `crates/terrane_app/src/shader.wgsl` is an engine file that names the game in three comments (lines 324 to
326). The guard in `crates/terrane_core/tests/boundaries.rs` scanned only `.rs` and `Cargo.toml`, so it could not see
this. The leaves lane owns `shader.wgsl` right now and must not be edited by another thread.

**What:**
- The guard now scans `.wgsl` files as well, in the same engine crates.
- `terrane_app/src/shader.wgsl` is added to `KNOWN_BREAKS` as a tolerated break. This adds a line, which the rule
  allows only with a decision, so this file is that decision.
- The list may only shrink. When the leaves lane edits `shader.wgsl` to name the look generically, the guard will
  fail with "no longer names the game" and that line must come off the list in the same PR.

**Not decided:** whether the three comments should be rewritten generically. They are comments, not behaviour.

Status: Decided, as a tolerated break until the leaves lane frees `shader.wgsl`.
