# Launcher modal polish (9 Dec 2026)

## Made
- modal_panel eases its open and close with an ease-out cubic (was linear), and rises 24 px instead of 16.
- Sunset-coloured rule (theme::EMBER, 2 px) under each modal title.
- Floating scrollbars in the Settings and Update log bodies (egui ScrollStyle::floating).

## Verified
- cargo build -p orvale_launcher passes (debug, container).
- Headless Xvfb run: opened Update log from the home screen, captured /mnt/project-files/launcher-modals/after_updates.png. Rule and floating scrollbar show.

## Not verified
- No before capture from this session; the earlier modal captures are in launcher-panels/.
- Hover and press feedback: the close button and icon buttons already tint on hover; nothing new added.
- Smooth scrolling is egui's default wheel smoothing, not measured.
- Colour is still mostly slate. A warmer panel fill was not tried.
- Release timings and PC/Mac look not checked.

## Next
- Warmer panel fill in the Orvale look, then a PC capture in the combined run.
