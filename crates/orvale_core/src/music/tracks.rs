//! The compositions. Every melody here is original, written for Orvale.
//!
//! The writing rules, so new tracks sit with these: slow tempos (54 to 76), mostly four beats a bar; added-tone
//! chords (sevenths, ninths, suspensions) rather than plain triads; a melody that leaves space, with long notes and
//! rests; a quiet opening of pad alone and a quiet close that rings out; two or three motifs that come back, varied
//! by the texture under them rather than rewritten. No track quotes or imitates another game's melody.
//!
//! Chord lines take one symbol a bar (`-` holds the last). Melody lines are `note:beats`, `r:beats`, `|` bar lines
//! and `$A` to play motif A.
//!
//! Adding a track: write a `pub const` below, add it to `ALL`, and run `cargo test -p orvale_core music`. The tests
//! check the chords and melodies read, the length (2 to 4 1/3 minutes), the loudness, and that every biome keeps
//! day and night music. Hear it with `cargo run --release -p orvale_core --example music_render -- target/music
//! <title>`. Where a track plays is its `Fits`; the builders (`Fits::WORLD.day().biomes(..)`) read best.

use super::score::*;
use terrane_core::terrain::Biome::{self, *};

const fn sec(chords: &'static str, melody: &'static str, tex: Tex, reps: u8, level: f32) -> Sec {
    Sec {
        chords,
        melody,
        tex,
        reps,
        level,
    }
}

const fn fits(
    title: bool,
    world: bool,
    creative: bool,
    when: When,
    biomes: &'static [Biome],
) -> Fits {
    Fits {
        title,
        world,
        creative,
        when,
        biomes,
        seasons: &[],
        rain: false,
        realms: &[],
    }
}

/// The title screen's theme. D major: a fifth that opens upward and settles, the same phrase answered higher.
pub const HEARTHLIGHT: Track = Track {
    title: "Hearthlight",
    fits: fits(true, true, false, When::Any, &[]),
    bpm: 64.0,
    beats: 4,
    arp: 0.5,
    seed: 0x4EA1,
    motifs: &[
        (
            "A",
            "r:1 A4:1 E5:1.5 D5:0.5 | C#5:3 r:1 | r:1 B4:1 F#5:1.5 E5:0.5 | D5:2 E5:1 r:1",
        ),
        (
            "A2",
            "r:1 A4:1 E5:1.5 F#5:0.5 | E5:2 C#5:1 A4:1 | B4:1.5 A4:0.5 G4:1 F#4:1 | E4:3 r:1",
        ),
        (
            "B",
            "G5:2 F#5:1 D5:1 | E5:3 r:1 | D5:1.5 C#5:0.5 B4:2 | A4:4",
        ),
    ],
    sections: &[
        sec("Dmaj7 Gmaj9 Dmaj7 Gmaj9", "", PAD, 1, 0.5),
        sec("Dmaj7 F#m7 Gmaj9 Asus4", "$A", PAD | ROLL, 1, 0.7),
        sec("Dmaj7 A/C# Bm7 A", "$A2", PAD | ROLL | BASS, 1, 0.72),
        sec(
            "Dmaj7 F#m7 Gmaj9 Asus4",
            "$A",
            PAD | ROLL | BASS | ECHO,
            1,
            0.8,
        ),
        sec("Dmaj7 A/C# Bm7 A", "$A2", PAD | ARP | BASS, 1, 0.75),
        sec(
            "Gmaj7 Em9 Bm7 Aadd9",
            "$B",
            PAD | ARP | BASS | BELLS,
            2,
            0.8,
        ),
        sec("Gmaj9 D/F# Em9 Asus4", "", PAD | BELLS | PULSE, 1, 0.6),
        sec("Dmaj7 F#m7 Gmaj9 Asus4", "$A", PAD | ROLL | ECHO, 1, 0.65),
        sec("Gmaj9 Dmaj7 Gmaj9 Dadd9", "", PAD | ROLL, 1, 0.45),
    ],
};

