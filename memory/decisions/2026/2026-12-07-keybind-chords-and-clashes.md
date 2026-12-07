# 7 Dec 2026: Keybinds: chords, mouse buttons, unbind, clashes shown, not swapped

Status: accepted (Nate, 7 Dec, "add Ctrl + and Shift +" in the keybinds thread).

## Decision
- A bind is a key or mouse button with optional Ctrl, Alt and Shift. It is stored as text: `Ctrl+KeyS`, `MouseLeft`,
  `none`. Old files (`key_forward = KeyW`) read unchanged. The file name `key_debug` stays for the F3 info key.
- Every action is bindable, grouped in sections: Movement, Gameplay, Inventory, Hotbar slots 1 to 9, Interface and
  Hearthbook, Chat, Camera, Debug. Break and place default to the left and right mouse buttons.
- Matching: Ctrl and Alt must match exactly; Shift matches only when the bind asks for it (Shift is Run, so E still
  opens the Pack while running). When two binds match, the one with more modifiers wins. Held actions (walk, jump,
  break) need only their own modifiers held.
- A conflict is two actions with the same whole bind. Ctrl+S and S do not clash. Both rows show red and the tooltip
  names the other action. Conflicts are shown, not fixed: nothing is swapped any more.
- Esc is never bound. Backspace or Delete (or the Unbind button) clears a bind. Left and right click are not captured
  on the Controls tab, because the menu uses them.

## Where
- `crates/terrane_app/src/keys.rs`: bind model, parsing, matching, conflicts.
- `crates/orvale_core/src/settings.rs`: the 34 action names and defaults (in the order of `keys::Action`).
- `crates/orvale_game/src/menu/options.rs`: sections, search, reset per bind, unbind, reset all.
- `crates/terrane_app/src/menu/widgets.rs`: `Tone::Clash` (red button).
