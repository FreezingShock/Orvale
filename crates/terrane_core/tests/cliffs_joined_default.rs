#[path = "shared/cliffs.rs"]
mod shared;

#[test]
fn no_rock_floats_off_the_default_cliffs() {
    std::env::set_var("TERRANE_CONTINENTS", "on");
    assert_eq!(shared::loose_blocks(), 0);
}
