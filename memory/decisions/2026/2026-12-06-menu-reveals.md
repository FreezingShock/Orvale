# 6 Dec 2026: Every menu element and line of text reveals on one rule

Status: Accepted (Nate, 6 Dec: "refine and systematize all the animations for opening menus, panels, inventories, the
Hearthbook and its subpages... every element and text should be animated... polished, performant").

## Decision
- One reveal rule for every surface in the menus and HUD, in `terrane_ui::reveal`: an item fades in and rises
  `RISE` (8 pt) into place on `motion::stagger`, so items come in one after another and all land together when the
  surface's progress reaches 1. Text reveals word by word (`reveal::words`, rising `TEXT_RISE`).
- The progress comes from the surface's own motion: the Hearthbook uses the lower of its opening and its page slide
  (`hub.rs` `reveal_p`), the pause family uses its layer's spring (`Menu::page_reveal`), an options tab uses
  `Menu::tab_reveal` (rewound by `Menu::set_tab`), the title uses its intro clock, the Pack uses `pack_motion`.
- Egui layout widgets take their beat through `reveal::element`, which applies the rise as a visual transform and the
  fade as a painter opacity. The layout does not move while it plays. Custom-painted tiles take the beat as a rect
  offset and a faded painter.
- Captures hold each motion at a fixed point (`+open40`, `+slide30`, `TERRANE_MORPH_AT`, `TERRANE_INTRO_AT`).

## Consequences
- Items past a cascade's counted length share the last item's beat (`Cascade::at` clamps), so a list whose length
  changed cannot stick half shown.
- Glass fills drawn by the liquid pass keep the morph's own gate; only egui content (text, icons, stone plates) takes
  the per-item reveal. This matches what the morph already did for glass.
- A reveal asks for frames only while it runs. Settled surfaces cost one equality check per item.
