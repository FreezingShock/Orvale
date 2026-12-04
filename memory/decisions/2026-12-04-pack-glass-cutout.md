# Pack: liquid glass with a clear cutout for the dwarf

Status: Decided (4 Dec 2026, Nathan's request in the Pack thread).

- The Pack's background is the Hearthbook's glass sheet over a dimmed blur of the world. The screen hotbar stays visible below it.
- The dwarf stands in a clear glass cutout. It is drawn after the glass pass (`Frame::preview_figure`), so it is sharp, not blurred. Anything else that must stay sharp in a glass window needs the same treatment.
- Without glass the dwarf is left out, rather than drawn under a solid panel.
