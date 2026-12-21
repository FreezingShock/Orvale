# Website on GitHub Pages (21 Dec 2026)

## Made
- `.github/workflows/site.yml` builds the data, checks the files and publishes `site/`. It skips publishing, without
  failing, while Pages is off.
- Page title, description, share image, icons and a 404 page that offers the wiki page an address was guessing at.
- Download says before the button that there is no installer yet.
- Website-only pull requests skip the app builds in CI.

## Verified (and how)
- Served locally at `/Orvale/` with a 404 fallback like Pages: 162 pages at three widths, fonts, search, the 3D viewer,
  a deep link and the 404 page, with no failed request.
- `check.py` fails when a picture is removed.

## Not verified
- The workflow itself, until it runs on main with Pages switched on.

## Next
- Pages use `#` addresses, so search engines see one page. Real addresses per wiki page would fix that.
