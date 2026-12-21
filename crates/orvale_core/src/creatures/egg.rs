//! Spawn eggs: one creative-only item per creature kind. Right-click a block with one to put that creature there.
//! Each egg has two colours that suit its creature (shell and speckle), in the Orvale look.

use super::Kind;

/// The two colours of an egg: the shell and the speckles and band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colours {
    pub shell: [u8; 3],
    pub accent: [u8; 3],
}

/// The item key of `kind`'s egg.
pub const fn key(kind: Kind) -> &'static str {
    match kind {
        Kind::Sheep => "orvale:sheep_spawn_egg",
        Kind::Zombie => "orvale:zombie_spawn_egg",
        Kind::Skeleton => "orvale:skeleton_spawn_egg",
        Kind::Hare => "orvale:hare_spawn_egg",
        Kind::Deer => "orvale:deer_spawn_egg",
        Kind::Fox => "orvale:fox_spawn_egg",
        Kind::Chicken => "orvale:chicken_spawn_egg",
        Kind::Pig => "orvale:pig_spawn_egg",
    }
}

/// The creature a spawn egg item key makes, if `key` is one.
pub fn kind_of(item: &str) -> Option<Kind> {
    Kind::ALL.into_iter().find(|k| key(*k) == item)
}

/// The shown name of `kind`'s egg.
pub fn name(kind: Kind) -> String {
    format!("{} Spawn Egg", kind.name())
}

/// The egg's colours: wool cream with fleece brown, rotted green with blue-purple, bone with deep violet, sand with
/// white, warm brown with fawn, fox orange with white.
pub const fn colours(kind: Kind) -> Colours {
    let (shell, accent) = match kind {
        Kind::Sheep => ([0xF2, 0xDF, 0xBE], [0xA0, 0x76, 0x4E]),
        Kind::Zombie => ([0x6E, 0x9A, 0x52], [0x4A, 0x4E, 0x86]),
        Kind::Skeleton => ([0xE8, 0xE0, 0xCC], [0x5A, 0x4A, 0x78]),
        Kind::Hare => ([0xC9, 0xA2, 0x7A], [0xF4, 0xEE, 0xE4]),
        Kind::Deer => ([0x9A, 0x6A, 0x3E], [0xE2, 0xC4, 0x92]),
        Kind::Fox => ([0xE0, 0x7B, 0x39], [0xF6, 0xEF, 0xE4]),
        Kind::Chicken => ([0xF6, 0xF0, 0xE2], [0xD8, 0x52, 0x42]),
        Kind::Pig => ([0xEE, 0xA6, 0xA0], [0xB8, 0x64, 0x72]),
    };
    Colours { shell, accent }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_its_own_egg() {
        for k in Kind::ALL {
            assert_eq!(kind_of(key(k)), Some(k));
        }
        let keys: std::collections::HashSet<_> = Kind::ALL.into_iter().map(key).collect();
        assert_eq!(keys.len(), Kind::ALL.len());
    }
}
