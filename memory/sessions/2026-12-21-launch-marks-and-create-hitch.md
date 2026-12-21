# Launch marks and the Create hitch (21 Dec 2026)

## Made
- Frame log `startup` lines now carry `play_frame` (first frame with menus closed after Play), `play_near` (the splash's
  near-chunk count reached) and `play_quiet` (chunk count unchanged for 60 frames after that), next to the existing `play`
  click mark. `settled` only ever fires once, at the title, so it never measured Play to playable.
- Chunk log lines (TERRANE_CHUNK_LOG) name slow steps: `slow menu egui run`, `slow menu act <Act>` (over 20 ms) and
  `slow character span: frame_view / build_character_frame / camera_eye` (over 20 ms in total).

## Found
- PR 1760's warm plan took the plan build off the Create frame (0.0 ms wait). The 120-130 ms hitch PC runs still show is
  not the plan.
- Cloud run (software Vulkan, 4 cores): the first frame after Create spends 91 ms in `build_character_frame`, the
  character-select scene figures built on first use (`ensure_worn` for each race's model). That is the likeliest source
  of the PC hitch (not proven on the PC; the new log lines will say). It lives in the character-select files, which
  another thread owns: the fix is to build those models while the title or the New World form is up.
- `open_world` itself is about 25 ms (switch) and `world_chosen` 0.1 ms.

## Not verified
- On a real GPU. The cloud box cannot show the PC's 125 ms.

## Next
- PC rerun with the new lines; read `slow character span` and `slow menu act` around Create.
- Open-world case needs a saves folder with a character (create one with the scripted creation from #1764).
