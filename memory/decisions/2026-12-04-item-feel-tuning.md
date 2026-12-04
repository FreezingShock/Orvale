# Item feel tuning values (Temporary)

Status: Temporary. Set by the item feel pass on 4 Dec 2026, without a live look. Judge on the PC and change them there.

- Drop pickup attraction range: 2.0 blocks (was 2.5). Reason: 2.5 pulled drops across a room. Test on the PC.
- New drops fall from 0.3 blocks above their hover and bounce twice (gravity 14 blocks/s², each bounce 35% of the last).
  The landing is over by 0.597 s, before the 0.6 s pickup delay.
- Hand strike: the hit lands at 40% of the 0.34 s swing, then the return eases in and out.

Constants live in `crates/terrane_app/src/hud/mod.rs` (drops) and `crates/terrane_app/src/app/hand.rs` (strike).
