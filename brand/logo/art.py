"""Drawing code for the Oathblade brand (Nate's pick, 21 Dec 2026): type, sword, rocks and the cairn, as SVG.

`build_logo.py` lays these out and exports them. Everything is drawn here; there are no hand-edited SVGs.
"""
import math
import os
import random

import pathops
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.ttLib import TTFont

HERE = os.path.dirname(os.path.abspath(__file__))
FONT = os.path.join(HERE, "..", "fonts", "CinzelDecorative-Black.ttf")
CAP = 700  # cap height of the font, in font units

# ---- The Oathblade colours (brand/STYLE.md says where each one goes) ----
INK = "#120f24"  # outline around every shape
NIGHT_TOP, NIGHT_BOTTOM = "#2b3566", "#120f2a"
GOLD, GOLD_LIGHT = "#d9a94f", "#ffe7a8"
SILVER = ((0, "#ffffff"), (0.48, "#d4dcf4"), (0.54, "#8c98c2"), (1, "#e4e9fb"))
SILVER_SHADE, SHADOW = "#4d5684", "#0d0a1c"
STEEL_LIGHT, STEEL_DARK, FULLER = "#f4f7ff", "#8d99bd", "#5b668f"
GRIP, GRIP_WRAP = "#3a2850", "#8a5f9a"
GEM = "#57d6e0"
COOL_STONE = ["#1d1b3a", "#333463", "#4f5488", "#747cab", "#a3abce", "#d5dcf2", "#ffffff"]
COOL_MOSS = ("#1f4a4d", "#3c7d74", "#8fd0b4")

SWORD = dict(edge=INK, blade_light=STEEL_LIGHT, blade_dark=STEEL_DARK, fuller=FULLER, hilt=GOLD,
             hilt_light=GOLD_LIGHT, grip=GRIP, grip_wrap=GRIP_WRAP, gem=GEM)

_ids = ["o", 0]


def ids(prefix):
    """Start a new SVG file: its ids are prefixed so that several files can sit on one web page."""
    _ids[0], _ids[1] = prefix, 0


def uid(p="i"):
    _ids[1] += 1
    return f"{_ids[0]}-{p}{_ids[1]}"


def f(x):
    return f"{x:.1f}"

def poly(pts, fill="none", stroke="none", sw=0, extra=""):
    d = "M" + " L".join(f"{f(x)},{f(y)}" for x, y in pts) + "Z"
    return f'<path d="{d}" fill="{fill}" stroke="{stroke}" stroke-width="{sw}" stroke-linejoin="round" {extra}/>'

def line(pts, stroke, sw, extra=""):
    d = "M" + " L".join(f"{f(x)},{f(y)}" for x, y in pts)
    return f'<path d="{d}" fill="none" stroke="{stroke}" stroke-width="{sw:.2f}" stroke-linecap="round" stroke-linejoin="round" {extra}/>'

def lin(stops, x1=0, y1=0, x2=0, y2=1, user=False):
    i = uid("g")
    u = ' gradientUnits="userSpaceOnUse"' if user else ""
    s = "".join(f'<stop offset="{o}" stop-color="{c}"/>' for o, c in stops)
    return f'<linearGradient id="{i}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"{u}>{s}</linearGradient>', f"url(#{i})"

def rad(stops):
    i = uid("r")
    s = "".join(f'<stop offset="{o}" stop-color="{c}" stop-opacity="{a}"/>' for o, c, a in stops)
    return f'<radialGradient id="{i}">{s}</radialGradient>', f"url(#{i})"

def glow(cx, cy, r, color, a=0.9):
    d, u = rad([(0, color, a), (0.35, color, a * 0.45), (1, color, 0)])
    return f'{d}<circle cx="{f(cx)}" cy="{f(cy)}" r="{f(r)}" fill="{u}"/>'

# ---- Type ----

_font = None


def font():
    global _font
    if _font is None:
        _font = TTFont(FONT, recalcTimestamp=False)
    return _font


def _draw(ch, pen):
    glyphs = font().getGlyphSet()
    glyphs[font().getBestCmap()[ord(ch)]].draw(pen)


def glyph_box(ch):
    bp = BoundsPen(font().getGlyphSet())
    _draw(ch, bp)
    return bp.bounds


