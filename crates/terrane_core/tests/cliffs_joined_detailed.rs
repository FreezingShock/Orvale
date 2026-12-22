#[path = "shared/cliffs.rs"]
mod shared;

#[test]
fn no_rock_floats_off_the_detailed_cliffs() {
    std::env::set_var("TERRANE_CONTINENTS", "on");
    std::env::set_var("TERRANE_CLIFFS", "detailed");
    assert_eq!(shared::loose_blocks(), 0);
}
