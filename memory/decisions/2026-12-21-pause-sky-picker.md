# The pause menu has a sky picker: time, season and weather, one click each

Status: Decided

Nathan asked for a better pause menu "with the weather select on there somehow too" (21 Dec 2026).

- Three rows of pixel icons on the pause page replace the two picker pages. A click acts at once and stays on the page.
- **Rule for survival worlds:** weather follows the rule time and season already had on this menu: free in every mode. A
  picked weather holds until Natural is picked, another place's weather takes over (a dimension), or the game restarts.
  Natural gives the sky back to the seeded climate, which never changed.
- The sky turns while the game is paused (`Weather::pick`, `Sky::glide_to_hour`); wet ground, settled snow and puddles
  keep the game's own time.
- The blur lifts off the world while the picker is in use, so a choice is seen.
- Changing the seed replaces the world, so it moved from a full button to an icon at the foot.
