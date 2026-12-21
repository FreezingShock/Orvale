//! The staging of the character screen: where the figures stand in the forge hall and where the camera is, as pure
//! numbers (no graphics). Two carousels share one idea. In the rotunda the player's characters stand on a ring round the
//! forge fire and the chosen one is nearest the camera at the south; the others curve away to each side, smaller and
//! greyed. In the founding chamber the five races do the same round the plinth. Choosing New flies the camera from the
//! rotunda through the corridor to the chamber; choosing a character is a short push in.

use crate::character::Kind;
use crate::character_hall::{CHAMBER, FLOOR, ORIGIN, ROTUNDA};

/// A figure's place and look on the stage. `at` is in world blocks (feet).
#[derive(Clone, Debug, PartialEq)]
pub struct Fig {
    pub kind: Kind,
    pub at: [f32; 3],
    pub facing: f32,
    pub size: f32,
    /// How far the figure is greyed, 0 (full colour) to 1.
    pub grey: f32,
    /// An offset on the idle clock so the figures do not move in step.
    pub phase: f32,
    /// Which carousel slot it fills (the card's or the race's index).
    pub slot: usize,
}

/// One frame of the stage.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub eye: [f32; 3],
    pub look: [f32; 3],
    /// The hall's middle: the point to stream chunks round, the same for the whole flight.
    pub anchor: [f32; 3],
    pub figs: Vec<Fig>,
}

/// Seconds the camera takes to fly from the rotunda to the founding chamber.
pub const TRAVEL_SECONDS: f32 = 3.2;
/// Seconds the camera takes to push in on a chosen character.
pub const PUSH_SECONDS: f32 = 0.55;
/// The carousel's step between neighbours, in degrees round the ring.
const STEP_DEG: f32 = 58.0;
/// The most characters the hall holds: eight points round the fire, all the same distance from its centre.
pub const MAX_CARDS: usize = 8;
/// The ring radii: round the forge fire, and round the plinth.
const FIRE_R: f32 = 6.5;
const PLINTH_R: f32 = 4.2;

fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn smooth(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

/// Uniform Catmull-Rom through four or more points, `s` from 0 to 1 over the whole path.
fn path(points: &[[f32; 3]], s: f32) -> [f32; 3] {
    let n = points.len() - 1;
    let x = s.clamp(0.0, 1.0) * n as f32;
    let i = (x.floor() as usize).min(n - 1);
    let u = x - i as f32;
    let p = |k: isize| points[(i as isize + k).clamp(0, n as isize) as usize];
    let (p0, p1, p2, p3) = (p(-1), p(0), p(1), p(2));
    let mut out = [0.0; 3];
    for a in 0..3 {
        out[a] = 0.5
            * ((2.0 * p1[a])
                + (-p0[a] + p2[a]) * u
                + (2.0 * p0[a] - 5.0 * p1[a] + 4.0 * p2[a] - p3[a]) * u * u
                + (-p0[a] + 3.0 * p1[a] - 3.0 * p2[a] + p3[a]) * u * u * u);
    }
    out
}

fn world(local: [f32; 3]) -> [f32; 3] {
    [
        ORIGIN[0] as f32 + local[0],
        ORIGIN[1] as f32 + local[1],
        ORIGIN[2] as f32 + local[2],
    ]
}

/// The rotunda camera at rest, and the point it looks at.
fn pick_camera() -> ([f32; 3], [f32; 3]) {
    let c = [ROTUNDA[0] as f32 + 0.5, ROTUNDA[1] as f32 + 0.5];
    (
        world([c[0], FLOOR as f32 + 2.7, c[1] + 14.0]),
        world([c[0], FLOOR as f32 + 1.9, c[1] + FIRE_R]),
    )
}

/// The chamber camera at rest, and the point it looks at: west of the plinth, looking east at the chosen race.
fn create_camera() -> ([f32; 3], [f32; 3]) {
    let c = [CHAMBER[0] as f32 + 0.5, CHAMBER[1] as f32 + 0.5];
    (
        world([c[0] - 11.0, FLOOR as f32 + 3.6, c[1]]),
        world([c[0] - PLINTH_R, FLOOR as f32 + 3.2, c[1]]),
    )
}

/// Where the camera rests in the rotunda (the character carousel) and in the chamber (the creation view), and the point
/// it looks at from each. The admin's markers (`/admin structure`) show the first of each pair.
pub fn camera_marks() -> [([f32; 3], [f32; 3]); 2] {
    [pick_camera(), create_camera()]
}

/// What the stage shows and how far its camera has travelled.
#[derive(Clone, Debug)]
pub struct Stage {
    /// The races of the player's characters, one per card, in list order.
    cards: Vec<Kind>,
    /// The carousel positions, eased towards their targets: the card in front, and the race in front.
    card_pos: f32,
    card_target: isize,
    race_pos: f32,
    race_target: isize,
    /// 0 in the rotunda, 1 in the chamber; moves towards `travel_to`.
    travel: f32,
    travel_to: f32,
    /// A push-in on the chosen character, 0 to 1.
    push: f32,
    pushing: bool,
}

impl Stage {
    pub fn new(cards: Vec<Kind>) -> Stage {
        Stage {
            cards,
            card_pos: 0.0,
            card_target: 0,
            race_pos: 0.0,
            race_target: 0,
            travel: 0.0,
            travel_to: 0.0,
            push: 0.0,
            pushing: false,
        }
    }

    pub fn cards(&self) -> &[Kind] {
        &self.cards
    }
    /// The card in front, as an index into the list.
    pub fn card(&self) -> usize {
        match self.cards.len() {
            0 => 0,
            n => self.card_target.rem_euclid(n as isize) as usize,
        }
    }
    /// The race in front, as an index into `Kind::ALL`.
    pub fn race(&self) -> usize {
        self.race_target.rem_euclid(Kind::ALL.len() as isize) as usize
    }
    pub fn in_chamber(&self) -> bool {
        self.travel_to >= 1.0
    }
    /// True while the camera is flying between the rooms.
    pub fn travelling(&self) -> bool {
        (self.travel - self.travel_to).abs() > 0.002
    }
    /// How far the push-in on a chosen character has gone, 0 to 1 (1 means the caller may start the game).
    pub fn pushed(&self) -> f32 {
        self.push
    }

    /// Choose a card, turning the short way round the ring.
    pub fn select_card(&mut self, i: usize) {
        let n = self.cards.len() as isize;
        if n > 0 {
            let d = (i as isize - self.card_target).rem_euclid(n);
            self.card_target += if d * 2 > n { d - n } else { d };
        }
    }
    /// Turn the carousel by `d` places. It loops: past the last card is the first, with no snap back.
    pub fn step_card(&mut self, d: isize) {
        if !self.cards.is_empty() {
            self.card_target += d;
        }
    }
    /// Choose a race in the chamber, looping.
    pub fn step_race(&mut self, d: isize) {
        self.race_target += d;
    }
    pub fn select_race(&mut self, i: usize) {
        let n = Kind::ALL.len() as isize;
        let d = (i as isize - self.race_target).rem_euclid(n);
        self.race_target += if d * 2 > n { d - n } else { d };
    }
    pub fn go_create(&mut self) {
        self.travel_to = 1.0;
    }
    pub fn go_pick(&mut self) {
        self.travel_to = 0.0;
    }
    pub fn push_in(&mut self) {
        self.pushing = true;
    }
    pub fn clear_push(&mut self) {
        self.pushing = false;
        self.push = 0.0;
    }
    /// A card was added at `at`, and is now the chosen one.
    pub fn add_card(&mut self, kind: Kind, at: usize) {
        let at = at.min(self.cards.len());
        self.cards.insert(at, kind);
        self.card_target = at as isize;
        self.card_pos = at as f32 - 1.0;
    }
    pub fn remove_card(&mut self, i: usize) {
        if i < self.cards.len() {
            self.cards.remove(i);
            self.card_target = self
                .card_target
                .rem_euclid(self.cards.len().max(1) as isize);
            self.card_pos = self.card_target as f32;
        }
    }

    /// Advance the motions by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.25);
        let ease = 1.0 - (-9.0 * dt).exp();
        self.card_pos += (self.card_target as f32 - self.card_pos) * ease;
        self.race_pos += (self.race_target as f32 - self.race_pos) * ease;
        let rate = dt / TRAVEL_SECONDS;
        if self.travel < self.travel_to {
            self.travel = (self.travel + rate).min(self.travel_to);
        } else if self.travel > self.travel_to {
            self.travel = (self.travel - rate).max(self.travel_to);
        }
        if self.pushing {
            self.push = (self.push + dt / PUSH_SECONDS).min(1.0);
        }
    }

    /// Settle every motion at once (a capture wants the resting frame).
    pub fn settle(&mut self) {
        self.card_pos = self.card_target as f32;
        self.race_pos = self.race_target as f32;
        self.travel = self.travel_to;
    }

    /// One carousel: `slots` figures round a ring, the one at `pos` in front. `front` is the ring angle (degrees) that
    /// faces the camera, `toward` the yaw a figure in front faces.
    fn ring(
        centre: [f32; 3],
        radius: f32,
        front_deg: f32,
        toward: f32,
        pos: f32,
        kinds: &[Kind],
        clock_phase: f32,
    ) -> Vec<Fig> {
        let mut out = Vec::new();
        let n = kinds.len() as f32;
        // The points are spaced evenly on the ring: 58 degrees apart, closing to 45 with eight characters.
        let step = STEP_DEG.min(360.0 / n.max(1.0));
        for (i, &kind) in kinds.iter().enumerate() {
            // The shortest way round the ring, so the last card sits beside the first and the loop never snaps.
            let raw = i as f32 - pos;
            let d = raw - n * (raw / n).round();
            let a = (front_deg + d * step).to_radians();
            let near = 1.0 - d.abs().min(1.0);
            out.push(Fig {
                kind,
                at: [
                    centre[0] + radius * a.cos(),
                    centre[1],
                    centre[2] + radius * a.sin(),
                ],
                facing: toward - d * 0.3,
                size: 1.0 - 0.13 * d.abs().min(2.0),
                grey: (1.0 - near) * 0.62,
                phase: clock_phase + i as f32 * 0.9,
                slot: i,
            });
        }
        out
    }

    /// The stage at clock time `t` (seconds), for the camera's slow sway and the idle phases.
    pub fn view(&self, t: f32) -> View {
        let rot_c = world([
            ROTUNDA[0] as f32 + 0.5,
            FLOOR as f32,
            ROTUNDA[1] as f32 + 0.5,
        ]);
        let cha_c = world([
            CHAMBER[0] as f32 + 0.5,
            FLOOR as f32 + 2.0,
            CHAMBER[1] as f32 + 0.5,
        ]);
        let half = std::f32::consts::FRAC_PI_2;
        let mut figs = Self::ring(rot_c, FIRE_R, 90.0, half, self.card_pos, &self.cards, 0.0);
        figs.extend(Self::ring(
            cha_c,
            PLINTH_R,
            180.0,
            std::f32::consts::PI,
            self.race_pos,
            &Kind::ALL,
            2.0,
        ));
        let (pe, pl) = pick_camera();
        let (ce, cl) = create_camera();
        // The flight: out of the rotunda's middle, through the door, along the corridor, into the chamber.
        let door = world([
            ROTUNDA[0] as f32 + 24.0,
            FLOOR as f32 + 3.4,
            ROTUNDA[1] as f32 + 0.5,
        ]);
        let hall = world([
            ROTUNDA[0] as f32 + 44.0,
            FLOOR as f32 + 3.6,
            ROTUNDA[1] as f32 + 0.5,
        ]);
        let ahead_a = world([
            ROTUNDA[0] as f32 + 50.0,
            FLOOR as f32 + 3.4,
            ROTUNDA[1] as f32 + 0.5,
        ]);
        let ahead_b = world([
            ROTUNDA[0] as f32 + 70.0,
            FLOOR as f32 + 3.2,
            ROTUNDA[1] as f32 + 0.5,
        ]);
        let s = smooth(self.travel);
        let eye_path = [pe, door, hall, ce];
        let look_path = [pl, ahead_a, ahead_b, cl];
        let mut eye = path(&eye_path, s);
        let mut look = path(&look_path, s);
        // A slow sway, strongest at rest.
        let rest = 1.0 - (s * 2.0 - 1.0).abs().min(1.0) * 0.0;
        eye[0] += 0.45 * (t * 0.27).sin() * rest;
        eye[1] += 0.12 * (t * 0.19).sin() * rest;
        look[0] += 0.3 * (t * 0.21 + 1.0).sin() * rest;
        // The push towards the chosen character.
        if self.push > 0.0 {
            let k = smooth(self.push);
            let target = world([
                ROTUNDA[0] as f32 + 0.5,
                FLOOR as f32 + 2.6,
                ROTUNDA[1] as f32 + 0.5 + FIRE_R,
            ]);
            eye = lerp(eye, lerp(eye, target, 0.78), k);
            look = lerp(look, target, k);
        }
        // Both rooms lie within a few chunks of the hall's middle, so streaming round it needs no re-pick in flight.
        let anchor = world([
            (ROTUNDA[0] + CHAMBER[0]) as f32 / 2.0,
            // Half the hall's height: the stream's rings reach two chunks up and down from here, which covers the
            // whole 96-block-high hall (dome included).
            48.0,
            ROTUNDA[1] as f32 + 0.5,
        ]);
        View {
            eye,
            look,
            anchor,
            figs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character_hall::default_zone;

    fn stage() -> Stage {
        Stage::new(vec![Kind::Delver, Kind::Warden, Kind::Tidewalker])
    }

    #[test]
    fn the_chosen_card_stands_nearest_the_camera_and_the_others_are_smaller_and_greyed() {
        let s = stage();
        let v = s.view(0.0);
        let front: Vec<&Fig> = v
            .figs
            .iter()
            .filter(|f| f.slot == 0 && f.at[0] < ORIGIN[0] as f32 + 80.0)
            .collect();
        assert_eq!(front.len(), 1);
        assert_eq!(front[0].grey, 0.0);
        assert_eq!(front[0].size, 1.0);
        let next = v
            .figs
            .iter()
            .find(|f| f.slot == 1 && f.at[0] < ORIGIN[0] as f32 + 80.0)
            .unwrap();
        assert!(next.size < 1.0 && next.grey > 0.4);
        // The front figure is the one closest to the camera.
        let d = |f: &Fig| (f.at[0] - v.eye[0]).powi(2) + (f.at[2] - v.eye[2]).powi(2);
        assert!(v
            .figs
            .iter()
            .filter(|f| f.at[0] < ORIGIN[0] as f32 + 80.0)
            .all(|f| d(front[0]) <= d(f) + 0.001));
    }

    #[test]
    fn the_carousel_eases_to_its_target() {
        let mut s = stage();
        s.step_card(1);
        for _ in 0..60 {
            s.step(1.0 / 60.0);
        }
        assert!((s.card_pos - 1.0).abs() < 0.05);
        s.step_card(10);
        assert_eq!(s.card(), 2);
    }

    #[test]
    fn the_carousels_loop_without_snapping_back() {
        let mut s = stage();
        // Past the last card is the first, and the clock never runs backwards through the list.
        s.step_card(3);
        assert_eq!(s.card(), 0);
        let before = s.card_pos;
        s.step_card(-1);
        assert_eq!(s.card(), 2);
        assert!(s.card_target < before as isize + 3);
        // Five races, six steps right: back to the second, still moving one way.
        for _ in 0..6 {
            s.step_race(1);
        }
        assert_eq!(s.race(), 1);
        assert_eq!(s.race_target, 6);
        // The front figure is always the one in the middle of the ring, even mid-turn at the seam.
        for k in 0..30 {
            s.card_pos = 2.0 + k as f32 * 0.05;
            let v = s.view(0.0);
            let near = v
                .figs
                .iter()
                .filter(|f| f.at[0] < ORIGIN[0] as f32 + 80.0)
                .min_by(|a, b| a.grey.partial_cmp(&b.grey).unwrap())
                .unwrap();
            assert!(near.size > 0.85);
        }
    }

    #[test]
    fn the_flight_keeps_the_camera_in_open_air_all_the_way() {
        let z = default_zone();
        let mut s = stage();
        s.go_create();
        for i in 0..=400 {
            s.step(TRAVEL_SECONDS / 400.0);
            let v = s.view(i as f32 * 0.01);
            let [x, y, zz] = v.eye;
            assert_eq!(
                z.get(x.floor() as i32, y.floor() as i32, zz.floor() as i32),
                0,
                "camera inside a block at step {i}: {:?}",
                v.eye
            );
        }
        assert!(s.in_chamber() && !s.travelling());
    }

    #[test]
    fn a_race_ring_shows_the_chosen_race_in_front() {
        let mut s = stage();
        s.select_race(3);
        s.settle();
        let v = s.view(0.0);
        let chamber: Vec<&Fig> = v
            .figs
            .iter()
            .filter(|f| f.at[0] > ORIGIN[0] as f32 + 80.0)
            .collect();
        let front = chamber.iter().find(|f| f.grey == 0.0).unwrap();
        assert_eq!(front.kind, Kind::ALL[3]);
    }

    #[test]
    fn eight_characters_stand_on_eight_equal_points_round_the_fire() {
        let s = Stage::new(vec![Kind::Delver; MAX_CARDS]);
        let v = s.view(0.0);
        let hall: Vec<&Fig> = v
            .figs
            .iter()
            .filter(|f| f.at[0] < ORIGIN[0] as f32 + 80.0)
            .collect();
        assert_eq!(hall.len(), 8);
        let c = [
            ORIGIN[0] as f32 + ROTUNDA[0] as f32 + 0.5,
            ORIGIN[2] as f32 + ROTUNDA[1] as f32 + 0.5,
        ];
        let mut angles: Vec<f32> = hall
            .iter()
            .map(|f| {
                let (dx, dz) = (f.at[0] - c[0], f.at[2] - c[1]);
                assert!(((dx * dx + dz * dz).sqrt() - FIRE_R).abs() < 0.01);
                dz.atan2(dx).to_degrees().rem_euclid(360.0)
            })
            .collect();
        angles.sort_by(f32::total_cmp);
        for w in angles.windows(2) {
            assert!((w[1] - w[0] - 45.0).abs() < 0.1, "{angles:?}");
        }
    }
}