/// Open grassland by day. G with a raised fourth: wide, sunlit, unhurried.
pub const LONG_GRASS: Track = Track {
    title: "Long Grass",
    fits: fits(
        false,
        true,
        false,
        When::Day,
        &[Meadow, Steppe, Highland, Beach, Cherry],
    ),
    bpm: 70.0,
    beats: 4,
    arp: 0.5,
    seed: 0x6A55,
    motifs: &[
        (
            "A",
            "B4:1 D5:1 A5:2 | F#5:2 E5:1 D5:1 | B4:1 D5:1 G5:1.5 F#5:0.5 | E5:4",
        ),
        (
            "B",
            "C#5:1.5 D5:0.5 E5:2 | B4:3 r:1 | A4:1 B4:1 D5:1 E5:1 | D5:4",
        ),
    ],
    sections: &[
        sec("Gmaj7 A/G Gmaj7 A/G", "", PAD | BASS, 1, 0.45),
        sec("Gmaj7 A/G Gmaj7 A/G", "$A", PAD | ARP, 2, 0.65),
        sec("A/G Em7 Cmaj7 D6", "$B", PAD | ROLL | BASS, 1, 0.7),
        sec(
            "Gmaj7 A/G Gmaj7 A/G",
            "$A",
            PAD | ARP | BASS | ECHO,
            1,
            0.72,
        ),
        sec("Em7 Cmaj7 Em7 Cmaj7", "", PAD | PULSE | BELLS, 2, 0.55),
        sec("A/G Em7 Cmaj7 D6", "$B", PAD | ARP | BASS, 2, 0.7),
        sec("Gmaj7 A/G Gmaj7 A/G", "$A", PAD | ROLL, 1, 0.55),
        sec("Cmaj7 Gmaj7 Cmaj7 Gmaj7", "", PAD, 1, 0.4),
    ],
};

/// Under the trees by day. E minor in three: a turning, leaf-shadow line that opens into G.
pub const UNDER_BOUGH: Track = Track {
    title: "Under Bough",
    fits: fits(false, true, false, When::Day, &[Forest, PineForest, Marsh, MapleSpruce, OldGrowth]),
    bpm: 60.0,
    beats: 3,
    arp: 0.5,
    seed: 0xB0B6,
    motifs: &[
        ("A", "B4:1 E5:1 F#5:1 | G5:2 F#5:1 | E5:1 D5:1 B4:1 | D5:3 | C5:1 B4:1 G4:1 | A4:2 B4:1 | E4:3 | r:3"),
        ("B", "G5:1 A5:1 B5:1 | A5:2 G5:1 | F#5:2 D5:1 | E5:3 | G5:1 F#5:1 E5:1 | D5:2 B4:1 | C5:2 B4:1 | A4:3"),
    ],
    sections: &[
        sec("Em9 Cmaj7 Em9 Cmaj7", "", PAD | DRONE, 1, 0.4),
        sec("Em9 Em9 Cmaj7 G Cmaj7 Am7 Em Em", "$A", PAD | ROLL, 1, 0.6),
        sec("Em9 Em9 Cmaj7 G Cmaj7 Am7 Em Em", "$A", PAD | ARP | BASS | ECHO, 1, 0.7),
        sec("G D/F# Bm7 Em7 Cmaj7 G/B Am7 D", "$B", PAD | ROLL | BASS, 1, 0.7),
        sec("Em9 Cmaj7 Am7 Bm7", "", PAD | BELLS | PULSE, 2, 0.5),
        sec("G D/F# Bm7 Em7 Cmaj7 G/B Am7 D", "$B", PAD | ARP | BASS, 1, 0.68),
        sec("Em9 Em9 Cmaj7 G Cmaj7 Am7 Em Em", "$A", PAD | ROLL | MEL_BELL, 1, 0.55),
        sec("Cmaj7 Em9 Cmaj7 Em9", "", PAD, 1, 0.4),
    ],
};

/// Night anywhere. A Dorian, the bell carrying the tune over a heartbeat pulse.
pub const LANTERN_HOURS: Track = Track {
    title: "Lantern Hours",
    fits: fits(false, true, false, When::Night, &[]),
    bpm: 56.0,
    beats: 4,
    arp: 0.5,
    seed: 0x1A47,
    motifs: &[
        (
            "A",
            "E5:2 r:0.5 D5:0.5 C5:1 | B4:3 r:1 | E5:1 G5:1 F#5:1.5 E5:0.5 | D5:4",
        ),
        (
            "B",
            "C5:1.5 D5:0.5 E5:2 | G5:2 F#5:1 D5:1 | E5:3 B4:1 | A4:4",
        ),
    ],
    sections: &[
        sec("Am9 G6 Am9 G6", "", PAD | DRONE, 1, 0.35),
        sec("Am9 G6 Am9 D", "$A", PAD | PULSE | MEL_BELL, 1, 0.55),
        sec("Am9 G6 Am9 D", "$A", PAD | ROLL | BASS, 1, 0.6),
        sec("Cmaj7 G Em7 Am9", "$B", PAD | ROLL | BASS, 1, 0.6),
        sec("Cmaj7 Am9 Cmaj7 Em7", "", PAD | BELLS, 2, 0.45),
        sec("Am9 G6 Am9 D", "$A", PAD | ARP | MEL_BELL | ECHO, 1, 0.5),
        sec("Cmaj7 G Em7 Am9", "$B", PAD | ROLL | BASS, 1, 0.58),
        sec("Am9 G6 Am9 -", "", PAD | BELLS, 1, 0.3),
    ],
};

