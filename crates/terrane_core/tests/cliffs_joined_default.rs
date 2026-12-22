#[path = "shared/cliffs.rs"]
mod shared;

#[test]
fn no_rock_floats_off_the_default_cliffs() {
    std::env::set_var("TERRANE_CONTINENTS", "on");
    assert_eq!(shared::loose_blocks(), 0);
    let (near, far) = (shared::mountain_rock(0), shared::mountain_rock(1));
    assert!(
        near * 10 > far * 9,
        "mountain lost up close: {near} of {far}"
    );
}
