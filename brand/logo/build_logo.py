#!/usr/bin/env python3
"""Builds the Orvale logo family: SVG sources and PNG, ICO and ICNS exports.

Run from the repository root:  python3 brand/logo/build_logo.py
Needs: fonttools, cairosvg, Pillow. The wordmark is drawn from the bundled Marcellus font as outlines,
so every SVG renders the same with no font installed.

Outputs:
  brand/logo/*.svg            mark, wordmark and the two lockups (sources)
  brand/logo/png/             PNG exports of each of them
  brand/icon/png/orvale-icon-1024.png  the app icon master (source for every icon size)
  brand/icon/png/             icon PNGs from 16 to 1024 px
  brand/icon/orvale.ico       Windows icon (16 to 256 px)
  brand/icon/orvale.icns      macOS icon
  brand/logo/logo-options.png review sheet: before and after, both lockups, the icon at sizes
"""
import io
import os
import struct

import cairosvg
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
BRAND = os.path.dirname(HERE)
REPO = os.path.dirname(BRAND)
FONT = os.path.join(REPO, "crates", "orvale_core", "assets", "fonts", "Marcellus-Regular.ttf")
LOGO_DIR = os.path.join(BRAND, "logo")
LOGO_PNG = os.path.join(LOGO_DIR, "png")
ICON_DIR = os.path.join(BRAND, "icon")
ICON_PNG = os.path.join(ICON_DIR, "png")

# Orvale look tokens (crates/orvale_core/src/theme.rs). Kept as literals so this script has no Rust dependency.
NIGHT = "#1E2233"
PANEL = "#2A2F43"
RULE = "#4A4F68"
STROKE = "#7D82A8"
SLATE = "#6B5A6E"
STONE = "#8E889C"
STONE_LIGHT = "#B9B3C4"
CREAM = "#F4EBD0"
EMBER = "#F7B45A"
GLOW = "#FBD58A"
FAINT = "#B9B3C4"
MUTED = "#C9C3D2"

# The mark on a 16 by 16 grid: (x, y, width, height, colour), y counted from the top.
# Refined from theme::CAIRN_DETAILED: every stone is now centred on x = 8 (the top stone was half a unit
# off), the top stone is 6 wide to match the step, and the carved sun sits one unit in from the edge.
MARK16 = [
    # Bottom stone: body, lit edge, dark underside.
    (1, 12, 14, 3, STONE), (2, 12, 12, 1, STONE_LIGHT), (1, 14, 14, 1, SLATE),
    # Second stone.
    (3, 9, 10, 3, STONE_LIGHT), (4, 9, 8, 1, CREAM), (3, 11, 10, 1, SLATE),
    # Third stone.
    (4, 6, 8, 3, STONE), (5, 6, 6, 1, STONE_LIGHT), (4, 8, 8, 1, SLATE),
    # Top stone.
    (5, 3, 6, 3, STONE_LIGHT), (6, 3, 4, 1, CREAM), (5, 5, 6, 1, SLATE),
    # Carved sun, one unit clear of the stack, with a warm core.
    (12, 0, 4, 4, EMBER), (13, 1, 2, 2, GLOW),
    # Ground line.
    (0, 15, 16, 1, RULE),
]

# The version before this change, for the before and after sheet.
MARK16_BEFORE = [
    (1, 12, 14, 3, STONE), (2, 12, 12, 1, STONE_LIGHT), (1, 14, 14, 1, SLATE),
    (3, 9, 10, 3, STONE_LIGHT), (4, 9, 8, 1, CREAM), (3, 11, 10, 1, SLATE),
    (4, 6, 8, 3, STONE), (5, 6, 6, 1, STONE_LIGHT), (4, 8, 8, 1, SLATE),
    (6, 3, 5, 3, STONE_LIGHT), (7, 3, 3, 1, CREAM), (6, 5, 5, 1, SLATE),
    (11, 0, 4, 4, EMBER), (12, 1, 2, 2, GLOW), (0, 15, 16, 1, RULE),
]

# The simple mark for sizes under 48 px (theme::CAIRN), on an 8 by 8 grid.
MARK8 = [
    (0, 6, 6, 2, STONE_LIGHT), (1, 4, 4, 2, STONE), (1, 2, 3, 2, STONE_LIGHT),
    (2, 0, 2, 2, CREAM), (5, 0, 3, 3, EMBER),
]

WORD = "ORVALE"
WORD_TRACKING = 0.16  # em of letter spacing, the same as the label style

_font = TTFont(FONT)


