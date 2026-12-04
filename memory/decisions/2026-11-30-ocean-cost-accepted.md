# Ocean basins and islands accepted at about 3% load cost

Status: Decided

## Decision
The deep-ocean basins and islands ship at about 3% extra load cost (PC parbench, medians, 16 and 22 threads).
Basin and island noise are each one value-noise octave.

## Why
The ocean is the largest visible change in this set, and the PC verdict on the look was good. Load speed is a fixed
priority, but 3% is within the PC's run-to-run spread for these medians.

## Follow-up (not done)
Limit island noise to shelf depths (about 26 blocks under sea level and shallower). That would skip the calls in the
deepest water. It changes which islands exist, so it needs a new PC verdict. Do it only if the load bench slips again.
