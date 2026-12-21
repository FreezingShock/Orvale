# Character select stalls: world open and first menu draw (21 Dec 2026)

## Made
- The launch plan goes through `worker::plan_for`, so opening the world the title shows finds it cached.
- `mark_prop_blocks` runs once per process, not on every world switch (17 ms each time).
- The item list (`find_giveable`) is built on a thread at start; it was about 40 ms on the first starting-kit frame.

## Verified (cloud, software Vulkan, `character_select_play.input` with a 5 s wait on the title, 3 runs)
- `slow menu act OpenWorld` 104-112 ms and `slow menu egui run` 53-67 ms before; neither line appears after.
- `open_world: plan wait` 84 ms before (1.5 s wait script), 0.0 after; `switch` 19-27 ms before, 2.4-4.3 ms after.

## Not verified
- On the PC or a real GPU. A new random seed still relies on the New World form's prefetch.

## Next
- PC rerun with `TERRANE_CHAR_PROFILE=1`: the 23-25 ms `build_character_frame` span does not reproduce here.
