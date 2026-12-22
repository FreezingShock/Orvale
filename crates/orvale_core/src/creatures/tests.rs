use super::*;
use terrane_core::entity::Ground;

/// A test world: flat ground with its top at `floor`, a biome for every column, water up to the sea where the
/// floor is low, and unloaded columns beyond `edge` blocks.
struct Flat {
    floor: i32,
    biome: Biome,
    edge: i32,
    walls: Vec<[i32; 3]>,
}

impl Flat {
    fn meadow() -> Flat {
        Flat {
            floor: 60,
            biome: Biome::Meadow,
            edge: 4000,
            walls: Vec::new(),
        }
    }
}

impl Ground for Flat {
    fn solid(&mut self, x: i32, y: i32, z: i32) -> bool {
        x.abs() > self.edge
            || z.abs() > self.edge
            || y <= self.floor
            || self.walls.contains(&[x, y, z])
    }
    fn water(&mut self, _x: i32, y: i32, _z: i32) -> bool {
        y > self.floor && y < SEA_TOP
    }
}

impl World for Flat {
    fn top(&mut self, x: i32, z: i32, from: i32) -> Option<i32> {
        let wall = self
            .walls
            .iter()
            .filter(|w| w[0] == x && w[2] == z && w[1] <= from)
            .map(|w| w[1])
            .max();
        (x.abs() <= self.edge && z.abs() <= self.edge)
            .then_some(wall.map_or(self.floor, |y| y.max(self.floor)))
    }
    fn biome(&mut self, _x: i32, _z: i32) -> Biome {
        self.biome
    }
}

fn senses(at: [f32; 3]) -> Senses {
    Senses::at(at)
}

fn run(c: &mut Creatures, w: &mut Flat, s: &Senses, secs: f32) -> Vec<Event> {
    let mut all = Vec::new();
    let mut t = 0.0;
    while t < secs {
        all.extend(c.update(w, s, 1.0 / 60.0));
        t += 1.0 / 60.0;
    }
    all
}

/// A spot far from the plaza, where herds may live.
const OUT: [f32; 3] = [400.0, 61.0, 400.0];

#[test]
fn herds_spawn_on_grass_and_stand_on_the_ground() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    run(&mut c, &mut w, &senses(OUT), 3.0);
    assert!(!c.is_empty(), "no herd within {SPAWN_RANGE} blocks");
    assert!(c.len() <= HARD_CAP);
    for s in c.iter() {
        assert!(s.body.on_ground, "{:?}", s.body.feet);
        assert!((s.body.feet[1] - 61.0).abs() < 1e-3, "{:?}", s.body.feet);
        assert!(s.herd.is_some());
    }
}

#[test]
fn the_same_seed_puts_the_same_herds_in_the_same_places() {
    let place = |seed: u64| {
        let mut c = Creatures::new(seed);
        let mut w = Flat::meadow();
        // One update: spawning only, before anyone walks.
        c.update(&mut w, &senses(OUT), 0.0);
        let mut v: Vec<[i32; 2]> = c
            .iter()
            .map(|s| {
                [
                    (s.body.feet[0] * 10.0) as i32,
                    (s.body.feet[2] * 10.0) as i32,
                ]
            })
            .collect();
        v.sort();
        v
    };
    assert_eq!(place(7), place(7));
    assert_ne!(place(7), place(2026));
}

#[test]
fn no_flocks_in_the_desert_under_the_sea_or_at_the_plaza() {
    let mut c = Creatures::new(7);
    let mut w = Flat {
        biome: Biome::Desert,
        ..Flat::meadow()
    };
    run(&mut c, &mut w, &senses(OUT), 2.0);
    assert!(c.is_empty());
    let mut w = Flat {
        floor: 40,
        ..Flat::meadow()
    };
    run(&mut c, &mut w, &senses(OUT), 2.0);
    assert!(c.is_empty());
    let mut w = Flat::meadow();
    run(&mut c, &mut w, &senses([0.0, 61.0, 0.0]), 2.0);
    assert!(c.iter().all(|s| {
        let [x, _, z] = s.body.feet;
        (x * x + z * z).sqrt() > PLAZA_CLEAR - spawn::SPREAD - 1.0
    }));
}

#[test]
fn herds_wait_for_unloaded_ground() {
    let mut c = Creatures::new(7);
    let mut w = Flat {
        edge: 10,
        ..Flat::meadow()
    };
    run(&mut c, &mut w, &senses(OUT), 2.0);
    assert!(c.is_empty());
    w.edge = 4000;
    run(&mut c, &mut w, &senses(OUT), 2.0);
    assert!(!c.is_empty());
}

#[test]
fn creatures_leave_when_the_player_goes_far_and_come_back_in_the_same_place() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    c.update(&mut w, &senses(OUT), 0.0);
    let n = c.len();
    assert!(n > 0);
    let first: Vec<[f32; 3]> = c.iter().map(|s| s.body.feet).collect();
    run(&mut c, &mut w, &senses([OUT[0] + 500.0, 61.0, OUT[2]]), 1.5);
    assert!(
        c.iter().all(|s| s.body.feet[0] > OUT[0] + 300.0),
        "the old herds left"
    );
    let mut c2 = Creatures::new(7);
    c2.update(&mut w, &senses(OUT), 0.0);
    let again: Vec<[f32; 3]> = c2.iter().map(|s| s.body.feet).collect();
    assert_eq!(first, again);
}

#[test]
fn sheep_wander_but_keep_near_their_herd_and_out_of_the_water() {
    let mut c = Creatures::new(7);
    // A meadow at y 60 with a lake (floor 40, water to the sea) for x > 420.
    struct Lake(Flat);
    impl Ground for Lake {
        fn solid(&mut self, x: i32, y: i32, z: i32) -> bool {
            if x > 420 {
                y <= 40
            } else {
                self.0.solid(x, y, z)
            }
        }
        fn water(&mut self, x: i32, y: i32, _z: i32) -> bool {
            x > 420 && y > 40 && y < SEA_TOP
        }
    }
    impl World for Lake {
        fn top(&mut self, x: i32, _z: i32, _from: i32) -> Option<i32> {
            Some(if x > 420 { 40 } else { 60 })
        }
        fn biome(&mut self, _x: i32, _z: i32) -> Biome {
            Biome::Meadow
        }
    }
    let mut w = Lake(Flat::meadow());
    let s = senses(OUT);
    let mut t = 0.0;
    let mut start = Vec::new();
    while t < 90.0 {
        c.update(&mut w, &s, 1.0 / 30.0);
        if start.is_empty() {
            start = c.iter().map(|s| (s.id, s.body.feet)).collect();
        }
        t += 1.0 / 30.0;
    }
    assert!(!c.is_empty());
    let mut moved = 0;
    for s in c.iter() {
        assert!(
            s.body.feet[0] <= 421.0,
            "walked into the lake: {:?}",
            s.body.feet
        );
        assert!(s.body.feet[1] > 59.0);
        if let Some((_, f)) = start.iter().find(|(id, _)| *id == s.id) {
            let d = ((f[0] - s.body.feet[0]).powi(2) + (f[2] - s.body.feet[2]).powi(2)).sqrt();
            assert!(d < 20.0, "strayed {d} blocks");
            if d > 0.5 {
                moved += 1;
            }
        }
    }
    assert!(moved > 0, "nobody wandered in 90 s");
}

