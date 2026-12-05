//! A parallel map over a slice, on long-lived std threads. The first call that needs threads starts them, and they
//! stay for the life of the process, so a call does not start threads of its own (a spawn costs tens of microseconds,
//! and the world thread makes several calls per batch). Items are taken one at a time from a shared counter, so a
//! slow item does not leave the other threads idle. The results keep the order of the input.
use std::any::Any;
use std::cell::Cell;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};

thread_local! {
    /// True on a pool worker. A `par_map` called from inside a job runs on its own thread: the workers may all be
    /// busy with the job that made the call, so waiting for them there could never finish.
    static ON_WORKER: Cell<bool> = const { Cell::new(false) };
}

/// One inbox per worker. Grows to the most threads any call has asked for. Workers never exit, so the senders
/// stay valid, and a send never fails.
static POOL: Mutex<Vec<mpsc::Sender<Arc<Job>>>> = Mutex::new(Vec::new());

/// One `par_map` call, as the workers see it.
struct Job {
    /// The next item to take.
    next: AtomicUsize,
    /// The number of items.
    n: usize,
    /// Runs item `i`. It points at a closure in the calling `par_map`'s stack frame. That frame does not return
    /// until every worker sent this job has added itself to `State::finished`, and a worker reads `body` only
    /// before that, so the pointer is never used after the closure is gone.
    body: *const (dyn Fn(usize) + Sync + 'static),
    state: Mutex<State>,
    done: Condvar,
}

struct State {
    /// Workers that have finished their share of this job.
    finished: usize,
    /// The first panic from the item body, to resume on the calling thread.
    panic: Option<Box<dyn Any + Send>>,
}

// SAFETY: `body` is only read while the `par_map` that created the job is blocked waiting for it (see the field
// note). The closure is `Sync`, so calling it from any thread is allowed.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

fn worker(inbox: mpsc::Receiver<Arc<Job>>) {
    ON_WORKER.with(|w| w.set(true));
    for job in inbox {
        take_items(&job);
        let mut st = job.state.lock().unwrap();
        st.finished += 1;
        job.done.notify_all();
    }
}

/// Takes items of `job` until none are left. A panic in an item is kept and resumed by the caller, and the other
/// items still run, so the caller's wait always ends.
fn take_items(job: &Job) {
    loop {
        let i = job.next.fetch_add(1, Ordering::Relaxed);
        if i >= job.n {
            break;
        }
        // SAFETY: see `Job::body`. The `par_map` that made this job is waiting for this worker to finish.
        let r = catch_unwind(AssertUnwindSafe(|| unsafe { (*job.body)(i) }));
        if let Err(p) = r {
            job.state.lock().unwrap().panic.get_or_insert(p);
        }
    }
}

/// The inboxes of the first `k` workers, starting new workers if the pool has fewer.
fn inboxes(k: usize) -> Vec<mpsc::Sender<Arc<Job>>> {
    let mut pool = POOL.lock().unwrap();
    while pool.len() < k {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("terrane-par".into())
            .spawn(move || worker(rx))
            .expect("start a worker thread");
        pool.push(tx);
    }
    pool[..k].to_vec()
}

/// `f` applied to every item, on up to `threads` threads (at least one). Runs on the calling thread when
/// there is one thread or one item, and when it is called from a pool worker. Panics in `f` propagate to the
/// caller, after the other items have run.
pub fn par_map<T, R, F>(items: &[T], threads: usize, f: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    let n = items.len();
    let threads = threads.clamp(1, n.max(1));
    if threads == 1 || ON_WORKER.with(|w| w.get()) {
        return items.iter().map(&f).collect();
    }
    let slots: Vec<Mutex<Option<R>>> = (0..n).map(|_| Mutex::new(None)).collect();
    let run = |i: usize| {
        let r = f(&items[i]);
        *slots[i].lock().unwrap() = Some(r);
    };
    let run: &(dyn Fn(usize) + Sync) = &run;
    // SAFETY: the lifetime is erased only so the pointer can sit in the shared `Job`. `run` lives in this frame,
    // and this function does not return until every worker that got the job has finished with it (below).
    let body: *const (dyn Fn(usize) + Sync + 'static) = unsafe { std::mem::transmute(run) };
    let job = Arc::new(Job {
        next: AtomicUsize::new(0),
        n,
        body,
        state: Mutex::new(State {
            finished: 0,
            panic: None,
        }),
        done: Condvar::new(),
    });
    for inbox in inboxes(threads) {
        // The workers never drop their inbox, so this send cannot fail. If it could, the wait below would be
        // skipped while a worker still held `body`.
        inbox.send(job.clone()).expect("pool workers are alive");
    }
    let mut st = job.state.lock().unwrap();
    while st.finished < threads {
        st = job.done.wait(st).unwrap();
    }
    if let Some(p) = st.panic.take() {
        drop(st);
        resume_unwind(p);
    }
    drop(st);
    slots
        .into_iter()
        .map(|m| m.into_inner().unwrap().expect("every item is mapped once"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_input_order_on_any_thread_count() {
        let items: Vec<u64> = (0..97).collect();
        for threads in [1, 2, 3, 8, 200] {
            let out = par_map(&items, threads, |&x| x * x + 1);
            let want: Vec<u64> = items.iter().map(|&x| x * x + 1).collect();
            assert_eq!(out, want, "threads {threads}");
        }
    }

    #[test]
    fn empty_input_gives_empty_output() {
        let out: Vec<u8> = par_map(&[] as &[u8], 4, |&x| x);
        assert!(out.is_empty());
    }

    #[test]
    fn a_panic_reaches_the_caller_and_the_pool_still_works() {
        let items: Vec<u32> = (0..40).collect();
        let r = std::panic::catch_unwind(|| {
            par_map(&items, 4, |&x| {
                if x == 7 {
                    panic!("item seven");
                }
                x
            })
        });
        assert!(r.is_err());
        let out = par_map(&items, 4, |&x| x + 1);
        assert_eq!(out[39], 40);
    }

    #[test]
    fn a_nested_call_runs_on_the_worker_and_finishes() {
        let outer: Vec<u32> = (0..16).collect();
        let out = par_map(&outer, 4, |&x| {
            let inner: Vec<u32> = (0..8).collect();
            par_map(&inner, 4, |&y| x * 10 + y).into_iter().sum::<u32>()
        });
        assert_eq!(out[3], (0..8).map(|y| 30 + y).sum::<u32>());
    }

    #[test]
    fn callers_on_several_threads_share_the_pool() {
        let handles: Vec<_> = (0..4)
            .map(|t| {
                std::thread::spawn(move || {
                    let items: Vec<u64> = (0..200).collect();
                    for _ in 0..20 {
                        let out = par_map(&items, 3, |&x| x * 3 + t);
                        assert_eq!(out[199], 597 + t);
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
    }
}
