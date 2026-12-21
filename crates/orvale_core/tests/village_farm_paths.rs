use orvale_core::villagers::path;
struct W;
impl terrane_core::entity::Ground for W {
    fn solid(&mut self, x: i32, y: i32, z: i32) -> bool {
        let id = orvale_core::village::state_block(x, y, z, 7);
        let below = if y > 0 {
            orvale_core::village::state_block(x, y - 1, z, 7).unwrap_or(0)
        } else {
            0
        };
        match id {
            Some(id) => orvale_core::creatures::blocks_mobs(id, below, true),
            None => y < 0 || (y == 0) || orvale_core::creatures::blocks_mobs(0, below, true),
        }
    }
    fn water(&mut self, x: i32, y: i32, z: i32) -> bool {
        y == 0
            && orvale_core::village::state_block(x, y, z, 7)
                .is_some_and(|i| terrane_core::block::is_water(i))
    }
}
#[test]
fn a_villager_can_walk_in_through_the_farm_gate_to_every_crop() {
    let mut w = W;
    // North-west wheat plot (x -27..-19, z -29..-23, gate east at (-18, -26)), from beside its yard.
    let from = [-17, 1, -29];
    let cells: Vec<_> = orvale_core::village::crop_cells()
        .into_iter()
        .filter(|c| c[0] <= -19 && c[0] >= -27 && c[1] >= -29 && c[1] <= -23)
        .collect();
    // From the yard outside the gate, over the village's own blocks (ground at y 0, crops solid, the gate open).
    let ok = cells
        .iter()
        .filter(|c| path::find(&mut w, from, [c[0], 0, c[1]], 1).is_some())
        .count();
    assert_eq!(
        ok,
        cells.len(),
        "a villager can stand beside every crop of the north-west plot"
    );
}
