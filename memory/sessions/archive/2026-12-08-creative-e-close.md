# Creative window: E closes it (8 Dec 2026)

## Made
- Nate's answer to the audit question: yes, E closes the creative window. The key is swallowed only while the search has text.
  `app/input.rs`: `pack_closes_creative` lets the Pack key through when `creative_search` is empty.

## Verified
- Linux, headless `xvfb-run`, seed 7: `inventory_gamemodes` 26 PASS (its Creative step now presses E, not Escape),
  `inventory_rows` 48 PASS, `creative_menu` 7 PASS, `creative_first_open` 2 PASS.

## Not verified
- Windows, macOS, PC GPU check. Typing into a non-empty creative search still swallows E (checked by reading, not by script).

## Next
- Add a script step that types into the creative search and checks E types instead of closing.
