# Combat and tool moves: keyed, eased arm moves on top of the procedural pose

Status: Decided (Nate, 11 Dec 2026, thread "Build tool and weapon combat animations")

## Decision
- Sword M1 is a three-hit combo: a right-to-left slash, a backhand left-to-right, and an overhead finisher. A press
  within 0.45 s (`COMBO_LINK`) of a move ending continues it; two moves never start closer than 0.25 s (the input cap).
  A press late in a move is kept and plays the next hit as soon as the move may chain.
- Visual only for now: no creatures exist. Each move has a hit window where damage will land later.
- A sword's M1 always swings the combo and never mines by itself; holding M1 on a block still breaks it slowly with
  the plain swing. Right-click with a sword raises a guard that holds until the button is let go (read as "right
  click blocks"; Nate may still mean placement, ask if he says so).
- Air slam: M1 with a sword in the air with at least 2 blocks below. The body hangs a moment, then dives at 26 blocks
  a second, and the landing plants the blade with a dust ring, a camera kick and a hit-stop. Fall damage is unchanged
  (it is counted by height).
- Slide M1 is a low sweep; crouched M1 is a quick upward stab.
- Pickaxe, axe and shovel (and hoe) each have their own stroke, two variants that alternate while mining. An empty
  hand or a block jabs.
- A faint cream slash trail follows the blade through the hit, with an Options toggle (Controls, "Sword slash trail",
  on by default).

## How
- Engine: `terrane_core::moves` (no game names): `Beat` (offsets for the figure's joints and for the first-person
  item), `Key`, `Ease`, `Move`, `Chain`. `Motion::beat` adds a beat on top of the animator's pose.
- Game: `orvale_core::combat_moves` holds the tables and picks a set by class and stance.
- App: `app/attack.rs` plays the set; `app/character.rs` routes presses, slams and the trail; `hud::model::draw_held`
  takes the beat.