def advance(ch):
    return font().getGlyphSet()[font().getBestCmap()[ord(ch)]].width


def glyph_d(ch):
    """The letter's outline, with overlapping strokes joined so the bevel only follows the outside."""
    path = pathops.Path()
    _draw(ch, path.getPen())
    out = SVGPathPen(None)
    pathops.union(list(path.contours), out)
    return out.getCommands()


def scale(size):
    return size / font()["head"].unitsPerEm


def place(x, base, size):
    """The transform that puts font units (y up) at pen position x on the baseline."""
    s = scale(size)
    return f"translate({f(x)},{f(base)}) scale({s:.5f},{-s:.5f})"


def swash_r(end):
    """The R with its tail drawn on into the underline: one shape, so no line crosses a letter.

    `end` is how far the underline runs, in font units from the R's own origin. Its top stays below
    -110 once past the R, so it never touches the letters that follow."""
    path = pathops.Path()
    _draw("R", path.getPen())
    tail = pathops.Path()
    p = tail.getPen()
    u = font()["head"].unitsPerEm
    mid = 0.5 * (end + 1.0 * u)
    p.moveTo((0.78 * u, -0.105 * u))
    p.curveTo((0.98 * u, -0.215 * u), (mid, -0.125 * u), (end, -0.160 * u))
    p.lineTo((end, -0.178 * u))
    p.curveTo((mid, -0.190 * u), (1.22 * u, -0.238 * u), (0.945 * u, -0.232 * u))
    p.curveTo((0.86 * u, -0.230 * u), (0.76 * u, -0.150 * u), (0.78 * u, -0.105 * u))
    p.closePath()
    out = SVGPathPen(None)
    pathops.union(list(path.contours) + list(tail.contours), out)
    return out.getCommands()


def chisel(shapes, size, edge_w=8.0, bev=2.4, rim=GOLD, drop=5.0):
    """Silver letters: drop shadow, gold rim, ink outline, metal fill, lit top-left and shaded bottom-right.

    `shapes` is a list of (path data in font units, pen x, baseline y). Each path is written once."""
    s = scale(size)
    g = uid("g")
    stops = "".join(f'<stop offset="{o}" stop-color="{c}"/>' for o, c in SILVER)
    o = [f'<linearGradient id="{g}" gradientUnits="userSpaceOnUse" x1="0" y1="{CAP}" x2="0" y2="0">{stops}</linearGradient>']
    names = []
    for d, x, base in shapes:
        n = uid("p")
        o.append(f'<defs><path id="{n}" d="{d}"/></defs>')
        names.append((n, x, base))

    def use(n, x, base, attrs, dx=0.0, dy=0.0):
        return f'<use href="#{n}" xlink:href="#{n}" transform="{place(x + dx, base + dy, size)}" {attrs}/>'

    for n, x, base in names:
        o.append(use(n, x, base, f'fill="{SHADOW}" opacity="0.55" stroke="{SHADOW}" stroke-width="{edge_w / s:.1f}"', 0, drop))
    if rim:
        for n, x, base in names:
            o.append(use(n, x, base, f'fill="none" stroke="{rim}" stroke-width="{(edge_w * 1.75) / s:.1f}" stroke-linejoin="round"'))
    for n, x, base in names:
        o.append(use(n, x, base, f'fill="{INK}" stroke="{INK}" stroke-width="{edge_w / s:.1f}" stroke-linejoin="round"'))
    for n, x, base in names:
        c = uid("c")
        # a clip needs the shape itself: <use> inside clipPath is not read by every renderer
        d = shapes[[m[0] for m in names].index(n)][0]
        o.append(f'<clipPath id="{c}"><path d="{d}" transform="{place(x, base, size)}"/></clipPath>')
        o.append(use(n, x, base, f'fill="url(#{g})"'))
        o.append(f'<g clip-path="url(#{c})">')
        o.append(use(n, x, base, f'fill="none" stroke="{SILVER_SHADE}" stroke-width="{bev * 2.2 / s:.1f}"', -bev * 0.8, -bev * 0.8))
        o.append(use(n, x, base, f'fill="none" stroke="#ffffff" stroke-width="{bev * 1.6 / s:.1f}"', bev * 0.8, bev * 0.8))
        o.append("</g>")
    return "".join(o)