#[test]
fn a_hit_flashes_knocks_back_and_scares_a_sheep_and_enough_hits_kill_it() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let id = c
        .summon(Kind::Sheep, [10.5, 61.0, 10.5], Fleece::Cream)
        .unwrap();
    let from = [8.5, 61.0, 10.5];
    let s = senses(from);
    let r = c.hit(id, 6.0, from, false, damage::KNOCK).unwrap();
    assert!(!r.killed);
    assert_eq!(c.popups.len(), 1);
    // Inside the cooldown a second hit does nothing.
    assert!(c.hit(id, 6.0, from, false, 5.0).is_none());
    let before = c.get(id).unwrap().body.feet[0];
    run(&mut c, &mut w, &s, 1.0);
    let sheep = c.get(id).unwrap();
    assert!(
        sheep.body.feet[0] > before + 1.0,
        "knocked and ran away from the hit"
    );
    assert!(matches!(sheep.mind, Mind::Flee { .. }));
    let shown = c.shown();
    assert!(shown[0].bar.is_some(), "the bar shows after a hit");
    let mut killed = None;
    for _ in 0..10 {
        if let Some(r) = c.hit(id, 6.0, from, false, 5.0) {
            if r.killed {
                killed = Some(r);
                break;
            }
        }
        run(&mut c, &mut w, &s, 0.4);
    }
    let k = killed.expect("killed");
    assert!((1..=2).contains(&k.wool));
    assert_eq!(k.xp, Kind::Sheep.def().xp);
    // It falls over, then goes with a puff.
    let ev = run(&mut c, &mut w, &s, DEATH_TIME + 0.1);
    assert!(c.get(id).is_none());
    assert!(ev.iter().any(|e| matches!(e, Event::Gone { .. })));
}

#[test]
fn shearing_gives_wool_once_and_grazing_grows_it_back() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let id = c
        .summon(Kind::Sheep, [10.5, 61.0, 10.5], Fleece::Grey)
        .unwrap();
    let n = c.shear(id).unwrap();
    assert!((1..=3).contains(&n));
    assert!(c.shear(id).is_none(), "already shorn");
    assert!(c.get(id).unwrap().shorn);
    // A shorn sheep killed drops no wool.
    let mut regrown = false;
    let s = Senses {
        spawning: false,
        ..senses([30.0, 61.0, 10.5])
    };
    for _ in 0..1500 {
        let ev = c.update(&mut w, &s, 0.2);
        if ev.iter().any(|e| matches!(e, Event::Regrown { .. })) {
            regrown = true;
            break;
        }
    }
    assert!(regrown, "wool grew back within five minutes of grazing");
    assert!(!c.get(id).unwrap().shorn);
}

#[test]
fn sheep_follow_a_player_holding_wheat() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let id = c
        .summon(Kind::Sheep, [10.5, 61.0, 10.5], Fleece::Cream)
        .unwrap();
    let player = [17.5, 61.0, 10.5];
    let s = Senses {
        lure: true,
        spawning: false,
        ..senses(player)
    };
    run(&mut c, &mut w, &s, 8.0);
    let d = c.get(id).unwrap().level_dist(player);
    assert!(d < 3.0, "came to the wheat: {d}");
    assert!(d > 1.5, "stops short of the player: {d}");
}

#[test]
fn aim_finds_the_nearest_sheep_on_the_ray() {
    let mut c = Creatures::new(7);
    let a = c
        .summon(Kind::Sheep, [5.0, 0.0, 0.0], Fleece::Cream)
        .unwrap();
    let _b = c
        .summon(Kind::Sheep, [9.0, 0.0, 0.0], Fleece::Cream)
        .unwrap();
    let (id, t) = c.aim([0.0, 0.6, 0.0], [1.0, 0.0, 0.0], 20.0).unwrap();
    assert_eq!(id, a);
    assert!((t - (5.0 - Kind::Sheep.def().hit_half)).abs() < 1e-4);
    assert!(c.aim([0.0, 0.6, 0.0], [-1.0, 0.0, 0.0], 20.0).is_none());
    let near = c.around([0.0, 0.6, 0.0], [1.0, 0.0], 6.0, 0.5);
    assert_eq!(near, vec![a]);
}

#[test]
fn the_cap_holds_however_many_herds_are_in_range() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    for i in 0..40 {
        let p = [OUT[0] + i as f32 * 30.0, 61.0, OUT[2]];
        run(&mut c, &mut w, &senses(p), 0.6);
        for kind in [Kind::Sheep, Kind::Hare, Kind::Deer] {
            let n = c.iter().filter(|x| x.kind == kind).count();
            assert!(n <= cap_of(kind), "{n} {kind:?}");
        }
    }
}

#[test]
fn hares_and_deer_live_where_the_ground_suits_them() {
    use terrane_core::terrain::Biome;
    let mut seen = std::collections::HashSet::new();
    for cx in 0..80 {
        let slot = spawn::Slot {
            cell: (cx, 0),
            at: [0, 0],
            size: 3,
            salt: spawn::mix(cx as u64 * 31 + 5),
        };
        // No deer in the open meadow.
        assert_ne!(species(&slot, Biome::Meadow), Kind::Deer);
        seen.insert((Biome::PineForest as u8, species(&slot, Biome::PineForest)));
        seen.insert((Biome::Steppe as u8, species(&slot, Biome::Steppe)));
    }
    assert!(seen.contains(&(Biome::PineForest as u8, Kind::Deer)));
    assert!(seen.contains(&(Biome::Steppe as u8, Kind::Hare)));
}

#[test]
fn a_hare_bolts_before_it_is_touched_and_a_deer_drops_its_haul() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let hare = c
        .summon(Kind::Hare, [OUT[0] + 4.0, 61.0, OUT[2]], Fleece::Cream)
        .unwrap();
    let s = Senses {
        spawning: false,
        ..senses(OUT)
    };
    run(&mut c, &mut w, &s, 1.0);
    assert!(c.get(hare).unwrap().level_dist(OUT) > 6.0);
    let deer = c
        .summon(Kind::Deer, [OUT[0] + 2.0, 61.0, OUT[2]], Fleece::Cream)
        .unwrap();
    let st = c.hit(deer, 999.0, OUT, false, 0.0).unwrap();
    assert!(st.killed && st.loot.count(drops::RAW_VENISON) >= 1 && st.loot.count(drops::HIDE) >= 1);
}

#[test]
fn passive_creatures_take_levels_and_grow_health_xp_and_drops() {
    use super::level::Scale;
    let s = Scale::passive(100);
    assert!((s.health - (1.0 + level::PASSIVE_HEALTH_PER_LEVEL * 99.0)).abs() < 1e-4);
    assert!((s.xp - (1.0 + level::PASSIVE_XP_PER_LEVEL * 99.0)).abs() < 1e-4);
    assert!((s.drops - 1.495).abs() < 1e-3);
    assert_eq!(Scale::passive(1), Scale::ONE);
    // Hostiles keep their own table: their drops never grow.
    assert_eq!(Scale::of(100).drops, 1.0);

    let mut c = Creatures::new(7);
    let deer = c
        .summon(Kind::Deer, [OUT[0] + 2.0, 61.0, OUT[2]], Fleece::Cream)
        .unwrap();
    assert!(c.set_level(deer, 100));
    let full = Kind::Deer.def().health * s.health;
    assert!((c.get(deer).unwrap().max_health() - full).abs() < 1e-3);
}

