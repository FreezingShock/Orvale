# Settings choice rows on one line; button rules replace the stripe (2026-12-04)

## What changed
- The choice row (Leaf quality, the only choice row in settings) puts the label on the left and the choices on the
  right, on one line. If the row is too wide, the choice text shrinks (down to 12 pt) before anything wraps. If it
  still does not fit, the label is cut short with an ellipsis.
- Buttons, both styles: the left ember tick is replaced by two rules, one either side of the label. They grow out
  from the text as the hover eases in, and shrink back as it eases out. Each one is solid at the text and fades to
  nothing at its outer end. Stone labels turn ember on hover. Primary (Resume) keeps its orange face and dark label,
  and its rules are drawn in the label colour.

## Verified
- `cargo build -p terrane_app`, `cargo test -p terrane_app`, `cargo test -p orvale`.
- Headless captures: `preset:options` (Leaf quality on one row) and `preset:gallery` (forced hover, rules fully
  grown). Copies: `/mnt/project-files/ui/menu-rules/`.

## Not verified
- Mid-grow frames are not captured. The hover animation runs on real time, and a capture has no hover input, so
  the mid-state cannot be frozen yet. It needs a capture-time hover value.
- The gallery buttons are 128 px wide, so the rules are short there (about 11 px). The real menu buttons are 300 px
  and longer, so the rules have much more room in the game.
- Not run on Windows or macOS, and not watched in a real window.
