# Orvale logo

The titles, emblem, icon and cairn of the Oathblade brand. Which file to use where, and the colours, are in
`../STYLE.md`. Everything here and in `../icon/` is generated:

    python3 brand/logo/build_logo.py

`art.py` draws the letters, sword and rocks; `build_logo.py` lays them out and exports them. Edit those and run
the script again rather than hand-editing an SVG. PNG exports are in `png/`.

The 16 and 24 px icons use a thicker drawing with the sword on the diagonal. They have not yet been seen on the
Windows taskbar or the Mac dock.