#[test]
fn passive_drops_average_the_level_multiplier() {
    let mut loot = drops::Loot::default();
    loot.add(drops::RAW_VENISON, 2);
    // Lv. 1 draws nothing extra: the same loot comes back.
    let same = drops::fortune(&loot, 1.0, || panic!("a Lv. 1 kill draws nothing"));
    assert_eq!(same.count(drops::RAW_VENISON), 2);
    // Lv. 100 averages about 1.5 of each drop, so two venison average about 2.99.
    let mut state = 12_345u64;
    let mut roll = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 40) as f32 / (1u64 << 24) as f32
    };
    let m = level::Scale::passive(100).drops;
    let n = 20_000u32;
    let total: u32 = (0..n)
        .map(|_| drops::fortune(&loot, m, &mut roll).count(drops::RAW_VENISON))
        .sum();
    let avg = total as f32 / n as f32;
    assert!((avg - 2.0 * m).abs() < 0.03, "average {avg}");
}

#[test]
fn maple_spruce_foxes_are_russet_and_share_the_fox_kind() {
    use terrane_core::terrain::Biome;
    let (mut maple_fox, mut other) = (false, false);
    for cx in 0..200 {
        let slot = spawn::Slot {
            cell: (cx, 0),
            at: [0, 0],
            size: 3,
            salt: spawn::mix(cx as u64 * 29 + 11),
        };
        if species(&slot, Biome::MapleSpruce) == Kind::Fox {
            maple_fox = true;
            assert_eq!(fox_coat(&slot, Biome::MapleSpruce), Fleece::Maple);
        } else {
            other = true;
        }
    }
    assert!(
        maple_fox && other,
        "maple spruce should hold foxes and sheep"
    );
    // Every model key stays unique, so the Maple fox gets its own mesh.
    let keys: Vec<_> = look::LookKey::all()
        .into_iter()
        .map(|k| k.index())
        .collect();
    let mut sorted = keys.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), keys.len());
    let maple = look::LookKey {
        kind: Kind::Fox,
        fleece: Fleece::Maple,
        shorn: false,
    };
    assert!(maple.index() < look::LookKey::all().len());
}

#[test]
fn foxes_live_in_wooded_country_and_never_in_meadow() {
    use terrane_core::terrain::Biome;
    let (mut forest, mut meadow) = (false, false);
    for cx in 0..120 {
        let slot = spawn::Slot {
            cell: (cx, 0),
            at: [0, 0],
            size: 3,
            salt: spawn::mix(cx as u64 * 17 + 3),
        };
        forest |= species(&slot, Biome::PineForest) == Kind::Fox;
        meadow |= species(&slot, Biome::Meadow) == Kind::Fox;
    }
    assert!(forest && !meadow);
}

#[test]
fn a_fox_stalks_a_hare_pounces_and_the_hare_bolts_unharmed() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let far = [OUT[0] + 60.0, OUT[1], OUT[2]];
    let s = Senses {
        spawning: false,
        ..senses(far)
    };
    let fox = c
        .summon(Kind::Fox, [OUT[0], 61.0, OUT[2]], Fleece::Cream)
        .unwrap();
    let hare = c
        .summon(Kind::Hare, [OUT[0] + 5.0, 61.0, OUT[2]], Fleece::Cream)
        .unwrap();
    let gap = |c: &Creatures| {
        let (f, h) = (
            c.get(fox).unwrap().body.feet,
            c.get(hare).unwrap().body.feet,
        );
        ((f[0] - h[0]).powi(2) + (f[2] - h[2]).powi(2)).sqrt()
    };
    let start = gap(&c);
    let mut closest = start;
    let mut bolted = false;
    for _ in 0..400 {
        run(&mut c, &mut w, &s, 0.05);
        closest = closest.min(gap(&c));
        bolted |= matches!(c.get(hare).unwrap().mind, Mind::Flee { .. });
    }
    assert!(closest < 3.0, "the fox never closed in: {closest}");
    assert!(bolted, "the hare never bolted");
    assert!(c.get(hare).unwrap().health > 7.9);
}

#[test]
fn foxes_come_red_and_grey_and_both_models_exist() {
    use terrane_core::terrain::Biome;
    let (mut red, mut grey) = (false, false);
    for cx in 0..60 {
        let slot = spawn::Slot {
            cell: (cx, 0),
            at: [0, 0],
            size: 2,
            salt: spawn::mix(cx as u64 * 13 + 1),
        };
        match fox_coat(&slot, Biome::Highland) {
            Fleece::Grey => grey = true,
            _ => red = true,
        }
    }
    assert!(red && grey);
    let keys: Vec<_> = look::LookKey::all()
        .into_iter()
        .filter(|k| k.kind == Kind::Fox)
        .collect();
    assert_eq!(keys.len(), 3);
    let coat = |k: look::LookKey| -> Vec<[u8; 3]> {
        look::rig(k).parts[0].cells.iter().map(|c| c.rgb).collect()
    };
    assert_ne!(coat(keys[0]), coat(keys[1]));
    assert_ne!(coat(keys[0]), coat(keys[2]));
    assert_ne!(coat(keys[1]), coat(keys[2]));
}

#[test]
fn a_fox_bolts_from_a_player_far_off_and_keeps_running() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let fox = c
        .summon(Kind::Fox, [OUT[0] + 13.0, 61.0, OUT[2]], Fleece::Cream)
        .unwrap();
    let s = Senses {
        spawning: false,
        ..senses(OUT)
    };
    run(&mut c, &mut w, &s, 0.5);
    assert!(matches!(c.get(fox).unwrap().mind, Mind::Flee { .. }));
    run(&mut c, &mut w, &s, 3.0);
    assert!(c.get(fox).unwrap().level_dist(OUT) > 20.0);
}

#[test]
fn a_fox_drops_at_most_a_hide() {
    let mut c = Creatures::new(7);
    let fox = c
        .summon(Kind::Fox, [OUT[0], 61.0, OUT[2]], Fleece::Cream)
        .unwrap();
    // At Lv. 1 the table is as written; a higher level grows the count (see passive_drops_average...).
    c.set_level(fox, 1);
    let st = c.hit(fox, 999.0, OUT, false, 0.0).unwrap();
    assert!(
        st.killed
            && st.loot.count(drops::HIDE) <= 1
            && st.loot.iter().all(|(k, _)| k == drops::HIDE)
    );
}

