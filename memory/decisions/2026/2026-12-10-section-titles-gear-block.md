# One section-title style; Profile gear block = Pack gear block

Status: accepted (Nate asked, 10 Dec 2026)

- `terrane_app::hud::pack::section_title`: display face 17 pt in cream, an 18 pt ember bar under the first letters,
  a hairline rule running on to the group's width. Used by the Pack (Gear, Equipment, Crafting) and Your Profile
  (Gear, Equipment, Attributes). The old small-caps `label_panel` and faint `section_label` are gone.
- Your Profile's gear block uses the Pack's numbers (`GEAR_SLOT`, `GAP`, `PREVIEW_W/H`, `PREVIEW_GAP`), the Pack's
  blank silhouettes (`pack::blank_slot`) and a clear glass window in the frame (`liquid::window`), centred top to
  bottom. It shrinks by one factor only where the book's well is too short. The Profile footer is centred under the
  attributes so the gear block keeps its size.
