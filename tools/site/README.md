# The Orvale website

`site/` is the public site, wiki and published Codex: plain HTML, CSS and JavaScript with no build step.

- **Refresh the data:** `tools/site/update.sh`. It dumps items, recipes, stats and models from the checked-out code, reads
  releases and tags from GitHub, and writes `site/js/{data,models,versions}.js` and `site/assets/`. Those are ignored by
  git (large, and every item changes them), so run it once after a clone. Then open `site/index.html`.
- **It publishes itself:** `.github/workflows/site.yml` puts `site/` on https://freezingshock.github.io/Orvale/ after a
  merge that touches the site or `orvale_core`, and once a day for new releases. It runs on GitHub's machines and needs
  Settings > Pages > Source: GitHub Actions. To run it by hand: Actions > Website > Run workflow.
- **Preview it at the same path:** the address ends in `/Orvale/`, so keep every link relative. `tools/site/check.py`
  stops a publish when a file is missing.
- **New domain:** change the addresses in `index.html`, `<base>` in `404.html` and `BASE` in `check.py`.
- **Copy it elsewhere:** `tools/site/update.sh <folder>`.
- **Add a page, biome or Codex volume:** edit `site/js/content.js` only. Its first lines explain the format. Link with
  `[[page-id]]`, show an item with `{{orvale:item_id}}` and an attribute with `{{stat:Key}}`; tooltips come with them.
- **Turn on the real download:** set `RELEASE.win`, `RELEASE.mac` and `RELEASE.linux` in `content.js` to the
  `players` files in `docs/kb/tooling/installers.md`, once they are published. Until then the button shows the build steps.
- **Change how a control looks:** `site/css/controls.css`, which loads last. Corners are clipped, so a CSS `border` breaks
  at the chamfer. Set `--o` (stroke), `--f` (fill) and `--i` (inner hairline) instead.
- **Pictures** in `site/img/` are game captures (`tools/snap.sh`), 1600 px WebP. Never add reference clips.
