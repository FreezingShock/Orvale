//! The website's wiki has one page for each biome and creature the game has. The numbers on those pages come from the
//! game (`src/bin/wikidump.rs`); this checks the hand-written half, `site/js/content.js`, so that a renamed biome or a new
//! creature fails here, in the pull request that made it, and not later when the site publishes.
use orvale_core::biome_names;
use orvale_core::creatures::Kind;
use std::collections::BTreeSet;
use terrane_core::terrain::Biome;

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../site/js/content.js");

/// Every value that follows `start` in `text`, up to the next quote.
fn quoted<'a>(text: &'a str, start: &str) -> BTreeSet<&'a str> {
    text.split(start)
        .skip(1)
        .filter_map(|t| t.split('\'').next())
        .collect()
}

#[test]
fn every_creature_has_a_wiki_page() {
    let content = std::fs::read_to_string(CONTENT).expect("site/js/content.js");
    let game: BTreeSet<String> = Kind::ALL.iter().map(|k| k.name().to_lowercase()).collect();
    let wiki: BTreeSet<String> = quoted(&content, "mob:'")
        .into_iter()
        .map(String::from)
        .collect();
    assert_eq!(
        game, wiki,
        "add or remove a `mob:` page in site/js/content.js"
    );
}

#[test]
fn every_biome_has_a_wiki_page() {
    let content = std::fs::read_to_string(CONTENT).expect("site/js/content.js");
    let from = content.find("window.BIOMES=[").expect("the biome pages");
    let to = content[from..].find("];").expect("their end") + from;
    // Autumn Woods is in the table but no longer generates, so it has no page.
    let game: BTreeSet<&str> = [
        Biome::Ocean,
        Biome::Beach,
        Biome::Meadow,
        Biome::Forest,
        Biome::PineForest,
        Biome::Desert,
        Biome::Snow,
        Biome::Highland,
        Biome::Marsh,
        Biome::Steppe,
        Biome::MapleSpruce,
        Biome::Cherry,
        Biome::OldGrowth,
    ]
    .map(biome_names::name)
    .into();
    assert_eq!(
        game,
        quoted(&content[from..to], ",n:'"),
        "the biome pages in site/js/content.js must use the game's names"
    );
}
