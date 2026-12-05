# 2026-12-04: Hovered button labels stay legible

**Changed**
- `crates/terrane_app/src/menu/widgets.rs`: a stone button's label stays cream on hover, instead of turning orange on the orange hover face. Stone labels get a dark shadow 1.5 points down and right. Primary labels get no shadow.
- `crates/terrane_app/src/menu/title.rs`: the Options and Quit icons get a dark shadow 1.5 points down and right, under the gold icon.

**Verified**
- `cargo test -p terrane_app` (95 passed). Capture `title+hover+glass`: the Options label reads clearly and its icon has a dark shadow.

**Not verified**
- The hover rules are still faint orange on the orange face, which is a remaining weak point. The PC GPU look.
