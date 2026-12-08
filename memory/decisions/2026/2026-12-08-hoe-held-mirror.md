# Held hoe blade mirrored in hands only (8 Dec 2026)

Status: Decided

- Nate chose "Mirror in hands only" (decision card, 8 Dec, after the held hoe faced the wrong way in both
  first-person and third-person views). Inventory icons keep the blade as the forge draws it.
- Code: `item_look::holds_mirrored` (true for a `Layer::Break(Tool::Hoe)` gear stack), `hud/model.rs`
  `mirror_about_handle` (mirrors the boxes and the grip about the handle's centre), and the `mirrored` branch of
  `grip_first` that stands the hoe more upright in first person.
- The axe is not changed here. Its facing belongs to the hand-grip thread (#602).
- Source of the rule: Nate, 7 Dec (item style): tools must not face the camera in first person.
