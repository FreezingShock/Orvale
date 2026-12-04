# 2026-12-04: Hover rules cream on the orange face

**Changed**
- `crates/terrane_app/src/menu/widgets.rs`: a stone button's hover rules are orange at rest and turn cream as the hover overlay comes in (`rule_colour`). Primary buttons keep their dark rules.

**Verified**
- `cargo test -p terrane_app`. Capture `title+hover+glass`: the Options rules show clearly on the orange face, and the icon is clear of them.

**Not verified**
- The PC GPU look. The orange rules on glass faces at rest are unchanged.