/// The shore. A major with a lowered seventh, in a rocking six: the swell of slow water.
pub const SALTWIND: Track = Track {
    title: "Saltwind",
    fits: fits(false, true, false, When::Any, &[Beach, Ocean]),
    bpm: 120.0,
    beats: 6,
    arp: 1.0,
    seed: 0x5A17,
    motifs: &[
        ("A", "E5:3 C#5:2 D5:1 | E5:4 r:2 | D5:2 B4:1 G4:2 A4:1 | B4:6 | A4:2 B4:1 C#5:3 | D5:2 C#5:1 A4:3 | G4:2 A4:1 B4:3 | A4:6"),
        ("B", "C#5:2 E5:1 A5:3 | G5:3 F#5:3 | E5:2 D5:1 A4:3 | B4:6"),
    ],
    sections: &[
        sec("A G/A A G/A", "", PAD | ARP, 1, 0.45),
        sec("A A G/A G/A D Bm7 G A", "$A", PAD | ARP | BASS, 1, 0.6),
        sec("A G D/F# Esus4", "$B", PAD | ROLL | BASS, 2, 0.65),
        sec("D/A A D/A A", "", PAD | BELLS, 2, 0.5),
        sec("A A G/A G/A D Bm7 G A", "$A", PAD | ARP | BASS | ECHO, 2, 0.62),
        sec("G/A A G/A A", "", PAD | ARP, 1, 0.35),
    ],
};

/// The autumn woods, and any land in autumn. F major: lines that fall like leaves and land softly.
pub const AMBER_FOLD: Track = Track {
    title: "Amber Fold",
    fits: Fits {
        seasons: &[2],
        ..fits(false, true, false, When::Any, &[Autumn])
    },
    bpm: 62.0,
    beats: 4,
    arp: 0.5,
    seed: 0xA3B3,
    motifs: &[
        (
            "A",
            "A5:1.5 G5:0.5 F5:1 E5:1 | C5:4 | D5:1.5 C5:0.5 Bb4:1 A4:1 | G4:3 r:1",
        ),
        (
            "A2",
            "A5:1.5 G5:0.5 F5:1 C6:1 | Bb5:2 A5:1 G5:1 | F5:1.5 E5:0.5 D5:1 C5:1 | F5:4",
        ),
        ("B", "D5:2 E5:1 F5:1 | G5:3 A5:1 | F5:2 E5:1 D5:1 | E5:4"),
    ],
    sections: &[
        sec("Fmaj7 Bbmaj7 Fmaj7 Bbmaj7", "", PAD, 1, 0.4),
        sec("Fmaj7 Am7 Bbmaj7 C6", "$A", PAD | ROLL, 2, 0.6),
        sec("Fmaj7 Gm7 Bbmaj9 Fadd9", "$A2", PAD | ROLL | BASS, 1, 0.66),
        sec("Dm9 Gm9 Bbmaj7 C", "$B", PAD | ARP | BASS, 2, 0.7),
        sec("Fmaj7 Am7 Bbmaj7 C6", "$A", PAD | ARP | BASS | ECHO, 1, 0.7),
        sec("Bbmaj7 Am7 Gm7 Csus4", "", PAD | BELLS | PULSE, 1, 0.5),
        sec("Fmaj7 Gm7 Bbmaj9 Fadd9", "$A2", PAD | ROLL, 1, 0.55),
        sec("Bbmaj7 Fmaj7 Bbmaj7 Fadd9", "", PAD, 1, 0.35),
    ],
};