# ---------------------------------------------------------------- sword
def sword(cx, cy, L, ang, pal, w=1.0, simple=False, part="all", gem=None):
    """Sword centred on (cx,cy), total length L, tip towards angle ang (0 = up, clockwise)."""
    hw = L * 0.040 * w          # blade half width
    top = -L / 2
    gy = L * 0.19               # guard line
    o = [f'<g transform="translate({f(cx)},{f(cy)}) rotate({ang})">']
    ow = L * (0.022 if simple else 0.010)
    edge = pal["edge"]
    blade = [(0, top), (hw, top + hw * 2.6), (hw * 0.86, gy), (-hw * 0.86, gy), (-hw, top + hw * 2.6)]
    o.append(poly(blade, edge, edge, ow * 2))
    o.append(poly([(0, top), (hw, top + hw * 2.6), (hw * 0.86, gy), (0, gy)], pal["blade_dark"]))
    o.append(poly([(0, top), (-hw, top + hw * 2.6), (-hw * 0.86, gy), (0, gy)], pal["blade_light"]))
    if not simple:
        o.append(line([(0, top + hw * 4.2), (0, gy - hw)], pal["fuller"], hw * 0.42))
        o.append(line([(-hw * 0.72, top + hw * 3.2), (-hw * 0.62, gy - 2)], "#ffffff", hw * 0.12, 'opacity="0.85"'))
    # guard: swept quillons
    g = L * 0.135
    gt = L * 0.030 * (1.25 if simple else 1)
    guard = [(-g, gy - gt * 1.5), (-g * 0.82, gy - gt * 0.2), (-hw * 1.5, gy - gt * 0.5), (0, gy - gt * 1.1),
             (hw * 1.5, gy - gt * 0.5), (g * 0.82, gy - gt * 0.2), (g, gy - gt * 1.5), (g * 0.93, gy + gt * 0.7),
             (hw * 1.6, gy + gt), (0, gy + gt * 1.5), (-hw * 1.6, gy + gt), (-g * 0.93, gy + gt * 0.7)]
    o.append(poly(guard, pal["hilt"], edge, ow * 2))
    if not simple:
        o.append(line([(-g * 0.9, gy - gt * 0.6), (-g * 0.75, gy + gt * 0.05), (-hw * 1.4, gy - gt * 0.1)], pal["hilt_light"], ow * 1.1))
        o.append(line([(g * 0.9, gy - gt * 0.6), (g * 0.75, gy + gt * 0.05), (hw * 1.4, gy - gt * 0.1)], pal["hilt_light"], ow * 1.1))
    grip_top, grip_bot, gw = gy + gt * 1.3, L / 2 - L * 0.065, hw * 0.66
    o.append(poly([(-gw, grip_top), (gw, grip_top), (gw * 0.85, grip_bot), (-gw * 0.85, grip_bot)], pal["grip"], edge, ow * 1.6))
    if not simple:
        n = 6
        for i in range(n):
            y = grip_top + (grip_bot - grip_top) * (i + 0.3) / n
            o.append(line([(-gw * 0.85, y + gw * 0.7), (gw * 0.85, y)], pal["grip_wrap"], gw * 0.34))
    pr = L * 0.040 * (1.2 if simple else 1)
    py = L / 2 - pr * 0.9
    o.append(poly([(0, py - pr * 1.1), (pr, py), (0, py + pr * 1.25), (-pr, py)], pal["hilt"], edge, ow * 2))
    o.append(f'<circle cx="0" cy="{f(py)}" r="{f(pr*0.48)}" fill="{gem or pal["gem"]}"/>')
    o.append(f'<circle cx="0" cy="{f(gy+gt*0.15)}" r="{f(gt*0.62)}" fill="{gem or pal["gem"]}" stroke="{edge}" stroke-width="{f(ow*0.7)}"/>')
    if not simple:
        o.append(f'<circle cx="{f(-gt*0.2)}" cy="{f(gy-gt*0.05)}" r="{f(gt*0.18)}" fill="#fff"/>')
    o.append("</g>")
    return "".join(o)

