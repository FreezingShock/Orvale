# Player body: units and feel (Decided)

Status: Decided, tunable. The numbers are constants at the top of `crates/terrane_core/src/player.rs`.

- One block is one metre. The body is 0.6 wide, 1.8 tall, eyes at 1.62.
- Gravity 32 blocks/s². Jump reaches 1.25 blocks (Minecraft's numbers). Holding jump on the ground jumps again on
  each landing. A held jump does not repeat in the air.
- Step up: the body climbs a ledge up to 1 block high without jumping. Taller walls stop it.
- Walk 4.6, sprint 6.4 blocks/s. Water slows walking to 60%.
- Water is passable and makes the body swim. Jump swims up at 2.6/s, sneak dives at 2.6/s, no input sinks at 0.8/s.
- Air and water are passable. Every other block is solid, Wheat and Rose included.
- Everything below y = 0 is solid.
- Fly mode keeps the old free camera (34 blocks/s, 220 sprint) for debugging. Toggling clears velocity.
- Moves average the velocity over each step, so a jump rises its full height.