/// Snowfields, and any land in winter. B minor, very sparse: a bell in cold air, a fire somewhere.
pub const KINDLE_AND_SNOW: Track = Track {
    title: "Kindle and Snow",
    fits: Fits {
        seasons: &[3],
        ..fits(false, true, false, When::Any, &[Snow])
    },
    bpm: 54.0,
    beats: 4,
    arp: 0.5,
    seed: 0x5404,
    motifs: &[
        ("A", "F#5:3 E5:1 | D5:2 C#5:2 | B4:4 | r:4"),
        ("B", "A5:2 F#5:1 E5:1 | D5:4 | E5:2 F#5:1 A5:1 | B5:4"),
    ],
    sections: &[
        sec("Bmadd9 Gmaj7 Bmadd9 Gmaj7", "", PAD | DRONE, 1, 0.3),
        sec("Bmadd9 Gmaj7 Bm7 Em9", "$A", PAD | MEL_BELL, 1, 0.5),
        sec("Bmadd9 Gmaj7 Bm7 Em9", "$A", PAD | ROLL, 1, 0.55),
        sec("D Gmaj7 Em9 Bm9", "$B", PAD | BASS | MEL_BELL, 1, 0.55),
        sec("Gmaj7 D/F# Em9 F#sus4", "", PAD | BELLS, 1, 0.42),
        sec("D Gmaj7 Em9 Bm9", "$B", PAD | ROLL | BASS | ECHO, 1, 0.58),
        sec("Bmadd9 Gmaj7 Bm7 Em9", "$A", PAD | MEL_BELL, 1, 0.48),
        sec("Gmaj7 Bmadd9 Gmaj7 Bmadd9", "", PAD, 1, 0.25),
    ],
};

/// Sand and dry grass. D Dorian over a long drone: heat, distance, a slow walk.
pub const DUNE_HOUR: Track = Track {
    title: "Dune Hour",
    fits: fits(false, true, false, When::Any, &[Desert, Steppe]),
    bpm: 66.0,
    beats: 4,
    arp: 0.5,
    seed: 0xD0E5,
    motifs: &[
        ("A", "A4:1 D5:1 E5:2 | F5:1 E5:1 D5:1 B4:1 | A4:4 | r:4"),
        ("B", "C5:2 D5:1 E5:1 | G5:3 F5:1 | E5:2 D5:1 C5:1 | D5:4"),
    ],
    sections: &[
        sec("Dsus2 - G/D Dsus2", "", PAD | DRONE, 1, 0.35),
        sec("Dm9 G/D Dm9 G/D", "$A", PAD | DRONE | ROLL, 2, 0.55),
        sec("Dm9 G/D Dm9 G/D", "$A", PAD | ARP | BASS, 1, 0.62),
        sec("Fmaj7 C/E Am7 Dsus2", "$B", PAD | ROLL | BASS, 2, 0.65),
        sec("Dm9 G/D Dm9 G/D", "", PAD | BELLS | DRONE, 1, 0.48),
        sec("Dm9 G/D Dm9 G/D", "$A", PAD | ARP | BASS | ECHO, 1, 0.6),
        sec("Fmaj7 C/E Am7 Dsus2", "$B", PAD | ROLL, 1, 0.55),
        sec("G/D Dsus2 G/D Dsus2", "", PAD | DRONE, 1, 0.3),
    ],
};

/// Creative mode. C with a raised fourth, a little more motion: a morning with a plan.
pub const BUILDERS_MORNING: Track = Track {
    title: "Builder's Morning",
    fits: fits(false, true, true, When::Any, &[]),
    bpm: 76.0,
    beats: 4,
    arp: 0.5,
    seed: 0xB11D,
    motifs: &[
        (
            "A",
            "G5:1 E5:1 D5:1 E5:1 | F#5:2 E5:1 D5:1 | G5:1 E5:1 C5:1 D5:1 | E5:4",
        ),
        (
            "B",
            "A5:1.5 G5:0.5 E5:2 | F5:1.5 E5:0.5 C5:2 | D5:1 E5:1 G5:1 A5:1 | G5:4",
        ),
        (
            "C",
            "E5:1 D5:1 B4:1 G4:1 | A4:2 C5:2 | D5:1 F5:1 A5:1 G5:1 | G5:2 r:2",
        ),
    ],
    sections: &[
        sec("Cmaj7 D/C Cmaj7 D/C", "", PAD | ARP, 1, 0.45),
        sec("Cmaj7 D/C Cmaj7 D/C", "$A", PAD | ARP | BASS, 2, 0.62),
        sec("Am7 Fmaj7 G6 Cmaj9", "$B", PAD | ROLL | BASS, 1, 0.66),
        sec("Em7 Fmaj7 Dm7 G", "$C", PAD | ARP | BASS | PULSE, 1, 0.66),
        sec(
            "Cmaj7 D/C Cmaj7 D/C",
            "$A",
            PAD | ARP | BASS | ECHO,
            1,
            0.68,
        ),
        sec("Fmaj7 Cmaj7/E Dm7 G6", "", PAD | BELLS | ARP, 1, 0.5),
        sec("Am7 Fmaj7 G6 Cmaj9", "$B", PAD | ROLL | BASS, 1, 0.64),
        sec("Em7 Fmaj7 Dm7 G", "$C", PAD | ARP, 1, 0.6),
        sec("Cmaj7 D/C Cmaj7 D/C", "$A", PAD | ROLL, 1, 0.5),
        sec("Fmaj7 Cmaj7 Fmaj7 Cmaj9", "", PAD, 1, 0.35),
    ],
};

