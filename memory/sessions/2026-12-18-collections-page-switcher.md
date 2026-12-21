# Collections page switcher (18 Dec 2026)
## Made
Collections categories show two rows (14 items) a page. A page switcher sits right of Close: two pages = one two-way glyph tile (E069 page_swap, new, aqua), three or more = Previous and Next with the E060/E061 arrow glyphs (the end one dims). The Switch tile on other pages uses E069 too. Codes: tools/glyphs/new_glyphs.g7.
## Verified
Core and shell tests; headless captures of Mining and Combat (two pages, toggle) and a temporary one-row-a-page build for the Previous/Next arrows (/mnt/project-files/page-switcher/).
## Not verified
No category has more than two pages yet, so the arrows only showed in the temporary build. No GPU run. Rebased/merged with #1643 may need a trivial book.rs merge.
