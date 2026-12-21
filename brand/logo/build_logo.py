#!/usr/bin/env python3
"""Builds the Orvale brand kit (Oathblade): SVG sources and PNG, ICO, ICNS and in-game icon exports.

Run from the repository root:  python3 brand/logo/build_logo.py
Needs: fonttools, skia-pathops, cairosvg, Pillow. The letters are outlined from the Cinzel Decorative font in
brand/fonts/, so every SVG renders the same with no font installed. The drawing code is art.py.
"""
import io
import os

import cairosvg
from PIL import Image

import art
from art import (CAP, GEM, GOLD, INK, NIGHT_BOTTOM, NIGHT_TOP, advance, cairn, chisel, f, glow, glyph_box,
                 glyph_d, lin, poly, scale, swash_r, sword, threaded)

LOGO_DIR = os.path.dirname(os.path.abspath(__file__))
BRAND = os.path.dirname(LOGO_DIR)
REPO = os.path.dirname(BRAND)
LOGO_PNG = os.path.join(LOGO_DIR, "png")
ICON_DIR = os.path.join(BRAND, "icon")
ICON_PNG = os.path.join(ICON_DIR, "png")
GAME_ICON = os.path.join(REPO, "crates", "orvale_shell", "assets", "icon", "orvale-icon-256.rgba")

SMALL_UP_TO = 48  # icon sizes up to this use the thick, simple drawing


def svg(w, h, body, vb=None):
    vb = vb or f"0 0 {w:g} {h:g}"
    return ('<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
            f'width="{w:g}" height="{h:g}" viewBox="{vb}">{body}</svg>\n')


# ---- Letters ----

def word_width(rest, size, track):
    return sum(advance(c) * scale(size) + track * size for c in rest) - track * size


def underlined(x, base, size, lead, track=0.032):
    """`lead` (letters before the R), then R with its underline tail, then VALE. Returns SVG and the end x."""
    shapes, cx = [], x
    for c in lead:
        shapes.append((glyph_d(c), cx, base))
        cx += advance(c) * scale(size) + track * size
    rx = cx
    cx += advance("R") * scale(size) + track * size
    for c in "vale":
        shapes.append((glyph_d(c), cx, base))
        cx += advance(c) * scale(size) + track * size
    end = cx - track * size - 8 * scale(size)
    shapes.insert(len(lead), (swash_r((end - rx) / scale(size)), rx, base))
    body = chisel(shapes, size, edge_w=size * 0.042, bev=size * 0.0135, drop=size * 0.028)
    # the gem that closes the underline
    gy, r = base + 0.169 * size, size * 0.052
    body += poly([(end, gy - r), (end + r, gy), (end, gy + r), (end - r, gy)], GEM, INK, size * 0.016)
    body += poly([(end, gy - r * 0.55), (end - r * 0.5, gy), (end, gy)], "#e8ffff")
    return body, end + r


def plain(x, base, size, text, track=0.032):
    shapes, cx = [], x
    for c in text:
        shapes.append((glyph_d(c), cx, base))
        cx += advance(c) * scale(size) + track * size
    return chisel(shapes, size, edge_w=size * 0.07, bev=size * 0.014, rim=None, drop=size * 0.04)


# ---- Emblem: the O with the sword through it ----

def ring(cx, cy, size, small):
    x0, y0, x1, y1 = glyph_box("O")
    s = scale(size)
    x, base = cx - (x0 + x1) / 2 * s, cy + (y0 + y1) / 2 * s
    return chisel([(glyph_d("O"), x, base)], size, edge_w=size * (0.075 if small else 0.030), bev=size * 0.006,
                  rim=None if small else GOLD, drop=size * 0.02)


def emblem(cx, cy, size, small=False):
    ang = 45 if small else 0
    return threaded(cx, cy, size / 2, ring(cx, cy, size, small),
                    lambda: sword(cx, cy, size * 1.22, ang, art.SWORD, w=1.9 if small else 1.05, simple=small), ang)


# ---- Titles ----

def title_wide():
    w, h, size, mark = 1000, 360, 182, 252
    rest = word_width("Rvale", size, 0.032)
    x0 = (w - (mark * 0.90 + rest)) / 2
    base = h / 2 + 56
    letters, _ = underlined(x0 + mark * 0.90, base, size, "")
    return svg(w, h, letters + emblem(x0 + mark * 0.43, base - 66, mark))