/// Marshes, and anywhere it rains. C minor, low and hushed: reeds, standing water, mist.
pub const REED_AND_MIST: Track = Track {
    title: "Reed and Mist",
    fits: Fits {
        rain: true,
        ..fits(false, true, false, When::Any, &[Marsh])
    },
    bpm: 58.0,
    beats: 4,
    arp: 0.5,
    seed: 0x4EED,
    motifs: &[
        (
            "A",
            "G4:2 Bb4:1 C5:1 | Eb5:3 D5:1 | C5:2 Bb4:1 G4:1 | Bb4:4",
        ),
        (
            "B",
            "Eb5:1.5 F5:0.5 G5:2 | F5:2 Eb5:1 C5:1 | D5:3 Bb4:1 | C5:4",
        ),
    ],
    sections: &[
        sec("Cm9 Abmaj7 Cm9 Abmaj7", "", PAD | DRONE, 1, 0.3),
        sec("Cm9 Abmaj7 Ebmaj7 Bbsus4", "$A", PAD | ROLL, 1, 0.5),
        sec("Cm9 Abmaj7 Ebmaj7 Bbsus4", "$A", PAD | ARP | BASS, 1, 0.56),
        sec("Ebmaj7 Fm7 Bb Cm9", "$B", PAD | ROLL | BASS, 1, 0.58),
        sec("Abmaj7 Ebmaj7/G Fm7 Bbsus4", "", PAD | PULSE, 2, 0.42),
        sec("Ebmaj7 Fm7 Bb Cm9", "$B", PAD | ARP | BASS | ECHO, 1, 0.56),
        sec("Cm9 Abmaj7 Ebmaj7 Bbsus4", "$A", PAD | ROLL, 1, 0.45),
        sec("Abmaj7 Cm9 Abmaj7 Cm9", "", PAD | DRONE, 1, 0.28),
    ],
};

/// High bare ground and the cairns. A major in open fifths: wind over stone, a long view.
pub const CAIRN_WIND: Track = Track {
    title: "Cairn Wind",
    fits: fits(false, true, false, When::Any, &[Highland, Snow, Meadow]),
    bpm: 60.0,
    beats: 4,
    arp: 0.5,
    seed: 0xCA12,
    motifs: &[
        (
            "A",
            "E5:2 B4:1 C#5:1 | A4:3 r:1 | E5:1 F#5:1 A5:2 | F#5:2 E5:2",
        ),
        (
            "B",
            "D5:1.5 C#5:0.5 B4:2 | C#5:2 E5:2 | F#5:1.5 E5:0.5 C#5:2 | B4:4",
        ),
    ],
    sections: &[
        sec("Asus2 Dadd9/A Asus2 Dadd9/A", "", PAD | DRONE, 1, 0.35),
        sec(
            "Asus2 Dadd9/A Asus2 F#m7",
            "$A",
            PAD | ROLL | DRONE,
            1,
            0.55,
        ),
        sec("Asus2 Dadd9/A Asus2 F#m7", "$A", PAD | ARP | BASS, 2, 0.62),
        sec("Bm7 C#m7 F#m7 Esus4", "$B", PAD | ROLL | BASS, 2, 0.64),
        sec("Dmaj7 Asus2 Dmaj7 Esus4", "", PAD | BELLS, 1, 0.48),
        sec(
            "Asus2 Dadd9/A Asus2 F#m7",
            "$A",
            PAD | ARP | BASS | ECHO,
            1,
            0.6,
        ),
        sec("Dadd9/A Asus2 Dadd9/A Asus2", "", PAD | DRONE, 1, 0.3),
    ],
};