def text_outline(text, size, tracking=WORD_TRACKING):
    """Marcellus outlines for `text` at `size` px, baseline at y = 0, text running right.

    Returns (path data, advance width in px, cap height in px)."""
    upm = _font["head"].unitsPerEm
    s = size / upm
    cmap = _font.getBestCmap()
    glyphs = _font.getGlyphSet()
    hmtx = _font["hmtx"]
    x = 0.0
    parts = []
    for i, ch in enumerate(text):
        name = cmap[ord(ch)]
        pen = SVGPathPen(glyphs)
        glyphs[name].draw(TransformPen(pen, (s, 0, 0, -s, x, 0)))
        d = pen.getCommands()
        if d:
            parts.append(d)
        x += hmtx[name][0] * s
        if i < len(text) - 1:
            x += tracking * size
    cap = _font["OS/2"].sCapHeight * s
    return " ".join(parts), x, cap


def mark_rects(x0, y0, size, grid, stones):
    u = size / grid
    out = []
    for x, y, w, h, c in stones:
        out.append(
            f'<rect x="{x0 + x * u:.3f}" y="{y0 + y * u:.3f}" '
            f'width="{w * u:.3f}" height="{h * u:.3f}" fill="{c}"/>'
        )
    return "\n".join(out)


def svg_doc(w, h, body, bg=None):
    bg_el = f'<rect width="{w:g}" height="{h:g}" fill="{bg}"/>\n' if bg else ""
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:g} {h:g}" '
        f'width="{w:g}" height="{h:g}">\n{bg_el}{body}\n</svg>\n'
    )


def wordmark_path(x, baseline, size, fill=CREAM):
    d, width, cap = text_outline(WORD, size)
    el = f'<path transform="translate({x:.2f} {baseline:.2f})" d="{d}" fill="{fill}"/>'
    return el, width, cap


# ---- Marks ----

def mark_svg(stones, grid, bg=None):
    return svg_doc(grid, grid, mark_rects(0, 0, grid, grid, stones), bg)


def wordmark_svg(size=160, pad=32):
    d, width, cap = text_outline(WORD, size)
    w = width + 2 * pad
    h = cap + 2 * pad
    el, _, _ = wordmark_path(pad, pad + cap, size)
    return svg_doc(w, h, el)


def lockup_stacked_svg():
    pad, mark, gap, size = 64, 192, 56, 112
    d, width, cap = text_outline(WORD, size)
    w = max(mark, width) + 2 * pad
    h = pad + mark + gap + cap + pad
    body = mark_rects((w - mark) / 2, pad, mark, 16, MARK16)
    el, _, _ = wordmark_path((w - width) / 2, pad + mark + gap + cap, size)
    return svg_doc(w, h, body + "\n" + el)


def lockup_horizontal_svg():
    pad, mark, gap, size = 48, 104, 36, 96
    d, width, cap = text_outline(WORD, size)
    h = mark + 2 * pad
    w = pad + mark + gap + width + pad
    cy = h / 2
    body = mark_rects(pad, cy - mark / 2, mark, 16, MARK16)
    el, _, _ = wordmark_path(pad + mark + gap, cy + cap / 2, size)
    return svg_doc(w, h, body + "\n" + el)


# ---- App icon ----

def _octagon(d, s, c):
    """A square inset by `d` inside a 1024 box, with its corners cut at 45 degrees.

    `c` is the cut on the outer edge. Moving a 45-degree cut inward by d changes its size by (sqrt(2) - 2) * d."""
    k = c + (2 ** 0.5 - 2) * d
    a, b = d, s - d
    pts = [(a + k, a), (b - k, a), (b, a + k), (b, b - k), (b - k, b), (a + k, b), (a, b - k), (a, a + k)]
    return " ".join(f"{x:.1f},{y:.1f}" for x, y in pts)


def icon_svg(mini=False, frame=True, mark_px=None):
    """The app icon at 1024. The mark sits on a chamfered NIGHT tile, the same cut corners as the game's panels.

    mini: the 8 by 8 mark, for sizes under 48 px. frame: the double panel frame (STROKE and RULE lines)."""
    s = 1024
    cut = 150
    if mark_px is None:
        mark_px = 560 if frame else 600
    grid = 8 if mini else 16
    stones = MARK8 if mini else MARK16
    body = [f'<polygon points="{_octagon(0, s, cut)}" fill="{NIGHT}"/>']
    if frame:
        body.append(f'<polygon points="{_octagon(48, s, cut)}" fill="none" stroke="{STROKE}" stroke-width="8"/>')
        body.append(f'<polygon points="{_octagon(84, s, cut)}" fill="none" stroke="{RULE}" stroke-width="6"/>')
    x0 = (s - mark_px) / 2
    body.append(mark_rects(x0, x0, mark_px, grid, stones))
    return svg_doc(s, s, "\n".join(body))


