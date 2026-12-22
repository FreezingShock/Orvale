//! Letting go of a world the player has left. A home world holds hundreds of megabytes in many small pieces, and
//! freeing them all at once may hold up every other thread that asks for memory, the drawing one too.

use std::time::{Duration, Instant};
use terrane_core::world::World;

/// Bytes freed at a time, and the rest after each: about 250 MB a second.
const STEP: usize = 512 << 10;
const REST: Duration = Duration::from_millis(2);

/// The left world's GPU pages wait until the frames that drew them are through (a page the GPU still uses is freed
/// inside a later submit, on the drawing thread), then go one at a time.
const PAGES_WAIT: Duration = Duration::from_millis(300);
const PAGE_REST: Duration = Duration::from_millis(15);

/// Frees the left world's GPU pages on the calling thread, one at a time (`TERRANE_RETIRE_GPU=now`: all at once, as
/// it was before 22 Dec 2026).
pub(crate) fn free_pages<T>(pages: Vec<T>) {
    if std::env::var("TERRANE_RETIRE_GPU").is_ok_and(|v| v == "now") {
        return;
    }
    let (t, n) = (Instant::now(), pages.len());
    std::thread::sleep(PAGES_WAIT);
    for page in pages {
        drop(page);
        std::thread::sleep(PAGE_REST);
    }
    crate::pool::log_mark(&format!(
        "world left: {n} GPU pages freed over {:.0} ms",
        t.elapsed().as_secs_f32() * 1e3
    ));
}

/// How a left world's memory goes (`TERRANE_RETIRE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum How {
    /// A little at a time, on a thread of its own (the default).
    Slowly,
    /// All at once on the world thread, as it was before 22 Dec 2026 (`now`).
    Now,
    /// Never: only for a bench that asks what freeing costs (`keep`).
    Keep,
}

fn how(var: Option<&str>) -> How {
    match var {
        Some("now") => How::Now,
        Some("keep") => How::Keep,
        _ => How::Slowly,
    }
}

/// Closes the saved `world`'s files, then frees its memory. Returns before the memory is free: nothing waits for it,
/// and a quitting game leaves the rest to the system.
pub(crate) fn let_go(world: World) {
    let how = how(std::env::var("TERRANE_RETIRE").ok().as_deref());
    if how == How::Now {
        return;
    }
    let closed = world.close();
    if how == How::Keep {
        std::mem::forget(closed);
        return;
    }
    let _ = std::thread::Builder::new()
        .name("world-free".into())
        .spawn(move || {
            crate::thread_priority::lower_if_enabled();
            let (t, mb) = (Instant::now(), closed.bytes() >> 20);
            closed.free(STEP, || std::thread::sleep(REST));
            crate::pool::log_mark(&format!(
                "world left: {mb} MB of chunks freed over {:.0} ms",
                t.elapsed().as_secs_f32() * 1e3
            ));
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_left_world_goes_slowly_unless_a_bench_asks() {
        assert_eq!(how(None), How::Slowly);
        assert_eq!(how(Some("1")), How::Slowly);
        assert_eq!(how(Some("now")), How::Now);
        assert_eq!(how(Some("keep")), How::Keep);
    }

    #[test]
    fn a_closed_world_is_freed_in_steps() {
        let mut w = World::new(7, 1 << 28, None);
        for x in 0..4 {
            w.get_block(x * 32, 60, 0);
        }
        let closed = w.close();
        assert!(closed.bytes() > 0);
        let mut rests = 0;
        closed.free(1, || rests += 1);
        assert_eq!(rests, 4);
    }
}
