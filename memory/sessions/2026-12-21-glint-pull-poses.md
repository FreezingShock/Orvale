# Glint pulled toward the eye; clear PC poses (21 Dec)
Findings from PC sheet g_k1 (eye y 133-135 at z 189): the homestead plots sit behind hay bushes and terraced beds from there, so a low camera sees almost none of the lit crops; "16 props lit, 4-8 draw calls" means the highlight is drawing.
Made: vs_hl_glint pulls the fill shell 0.05 blocks toward the eye along the view ray (a real GPU's depth rounding can lose a hair-thin shell the software rasteriser keeps).
Verified: snaps from the yard (24 135.2 184 at 27.5 131.8 178.5) show pink corn and green wheat. Not verified: any real GPU.
Poses: stand in the yard gap south of the door, not on the terrace: eye 24 135.2 184.
