# Ready glow while talking, contrasting quest tints (20 Dec)
Made: the ready-villager glow no longer hides with the talk box/Pack (only the badge does: villager_marks_all); quest crop tints now contrast with autumn crops: wheat green (the benchmark), barley aqua, corn pink (gold on gold wheat was invisible).
Cause found from the PC sheet g_hal9: every Hallie frame had her talk box open, and the glow shared the badge's "hide while talking" rule.
Verified: tests (65 villagers/highlight), cargo check. Not verified: seen on GPU.
Next: PC look at wheat in green and at Hallie with the Pack closed.
