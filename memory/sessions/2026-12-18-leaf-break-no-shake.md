# 2026-12-18 Leaf break no longer shakes the canopy
Made: `Wind::rattle` (wind.rs) no longer sets the shake, so breaking or cracking a leaf does not rattle every leaf card within 7 blocks. A few shed leaves still fall.
Verified: nothing compiled (cloud box lacks alsa); change is 2 lines plus one test assert.
Not verified: that the lag is gone on a GPU; if a hitch remains it is the chunk remesh on break, not the shader.
Next: PC check: break leaves in a dense forest, compare frame log before and after.
