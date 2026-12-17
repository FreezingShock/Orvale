# Unify tooltip CTA rows (17 Dec)
## Made
`hud_tip_bar::draw_cta`/`cta_text`/`is_cta`: one bold yellow centred "Click to ...!" row. Book slot tips (book.rs hint) and Profile attribute-category tiles (profile.rs, was serif caps in skill hue) use it. Supersedes the 10 Dec "yellow only in Collections" rule.
## Verified
cargo check + release build on Linux; tools/shot.sh ui captures (hud_book+tip1, hud_book_skills+tip2) show the new row. Shots in /mnt/project-files/tooltip-cta/.
## Not verified
Profile attribute tile itself not captured (no preset found); real GPU look.
## Next
Banner and trade CTAs now use the `&^` marker line (draw_cta). Profile attribute tile not captured: profile_attributes.input never reached the page under the software renderer.