ICON_MASTER = os.path.join(ICON_PNG, "orvale-icon-1024.png")


def icon_png_for(px):
    """The app icon at px, resized from the committed 1024 px master (Glow Steel concept)."""
    im = Image.open(ICON_MASTER).convert("RGBA")
    buf = io.BytesIO()
    im.resize((px, px), Image.LANCZOS).save(buf, format="PNG")
    return buf.getvalue()


def icon_svg_for(px):
    """The icon as it should look at `px` pixels: frame and fine mark when large, simpler marks when small."""
    if px >= 128:
        return icon_svg(mini=False, frame=True)
    if px >= 48:
        return icon_svg(mini=False, frame=False, mark_px=600)
    return icon_svg(mini=True, frame=False, mark_px=600)


def render_png(svg_text, px, path=None):
    """A square PNG of `px` pixels (the mark and the icon)."""
    data = cairosvg.svg2png(bytestring=svg_text.encode("utf-8"), output_width=px, output_height=px)
    if path:
        with open(path, "wb") as f:
            f.write(data)
    return data


def render_width(svg_text, width, path=None):
    """A PNG `width` pixels wide with the SVG's own aspect ratio (the wordmark and the lockups)."""
    data = cairosvg.svg2png(bytestring=svg_text.encode("utf-8"), output_width=width)
    if path:
        with open(path, "wb") as f:
            f.write(data)
    return data


def write_ico(path, sizes):
    """Windows icon with PNG entries. Each size is rendered for its own pixel size."""
    blobs = [(px, render_png(icon_svg_for(px), px)) for px in sizes]
    header = struct.pack("<HHH", 0, 1, len(blobs))
    offset = 6 + 16 * len(blobs)
    entries = b""
    data = b""
    for px, blob in blobs:
        w = 0 if px >= 256 else px
        entries += struct.pack("<BBBBHHII", w, w, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)
        data += blob
    with open(path, "wb") as f:
        f.write(header + entries + data)


def write_text(path, text):
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def write_files():
    for d in (LOGO_DIR, LOGO_PNG, ICON_DIR, ICON_PNG):
        os.makedirs(d, exist_ok=True)

    # Sources.
    write_text(os.path.join(LOGO_DIR, "orvale-mark.svg"), mark_svg(MARK16, 16))
    write_text(os.path.join(LOGO_DIR, "orvale-mark-small.svg"), mark_svg(MARK8, 8))
    write_text(os.path.join(LOGO_DIR, "orvale-wordmark.svg"), wordmark_svg())
    write_text(os.path.join(LOGO_DIR, "orvale-lockup-stacked.svg"), lockup_stacked_svg())
    write_text(os.path.join(LOGO_DIR, "orvale-lockup-horizontal.svg"), lockup_horizontal_svg())

    # PNG exports: the mark at the sizes the game and launcher draw it, lockups at 1600 px wide.
    for px in (64, 128, 256, 512, 1024):
        render_png(mark_svg(MARK16, 16), px, os.path.join(LOGO_PNG, f"orvale-mark-{px}.png"))
    render_png(mark_svg(MARK8, 8), 32, os.path.join(LOGO_PNG, "orvale-mark-small-32.png"))
    render_png(mark_svg(MARK8, 8), 64, os.path.join(LOGO_PNG, "orvale-mark-small-64.png"))
    render_width(wordmark_svg(), 1200, os.path.join(LOGO_PNG, "orvale-wordmark-1200.png"))
    render_width(lockup_stacked_svg(), 1600, os.path.join(LOGO_PNG, "orvale-lockup-stacked-1600.png"))
    render_width(lockup_horizontal_svg(), 1600, os.path.join(LOGO_PNG, "orvale-lockup-horizontal-1600.png"))

    # Icon PNGs, each size drawn for its own pixel size.
    # The 1024 px master is the source; only the sizes are rebuilt from it.
    icon_sizes = (16, 24, 32, 48, 64, 128, 256, 512)
    for px in icon_sizes:
        with open(os.path.join(ICON_PNG, f"orvale-icon-{px}.png"), "wb") as f:
            f.write(icon_png_for(px))
    Image.open(ICON_MASTER).convert("RGBA").save(
        os.path.join(ICON_DIR, "orvale.icns"), format="ICNS"
    )
    Image.open(ICON_MASTER).convert("RGBA").save(
        os.path.join(ICON_DIR, "orvale.ico"), format="ICO",
        sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)],
    )
    # The in-game icon: straight RGBA bytes at 256 px, read by crates/orvale_core/src/icon.rs.
    rgba_path = os.path.join(REPO, "crates", "orvale_core", "assets", "icon", "orvale-icon-256.rgba")
    with open(rgba_path, "wb") as f:
        f.write(Image.open(ICON_MASTER).convert("RGBA").resize((256, 256), Image.LANCZOS).tobytes())


