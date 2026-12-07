# Session 2026-12-07: species woods and carpentry gaps

## Made
Five species logs and planks with slabs, fences and recipes; species trees grow from them; turf fringe on grass slab sides; fence arm aim boxes; slab crack overlay; `carpentry_lab_species` view; `TERRANE_CAPTURE_SEARCH`.

## Verified (and how)
terrane_core, orvale_core and terrane_app tests after merging main with #574. Headless captures: carpentry_lab views (species row, path with fringe, fences with aim arm) and creative-menu icon shots (slab, fence).

## Not verified
Real GPU run. Generated forests with the new logs were not looked at in a world capture. Coarse LOD shows the plain trunk. Sap bonus still only from `trunk`. Diagonal rails are not aimable.

## Next
GPU check; look at a spruce and a palm tree in a world capture; sap and axe loot for the new logs; stripped variants.