def threaded(cx, cy, R, ring_svg, sword_fn, ang):
    """The sword goes through the ring: behind it at the tip side, in front at the hilt side."""
    c = uid("c")
    a = math.radians(ang)
    # half plane on the hilt side of the ring centre
    ux, uy = -math.sin(a), math.cos(a)
    vx, vy = -uy, ux
    B = R * 4
    half = [(cx + vx * B, cy + vy * B), (cx - vx * B, cy - vy * B),
            (cx - vx * B + ux * B, cy - vy * B + uy * B), (cx + vx * B + ux * B, cy + vy * B + uy * B)]
    s1 = sword_fn()
    return (s1 + ring_svg + f'<clipPath id="{c}">{poly(half, "#000")}</clipPath><g clip-path="url(#{c})">{sword_fn()}</g>')

# ---------------------------------------------------------------- rocks
def mix(a, b, t):
    a, b = [int(a[i:i+2], 16) for i in (1, 3, 5)], [int(b[i:i+2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{round(x+(y-x)*t):02x}" for x, y in zip(a, b))

def ramp(cols, t):
    t = max(0.0, min(0.999, t)) * (len(cols) - 1)
    i = int(t)
    return mix(cols[i], cols[i + 1], t - i)

STONE = ["#262040", "#423858", "#635673", "#897a8c", "#b7a3a2", "#e8ceb0", "#ffe9c4"]

def rock(cx, cy, rx, ry, seed, cols=STONE, moss=None, cracks=2, tilt=0.0, outline="#17122b", ow=5, detail=True):
    R = random.Random(seed)
    n = 15
    ca, sa = math.cos(math.radians(tilt)), math.sin(math.radians(tilt))
    def rot(x, y):
        return (cx + x * ca - y * sa, cy + x * sa + y * ca)
    outer, inner = [], []
    for i in range(n):
        a = -math.pi + 2 * math.pi * (i + R.uniform(-0.25, 0.25)) / n
        c, s = math.cos(a), math.sin(a)
        # flattened superellipse: flat top and bottom so stones can sit on each other
        k = 0.58
        x = math.copysign(abs(c) ** (0.72), c) * rx * R.uniform(0.91, 1.07)
        y = math.copysign(abs(s) ** k, s) * ry * R.uniform(0.88, 1.08)
        outer.append((x, y))
        q = R.uniform(0.60, 0.76)
        inner.append((x * q + rx * 0.05 + R.uniform(-0.04, 0.04) * rx, y * q * 0.88 - ry * 0.08 + R.uniform(-0.09, 0.09) * ry))
    P = [rot(*p) for p in outer]
    Q = [rot(*p) for p in inner]
    L = (0.55, -0.74, 0.38)
    cid = uid("rk")
    o = [f'<clipPath id="{cid}">{poly(P, "#000")}</clipPath>', poly(P, cols[1], outline, ow * 2)]
    facets = []
    for i in range(n):
        j = (i + 1) % n
        mx = (outer[i][0] + outer[j][0]) / 2 / rx
        my = (outer[i][1] + outer[j][1]) / 2 / ry
        l = math.hypot(mx, my) or 1
        nx, ny, nz = mx / l * 0.86, my / l * 0.86, 0.5
        b = nx * L[0] + ny * L[1] + nz * L[2]
        t = 0.34 + 0.56 * b + R.uniform(-0.05, 0.05)
        quad = [P[i], P[j], Q[j], Q[i]]
        facets.append((quad, t))
        col = ramp(cols, t)
        o.append(poly([P[i], P[j], Q[j]], col, col, 1.2))
        col2 = ramp(cols, t + R.uniform(-0.07, 0.07))
        o.append(poly([P[i], Q[j], Q[i]], col2, col2, 1.2))
    d, u = lin([(0, ramp(cols, 0.70)), (0.55, ramp(cols, 0.50)), (1, ramp(cols, 0.34))], 0.8, 0, 0.2, 1)
    o.append(d + poly(Q, u, u, 1))
    o.append(f'<g clip-path="url(#{cid})">')
    # broad planes on the face
    for _ in range(4 if detail else 2):
        a, b, c = R.sample(Q, 3)
        o.append(poly([a, b, c], ramp(cols, R.uniform(0.38, 0.72)), extra='opacity="0.55"'))
    if detail:
        for _ in range(int(rx * ry / 190)):
            x, y = rot(R.uniform(-rx, rx), R.uniform(-ry, ry))
            r = R.uniform(0.8, 2.6)
            o.append(f'<circle cx="{f(x)}" cy="{f(y)}" r="{r:.1f}" fill="{cols[R.choice([0,1,5])]}" opacity="{R.uniform(0.3,0.7):.2f}"/>')
    for k in range(cracks):
        x, y = R.uniform(-0.6, 0.6) * rx, -ry * R.uniform(0.8, 1.05)
        if k % 2:
            y = -y
        dy = 1 if y < 0 else -1
        pts = [(x, y)]
        for s in range(4):
            x += R.uniform(-0.11, 0.11) * rx
            y += dy * R.uniform(0.14, 0.30) * ry
            pts.append((x, y))
        w = ow * 0.95
        for s in range(len(pts) - 1):
            o.append(line([rot(*pts[s]), rot(*pts[s+1])], cols[0], w * (1 - s / len(pts))))
            o.append(line([rot(pts[s][0] + 3, pts[s][1] + 2), rot(pts[s+1][0] + 3, pts[s+1][1] + 2)], cols[5], w * 0.4 * (1 - s / len(pts)), 'opacity="0.7"'))
        bx, by = pts[2]
        o.append(line([rot(bx, by), rot(bx + R.choice([-1, 1]) * rx * 0.13, by + dy * ry * 0.13)], cols[0], w * 0.4))
    # bounce shadow at the base
    d, u = lin([(0, "#1a1436"), (1, "#1a1436")])
    o.append(poly([rot(-rx*1.1, ry*0.55), rot(rx*1.1, ry*0.62), rot(rx*1.1, ry*1.3), rot(-rx*1.1, ry*1.3)], "#1a1436", extra='opacity="0.34"'))
    o.append("</g>")
    # rim light on the edges facing the sun
    for i in range(n):
        j = (i + 1) % n
        mx, my = (outer[i][0] + outer[j][0]) / 2 / rx, (outer[i][1] + outer[j][1]) / 2 / ry
        if mx * L[0] + my * L[1] > 0.45:
            o.append(line([P[i], P[j]], cols[6], ow * 0.75))
    if moss:
        o.append(mossy(outer, rot, rx, ry, R, moss, detail))
    return "".join(o)

def mossy(outer, rot, rx, ry, R, moss, detail):
    """A cap of moss that lies on the top left of a stone and drips down it."""
    dark, mid, light = moss
    top = sorted([p for p in outer if p[1] < -ry * 0.45 and p[0] < rx * 0.35], key=lambda p: p[0])
    if len(top) < 2:
        return ""
    upper = []
    for a, b in zip(top, top[1:]):
        for k in range(4):
            t = k / 4
            upper.append((a[0] + (b[0]-a[0])*t, a[1] + (b[1]-a[1])*t - R.uniform(0.0, 0.10) * ry))
    upper.append(top[-1])
    low = []
    for i, p in enumerate(reversed(upper)):
        drip = R.uniform(0.12, 0.30) if i % 3 else R.uniform(0.32, 0.62)
        taper = math.sin(math.pi * (i + 0.5) / len(upper)) ** 0.5
        low.append((p[0], p[1] + ry * drip * taper + 3))
    shape = [rot(*p) for p in upper + low]
    o = [poly(shape, mid, dark, 3)]
    for p in upper[:: (1 if detail else 3)]:
        x, y = rot(p[0], p[1] + ry * 0.04)
        o.append(f'<circle cx="{f(x)}" cy="{f(y)}" r="{R.uniform(0.045,0.085)*ry:.1f}" fill="{mid}"/>')
        o.append(f'<circle cx="{f(x+2)}" cy="{f(y-2)}" r="{R.uniform(0.022,0.045)*ry:.1f}" fill="{light}"/>')
    if detail:
        for _ in range(26):
            p = R.choice(upper)
            x, y = rot(p[0] + R.uniform(-8, 8), p[1] + R.uniform(0, 0.2) * ry)
            o.append(f'<circle cx="{f(x)}" cy="{f(y)}" r="{R.uniform(1.2,3):.1f}" fill="{R.choice([dark,light])}"/>')
    return "".join(o)

MOSS = ("#27462f", "#4f7d3a", "#a9c65c")

def tuft(x, y, s, col, R):
    o = []
    for i in range(7):
        a = -math.pi/2 + R.uniform(-0.8, 0.8)
        l = s * R.uniform(0.5, 1.0)
        o.append(poly([(x + i*s*0.09 - s*0.3, y), (x + i*s*0.09 - s*0.3 + math.cos(a)*l, y + math.sin(a)*l), (x + i*s*0.09 - s*0.18, y)], col))
    return "".join(o)

def ground_shadow(cx, cy, rx, ry, a=0.6):
    d, u = rad([(0, "#0d0a1c", a), (0.7, "#0d0a1c", a*0.6), (1, "#0d0a1c", 0)])
    return f'{d}<ellipse cx="{f(cx)}" cy="{f(cy)}" rx="{f(rx)}" ry="{f(ry)}" fill="{u}"/>'

def cairn(cols=STONE, moss=MOSS, simple=False, rune=None, outline="#17122b"):
    """The cairn, drawn in a 1000 x 1000 box."""
    R = random.Random(11)
    det = not simple
    o = [ground_shadow(500, 905, 440, 70)]
    if simple:
        o.append(rock(500, 800, 350, 118, 3, cols, None, 0, -1, outline, 16, False))
        o.append(rock(520, 598, 262, 100, 8, cols, None, 0, 4, outline, 16, False))
        o.append(rock(484, 430, 186, 84, 5, cols, moss, 0, -5, outline, 16, False))
    else:
        o.append(rock(212, 874, 118, 56, 21, cols, moss, 1, -8, outline, 4, det))
        o.append(rock(500, 812, 332, 108, 3, cols, moss, 3, -1, outline, 5, det))
        o.append(rock(810, 878, 96, 50, 22, cols, None, 1, 9, outline, 4, det))
        o.append(ground_shadow(520, 705, 250, 38, 0.75))
        o.append(rock(524, 632, 248, 90, 8, cols, None, 2, 4, outline, 5, det))
        o.append(ground_shadow(500, 545, 190, 30, 0.75))
        o.append(rock(482, 480, 182, 80, 5, cols, moss, 2, -5, outline, 5, det))
        o.append(ground_shadow(505, 402, 130, 22, 0.7))
        o.append(rock(510, 350, 122, 63, 13, cols, None, 2, 6, outline, 5, det))
    if rune:
        cx, cy, s = 512, 636, 56
        o.append(glow(cx, cy, 120, rune, 0.55))
        for dx, c, w in ((0, "#17122b", 20), (0, rune, 10), (0, "#fff6d8", 3)):
            o.append(line([(cx - s*0.55, cy + s*0.5), (cx - s*0.55, cy - s*0.1), (cx, cy - s*0.65), (cx + s*0.55, cy - s*0.1), (cx + s*0.55, cy + s*0.5)], c, w))
            o.append(line([(cx, cy - s*0.15), (cx, cy + s*0.55)], c, w))
    # the sword planted in the top stone
    sx, sy, length = 512, 188, 350
    o.append(glow(sx, 250, 190, GEM, 0.45))
    cid = uid("sw")
    o.append(f'<clipPath id="{cid}"><rect x="0" y="0" width="1000" height="322"/></clipPath><g clip-path="url(#{cid})">')
    o.append(sword(sx + 4, sy, length, 185 if not simple else 180, dict(SWORD, edge=outline),
                   w=1.9 if simple else 1.4, simple=simple))
    o.append("</g>")
    o.append(line([(478, 320), (505, 327), (548, 316)], outline, 9))
    if not simple:
        for x, y, s in ((140, 920, 74), (300, 915, 52), (742, 916, 60), (874, 918, 46), (640, 922, 38)):
            o.append(tuft(x, y, s, moss[0] if moss else outline, R))
            o.append(tuft(x + 10, y + 3, s * 0.72, moss[1] if moss else cols[2], R))
    return "".join(o)
