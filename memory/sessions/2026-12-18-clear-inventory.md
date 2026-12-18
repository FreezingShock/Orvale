# /clear empties the inventory (18 Dec)
## Made
- `/clear` now empties the whole bag (needs cheats) and reports the item count; it no longer clears chat. `Inventory::clear_all` added.
## Verified
- `cargo test -p orvale_core`: 1352 passed, incl. updated needs_cheats test.
## Not verified
- terrane_app not compiled locally (alsa-sys missing in the container); CI builds it. Not seen running.
## Next
- If Nate still wants a chat-clear, give it another name.
