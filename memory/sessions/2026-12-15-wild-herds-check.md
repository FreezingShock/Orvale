# 2026-12-15 Do wild herds spawn? Name-tag overlap

## Made
- Found why the PC saw none: `spawning` is off during TERRANE_CAPTURE by design (and the PC views were captures). Scripted input spawns normally.
- Script `wild_herds.input`; script `log` lines now end with `creatures N Kind:n ...`.
- Crowd overlay: tags drawn nearest first; a tag that would overlap a nearer one is skipped (no smear at distance).

## Verified (and how)
- Headless lavapipe, seed 7, scripted input: 20 creatures (13 Sheep, 4 Hare, 3 Deer) at 10,90; 14 at 300,300 (Deer, Hare, Sheep, Fox); only 2 hares at -300,200.
- mob_farm capture viewed: overlapping tags gone.

## Not verified
- Not on the PC GPU. Pine-forest spawn area showed 13 sheep, more than the biome table suggests (neighbouring meadow cells), worth a look.

## Next
- PC: run wild_herds.input (not a capture) to confirm herds in Maple Spruce, Cherry, Old Growth.
