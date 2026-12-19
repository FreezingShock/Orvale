//! A drop storm for GPU and CPU stress runs (`TERRANE_DROP_STORM`). Off unless the variable is set.
//!
//! `TERRANE_DROP_STORM=<per_s>,<items>,<secs>,<kinds>,<radius>` makes `per_s` breaks a second for `secs` seconds. Each break
//! drops `items` of one of `kinds` different materials (chosen round the ring so the drops do not all merge) on the
//! ground within `radius` blocks of the player, falling from head height like a broken crop. Example, a farm with
//! hundreds of Fortune: `20,40,30,24,6`. A thousand scattered items to walk through: `200,1,5,40,22`.
//! It only calls `Hud::spawn_from`, the same path a block break uses, so the pickup, merge, overflow and draw code under
//! test is the real one. Every 2 seconds it prints one `drop_storm` line to stderr.
use super::*;

/// The parsed variable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Storm {
    pub per_s: f32,
    pub items: u32,
    pub secs: f32,
    pub kinds: usize,
    pub radius: f32,
}

/// The storm the environment asks for, read once.
pub fn from_env() -> Option<Storm> {
    static S: std::sync::OnceLock<Option<Storm>> = std::sync::OnceLock::new();
    *S.get_or_init(|| parse(&std::env::var("TERRANE_DROP_STORM").ok()?))
}

fn parse(text: &str) -> Option<Storm> {
    let v: Vec<f32> = text.split(',').filter_map(|p| p.trim().parse().ok()).collect();
    if v.len() < 3 {
        return None;
    }
    Some(Storm {
        per_s: v[0].max(0.0),
        items: (v[1] as u32).max(1),
        secs: v[2].max(0.0),
        kinds: v.get(3).map_or(8, |k| (*k as usize).clamp(1, 200)),
        radius: v.get(4).copied().unwrap_or(4.0).clamp(0.0, 40.0),
    })
}

/// State kept between frames.
#[derive(Default)]
pub struct StormState {
    start: Option<f32>,
    owed: f32,
    last: f32,
    made: u64,
    next_print: f32,
    keys: Vec<&'static str>,
}

impl Hud {
    /// Called once a frame with the player's feet. `solid` is the world's collision.
    pub fn storm_step(&mut self, now: f32, feet: Vec3, solid: impl Fn(i32, i32, i32) -> bool) {
        let Some(s) = from_env() else {
            return;
        };
        let mut st = std::mem::take(&mut self.storm);
        let start = *st.start.get_or_insert(now);
        if st.keys.is_empty() {
            st.keys = orvale_core::gameplay::inventory::giveable()
                .iter()
                .filter(|g| orvale_core::gameplay::data::item(g.key).is_none())
                .map(|g| g.key)
                .collect();
        }
        let dt = (now - st.last).clamp(0.0, 0.1);
        st.last = now;
        if now - start <= s.secs && !st.keys.is_empty() {
            st.owed += s.per_s * dt;
            while st.owed >= 1.0 {
                st.owed -= 1.0;
                st.made += 1;
                let k = st.made as usize;
                let key = st.keys[(k * 7) % s.kinds.min(st.keys.len())];
                let ang = (k as f32) * 2.399_963; // golden angle, so spots never repeat
                let r = s.radius * ((k % 17) as f32 / 17.0).sqrt();
                let (x, z) = (feet.x + ang.cos() * r, feet.z + ang.sin() * r);
                let cell = [x.floor() as i32, feet.y.floor() as i32 + 1, z.floor() as i32];
                let ground = Vec3::new(cell[0] as f32 + 0.5, floor_from(cell[0], cell[1], cell[2], &solid), cell[2] as f32 + 0.5);
                let from = ground + Vec3::Y * ((feet.y + 1.5 - ground.y).max(0.0));
                self.spawn_from(Stack::Material { key, count: s.items }, from, ground, now);
            }
        }
        if now >= st.next_print {
            st.next_print = now + 2.0;
            eprintln!(
                "drop_storm t={:.1} breaks={} drops={} overflow={}",
                now - start,
                st.made,
                self.drops.len(),
                self.overflow_count(),
            );
        }
        self.storm = st;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_variable() {
        let s = parse("20,40,30,24,6").unwrap();
        assert_eq!((s.items, s.kinds), (40, 24));
        assert_eq!(parse("1,2"), None);
        assert_eq!(parse("a,b,c"), None);
    }
}
