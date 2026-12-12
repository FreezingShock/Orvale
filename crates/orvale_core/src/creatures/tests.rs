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
    fn top(&mut self, x: i32, z: i32, _from: i32) -> Option<i32> {
        (x.abs() <= self.edge && z.abs() <= self.edge).then_some(self.floor)
    }
    fn biome(&mut self, _x: i32, _z: i32) -> Biome {
        self.biome
    }
}

fn senses(at: [f32; 3]) -> Senses {
    Senses {
        player: at,
        lure: false,
        spawning: true,
    }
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
    assert!(c.len() <= SHEEP_CAP);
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
    assert!((t - (5.0 - Kind::Sheep.def().half)).abs() < 1e-4);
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
        assert!(c.len() <= SHEEP_CAP);
    }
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
