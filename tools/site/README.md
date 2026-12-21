# The Orvale website

`site/` is the public site, wiki and published Codex: plain HTML, CSS and JavaScript with no build step.

- **Refresh the data:** `tools/site/update.sh`. It dumps items, recipes, stats and models from the checked-out code, reads
  releases and tags from GitHub, and writes `site/js/{data,models,versions}.js` and `site/assets/`. Those are ignored by
  git (large, and every item changes them), so run it once after a clone. Then open `site/index.html`.
- **Copy it for publishing:** `tools/site/update.sh <folder>`.
- **Add a page, biome or Codex volume:** edit `site/js/content.js` only. Its first lines explain the format. Link with
  `[[page-id]]`, show an item with `{{orvale:item_id}}` and an attribute with `{{stat:Key}}`; tooltips come with them.
- **Turn on the real download:** set `RELEASE.win` and `RELEASE.mac` in `content.js`. Until then the button shows the
  build steps, because GitHub releases carry no installer.
- **Change how a control looks:** `site/css/controls.css`, which loads last. Corners are clipped, so a CSS `border` breaks
  at the chamfer. Set `--o` (stroke), `--f` (fill) and `--i` (inner hairline) instead.
- **Pictures** in `site/img/` are game captures (`tools/snap.sh`), 1600 px WebP. Never add reference clips.
