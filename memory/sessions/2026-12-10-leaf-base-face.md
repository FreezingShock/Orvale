# Leaf block face drawn under the cards (10 Dec 2026)

## Made
- Nate: Fancy showed only cards/fins, the leaf cube itself was invisible; he wants the base block like Fast. Cause:
  with cards on, mesh.rs gave outer leaf faces kind 5, which fs_leaf discards within CARD_NEAR (48 blocks).
  Now outer faces keep ordinary holes (kind 1) under the cards. TERRANE_LEAF_HIDE_FACE=1 restores the old behaviour.

## Verified
- Sheet vs #910 (face hidden): bushy-leaves/sheet/*_face.png. Close up the cube shows with cards on top; 30/80 a
  little denser and darker.

## Not verified
- GPU cost of the extra face fill within 48 blocks (PC check requested).
