//! Every named salt in `src/salt.rs` must be unique. Two features that share a salt draw the same
//! random stream, so their shapes would line up in every world. The test reads the source file itself,
//! so a salt added later is checked without touching this test.

const SALTS: &str = include_str!("../src/salt.rs");

fn parse(value: &str) -> u64 {
    let v = value.trim().trim_end_matches(';').replace('_', "");
    match v.strip_prefix("0x") {
        Some(hex) => u64::from_str_radix(hex, 16).expect("hex salt"),
        None => v.parse().expect("decimal salt"),
    }
}

#[test]
fn every_salt_is_unique() {
    let mut seen: Vec<(u64, &str)> = Vec::new();
    for line in SALTS.lines().map(str::trim) {
        let Some(rest) = line.strip_prefix("pub const ") else {
            continue;
        };
        let (name, after) = rest.split_once(": u64 = ").expect("salt line shape");
        seen.push((parse(after), name));
    }
    assert!(
        seen.len() >= 40,
        "found only {} salts; the parser is out of step with salt.rs",
        seen.len()
    );
    seen.sort();
    for pair in seen.windows(2) {
        assert_ne!(
            pair[0].0, pair[1].0,
            "salts {} and {} share the value {:#x}",
            pair[0].1, pair[1].1, pair[0].0
        );
    }
}
