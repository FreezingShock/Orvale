# The Orvale website

`site/` is the public site, wiki and published Codex: plain HTML, CSS and JavaScript with no build step.

- **Refresh the data:** `tools/site/update.sh`. It dumps items, recipes, stats and models from the checked-out code, reads
  releases and tags from GitHub, copies the brand kit, and writes `site/js/{data,versions}.js`, `site/js/models/` and
  `site/assets/`. Those are ignored by git (large, and every item changes them), so run it once after a clone. Then open `site/index.html`.
- **It publishes itself:** `.github/workflows/site.yml` puts `site/` on https://freezingshock.github.io/Orvale/ after a
  merge that touches the site or `orvale_core`, and once a day for new releases. It runs on GitHub's machines and needs
  Settings > Pages > Source: GitHub Actions. To run it by hand: Actions > Website > Run workflow.
- **Preview it at the same path:** the address ends in `/Orvale/`, so keep every link relative. `tools/site/check.py`
  stops a publish when a file is missing.
- **New domain:** change the addresses in `index.html`, `<base>` in `404.html` and `BASE` in `check.py`.
- **Copy it elsewhere:** `tools/site/update.sh <folder>`.
- **Add a page, biome or Codex volume:** edit `site/js/content.js` only. Its first lines explain the format. Link with
  `[[page-id]]`, show an item with `{{orvale:item_id}}` and an attribute with `{{stat:Key}}`; tooltips come with them.
- **Biome and creature pages are measured, not typed.** `wikidump` (in `orvale_core`) grows four real worlds and counts the
  trees, plants, blocks and herds of each biome, and reads creatures, drops, fish and weather from the game's tables.
  `content.js` holds only the words (`BIOMES`, and articles with `mob:`). A new biome or creature needs a page there, or
  `crates/orvale_core/tests/wiki_pages.rs` and `build.py` stop. A change in `terrane_core` alone shows up with the daily run.
- **Turn on the real download:** set `RELEASE.win`, `RELEASE.mac` and `RELEASE.linux` in `content.js` to the
  `players` files in `docs/kb/tooling/installers.md`, once they are published. Until then the button shows the build steps.
- **Change how a control looks:** `site/css/controls.css`, which loads last. The stroke is the element's own background, so set
  `--o` (stroke), `--f` (fill), `--w` (stroke width) and `--i` (inner hairline), not `border`.
- **Logos, tab icons and the cairn** come from `brand/` through `tools/site/brand.py`. Change the kit, never the copies.
- **Item icons and models are split on purpose.** Icons are in sheets of 100, rarest first, and the item page gives an
  icon its picture a screen before it is seen. Do not go back to one big sheet, and do not put `content-visibility` on
  each slot: it made fast scrolling on a phone slower.
- **Pictures** in `site/img/` are game captures (`tools/snap.sh`), 1600 px WebP. Never add reference clips.