#[test]
fn a_herd_that_lost_sheep_comes_back_smaller_until_it_rests() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    c.update(&mut w, &senses(OUT), 0.0);
    let victim = c.iter().next().unwrap();
    let (id, cell) = (victim.id, victim.herd.unwrap());
    let size = c.iter().filter(|s| s.herd == Some(cell)).count();
    let at = victim.body.feet;
    c.hit(id, 100.0, at, false, 0.0).unwrap();
    run(&mut c, &mut w, &senses(OUT), DEATH_TIME + 0.2);
    // Away and back: the herd returns one short.
    run(&mut c, &mut w, &senses([OUT[0] + 600.0, 61.0, OUT[2]]), 1.2);
    run(&mut c, &mut w, &senses(OUT), 1.2);
    let now = c.iter().filter(|s| s.herd == Some(cell)).count();
    assert_eq!(now, size - 1);
}

// ---- Hostiles ----

fn night(at: [f32; 3]) -> Senses {
    Senses {
        daylight: 0.0,
        ..senses(at)
    }
}

fn hits(ev: &[Event], kind: Kind) -> Vec<f32> {
    ev.iter()
        .filter_map(|e| match e {
            Event::PlayerHit {
                kind: k, amount, ..
            } if *k == kind => Some(*amount),
            _ => None,
        })
        .collect()
}

#[test]
fn hostiles_come_out_at_night_far_from_spawn_and_hold_their_caps() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let s = Senses {
        target: false,
        ..night(OUT)
    };
    run(&mut c, &mut w, &s, 40.0);
    let n = |k: Kind| c.iter().filter(|x| x.kind == k).count();
    assert!(
        n(Kind::Zombie) > 0 && n(Kind::Skeleton) > 0,
        "{} {}",
        n(Kind::Zombie),
        n(Kind::Skeleton)
    );
    assert!(n(Kind::Zombie) <= ZOMBIE_CAP && n(Kind::Skeleton) <= SKELETON_CAP);
    for h in c.iter().filter(|x| x.kind.hostile()) {
        let d = h.level_dist(OUT);
        // They spawn 22 to 44 blocks out, then wander.
        assert!(d <= HOSTILE_FAR + 15.0, "{d}");
        assert!(h.body.on_ground);
    }
}

#[test]
fn no_hostiles_by_day_and_none_near_spawn_at_night() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    run(&mut c, &mut w, &senses(OUT), 20.0);
    assert!(c.iter().all(|x| !x.kind.hostile()));
    let mut c = Creatures::new(7);
    let near = [12.0, 61.0, 8.0];
    run(
        &mut c,
        &mut w,
        &Senses {
            target: false,
            ..night(near)
        },
        30.0,
    );
    for h in c.iter().filter(|x| x.kind.hostile()) {
        let d = (h.body.feet[0].powi(2) + h.body.feet[2].powi(2)).sqrt();
        assert!(d >= HOSTILE_CLEAR - 1.0, "a hostile {d} blocks from spawn");
    }
}

#[test]
fn hostiles_burn_and_die_in_the_morning_and_give_no_drops() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    c.summon(Kind::Zombie, [OUT[0] + 30.0, 61.0, OUT[2]], Fleece::Cream);
    c.summon(Kind::Skeleton, [OUT[0], 61.0, OUT[2] + 30.0], Fleece::Cream);
    let s = Senses {
        spawning: false,
        target: false,
        ..senses(OUT)
    };
    let ev = run(&mut c, &mut w, &s, BURN_TIME + DEATH_TIME + 1.0);
    assert!(c.is_empty(), "{} left", c.len());
    assert!(
        ev.iter()
            .filter(|e| matches!(e, Event::Burn { .. }))
            .count()
            >= 10
    );
    // Water puts the fire out: a zombie standing in the sea does not burn.
    let mut c = Creatures::new(7);
    let mut sea = Flat {
        floor: 44,
        ..Flat::meadow()
    };
    let id = c
        .summon(Kind::Zombie, [OUT[0] + 20.0, 45.0, OUT[2]], Fleece::Cream)
        .unwrap();
    run(&mut c, &mut sea, &s, 1.0);
    assert!(!c.get(id).unwrap().burning());
}

#[test]
fn the_practice_zombie_waits_in_daylight_and_there_is_only_one() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    c.summon_practice([OUT[0] + 4.0, 61.0, OUT[2]]).unwrap();
    let id = c.summon_practice([OUT[0] + 5.0, 61.0, OUT[2]]).unwrap();
    let s = Senses {
        spawning: false,
        target: false,
        ..senses(OUT)
    };
    run(&mut c, &mut w, &s, BURN_TIME * 3.0);
    assert_eq!(c.len(), 1);
    assert!(!c.get(id).unwrap().burning());
    assert_eq!(c.get(id).unwrap().level, level::MIN);
}

#[test]
fn a_zombie_hunts_the_player_and_hits_for_eight() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let id = c
        .summon(Kind::Zombie, [OUT[0] + 9.0, 61.0, OUT[2]], Fleece::Cream)
        .unwrap();
    // The Lv. 1 numbers (levels have their own test).
    c.set_level(id, 1);
    let s = Senses {
        spawning: false,
        ..night(OUT)
    };
    let ev = run(&mut c, &mut w, &s, 8.0);
    let h = hits(&ev, Kind::Zombie);
    assert!(!h.is_empty(), "never swung");
    assert!(h.iter().all(|&a| a == ZOMBIE_HIT));
    // Swings are spaced, not one a tick.
    assert!(h.len() <= 8, "{} swings in 8 s", h.len());
    assert!(c.get(id).unwrap().level_dist(OUT) < 2.0);
    // No target (creative, a menu, dead): it lets the player be.
    let mut c = Creatures::new(7);
    c.summon(Kind::Zombie, [OUT[0] + 3.0, 61.0, OUT[2]], Fleece::Cream);
    let calm = Senses { target: false, ..s };
    assert!(hits(&run(&mut c, &mut w, &calm, 5.0), Kind::Zombie).is_empty());
}

#[test]
fn a_zombie_finds_its_way_round_a_wall() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    // A wall two blocks high and seven wide between the zombie and the player.
    let wx = OUT[0] as i32 + 4;
    for z in -3..=3 {
        for y in 61..=62 {
            w.walls.push([wx, y, OUT[2] as i32 + z]);
        }
    }
    c.summon(
        Kind::Zombie,
        [OUT[0] + 8.5, 61.0, OUT[2] + 0.5],
        Fleece::Cream,
    );
    let s = Senses {
        spawning: false,
        ..night(OUT)
    };
    let ev = run(&mut c, &mut w, &s, 20.0);
    assert!(!hits(&ev, Kind::Zombie).is_empty(), "stuck behind the wall");
}

#[test]
fn a_skeleton_keeps_its_distance_and_its_arrows_hit_for_ten() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let id = c
        .summon(Kind::Skeleton, [OUT[0] + 3.0, 61.0, OUT[2]], Fleece::Cream)
        .unwrap();
    c.set_level(id, 1);
    let s = Senses {
        spawning: false,
        ..night(OUT)
    };
    let ev = run(&mut c, &mut w, &s, 12.0);
    let shots = ev
        .iter()
        .filter(|e| matches!(e, Event::Shot { .. }))
        .count();
    assert!(shots >= 3, "{shots} shots");
    let h = hits(&ev, Kind::Skeleton);
    assert!(
        h.len() * 2 >= shots,
        "{} of {shots} arrows hit a player standing still",
        h.len()
    );
    assert!(h.iter().all(|&a| a == ARROW_DAMAGE));
    let d = c.get(id).unwrap().level_dist(OUT);
    assert!((5.0..=11.0).contains(&d), "kept {d} blocks away");
}

