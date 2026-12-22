"""Picture compare for tools/check.sh. Baselines are quarter-size JPEGs in git, so they are small and change only
when someone runs --accept. A pixel "moved" when a channel differs by more than its group's tolerance; a shot fails when the share
of moved pixels is above its group's limit. A failed shot writes <out>/diff_<group>_<name>.png: old | new | moved.

  python3 -I tools/check_compare.py [--accept] <out> <baseline> <group>...
"""
import io
import os
import sys

from PIL import Image, ImageChops

# How far a channel must move to count. Menus get more room: their frosted panels shift by up to 26 between
# two runs of one binary (measured 21 Dec 2026), so a very faint menu colour change is not caught.
TOLERANCE = {"ui": 32, "gallery": 16, "world": 16}
LIMIT = {"ui": 0.002, "gallery": 0.015, "world": 0.02}


def jpeg(im):
    """The picture as the baseline stores it. The new picture goes through the same encoding before a compare,
    so the compression itself never counts as a change."""
    buf = io.BytesIO()
    im.save(buf, "JPEG", quality=90)
    return buf


def thumb(path):
    im = Image.open(path).convert("RGB")
    return im.resize((max(1, im.width // 4), max(1, im.height // 4)), Image.BOX)


def names(folder, ext):
    return sorted(f[: -len(ext)] for f in os.listdir(folder) if f.endswith(ext)) if os.path.isdir(folder) else []


def moved(a, b, group):
    """(share of moved pixels, mask) for two pictures of one size; 1.0 when the sizes differ."""
    if a.size != b.size:
        return 1.0, None
    r, g, bl = ImageChops.difference(a, b).split()
    worst = ImageChops.lighter(ImageChops.lighter(r, g), bl)
    mask = worst.point(lambda v: 255 if v > TOLERANCE[group] else 0)
    return mask.histogram()[255] / (a.width * a.height), mask


def main(args):
    accept = args[:1] == ["--accept"]
    out, base, groups = args[accept], args[accept + 1], args[accept + 2:]
    failed = 0
    for group in groups:
        new_dir = os.path.join(out, group, "captures")
        old_dir = os.path.join(base, group)
        new = names(new_dir, ".png")
        if not new:
            print(f"FAIL {group}: no pictures were written")
            failed += 1
            continue
        old = names(old_dir, ".jpg")
        if accept:
            os.makedirs(old_dir, exist_ok=True)
            for n in set(old) - set(new):
                os.remove(os.path.join(old_dir, n + ".jpg"))
            written = 0
            for n in new:
                data = jpeg(thumb(os.path.join(new_dir, n + ".png")))
                t = Image.open(data).convert("RGB")
                path = os.path.join(old_dir, n + ".jpg")
                # Leave a picture that has not moved alone, so an accept only changes what changed.
                if n not in old or moved(Image.open(path).convert("RGB"), t, group)[0] > LIMIT[group]:
                    with open(path, "wb") as fh:
                        fh.write(data.getvalue())
                    written += 1
            print(f"  {group}: {written} of {len(new)} pictures updated")
            continue
        for n in sorted(set(new) | set(old)):
            name = f"{group}/{n}"
            if n not in new:
                print(f"FAIL {name}: in the baseline but not drawn")
                failed += 1
                continue
            if n not in old:
                print(f"FAIL {name}: no baseline (look at it, then --accept {group})")
                failed += 1
                continue
            a = Image.open(os.path.join(old_dir, n + ".jpg")).convert("RGB")
            b = Image.open(jpeg(thumb(os.path.join(new_dir, n + ".png")))).convert("RGB")
            if a.size != b.size:
                print(f"FAIL {name}: size {a.size} -> {b.size}")
                failed += 1
                continue
            share, mask = moved(a, b, group)
            if share > LIMIT[group]:
                sheet = Image.new("RGB", (a.width * 3, a.height))
                sheet.paste(a, (0, 0))
                sheet.paste(b, (a.width, 0))
                sheet.paste(Image.composite(Image.new("RGB", a.size, (255, 0, 255)), b, mask), (a.width * 2, 0))
                path = os.path.join(out, f"diff_{group}_{n}.png")
                sheet.save(path)
                print(f"FAIL {name}: {share:.2%} moved (limit {LIMIT[group]:.1%}). {path}")
                failed += 1
            else:
                print(f"  ok {name}: {share:.2%}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
