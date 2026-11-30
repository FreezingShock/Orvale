# Sub-seed salts are named in one file

Status: Decided

## Decision
Every sub-seed salt that generation uses lives in `crates/terrane_core/src/salt.rs` with a name. Call sites
read `seed ^ salt::NAME`. The values are unchanged, so the world is unchanged. The file is hashed into the chunk
cache key.

## Why
Salts were literal numbers scattered over nine files, two features shared one, and nothing said which were free.
A single list makes a collision visible in review.

## Consequences
- The two known collisions stay until the seed-scheme change, because fixing them changes trees and foliage
  everywhere. That change needs Nathan's OK, since every world changes.
- Any new feature picks a new name in `salt.rs` and does not reuse a value.
