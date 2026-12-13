# Sword abilities and the one particle system

Status: Decided (my calls, 12 Dec 2026, thread "Give top swords abilities and particles"; Nate asked for abilities
on the top swords with refined particles on one particle system, and left the details to the thread)

## Decision
- One particle system: `terrane_core::particles` (pool, bursts, shapes, cues, timelines). Dust, sparks, break bits,
  slide trail, skill bursts and the sword abilities all use it. Enchants, spells and later effects add recipes on it,
  never a second pool or draw loop.
- The three top swords have an ability each: Glow Steel Sword = Arclight Cleave (40 mana, 5 s), Rime Sword =
  Frostfall (70 mana, 8 s), Verdant Sword = Wildstep (50 mana, 6 s, dashes about 6 blocks). Lower swords have none.
- Ability key: X by default (`sword_ability` in the settings, Gameplay section of Controls). Not right-click: that is
  the guard stance.
- Mana is Intelligence (100 base). It comes back at 2% of the maximum per second. Creative casts for free.
- A press without the mana, or during the cooldown, is refused with a small fizzle and spends nothing. The hotbar cell
  shades bottom-up while the held sword's ability cools down.
- Damage numbers (180, 240, 150) are data for the tooltip and later creatures; nothing takes damage yet.
- The sword's edge sheds tier-coloured sparks while it is striking (all swords with a glow swatch).
