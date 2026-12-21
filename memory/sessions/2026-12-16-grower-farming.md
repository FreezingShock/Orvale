# 2026-12-16 Grower farming, part 1

## Made
- Growers harvest ripe crops within 12 blocks of their compost bin (village or player farms), carry up to 16 items, replant free, and empty their hands into a barrel within 12 blocks of the bin. Walking pace 2x on the round, one quick stroke per crop.
- Normal crop loot (wheat or barley, seeds) rolled by the app on `Msg::Reaped`; `Event::Deposit` fills the barrel container.
- `sites` registry now notes crop blocks (with ripe flag) and barrels per built chunk.
- Nate's picks (16 Dec): barrel storage, free to take, no seeds needed, any crop near the bin, 16-item hand, retill any land, bone meal if held. Memory: grower-farming.

## Verified
- `cargo test -p orvale_core --lib villagers` (36 pass, incl. two new: full round with barrel, no barrel = no work); `cargo test -p terrane_core` passes; `cargo check -p terrane_app` compiles (Linux).

## Not verified
- Not seen running on a GPU or in a capture; no village barrels exist yet (the farm thread places one beside each bin). Registry scan cost on chunks with crops not benched. Windows and Mac builds only by CI.

## Next
- PR 2: re-till dry or bare land near the field, bone meal from hands or barrel. PR 3: barrel-backed Grower trade stock. Capture preset with a bin, barrel and ripe field.