/// The first hours of light, anywhere, and the title screen. E major: a line that climbs and holds.
pub const FIRST_LIGHT: Track = Track {
    title: "First Light",
    fits: fits(true, true, false, When::Dawn, &[]),
    bpm: 62.0,
    beats: 4,
    arp: 0.5,
    seed: 0xF125,
    motifs: &[
        (
            "A",
            "B4:1 E5:1 F#5:1 G#5:1 | B5:3 r:1 | A5:1.5 G#5:0.5 F#5:1 E5:1 | G#5:4",
        ),
        (
            "B",
            "C#5:2 E5:1 G#5:1 | F#5:3 E5:1 | D#5:2 E5:1 F#5:1 | E5:4",
        ),
    ],
    sections: &[
        sec("Emaj7 Amaj7 Emaj7 Amaj7", "", PAD, 1, 0.35),
        sec("Emaj7 B/D# Amaj7 B6", "$A", PAD | ROLL, 2, 0.55),
        sec("Emaj7 B/D# Amaj7 B6", "$A", PAD | ARP | BASS, 1, 0.62),
        sec("C#m7 F#m7 B Emaj9", "$B", PAD | ROLL | BASS, 2, 0.64),
        sec("Amaj7 E/G# F#m7 Bsus4", "", PAD | BELLS | PULSE, 1, 0.48),
        sec("Emaj7 B/D# Amaj7 B6", "$A", PAD | ARP | BASS | ECHO, 1, 0.6),
        sec("Amaj7 Emaj7 Amaj7 Emaj9", "", PAD, 1, 0.3),
    ],
};

/// Cherry groves by day, and anywhere in spring. F major: petals turning on the air, the bell answering the piano.
pub const PETALFALL: Track = Track {
    title: "Petalfall",
    fits: Fits::WORLD.day().biomes(&[Cherry, Meadow]).seasons(&[0]),
    bpm: 66.0,
    beats: 4,
    arp: 0.5,
    seed: 0xFE7A,
    motifs: &[
        (
            "A",
            "C5:1 F5:1 G5:2 | A5:2 G5:1 F5:1 | E5:1 F5:1 C5:2 | D5:4",
        ),
        (
            "B",
            "Bb4:1 C5:1 D5:2 | F5:3 r:1 | E5:1.5 D5:0.5 C5:1 A4:1 | C5:4",
        ),
    ],
    sections: &[
        sec("Fmaj7 Bbmaj7 Fmaj7 Bbmaj7", "", PAD | BELLS, 1, 0.4),
        sec("Fmaj7 Am7 Bbmaj9 Csus4", "$A", PAD | ROLL, 1, 0.6),
        sec(
            "Fmaj7 Am7 Bbmaj9 Csus4",
            "$A",
            PAD | ARP | BASS | ECHO,
            1,
            0.68,
        ),
        sec("Dm9 Bbmaj7 Gm7 C", "$B", PAD | ROLL | BASS, 2, 0.66),
        sec("Bbmaj7 Fmaj7 Gm9 Csus4", "", PAD | BELLS | PULSE, 1, 0.5),
        sec(
            "Fmaj7 Am7 Bbmaj9 Csus4",
            "$A",
            PAD | ARP | MEL_BELL,
            1,
            0.58,
        ),
        sec("Dm9 Bbmaj7 Gm7 C", "$B", PAD | ROLL | BASS, 1, 0.62),
        sec("Bbmaj7 Fmaj7 Bbmaj7 Fadd9", "", PAD, 1, 0.38),
    ],
};

/// Deep woods: the old growth, the maple-spruce and the pines, any hour. D Dorian in three over a low drone.
pub const MOSS_HOLLOW: Track = Track {
    title: "Moss Hollow",
    fits: Fits::WORLD.biomes(&[OldGrowth, MapleSpruce, PineForest]),
    bpm: 58.0,
    beats: 3,
    arp: 0.5,
    seed: 0x3055,
    motifs: &[
        (
            "A",
            "A4:2 C5:1 | D5:3 | E5:1 F5:1 E5:1 | D5:2 A4:1 | C5:2 B4:1 | G4:2 A4:1 | A4:3 | r:3",
        ),
        (
            "B",
            "F5:2 E5:1 | D5:2 C5:1 | A4:3 | r:1 G4:1 A4:1 | C5:2 D5:1 | E5:2 D5:1 | D5:3 | r:3",
        ),
    ],
    sections: &[
        sec("Dm9 - G6 - Dm9 - G6 -", "", PAD | DRONE, 1, 0.38),
        sec(
            "Dm9 - G6 - Dm9 - Cmaj7 Am7",
            "$A",
            PAD | ROLL | DRONE,
            1,
            0.58,
        ),
        sec(
            "Dm9 - G6 - Dm9 - Cmaj7 Am7",
            "$A",
            PAD | ARP | BASS | ECHO,
            1,
            0.66,
        ),
        sec(
            "Fmaj7 C/E Dm9 G6 Bbmaj7 Fmaj7 Gm7 Asus4",
            "$B",
            PAD | ROLL | BASS,
            1,
            0.64,
        ),
        sec("Dm9 G6 Dm9 G6", "", PAD | BELLS | DRONE, 2, 0.45),
        sec(
            "Fmaj7 C/E Dm9 G6 Bbmaj7 Fmaj7 Gm7 Asus4",
            "$B",
            PAD | ARP | BASS,
            1,
            0.62,
        ),
        sec(
            "Dm9 - G6 - Dm9 - Cmaj7 Am7",
            "$A",
            PAD | ROLL | MEL_BELL,
            1,
            0.52,
        ),
        sec("Dm9 - G6 - Dm9 - - -", "", PAD | DRONE, 1, 0.35),
    ],
};

