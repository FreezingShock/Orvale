# Connected ground: per-edge sources and tints

Status: accepted (Nate, 10 Dec 2026, "go ahead" to the per-edge fix).

A blended face now keeps its own source for the V-axis (+z, -z) edges. The U-axis edges and corners keep the first
source. Each source has its own grass tint, so a blended grass edge takes its neighbour's shade. The fringe table is four
words per 6 vertices (mask and U spill, U tint, V spill, V tint). Shipped in #945 and #963.
