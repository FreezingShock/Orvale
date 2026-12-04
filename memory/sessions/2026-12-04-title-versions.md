# Title screen: Versions cards and title transitions

## Made
- `orvale::changelog`: the patch notes, read from `crates/orvale/data/changelog.txt` (built in with `include_str!`). A release is a `## version | date | headline` line and `- ` notes under it. Parsed once; `releases()` returns newest first. The text is plain language, in Orvale, not Terrane.
- Seeded from the 147 merged PRs (30 Nov to 4 Dec 2026), grouped into five dated releases: 0.0.1, 0.0.2, 0.0.3, 0.0.4 and 0.1.0. The 0.0.x numbers are a grouping I chose, not tagged releases (the repo has no tags); rename them in the file if you want other numbers.
- `menu::versions`: one page per release (`Page::Release(index)`). Older and Newer buttons and the arrow keys move between cards. Each card is a morph page, so moving between cards uses the same spring fade and grow as the pause menu. Notes scroll inside the screen height, so Back stays visible.
- Title screen is a morph layer (`title::page`). Its panorama is `title::backdrop`, which fades with the title; a dim fades in as the title leaves, so Title to Options and Title to Versions both flow.
- Clicking the version plate (bottom left) opens the cards. The plate shows a hand cursor on hover.
- Morph membership: Title, Pause, Options, Seed, Time, Season and Release pages. Closing the menu resets the morph, so reopening fades in from nothing.
- Captures: presets `versions`; `TERRANE_MORPH_FROM=title` with `TERRANE_MORPH_AT` for a mid-transition frame. Every menu preset is now held still at rest unless `TERRANE_MORPH_AT` is set, so captures are deterministic.

## Verified
- `cargo test -p orvale`: 121 pass, including the changelog parser tests and a check that the newest changelog release equals the crate version.
- `cargo test -p terrane_app`: 71 pass.
- `cargo fmt --all -- --check`: clean.
- Headless captures (Xvfb, lavapipe): title at rest, Versions card at rest (the first version fit the screen only after the header was made compact and the notes scroll), mid-transition Title to Versions, mid-transition Title to Options. Frames are in `/mnt/project-files/ui/title-versions/`.

## Not verified
- Windows and macOS builds: not run here.
- Motion: single frames only. Spring constants are untuned by eye.
- Scrolling inside the notes, and the arrow keys, were not driven in a capture. They are wired but not exercised.
- Mouse-wheel paging between cards is not implemented; the cards move with buttons and the arrow keys.
- Stone (non-glass) look: the title panorama is painted under the morph, but stone's sunset has no layer fade of its own yet, so a stone title can pop at the edges of a transition.
- Seed on the title screen: the title has no seed or new-world entry, so the coordinator's "seed / new world" step has nothing to attach to. Not added.
- Versions have no per-card icon or thumbnail.

## Next
- Decide the release numbering (0.0.x or a different scheme) and whether the history should be re-grouped by hand.
- Add a title-screen "New world" entry if Nathan wants one; the Seed page is already there.