#[test]
fn arrows_fall_stick_in_blocks_and_go_after_a_while() {
    let mut w = Flat::meadow();
    w.walls.extend((61..=65).map(|y| [410, y, 400]));
    let mut a =
        arrow::Arrow::aimed(1, [400.5, 62.5, 400.5], [410.5, 62.5, 400.5], [0.0; 2]).unwrap();
    let mut stuck = false;
    for _ in 0..60 {
        if a.step(&mut w, None, &[]) == arrow::Flight::Stuck {
            stuck = true;
            break;
        }
    }
    assert!(stuck);
    assert!((a.pos[0] - 410.0).abs() < 0.5, "{:?}", a.pos);
    while !a.done() {
        a.step(&mut w, None, &[]);
    }
    assert!(a.age > arrow::STUCK_TIME);
    // A long shot arcs: it rises before it falls, and still lands near the mark.
    let mut a =
        arrow::Arrow::aimed(1, [400.5, 62.0, 400.5], [425.5, 62.0, 400.5], [0.0; 2]).unwrap();
    assert!(a.vel[1] > 0.0);
    let mut open = Flat::meadow();
    let target = [425.2, 61.0, 400.2, 425.8, 62.8, 400.8];
    let mut hit = false;
    for _ in 0..90 {
        if a.step(&mut open, Some(target), &[]) == arrow::Flight::Hit {
            hit = true;
            break;
        }
    }
    assert!(hit, "missed, at {:?}", a.pos);
}

#[test]
fn a_hit_turns_a_hostile_on_whoever_hit_it() {
    let mut c = Creatures::new(7);
    let id = c.summon(Kind::Zombie, OUT, Fleece::Cream).unwrap();
    c.set_level(id, 1);
    let st = c
        .hit(id, 10.0, [OUT[0] - 2.0, 61.0, OUT[2]], false, 0.0)
        .unwrap();
    assert_eq!(st.wool, 0);
    assert!(matches!(c.get(id).unwrap().mind, Mind::Hunt { .. }));
    let st = c.hit(id, 100.0, OUT, false, 0.0);
    assert!(st.is_none(), "inside the hit cooldown");
    let mut w = Flat::meadow();
    run(
        &mut c,
        &mut w,
        &Senses {
            spawning: false,
            ..night(OUT)
        },
        0.5,
    );
    let st = c.hit(id, 100.0, OUT, false, 0.0).unwrap();
    assert!(st.killed && st.wool == 0 && st.xp == Kind::Zombie.def().xp);
}

#[test]
fn bodies_on_one_spot_push_apart() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let a = c.summon(Kind::Zombie, OUT, Fleece::Cream).unwrap();
    let b = c.summon(Kind::Zombie, OUT, Fleece::Cream).unwrap();
    let s = Senses {
        spawning: false,
        target: false,
        ..night([OUT[0] + 50.0, 61.0, OUT[2]])
    };
    run(&mut c, &mut w, &s, 1.0);
    let (pa, pb) = (c.get(a).unwrap().body.feet, c.get(b).unwrap().body.feet);
    let d = ((pa[0] - pb[0]).powi(2) + (pa[2] - pb[2]).powi(2)).sqrt();
    assert!(d > 0.45, "still {d} apart");
}

#[test]
fn a_hit_zombie_staggers_and_then_hunts_again() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let id = c
        .summon(Kind::Zombie, [OUT[0] + 6.0, 61.0, OUT[2]], Fleece::Cream)
        .unwrap();
    let s = Senses {
        spawning: false,
        ..night(OUT)
    };
    run(&mut c, &mut w, &s, 1.0);
    let from = [OUT[0] + 20.0, 61.0, OUT[2]];
    assert!(c.hit(id, 5.0, from, false, 0.0).is_some());
    // While it staggers it stops pushing: its speed (2.6 a second at the hunt) bleeds away.
    let speed = |c: &Creatures| {
        let v = c.get(id).unwrap().body.vel;
        (v[0] * v[0] + v[2] * v[2]).sqrt()
    };
    let before = speed(&c);
    run(&mut c, &mut w, &s, 0.2);
    assert!(speed(&c) < before * 0.7, "{} from {before}", speed(&c));
    // Then it is on the player again.
    run(&mut c, &mut w, &s, 1.5);
    assert!(c.get(id).unwrap().level_dist(OUT) < 4.5);
}

#[test]
fn the_fall_curve_overshoots_flat_and_settles() {
    use look::fall;
    assert_eq!(fall(0.0), 0.0);
    assert!(fall(0.4) < 0.3, "it starts slowly");
    assert!((fall(0.85) - 1.0).abs() < 1e-5);
    assert!(fall(0.92) > 1.0, "a little past flat");
    assert!((fall(1.0) - 1.0).abs() < 1e-5);
}

#[test]
fn a_fresh_hit_rocks_the_pose_back_and_it_eases_out() {
    let g = |hurt| Gait {
        walk: 1.0,
        hurt,
        ..Gait::default()
    };
    for kind in [Kind::Sheep, Kind::Zombie, Kind::Skeleton] {
        let hit = look::pose(kind, 0.0, &g(1.0));
        let calm = look::pose(kind, 0.0, &g(0.0));
        assert!(hit.lean < calm.lean, "{kind:?} did not rock back");
        assert!(hit.squash < 1.0);
        assert!(
            hit.joints[terrane_core::anim::HEAD].swing
                > calm.joints[terrane_core::anim::HEAD].swing
        );
    }
}

#[test]
fn a_skeleton_warns_before_it_shoots_and_an_arrow_leaves_a_trail() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    c.summon(Kind::Skeleton, [OUT[0] + 8.0, 61.0, OUT[2]], Fleece::Cream);
    let s = Senses {
        spawning: false,
        ..night(OUT)
    };
    let ev = run(&mut c, &mut w, &s, 8.0);
    let first = |f: fn(&Event) -> bool| ev.iter().position(f);
    let nock = first(|e| matches!(e, Event::Nock { .. })).expect("no glint");
    let shot = first(|e| matches!(e, Event::Shot { .. })).expect("no shot");
    assert!(nock < shot, "the glint comes first");
    assert!(ev.iter().any(|e| matches!(e, Event::Trail { .. })));
}

// ---- The player's arrows ----

fn players_arrow(stage: usize, at: [f32; 3], dir: [f32; 3]) -> arrow::Arrow {
    let shot = crate::bow::shot(
        &crate::bow::OAK_BOW,
        &crate::bow::FLINT_ARROW,
        stage,
        dir,
        [0.0; 2],
    );
    arrow::Arrow::fired(shot, shot.damage, at, crate::bow::FLINT_ARROW.head)
}