# ---- Review sheet ----

def paste_png(canvas, png_bytes, width, xy):
    im = Image.open(io.BytesIO(png_bytes)).convert("RGBA")
    if im.size[0] != width:
        im = im.resize((width, width), Image.LANCZOS)
    canvas.alpha_composite(im, xy)
    return im.size


def paste_svg(canvas, svg_text, width, xy):
    im = Image.open(io.BytesIO(render_width(svg_text, width))).convert("RGBA")
    canvas.alpha_composite(im, xy)
    return im.size


def build_sheet(path):
    W = 1600
    font_big = ImageFont.truetype(FONT, 44)
    font_mid = ImageFont.truetype(FONT, 26)
    font_small = ImageFont.truetype(FONT, 18)
    bg = Image.new("RGBA", (W, 1560), NIGHT)
    draw = ImageDraw.Draw(bg)

    def rgb(h):
        return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))

    draw.text((60, 40), "ORVALE LOGO", font=font_big, fill=rgb(CREAM))
    draw.text((60, 100), "Before and after, two lockup options, and the icon at sizes.", font=font_small, fill=rgb(FAINT))

    # 1. Mark, before and after.
    draw.text((60, 150), "1. MARK: BEFORE AND AFTER", font=font_mid, fill=rgb(EMBER))
    for i, (label, stones) in enumerate((("Before: the in-game cairn", MARK16_BEFORE), ("After: refined", MARK16))):
        x = 60 + i * 380
        tile = Image.new("RGBA", (340, 340), rgb(PANEL) + (255,))
        bg.alpha_composite(tile, (x, 200))
        paste_svg(bg, mark_svg(stones, 16), 260, (x + 40, 240))
        draw.text((x, 556), label, font=font_small, fill=rgb(MUTED))
    # Small-size check: the simple mark at 32 and 64 px, beside the fine one at 64.
    sx = 860
    draw.text((sx, 200), "Small sizes (under 48 px use the 8 by 8 mark)", font=font_small, fill=rgb(MUTED))
    tile = Image.new("RGBA", (680, 300), rgb(PANEL) + (255,))
    bg.alpha_composite(tile, (sx, 230))
    paste_svg(bg, mark_svg(MARK16, 16), 128, (sx + 40, 260))
    paste_svg(bg, mark_svg(MARK8, 8), 64, (sx + 220, 260))
    paste_svg(bg, mark_svg(MARK8, 8), 32, (sx + 220, 350))
    paste_svg(bg, mark_svg(MARK8, 8), 16, (sx + 220, 410))
    draw.text((sx + 320, 262), "16-grid mark, 128 px", font=font_small, fill=rgb(FAINT))
    draw.text((sx + 320, 300), "8-grid mark, 64 px / 32 px / 16 px", font=font_small, fill=rgb(FAINT))

    # 2. Option A: stacked lockup.
    draw.text((60, 620), "2. OPTION A: STACKED (mark over wordmark)", font=font_mid, fill=rgb(EMBER))
    tile = Image.new("RGBA", (700, 480), rgb(PANEL) + (255,))
    bg.alpha_composite(tile, (60, 670))
    paste_svg(bg, lockup_stacked_svg(), 600, (110, 730))

    # 3. Option B: horizontal lockup.
    draw.text((800, 620), "3. OPTION B: HORIZONTAL (mark beside wordmark)", font=font_mid, fill=rgb(EMBER))
    tile = Image.new("RGBA", (740, 480), rgb(PANEL) + (255,))
    bg.alpha_composite(tile, (800, 670))
    paste_svg(bg, lockup_horizontal_svg(), 640, (850, 790))

    # 4. App icon at sizes.
    draw.text((60, 1190), "4. APP ICON (one family with the mark)", font=font_mid, fill=rgb(EMBER))
    paste_png(bg, icon_png_for(512), 260, (60, 1240))
    x = 380
    for px in (128, 64, 48, 32, 24, 16):
        paste_png(bg, icon_png_for(px), px, (x, 1240 + (256 - px)))
        x += px + 24
    draw.text((380, 1250), "Shown at 128, 64, 48, 32, 24 and 16 px. Under 48 px the simple mark is used.", font=font_small, fill=rgb(FAINT))
    bg.convert("RGB").save(path)


def main():
    write_files()
    build_sheet(os.path.join(LOGO_DIR, "logo-options.png"))
    print("Wrote the logo family under", LOGO_DIR, "and", ICON_DIR)


if __name__ == "__main__":
    main()
