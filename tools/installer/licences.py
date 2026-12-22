"""Collects the licence texts of every Rust library in the two programs into one file, which the installer ships.

    python3 tools/installer/licences.py <output file>
"""
import json
import subprocess
import sys
from pathlib import Path

NAMES = ("license", "licence", "copying", "notice", "unlicense")


def main():
    meta = json.loads(subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--features", "orvale_launcher/installer"],
        cwd=Path(__file__).parent, check=True, capture_output=True, encoding="utf-8").stdout)
    parts, bare = [], []
    for p in sorted(meta["packages"], key=lambda p: (p["name"], p["version"])):
        if p["source"] is None:
            continue  # Orvale's own crates
        folder = Path(p["manifest_path"]).parent
        texts = [f for f in sorted(folder.iterdir()) if f.is_file() and f.name.lower().startswith(NAMES)]
        head = f"{p['name']} {p['version']}\nLicence: {p['license'] or 'see text'}\n{p['repository'] or ''}\n"
        if not texts:
            bare.append(p["name"])
        body = "\n\n".join(f.read_text(encoding="utf-8", errors="replace").strip() for f in texts)
        parts.append(head + "\n" + body)
    rule = "\n\n" + "=" * 100 + "\n\n"
    Path(sys.argv[1]).write_text("Orvale uses these open source libraries.\n" + rule + rule.join(parts) + "\n",
                                 encoding="utf-8")
    print(f"{len(parts)} libraries, {len(bare)} name a licence but ship no text: {', '.join(bare)}")


main()