def title_stacked():
    w, h, size = 600, 600, 118
    x = (w - word_width("orvale", size, 0.032)) / 2
    letters, _ = underlined(x, 522, size, "o")
    return svg(w, h, emblem(w / 2, 230, 300) + letters)


def wordmark():
    w, h, size = 640, 190, 130
    x = (w - word_width("orvale", size, 0.032)) / 2
    letters, _ = underlined(x, 135, size, "o")
    return svg(w, h, letters)


def title_small():
    """For rows under about 200 px wide: no underline or gold rim, heavier outline."""
    size = 110
    wd = word_width("orvale", size, 0.032)
    return svg(round(wd + 24), 104, plain(12, 90, size, "orvale"))


# ---- Icon ----

def icon(small):
    grad, fill = lin([(0, NIGHT_TOP), (1, NIGHT_BOTTOM)])
    body = grad + (f'<rect x="12" y="12" width="1000" height="1000" rx="220" fill="{fill}" stroke="{GOLD}" '
                   f'stroke-width="{10 if small else 22}"/>')
    if small:
        body += f'<g transform="translate(512,512) scale(1.12) translate(-512,-512)">{emblem(512, 512, 740, True)}</g>'
    else:
        body += (f'<rect x="48" y="48" width="928" height="928" rx="188" fill="none" stroke="{GOLD}" '
                 'stroke-width="6" opacity="0.7"/>' + glow(512, 512, 430, "#5f7bd6", 0.55) + emblem(512, 512, 660))
    return svg(1024, 1024, body)


def mark(small):
    """The cairn with the sword planted in it."""
    return svg(1000, 1000, cairn(art.COOL_STONE, art.COOL_MOSS, simple=small, rune=None if small else GEM))


# ---- Export ----

def render(text, width, height=None):
    return cairosvg.svg2png(bytestring=text.encode("utf-8"), output_width=width, output_height=height)


def write(path, data):
    with open(path, "wb") as out:
        out.write(data.encode("utf-8") if isinstance(data, str) else data)


def drawn(name, fn, *args):
    art.ids(name)
    text = fn(*args)
    write(os.path.join(LOGO_DIR, f"orvale-{name}.svg"), text)
    return text


def image(png):
    return Image.open(io.BytesIO(png)).convert("RGBA")


def main():
    for d in (LOGO_PNG, ICON_PNG, os.path.dirname(GAME_ICON)):
        os.makedirs(d, exist_ok=True)

    wide = drawn("lockup-horizontal", title_wide)
    stacked = drawn("lockup-stacked", title_stacked)
    words = drawn("wordmark", wordmark)
    drawn("title-small", title_small)
    drawn("emblem", lambda: svg(400, 400, emblem(200, 200, 300)))
    big, small = drawn("icon", icon, False), drawn("icon-small", icon, True)
    cairn_big, cairn_small = drawn("mark", mark, False), drawn("mark-small", mark, True)

    write(os.path.join(LOGO_PNG, "orvale-lockup-horizontal-1600.png"), render(wide, 1600))
    write(os.path.join(LOGO_PNG, "orvale-lockup-stacked-1600.png"), render(stacked, 1600))
    write(os.path.join(LOGO_PNG, "orvale-wordmark-1200.png"), render(words, 1200))
    for px in (64, 128, 256, 512, 1024):
        write(os.path.join(LOGO_PNG, f"orvale-mark-{px}.png"), render(cairn_big if px > 64 else cairn_small, px, px))
    for px in (32, 64):
        write(os.path.join(LOGO_PNG, f"orvale-mark-small-{px}.png"), render(cairn_small, px, px))

    sizes = {}
    for px in (16, 24, 32, 48, 64, 128, 256, 512, 1024):
        sizes[px] = render(small if px <= SMALL_UP_TO else big, px, px)
        write(os.path.join(ICON_PNG, f"orvale-icon-{px}.png"), sizes[px])
    ico = [16, 24, 32, 48, 64, 128, 256]
    image(sizes[256]).save(os.path.join(ICON_DIR, "orvale.ico"), format="ICO", sizes=[(p, p) for p in ico],
                           append_images=[image(sizes[p]) for p in ico[:-1]])
    image(sizes[1024]).save(os.path.join(ICON_DIR, "orvale.icns"), format="ICNS",
                            append_images=[image(sizes[p]) for p in (16, 32, 64, 128, 256, 512)])
    write(GAME_ICON, image(sizes[256]).tobytes())
    print("brand kit written")


if __name__ == "__main__":
    main()
