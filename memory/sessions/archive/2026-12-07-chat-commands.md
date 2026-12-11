# Chat commands (7 Dec 2026)

## Made
- Commands added to the chat box: `/home`, `/sethome` (saved per world in `home.txt` beside the player save), `/back`
  (toggles between the last two spots), `/spawn`, `/give <item> [count]` (up to 1000), `/speed [multiplier]` (0.25 to 8,
  scales the run speed on foot only), `/clear`, and `/teleport` as an alias of `/tp`. `/help` and tab-complete list them all.
- `/give` takes any item in the item registry (`gameplay::inventory::giveable()`): every material, every block with an
  item form, and every gear item. Tab-complete reads the same list, through a new generic argument kind `Arg::Built`
  in `terrane_core::command`. A test gives every registered item.
- Generic parser additions in `terrane_core::command`: `Arg::Word`, `Arg::Built`, `Value::Word`. The chat log gets `clear`.
- Scripted input can type into the box: `chat type <text>` and `chat send` (`script_input.rs`, `app/script.rs`).
- Scripted run `docs/workflow/input-scripts/chat_commands.input`, shots in `/mnt/project-files/chat-commands/`.

## Not done
- `/heal` and `/kill` are not built: the game has no health or death to act on. Building them means a health system first.
- `/give` and its tab-complete now use `creative::items()` (PR 437, on main since 7 Dec). `giveable()` maps each listing
  back to its table row. The creative list also shows `orvale:air` and `orvale:water`, which `/give` refuses. The creative
  menu's owner should filter them out; a test names them until then.
- `/back` is kept for the session only, and it does not record deaths (there are none).
- `/speed` changes only the run speed on foot. Flying speed is fixed in `terrane_core::player`.

## Verified (and how)
- `cargo test --release -p terrane_core`: 180 pass, zero warnings from the new code.
- `cargo test --release -p orvale_core`: 395 pass, including the parse tests and the every-item-can-be-given test.
- `cargo test --release -p terrane_app`: pass.
- `cargo build --release -p orvale_game -p orvale_launcher --locked`: builds on Linux after installing `libasound2-dev`.
- `TERRANE_INPUT=docs/workflow/input-scripts/chat_commands.input` under xvfb: PASS `expect count orvale:oak_log 16`.
  Screenshots checked by eye: the help list, the `/home` and `/sethome` messages, the give message, the error, and the cleared log.

## Not verified
- Not run on Windows or macOS. The GPU look is not checked here: this run used software rendering on Linux.
- `/sethome` writes `home.txt` only when the save is writable and the run is not headless. The write itself is not tested
  in the game (only its file format is tested in `save::home`).

## Next
- Creative menu: drop `orvale:air` and `orvale:water` from `creative::items()`, then remove the exception in the test.
- Decide what `/heal` and `/kill` should do once there is a health system.
