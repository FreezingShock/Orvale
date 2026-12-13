# Enemy levels by distance from spawn

Status: accepted (Nate, 13 Dec 2026, 17:06 UTC)

- Hostiles (zombie, skeleton) get Lv. 1 to Lv. 100 from flat distance to the origin: Lv. 1 inside 60 blocks, then +1
  per 30 blocks (Lv. 100 at about 3,030 blocks). Nate rejected the first proposal (+1 per 100 blocks) as "way too far"
  and asked for a natural range rather than exact rings, with a spread "a little more than 1": triangular stray of up to
  2.5 levels before rounding.
- Scale: health +4%/level, damage +2.5%/level, XP +3%/level, speed +15% and skeleton reload -20% at Lv. 100.
- Nameplate "Lv. 12 Zombie", level in the pixel number font, coloured by band (cream, gold, orange, red per 25 levels).
- Drops go through `creatures::drops` rule tables with level conditions. No gated drops yet; Nate adds them later.
- Passive creatures stay unlevelled.
