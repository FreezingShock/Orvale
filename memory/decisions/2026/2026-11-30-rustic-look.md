# Rustic pass for the Orvale look

Status: Decided

## Decisions
- The title mark has a detailed 16 by 16 form (`CAIRN_DETAILED`) for 48 px and up. The 8 by 8 form (`CAIRN`) stays for smaller sizes (Decided)
- Buttons, panels and the slider knob use 45 degree chamfers, not round corners. Play has a 3 px darker step (Decided)
- The slider track is 8 px with ticks every tenth, a 26 px knob (30 px when active) and a 22 px grab zone (Decided)
- Panels have a double frame (STROKE outer, RULE inner, 4 px in) and a 32 px header with a 40 px EMBER underline (Decided)
- Space uses one scale (4, 8, 16, 24, 40, 64). Controls in a group are 16 apart and sections are 40 apart with a RULE line (Decided)
- Motion is ease-out: hover 120 ms, press 60 ms, release 140 ms, panel in 220 ms, panel out 160 ms. Everything drops to 0 ms under reduced motion (Decided)
- The UI thread implements controls, slider handling and animation. This thread owns the mark, tokens and specs (Decided)

## Why
- Nate asked for a more rustic medieval feel, a slider that is easier to grab, animation and clearer space between things.

## Open
- Nothing here is seen running yet. Check the slider grab and the animation timing in the game
