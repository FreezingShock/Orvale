# Highlight census (20 Dec)
Made: when highlight draw calls are 0, stderr prints every ~10 s "highlight census: chunks held, in view, lit instances anywhere / in view, nearest lit chunk N blocks" (Plan::census).
Verified: cargo check.
Not verified: seen running. PC run on corn quest reads it: anywhere 0 = ids don't match what chunks hold (or no ripe corn prop); anywhere>0 but view 0 = LOD/range; nearest far = wrong place.
Next: read the PC line, then fix the real cause.