/// Night anywhere, the stillest track. E flat major, slowest of all: the bell names the stars one by one.
pub const STARFOLD: Track = Track {
    title: "Starfold",
    fits: Fits::WORLD.night(),
    bpm: 52.0,
    beats: 4,
    arp: 1.0,
    seed: 0x57A6,
    motifs: &[
        (
            "A",
            "G5:2 Bb5:1 G5:1 | F5:3 r:1 | Eb5:1 F5:1 G5:1.5 Bb4:0.5 | C5:4",
        ),
        (
            "B",
            "Ab4:1.5 Bb4:0.5 C5:2 | Eb5:2 D5:1 Bb4:1 | C5:3 G4:1 | Bb4:4",
        ),
    ],
    sections: &[
        sec("Ebmaj7 Abmaj7 Ebmaj7 Abmaj7", "", PAD | DRONE, 1, 0.32),
        sec(
            "Ebmaj7 Cm9 Abmaj9 Bbsus4",
            "$A",
            PAD | PULSE | MEL_BELL,
            1,
            0.5,
        ),
        sec("Ebmaj7 Cm9 Abmaj9 Bbsus4", "$A", PAD | ROLL | BASS, 1, 0.56),
        sec("Abmaj7 Eb/G Fm9 Bbsus4", "$B", PAD | ROLL | BASS, 1, 0.56),
        sec("Cm9 Abmaj7 Cm9 Abmaj7", "", PAD | BELLS, 2, 0.42),
        sec(
            "Ebmaj7 Cm9 Abmaj9 Bbsus4",
            "$A",
            PAD | ARP | MEL_BELL | ECHO,
            1,
            0.48,
        ),
        sec("Abmaj7 Eb/G Fm9 Bbsus4", "$B", PAD | ROLL, 1, 0.52),
        sec("Abmaj7 Ebmaj7 Abmaj7 -", "", PAD | BELLS, 1, 0.28),
    ],
};

// Ondra's Garden (dimension `GARDEN`): a cozy farming island in a long golden hour. These play only there, and
// only these play there.

/// The Garden by day. C major with added tones over a soft working pulse: hoeing, planting, looking up at the light.
pub const ONDRAS_ROWS: Track = Track {
    title: "Ondra's Rows",
    fits: Fits::WORLD.day().realms(&[super::GARDEN]),
    bpm: 68.0,
    beats: 4,
    arp: 0.5,
    seed: 0x0D2A,
    motifs: &[
        (
            "A",
            "E5:1 G5:1 A5:2 | G5:1.5 E5:0.5 D5:2 | C5:1 D5:1 E5:1 G5:1 | E5:4",
        ),
        (
            "B",
            "F5:2 E5:1 D5:1 | C5:3 r:1 | A4:1 C5:1 D5:1.5 E5:0.5 | D5:4",
        ),
    ],
    sections: &[
        sec("Cadd9 Fmaj7 Cadd9 Fmaj7", "", PAD | BASS, 1, 0.42),
        sec("Cadd9 Fmaj7 Am7 Gsus4", "$A", PAD | ROLL, 1, 0.6),
        sec(
            "Cadd9 Fmaj7 Am7 Gsus4",
            "$A",
            PAD | ARP | BASS | PULSE,
            1,
            0.66,
        ),
        sec("Fmaj9 Em7 Dm9 Gsus4", "$B", PAD | ROLL | BASS, 2, 0.64),
        sec("Am7 Fmaj7 Cadd9 Gsus4", "", PAD | BELLS | PULSE, 1, 0.5),
        sec(
            "Cadd9 Fmaj7 Am7 Gsus4",
            "$A",
            PAD | ARP | BASS | ECHO,
            1,
            0.64,
        ),
        sec("Fmaj9 Em7 Dm9 Gsus4", "$B", PAD | ROLL, 1, 0.58),
        sec("Fmaj7 Cadd9 Fmaj7 Cadd9", "", PAD, 1, 0.38),
    ],
};

