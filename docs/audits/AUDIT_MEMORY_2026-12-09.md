
## Cut 1: bounded mesh backlog (this PR)

The world thread sent meshed chunks to the app over an unbounded channel, so expanded vertex data piled up whenever
the app was slower. Now the world counts the mesh, solid and prop messages it has sent and the app has not yet taken
(`worker::MESH_BACKLOG`, 256). While the count is above the bound the world starts no new batch; the batch in flight
still goes out. Message order and contents are unchanged.

Headless, same capture (`preset:fps_ram`, 4096 MB budget, one run each):
- heap peak 564 MB before, 296 MB after;
- heap live about 246 MB in both.

Output: the capture is not deterministic run to run (two runs of the same build differ by up to 209 in a channel,
in a few hundred pixels), so pixel identity cannot be shown this way. The change alters when batches start, not what
they contain. `cargo test -p terrane_app` passes (269 passed). The game quits cleanly on the capture run.

Not verified: the effect on a PC flight (the PC run must show the same peak drop), and streaming feel under fast
flight, which needs the stream checks and a GPU check on the PC.