#[test]
fn a_players_arrow_reports_the_creature_it_reaches_and_passes_the_player() {
    let mut w = Flat::meadow();
    let mut c = Creatures::new(7);
    let id = c
        .summon(Kind::Sheep, [410.0, 61.0, 400.5], Fleece::Cream)
        .unwrap();
    let mut a = players_arrow(2, [400.5, 62.0, 400.5], [1.0, 0.0, 0.0]);
    // The player's own box is in the way for a skeleton's arrow, never for theirs.
    let me = [399.8, 60.0, 400.0, 401.2, 61.8, 401.0];
    let body = c.get(id).unwrap().body.bounds();
    let mut got = None;
    for _ in 0..60 {
        match a.step(&mut w, Some(me), &[(id, body)]) {
            arrow::Flight::HitCreature(i) => {
                got = Some(i);
                break;
            }
            arrow::Flight::Hit => panic!("hit its own shooter"),
            _ => {}
        }
    }
    assert_eq!(got, Some(id));
    assert!(a.crit && a.damage > crate::bow::OAK_BOW.stages[2].damage);
}

#[test]
fn a_skeletons_arrow_ignores_creatures() {
    let mut w = Flat::meadow();
    let mut c = Creatures::new(7);
    let id = c
        .summon(Kind::Sheep, [410.0, 61.0, 400.5], Fleece::Cream)
        .unwrap();
    let body = c.get(id).unwrap().body.bounds();
    let mut a =
        arrow::Arrow::aimed(1, [400.5, 62.0, 400.5], [420.5, 62.0, 400.5], [0.0; 2]).unwrap();
    for _ in 0..30 {
        assert!(!matches!(
            a.step(&mut w, None, &[(id, body)]),
            arrow::Flight::HitCreature(_)
        ));
    }
}

#[test]
fn draw_stages_fly_further_and_flatter() {
    // Loosed level from high up, a fuller draw reaches ten blocks sooner and has dropped less by then.
    let mut w = Flat::meadow();
    let mut at_ten = Vec::new();
    for stage in 0..3 {
        let mut a = players_arrow(stage, [400.5, 90.0, 400.5], [1.0, 0.0, 0.0]);
        let mut ticks = 0;
        while a.pos[0] < 410.5 && ticks < 120 {
            a.step(&mut w, None, &[]);
            ticks += 1;
        }
        at_ten.push((ticks, a.pos[1]));
    }
    assert!(
        at_ten[0].0 > at_ten[1].0 && at_ten[1].0 > at_ten[2].0,
        "{at_ten:?}"
    );
    assert!(
        at_ten[0].1 < at_ten[1].1 && at_ten[1].1 < at_ten[2].1,
        "{at_ten:?}"
    );
    // Gravity bends the path: after a second the vertical speed is gravity's.
    let mut a = players_arrow(1, [400.5, 90.0, 400.5], [1.0, 0.0, 0.0]);
    for _ in 0..30 {
        a.step(&mut w, None, &[]);
    }
    assert!(
        (a.vel[1] + crate::bow::OAK_BOW.gravity).abs() < 0.6,
        "{:?}",
        a.vel
    );
}

#[test]
fn a_players_arrow_that_stuck_can_be_picked_up_once() {
    let mut c = Creatures::new(7);
    let mut a = players_arrow(1, [400.5, 61.5, 400.5], [1.0, 0.0, 0.0]);
    a.stuck = true;
    a.recover = true;
    a.age = 1.0;
    c.shoot(a);
    // Out of reach: nothing. At the feet: one arrow, then none.
    assert_eq!(c.collect_arrows([405.0, 61.0, 400.5]), 0);
    assert_eq!(c.collect_arrows([400.0, 61.0, 400.5]), 1);
    assert_eq!(c.collect_arrows([400.0, 61.0, 400.5]), 0);
    assert_eq!(c.arrow_count(), 0);
}

#[test]
fn only_so_many_player_arrows_stay_out() {
    let mut c = Creatures::new(7);
    for i in 0..arrow::PLAYER_CAP + 10 {
        c.shoot(players_arrow(
            0,
            [400.0 + i as f32, 70.0, 400.0],
            [1.0, 0.0, 0.0],
        ));
    }
    assert_eq!(c.arrow_count(), arrow::PLAYER_CAP);
}

#[test]
fn the_skeletons_shot_is_the_bows_own_stage() {
    // A skeleton draws the oak bow to its `skeleton_stage`, so its arrow flies as that stage says.
    let s = crate::bow::OAK_BOW.stages[crate::bow::OAK_BOW.skeleton_stage];
    assert_eq!(arrow::SPEED, s.speed);
    assert_eq!(arrow::GRAVITY, crate::bow::OAK_BOW.gravity);
    let a = arrow::Arrow::aimed(1, [0.0; 3], [10.0, 0.0, 0.0], [0.0; 2]).unwrap();
    let sp = (a.vel[0].powi(2) + a.vel[1].powi(2) + a.vel[2].powi(2)).sqrt();
    assert!((sp - s.speed).abs() < 1e-3);
}

#[test]
fn a_loosed_arrow_turns_from_the_nocked_pose_to_its_flight_line() {
    // Nocked pointing at the player (+z); flying away along -z.
    let a = players_arrow(2, [0.0; 3], [0.0, 0.0, -1.0]).leaving([0.0, 0.0, 1.0]);
    let d0 = a.shown_dir();
    assert!(
        d0[2] > 0.99,
        "the first frame still shows the nocked pose: {d0:?}"
    );
    let mut b = a.clone();
    b.age = arrow::TURN_TIME * 0.5;
    let mid = b.shown_dir();
    let len = (mid[0] * mid[0] + mid[1] * mid[1] + mid[2] * mid[2]).sqrt();
    assert!((len - 1.0).abs() < 1e-3, "the blend stays a unit vector");
    assert!(
        mid[2].abs() < 0.5,
        "halfway it is turning through the side: {mid:?}"
    );
    b.age = arrow::TURN_TIME;
    assert!(b.shown_dir()[2] < -0.99, "then it points along its flight");
}

#[test]
fn the_nocked_axis_follows_the_string() {
    let look = &crate::bow::OAK_BOW.look;
    let (t0, h0) = crate::item_forge::bow_nock_axis(look, 0.0, 0.0);
    let (t1, h1) = crate::item_forge::bow_nock_axis(look, 1.0, 0.0);
    assert!(
        t1[0] > t0[0] && h1[0] > h0[0],
        "a deeper draw pulls the arrow back along x"
    );
    assert!((h0[0] - t0[0]).abs() > 0.1, "the arrow has length");
}

#[test]
fn a_players_arrow_rides_in_a_creature_then_drops_and_can_be_picked_up() {
    let mut w = Flat::meadow();
    let mut c = Creatures::new(7);
    let id = c
        .summon(Kind::Sheep, [410.0, 61.0, 400.5], Fleece::Cream)
        .unwrap();
    let mut a = players_arrow(2, [400.5, 62.0, 400.5], [1.0, 0.0, 0.0]);
    let mut body = c.get(id).unwrap().body.bounds();
    for _ in 0..60 {
        if let arrow::Flight::HitCreature(i) = a.step(&mut w, None, &[(id, body)]) {
            a.stick_in(i, body, 0.0);
            break;
        }
    }
    assert!(a.on.is_some() && a.stuck, "it stays in the body");
    let before = a.pos;
    // The creature walks two blocks: the arrow goes with it.
    body[0] += 2.0;
    body[3] += 2.0;
    assert_eq!(a.step(&mut w, None, &[(id, body)]), arrow::Flight::Riding);
    assert!((a.pos[0] - before[0] - 2.0).abs() < 1e-4);
    // The creature is gone: the arrow drops, falls, and lands stuck in the ground.
    assert_eq!(a.step(&mut w, None, &[]), arrow::Flight::Dropped);
    let mut landed = false;
    for _ in 0..200 {
        if a.step(&mut w, None, &[(id, body)]) == arrow::Flight::Stuck {
            landed = true;
            break;
        }
    }
    assert!(landed, "it reaches the ground and hits nothing on the way");
    assert!(a.pos[1] < 61.0 && a.on.is_none());
}

