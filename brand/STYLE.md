# Oathblade style (Nate's pick, 21 December 2026)

Silver letters and a sword on night blue, with gold trim and one cyan gem, over the game's own mountains.
This page is what every screen that carries the brand is built from.

## What it changes, and what stays

**Changes:** the logo, icons, cairn mark, banner, and the frame around brand moments (title, loading, launcher,
installer, website header and hero).

**Stays:** the sunset world and its blue-purple shade, Marcellus for headings and buttons, Spectral for body
text, the game's numerals and tooltip fonts, the 16 chat colours, and every layout Nate has set (the launcher
keeps its progress-in-the-button). Cinzel Decorative is for the logo only. Never set interface text in it.

This page is the only source for the brand's colours, type, strokes, ornament and logo use. Other docs link here
instead of repeating it. In code the colours are the `BRAND_*` constants in `crates/orvale_shell/src/theme.rs`.

## Where each logo shows, and who owns it

| Surface | Logo | Owner (21 December 2026) |
| --- | --- | --- |
| Title screen, loading splash | Stacked-canvas title | Branding thread |
| Pause header, launcher top strip | Title, small export | Branding thread |
| Window, taskbar, `.exe`, shortcut, Dock | App icon | Branding thread |
| In-game menus, in-game Codex | Colours and trim; no second logo | Menu revamp thread |
| Website, wiki, published Codex, favicon, share picture | Title, icon, banner | Website thread |
| Installer splash, pages, pictures | Title, icon, banner | Installer thread |

## Lessons

- Show the lettering alone and close up before adding anything to it. Two underline designs were turned down.
- In a title, join overlapping letters into one outline (`skia-pathops`), or the bevel traces the inner edges.

## Colours

| Name | Hex | Use |
| --- | --- | --- |
| Ink | `#120F24` | Outline around every brand shape |
| Night top | `#2B3566` | Panel and icon gradient, top |
| Night | `#1E2233` | Flat ground |
| Night bottom | `#120F2A` | Panel and icon gradient, bottom |
| Gold | `#D9A94F` | Trim, rules, sword guard |
| Gold light | `#FFE7A8` | Lit edge of gold, hover |
| Silver 0 / 48% / 54% / 100% | `#FFFFFF` `#D4DCF4` `#8C98C2` `#E4E9FB` | Letter metal, top to bottom. The hard step at 48 to 54% is what makes it read as metal |
| Silver shade | `#4D5684` | Lower right bevel |
| Steel light / dark | `#F4F7FF` / `#8D99BD` | The two faces of the blade |
| Gem | `#57D6E0` | One small accent per view: gem, rune, focus |
| Gem glint | `#E8FFFF` | Highlight on the gem |
| Grip / wrap | `#3A2850` / `#8A5F9A` | Sword grip, purple secondary |

## Strokes, corners, ornament

- **Letters:** ink outline 4% of the letter size, gold rim showing about 1.6% outside it, bevel about 1.4%,
  drop shadow 3% straight down at 55%. Under 200 px wide drop the gold rim (`orvale-title-small.svg`).
- **Panels:** radius 10 px; 2 px gold border; a 1 px gold line at 70% set 4 px inside it. Buttons: radius 8 px,
  1.5 px gold border.
- **App icon:** radius 22% of its width, gold border 2.2% (1% on the small drawing).
- **Divider:** a 2 px gold rule that fades out at both ends, with a cyan diamond (a square turned 45 degrees,
  ink edge) at the centre. **Panel corners:** no flourishes; at most the same diamond at the top centre.
- **Glow:** soft cyan behind the planted sword, soft blue (`#5F7BD6`) behind the icon's O. Nowhere else.

## The pieces

All files are in `brand/`, drawn by `python3 brand/logo/build_logo.py`. Do not hand-edit them. Letters are
outlined, so no font is needed, and every SVG has its own id prefix so several can share a web page.

| File | Use |
| --- | --- |
| `logo/orvale-lockup-horizontal.svg` | Wide title (1000 x 360): banners, launcher, pause |
| `logo/orvale-lockup-stacked.svg` | The same title on a squarer canvas (1000 x 600): title screen, splash |
| `logo/orvale-title-small.svg` | The title without its gold rim, about 120 to 200 px wide: web header |
| `logo/orvale-wordmark.svg` | The name alone, no sword |
| `logo/orvale-emblem.svg` | O and sword with no background |
| `logo/orvale-icon.svg`, `orvale-icon-small.svg` | App icon; the small drawing for 48 px and under |
| `logo/orvale-mark.svg`, `orvale-mark-small.svg` | The cairn with the sword planted in it; small for 128 px and under |
| `icon/` | `orvale.ico`, `orvale.icns` and PNGs from 16 to 1024 px |
| `banner/orvale-banner-mountains.png` | Mountain banner, 1280 x 720, no lettering. The view is seed 7, `tools/snap.sh` line `highland1 -544 190 0 110 -9 h=17 d=36` |

On the banner, darken behind the title with a soft ellipse of `#100C24` (about 55% at the centre, 12% at the
edge).

## Rules

- The title is the name with the sword through its O, nothing else (Nate, 21 December). No underline, no line
  through the letters, no second O above it. The curly tails stay.
- Do not stretch, recolour or add effects to a title.
- Leave clear space of at least the sword's guard width around a title.
- On light grounds the titles work as they are; the ink outline and gold rim hold them.
- Fonts: Cinzel Decorative Black by Natanael Gama, SIL Open Font License (`fonts/OFL-CinzelDecorative.txt`).
