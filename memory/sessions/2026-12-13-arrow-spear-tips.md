# Arrow and spear tooltip lines (13 Dec 2026)
## Made
- Tipped arrows say "Tipped in <colour> dye: +2 damage"; spears say "Held, it lengthens your Reach by +X blocks" (gameplay/tip.rs). The Reach stat line already fed the attribute.
## Verified
- cargo test -p orvale_core tip: 24 passed.
## Not verified
- Not seen in game; app builds left to CI.
## Next
- Nothing.