#[test]
fn an_arrow_in_a_creature_turns_with_it() {
    let mut w = Flat::meadow();
    let body = [409.7, 61.0, 400.2, 410.3, 62.8, 400.8];
    let mut a = players_arrow(2, [409.0, 62.0, 400.5], [1.0, 0.0, 0.0]);
    a.stick_in(1, body, 0.0);
    let before = a.pos;
    assert_eq!(a.step(&mut w, None, &[(1, body)]), arrow::Flight::Riding);
    a.turn_with(std::f32::consts::PI);
    // Half a turn: it sticks out of the other side, pointing back.
    let mid = 410.0;
    assert!(((a.pos[0] - mid) + (before[0] - mid)).abs() < 1e-3);
    assert!(a.dir()[0] < -0.9);
}

#[test]
fn every_hitbox_is_a_plain_box_bigger_than_the_body() {
    for kind in Kind::ALL {
        let d = kind.def();
        assert!(
            d.hit_half >= d.half + 0.1,
            "{kind:?} is hard to hit sideways"
        );
        assert!(
            d.hit_height >= d.height + 0.1,
            "{kind:?} is hard to hit high"
        );
        assert!(d.hit_half >= 0.4, "{kind:?} hit box under 0.8 wide");
    }
    // A shot that passes beside a zombie's body still finds the box.
    let mut c = Creatures::new(7);
    let id = c
        .summon(Kind::Zombie, [10.0, 61.0, 0.0], Fleece::Cream)
        .unwrap();
    let past = c.aim([0.0, 62.0, 0.42], [1.0, 0.0, 0.0], 20.0);
    assert_eq!(past.map(|h| h.0), Some(id));
    // And a hare is a smaller body than before but still a fair target.
    let h = Kind::Hare.def();
    assert!(h.height <= 0.4 && h.hit_height >= 0.7);
}

/// Perf bench (ignored): `cargo test --release -p orvale_core creature_bench -- --ignored --nocapture`.
#[test]
#[ignore]
fn creature_bench() {
    for (label, stress) in [("natural night", false), ("hard cap", true)] {
        let mut c = Creatures::new(7);
        let mut w = Flat::meadow();
        let mut s = senses(OUT);
        s.daylight = 0.0;
        s.target = false;
        run(&mut c, &mut w, &s, 20.0);
        if stress {
            let mut i = 0;
            while c
                .summon(
                    if i % 3 == 0 {
                        Kind::Zombie
                    } else {
                        Kind::Sheep
                    },
                    [
                        OUT[0] + (i % 12) as f32 * 1.5 - 9.0,
                        61.0,
                        OUT[2] + (i / 12) as f32 * 1.5 - 9.0,
                    ],
                    Fleece::Cream,
                )
                .is_some()
            {
                i += 1;
            }
        }
        let frames = 6000;
        let t = std::time::Instant::now();
        let mut ev = 0;
        for _ in 0..frames {
            ev += c.update(&mut w, &s, 1.0 / 60.0).len();
        }
        let us = t.elapsed().as_secs_f64() * 1e6 / frames as f64;
        println!(
            "BENCH {label}: {} creatures, {us:.2} us/frame, {ev} events",
            c.len()
        );
    }
}

// ---- Levels ----

#[test]
fn hostiles_level_up_with_distance_and_passives_stay_level_one() {
    let mut c = Creatures::new(7);
    let near = c
        .summon(Kind::Zombie, [70.0, 61.0, 0.0], Fleece::Cream)
        .unwrap();
    let far = c
        .summon(Kind::Zombie, [1_530.0, 61.0, 0.0], Fleece::Cream)
        .unwrap();
    let edge = c
        .summon(Kind::Skeleton, [5_000.0, 61.0, 0.0], Fleece::Cream)
        .unwrap();
    let sheep = c
        .summon(Kind::Sheep, [1_530.0, 61.0, 3.0], Fleece::Cream)
        .unwrap();
    let lv = |c: &Creatures, id| c.get(id).unwrap().level;
    assert!(lv(&c, near) <= 3, "{}", lv(&c, near));
    assert!((47..=53).contains(&lv(&c, far)), "{}", lv(&c, far));
    assert_eq!(lv(&c, edge), level::MAX);
    // Passive creatures take the same distance levels now (they stay gentler in health and drops).
    assert_eq!(lv(&c, sheep), level::roll([1_530.0, 61.0, 3.0], 7));
    // Health is full at the level's maximum, and the nameplate sees the level.
    let z = c.get(far).unwrap();
    assert_eq!(z.health, z.max_health());
    assert!(z.max_health() > Kind::Zombie.def().health * 2.0);
    let shown = c.shown();
    let of = |id| shown.iter().find(|s| s.id == id).unwrap();
    assert_eq!(of(far).level, Some(lv(&c, far)));
    assert_eq!(of(far).max, c.get(far).unwrap().max_health());
    assert_eq!(of(sheep).level, Some(lv(&c, sheep)));
    // Setting a level clamps, for hostiles and passives alike.
    assert!(c.set_level(far, 250));
    assert_eq!(lv(&c, far), level::MAX);
    c.set_level(sheep, 40);
    assert_eq!(lv(&c, sheep), 40);
}

#[test]
fn a_levelled_zombie_hits_harder_and_gives_more_xp() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let id = c
        .summon(Kind::Zombie, [OUT[0] + 9.0, 61.0, OUT[2]], Fleece::Cream)
        .unwrap();
    c.set_level(id, 41);
    let s = Senses {
        spawning: false,
        ..night(OUT)
    };
    let h = hits(&run(&mut c, &mut w, &s, 8.0), Kind::Zombie);
    assert!(!h.is_empty(), "the zombie reached the player");
    let want = ZOMBIE_HIT * level::Scale::of(41).damage;
    assert!(
        h.iter().all(|&a| (a - want).abs() < 1e-3),
        "{h:?} vs {want}"
    );
    let st = c.hit(id, 1.0e6, OUT, false, 0.0).unwrap();
    assert_eq!(st.level, 41);
    assert!(st.killed);
    assert_eq!(
        st.xp,
        (Kind::Zombie.def().xp as f32 * level::Scale::of(41).xp).round() as u64
    );
    assert!(
        st.loot.count(super::drops::ROTTING_FLESH) <= 2 && st.loot.count(super::drops::BONE) == 0,
        "a zombie drops from its own table: {:?}",
        st.loot
    );
}

