# Connected ground is on by default

Status: accepted (Nate's go-ahead via coordinator, 10 Dec 2026, after #931 and the grain edge merged).

Connected ground (terrane_core::blend, fringes on ground block edges) runs by default in the game.
Set `TERRANE_BLEND=0` (or `off`) to turn it off. Lab view stays behind `TERRANE_BLEND_LAB=1`.
Distant LOD rings still skip it.