/// The Garden at any hour: the golden light itself. B flat major in a slow rocking six, warm as late sun on hay.
pub const HONEY_HOUR: Track = Track {
    title: "Honey Hour",
    fits: Fits::WORLD.realms(&[super::GARDEN]),
    bpm: 108.0,
    beats: 6,
    arp: 1.0,
    seed: 0x4011,
    motifs: &[
        ("A", "D5:3 F5:2 Eb5:1 | D5:4 r:2 | C5:2 Bb4:1 G4:2 Bb4:1 | C5:6 | D5:2 Eb5:1 F5:3 | G5:2 F5:1 D5:3 | Eb5:2 D5:1 C5:3 | Bb4:6"),
        ("B", "G5:3 F5:2 D5:1 | Eb5:6 | D5:2 C5:1 Bb4:3 | C5:6"),
    ],
    sections: &[
        sec("Bbmaj7 Ebmaj7 Bbmaj7 Ebmaj7", "", PAD | ARP, 1, 0.42),
        sec("Bbmaj7 - Gm7 - Ebmaj7 Bbmaj7 Cm9 Fsus4", "$A", PAD | ARP | BASS, 1, 0.6),
        sec("Ebmaj7 Cm9 Gm7 Fsus4", "$B", PAD | ROLL | BASS, 2, 0.62),
        sec("Gm7 Ebmaj7 Bbmaj7 Fsus4", "", PAD | BELLS | PULSE, 1, 0.48),
        sec("Bbmaj7 - Gm7 - Ebmaj7 Bbmaj7 Cm9 Fsus4", "$A", PAD | ARP | BASS | ECHO, 1, 0.6),
        sec("Ebmaj7 Cm9 Gm7 Fsus4", "$B", PAD | ROLL, 1, 0.55),
        sec("Ebmaj7 Bbmaj7 Ebmaj7 Bbmaj7", "", PAD, 1, 0.32),
    ],
};

/// The Garden by night. G with a raised fourth, the bell over a slow pulse: lanterns along the furrows.
pub const FURROW_LANTERNS: Track = Track {
    title: "Furrow Lanterns",
    fits: Fits::WORLD.night().realms(&[super::GARDEN]),
    bpm: 54.0,
    beats: 4,
    arp: 1.0,
    seed: 0xF0A2,
    motifs: &[
        (
            "A",
            "B4:2 D5:1 E5:1 | D5:3 r:1 | G5:1.5 F#5:0.5 E5:1 D5:1 | B4:4",
        ),
        (
            "B",
            "C5:2 E5:1 G5:1 | F#5:3 r:1 | E5:1 D5:1 B4:1 A4:1 | G4:4",
        ),
    ],
    sections: &[
        sec("Gmaj7 Cmaj7#11 Gmaj7 Cmaj7#11", "", PAD | DRONE, 1, 0.32),
        sec(
            "Gmaj7 Em9 Cmaj7#11 Dsus4",
            "$A",
            PAD | PULSE | MEL_BELL,
            1,
            0.5,
        ),
        sec("Gmaj7 Em9 Cmaj7#11 Dsus4", "$A", PAD | ROLL | BASS, 1, 0.55),
        sec("Cmaj7 Bm7 Am7 Dsus4", "$B", PAD | ROLL | BASS, 1, 0.55),
        sec("Em9 Cmaj7 Em9 Cmaj7", "", PAD | BELLS, 2, 0.42),
        sec(
            "Gmaj7 Em9 Cmaj7#11 Dsus4",
            "$A",
            PAD | ARP | MEL_BELL | ECHO,
            1,
            0.48,
        ),
        sec("Cmaj7 Bm7 Am7 Dsus4", "$B", PAD | ROLL, 1, 0.5),
        sec("Cmaj7#11 Gmaj7 Cmaj7#11 -", "", PAD | BELLS, 1, 0.28),
    ],
};

/// Every track. The director picks from these by `score::Fits`.
pub const ALL: &[Track] = &[
    HEARTHLIGHT,
    LONG_GRASS,
    UNDER_BOUGH,
    LANTERN_HOURS,
    SALTWIND,
    AMBER_FOLD,
    KINDLE_AND_SNOW,
    DUNE_HOUR,
    BUILDERS_MORNING,
    REED_AND_MIST,
    CAIRN_WIND,
    FIRST_LIGHT,
    PETALFALL,
    MOSS_HOLLOW,
    STARFOLD,
    ONDRAS_ROWS,
    HONEY_HOUR,
    FURROW_LANTERNS,
];