#[test]
fn spawned_hostiles_carry_their_ground_level() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let s = Senses {
        target: false,
        ..night(OUT)
    };
    run(&mut c, &mut w, &s, 40.0);
    let mut any = false;
    for h in c.iter().filter(|x| x.kind.hostile()) {
        any = true;
        let smooth = level::smooth(level::distance(h.body.feet));
        let off = f32::from(h.level) - smooth;
        assert!(
            off.abs() <= level::SPREAD + 0.5,
            "{} at {:?}",
            h.level,
            h.body.feet
        );
        assert_eq!(h.health, h.max_health());
    }
    assert!(any);
}

#[test]
fn farm_animals_fill_some_sheep_slots_and_drop_their_meat() {
    use super::drops::{table, EGG, FEATHER, RAW_CHICKEN, RAW_PORK};
    let mut seen = std::collections::HashSet::new();
    for cx in -40..40 {
        for cz in -40..40 {
            if let Some(slot) = spawn::slot(7, (cx, cz)) {
                seen.insert(species(&slot, Biome::Meadow));
            }
        }
    }
    assert!(seen.contains(&Kind::Chicken) && seen.contains(&Kind::Pig));
    let items = |k: Kind| table(k).iter().map(|r| r.item).collect::<Vec<_>>();
    assert!(items(Kind::Chicken).contains(&RAW_CHICKEN));
    assert!(items(Kind::Chicken).contains(&FEATHER));
    assert!(items(Kind::Chicken).contains(&EGG));
    assert!(items(Kind::Pig).contains(&RAW_PORK));
}

#[test]
fn every_wild_biome_has_a_sensible_cast() {
    use std::collections::HashSet;
    let mut seen: HashSet<(u8, Kind)> = HashSet::new();
    for i in 0..400u64 {
        let slot = spawn::Slot {
            cell: (i as i32, 0),
            at: [0, 0],
            size: 3,
            salt: spawn::mix(i),
        };
        for b in [Biome::MapleSpruce, Biome::Cherry, Biome::OldGrowth] {
            seen.insert((b as u8, species(&slot, b)));
        }
    }
    // Maple woods: no flock to speak of; the old growth is deer country; blossom uplands have hares.
    assert!(seen.contains(&(Biome::MapleSpruce as u8, Kind::Deer)));
    assert!(seen.contains(&(Biome::OldGrowth as u8, Kind::Deer)));
    assert!(seen.contains(&(Biome::Cherry as u8, Kind::Hare)));
    assert!(grassy(Biome::Cherry) && grassy(Biome::OldGrowth));
    let sheep_in_maple = (0..400u64)
        .filter(|&i| {
            let slot = spawn::Slot {
                cell: (i as i32, 0),
                at: [0, 0],
                size: 3,
                salt: spawn::mix(i),
            };
            species(&slot, Biome::MapleSpruce) == Kind::Sheep
        })
        .count();
    assert!(
        sheep_in_maple < 80,
        "{sheep_in_maple} of 400 maple herds are sheep"
    );
}

fn paddock() -> PenSpec {
    PenSpec {
        at: [400.5, 400.5],
        top: 60,
        radius: 4.5,
        animals: vec![(Kind::Sheep, 2), (Kind::Chicken, 3), (Kind::Pig, 1)],
    }
}

#[test]
fn a_pen_stocks_its_animals_and_they_keep_to_it() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    c.set_pens(&[paddock()]);
    let s = Senses {
        spawning: true,
        ..senses([404.0, 61.0, 404.0])
    };
    run(&mut c, &mut w, &s, 2.0);
    let penned =
        |c: &Creatures, k: Kind| c.iter().filter(|x| x.home.is_some() && x.kind == k).count();
    assert_eq!(penned(&c, Kind::Sheep), 2);
    assert_eq!(penned(&c, Kind::Chicken), 3);
    assert_eq!(penned(&c, Kind::Pig), 1);
    // A minute of wandering: nobody strays far from the middle (the wall of the real pen does the rest).
    run(&mut c, &mut w, &s, 60.0);
    for a in c.iter().filter(|x| x.home.is_some()) {
        let d = (a.body.feet[0] - 400.5).hypot(a.body.feet[2] - 400.5);
        assert!(d < 12.0, "{:?} strayed {d}", a.kind);
    }
    // Clearing the pens takes the animals away; a second identical call changes nothing.
    c.set_pens(&[paddock()]);
    assert!(c.iter().any(|x| x.home.is_some()));
    c.set_pens(&[]);
    assert!(!c.iter().any(|x| x.home.is_some()));
}

#[test]
fn a_pen_stocks_everyone_on_its_floor_and_never_on_the_roof_or_hay() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    // A shade roof three up over the north half, and a hay bale by the middle.
    for x in 396..=404 {
        for z in 396..=399 {
            w.walls.push([x, 63, z]);
        }
    }
    w.walls.push([401, 61, 400]);
    c.set_pens(&[paddock()]);
    let s = Senses {
        spawning: true,
        ..senses([404.0, 61.0, 404.0])
    };
    // One update: they are stocked at once, before anyone walks.
    c.update(&mut w, &s, 0.0);
    let penned: Vec<_> = c.iter().filter(|x| x.home.is_some()).collect();
    assert_eq!(penned.len(), 6, "someone was left out");
    for a in penned {
        let y = a.body.feet[1];
        assert!((y - 61.0).abs() < 1e-3, "{:?} stands at {y}", a.kind);
    }
}

#[test]
fn feeding_regrows_fleece_and_makes_a_hen_lay() {
    let mut c = Creatures::new(7);
    let mut w = Flat::meadow();
    let sheep = c
        .summon(Kind::Sheep, [10.5, 61.0, 10.5], Fleece::Cream)
        .unwrap();
    let hen = c
        .summon(Kind::Chicken, [12.5, 61.0, 10.5], Fleece::Cream)
        .unwrap();
    let pig = c
        .summon(Kind::Pig, [14.5, 61.0, 10.5], Fleece::Cream)
        .unwrap();
    c.shear(sheep).unwrap();
    assert!(c.feed(sheep, "orvale:oak_log").is_none(), "wrong food");
    assert_eq!(
        c.feed(sheep, "orvale:wheat"),
        Some(livestock::Produce::Fleece)
    );
    assert!(!c.get(sheep).unwrap().shorn);
    assert!(c.feed(sheep, "orvale:wheat").is_none(), "still full");
    assert!(matches!(
        c.feed(pig, "orvale:wheat"),
        Some(livestock::Produce::Item {
            key: "orvale:fertilizer",
            ..
        })
    ));
    assert!(matches!(
        c.feed(hen, "orvale:wheat"),
        Some(livestock::Produce::Item {
            key: "orvale:egg",
            ..
        })
    ));
    let s = Senses {
        spawning: false,
        ..senses([30.0, 61.0, 10.5])
    };
    let ev = run(&mut c, &mut w, &s, 8.0);
    let eggs = ev
        .iter()
        .filter(|e| {
            matches!(
                e,
                Event::Laid {
                    key: "orvale:egg",
                    ..
                }
            )
        })
        .count();
    assert_eq!(eggs, 1);
    assert!(ev.iter().any(|e| matches!(
        e,
        Event::Laid {
            key: "orvale:fertilizer",
            ..
        }
    )));
}
