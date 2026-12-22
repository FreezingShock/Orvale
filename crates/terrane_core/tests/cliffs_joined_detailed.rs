#[path = "shared/cliffs.rs"]
mod shared;

#[test]
fn no_rock_floats_off_the_detailed_cliffs() {
    std::env::set_var("TERRANE_CONTINENTS", "on");
    std::env::set_var("TERRANE_CLIFFS", "detailed");
    assert_eq!(shared::loose_blocks(), 0);
    let (near, far) = (shared::mountain_rock(0), shared::mountain_rock(1));
    assert!(
        near * 10 > far * 9,
        "mountain lost up close: {near} of {far}"
    );
}
