#!/usr/bin/env python3
"""Stop a broken site from being published: every local file that the pages name must exist and hold something.

    python3 tools/site/check.py [site folder]
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://freezingshock.github.io/Orvale/"


def main():
    site = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "site"
    named = {"index.html", "404.html"}
    for page in ("index.html", "404.html"):
        html = (site / page).read_text(encoding="utf-8")
        for ref in re.findall(r'(?:href|src|content)="([^"]+)"', html):
            ref = ref.removeprefix(BASE)
            if re.fullmatch(r"[\w./-]+\.\w{2,5}", ref):
                named.add(ref)
    for sheet in (site / "css").glob("*.css"):
        for ref in re.findall(r"url\([\"']?([^\"')]+)", re.sub(r'url\("data:[^"]*"\)', "", sheet.read_text(encoding="utf-8"))):
            if not ref.startswith("data:"):
                named.add(str(Path("css") / ref))
    # fetched on demand, so no page names them
    named |= {f"js/models/{n}.js" for n in range(40)} | {"assets/items/0.webp"}
    content = (site / "js/content.js").read_text(encoding="utf-8")
    named |= {f"img/{name}.webp" for name in re.findall(r"\bimg:'([\w-]+)'", content)}
    broken = sorted(n for n in named if not (site / n).is_file() or not (site / n).stat().st_size)
    if broken:
        sys.exit("site: missing or empty: " + ", ".join(broken))
    print(f"site: {len(named)} files named by the pages, all present")


if __name__ == "__main__":
    main()
