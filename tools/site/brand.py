"""Bring the brand kit (brand/, see brand/STYLE.md) into the website.

    python3 tools/site/brand.py [site folder]

Copies the logos and tab icons into assets/brand/ and splits the cairn into its stones and sword, one picture each, so
the Download page can stack them. The folder is generated and ignored by git: change the kit, never the copies.
"""
import os
import re
import shutil
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
BRAND = Path(os.environ.get("ORVALE_BRAND", ROOT / "brand"))
LOGOS = ("lockup-horizontal", "title-small", "emblem", "icon", "mark-small")


def cairn_parts(svg):
    """The small cairn as [bottom stone, middle stone, top stone, sword], each on the full canvas."""
    head = svg[:svg.index(">") + 1]
    cuts = [m.start() for m in re.finditer(r'<clipPath id="[^"]*-rk\d+"', svg)]
    cuts.append(re.search(r'<radialGradient id="[^"]*-r11"', svg).start())
    cuts.append(svg.rindex("</svg>"))
    if len(cuts) != 5:
        sys.exit(f"brand: expected three stones and a sword in the small cairn, found {len(cuts) - 2} stones")
    return [f"{head}{svg[a:b]}</svg>" for a, b in zip(cuts, cuts[1:])]


def main(site):
    out = site / "assets/brand"
    out.mkdir(parents=True, exist_ok=True)
    for name in LOGOS:
        shutil.copyfile(BRAND / f"logo/orvale-{name}.svg", out / f"{name}.svg")
    for n, part in enumerate(cairn_parts((BRAND / "logo/orvale-mark-small.svg").read_text())):
        (out / f"cairn-{n}.svg").write_text(part)
    shutil.copyfile(BRAND / "icon/orvale.ico", out / "favicon.ico")
    with Image.open(BRAND / "icon/png/orvale-icon-512.png") as icon:
        # A phone paints a clear corner black and rounds the square itself, so its icon has the plate colour behind it.
        plate = Image.new("RGBA", icon.size, "#1E2233")
        plate.alpha_composite(icon.convert("RGBA"))
        plate.convert("RGB").resize((180, 180), Image.LANCZOS).save(out / "icon-180.png")


if __name__ == "__main__":
    main(Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "site")
