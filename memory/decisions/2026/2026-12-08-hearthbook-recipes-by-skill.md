# The Hearthbook Recipe Book reads the real recipe table, by skill

Status: accepted (Nathan, 8 Dec 2026: "completely overhaul the recipe book and make it actually follow the recipes in conjunction with the recipe book overhaul in the crafting menu ... organized by skill")

- One source: `hub::recipes::entries()` is exactly `recipe::all()`, the same table and the same unlock set
  (`Collections::recipes`) the Pack's Recipe Book window uses. No second list, no placeholder counts.
- Categories are `Cat::RECIPES`: Combat, Mining, Foraging, Farming, Fishing, Carpentry, General. Carpentry is a recipe
  category only; Collections keeps `Cat::ALL`.
- A slot shows the real output item (icon, count). A recipe you can craft now is lit, sorted first, and carries "xN" (how
  many crafts the bag allows) as its tag. Known recipes you cannot craft yet show their kind. Locked recipes are "Unknown"
  slots with "Reveals at: Obtain <materials>" and sort last.
- A category with more rows than fit scrolls by the wheel, one row a notch (thumb on the right). Two rows fit.
- The scripted `scroll` step now injects an egui wheel event too, so scripts can scroll menus.
