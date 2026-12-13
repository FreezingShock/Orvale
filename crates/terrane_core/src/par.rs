//! A parallel map over a slice, on long-lived std threads. The first call that needs threads starts them, and they
//! stay for the life of the process, so a call does not start threads of its own (a spawn costs tens of microseconds,
//! and the world thread makes several calls per batch). Items are taken one at a time from a shared counter, so a
//! slow item does not leave the other threads idle. The results keep the order of the input.
//!
//! `spawn_map` is the same work without the wait: it takes owned items and returns at once, so the caller can do
//! other work (the world prepares the next batch) and collect the results with `Pending::wait`.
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

/// Runs once at the start of each pool worker, before it takes any job, when the app set one (`on_worker_start`).
static START_HOOK: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

/// Sets a function every pool worker runs once when it starts, such as one that lowers the thread's priority. Set it
/// before the first parallel call: workers that already started do not run it. Only the first call takes effect.
pub fn on_worker_start(f: fn()) {
    let _ = START_HOOK.set(f);
}

/// One inbox per worker. Grows to the most threads any call has asked for. Workers never exit, so the senders
/// stay valid, and a send never fails.
static POOL: Mutex<Vec<mpsc::Sender<Arc<Job>>>> = Mutex::new(Vec::new());

/// What a worker runs for item `i`.
enum Body {
    /// Points at a closure in the stack frame of a `par_map` that waits for the job before it returns. A worker
    /// reads it only before that wait ends, so the pointer is never used after the closure is gone.
    Borrowed(*const (dyn Fn(usize) + Sync + 'static)),
    /// Owns everything it reads, so nothing has to wait for it to finish.
    Owned(Box<dyn Fn(usize) + Send + Sync>),
}

/// One call of `par_map` or `spawn_map`, as the workers see it.
struct Job {
    /// The next item to take.
    next: AtomicUsize,
    /// The number of items.
    n: usize,
    body: Body,
    state: Mutex<State>,
    done: Condvar,
}

struct State {
    /// Workers that have finished their share of this job.
    finished: usize,
    /// The first panic from the item body, to resume on the waiting thread.
    panic: Option<Box<dyn Any + Send>>,
}

// SAFETY: a `Borrowed` body is only read while the `par_map` that created the job is blocked waiting for it (see
// `Body::Borrowed`). The closure is `Sync`, so calling it from any thread is allowed. `Owned` bodies are `Send + Sync`.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

fn worker(inbox: mpsc::Receiver<Arc<Job>>) {
    ON_WORKER.with(|w| w.set(true));
    if let Some(f) = START_HOOK.get() {
        f();
    }
    for job in inbox {
        take_items(&job);
        let mut st = job.state.lock().unwrap();
        st.finished += 1;
        job.done.notify_all();
    }
}

/// Takes items of `job` until none are left. A panic in an item is kept and resumed by the waiting thread, and the
/// other items still run, so the wait always ends.
fn take_items(job: &Job) {
    loop {
        let i = job.next.fetch_add(1, Ordering::Relaxed);
        if i >= job.n {
            break;
        }
        let r = catch_unwind(AssertUnwindSafe(|| match &job.body {
            // SAFETY: see `Body::Borrowed`. The `par_map` that made this job is waiting for this worker to finish.
            Body::Borrowed(p) => unsafe { (**p)(i) },
            Body::Owned(f) => f(i),
        }));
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

/// Hands `job` to `k` workers. Each one takes items of it and counts itself finished.
fn dispatch(job: &Arc<Job>, k: usize) {
    for inbox in inboxes(k) {
        // The workers never drop their inbox, so this send cannot fail. If it could, a waiter would return while a
        // worker still held a `Borrowed` body.
        inbox.send(job.clone()).expect("pool workers are alive");
    }
}

fn new_job(n: usize, body: Body) -> Arc<Job> {
    Arc::new(Job {
        next: AtomicUsize::new(0),
        n,
        body,
        state: Mutex::new(State {
            finished: 0,
            panic: None,
        }),
        done: Condvar::new(),
    })
}

/// Blocks until `k` workers have finished `job`, then resumes the first panic from an item, if any.
fn wait_for(job: &Job, k: usize) {
    let mut st = job.state.lock().unwrap();
    while st.finished < k {
        st = job.done.wait(st).unwrap();
    }
    if let Some(p) = st.panic.take() {
        drop(st);
        resume_unwind(p);
    }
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
    // and this function does not return until every worker that got the job has finished with it (`wait_for`).
    let body: *const (dyn Fn(usize) + Sync + 'static) = unsafe { std::mem::transmute(run) };
    let job = new_job(n, Body::Borrowed(body));
    dispatch(&job, threads);
    wait_for(&job, threads);
    slots
        .into_iter()
        .map(|m| m.into_inner().unwrap().expect("every item is mapped once"))
        .collect()
}

/// Results of a `spawn_map` that is still running. `wait` returns them in the order of the items.
pub struct Pending<R> {
    job: Arc<Job>,
    threads: usize,
    slots: Arc<Vec<Mutex<Option<R>>>>,
}

impl<R> Pending<R> {
    /// Waits for every item and returns the results in order. Must not be called on a pool worker.
    pub fn wait(self) -> Vec<R> {
        wait_for(&self.job, self.threads);
        self.slots
            .iter()
            .map(|m| m.lock().unwrap().take().expect("every item is mapped once"))
            .collect()
    }
}

/// `f` applied to every item on up to `threads` pool threads, without waiting. The items and `f` are owned, so the
/// work can run while the caller does other things. Collect the results with `Pending::wait`. Unlike `par_map`,
/// this runs on the pool even when `threads` is one, so the caller keeps its own thread free.
pub fn spawn_map<T, R, F>(items: Vec<T>, threads: usize, f: F) -> Pending<R>
where
    T: Send + Sync + 'static,
    R: Send + 'static,
    F: Fn(&T) -> R + Send + Sync + 'static,
{
    let n = items.len();
    let threads = threads.clamp(1, n.max(1));
    let items = Arc::new(items);
    let slots: Arc<Vec<Mutex<Option<R>>>> = Arc::new((0..n).map(|_| Mutex::new(None)).collect());
    let (its, sl) = (items.clone(), slots.clone());
    let run = move |i: usize| {
        let r = f(&its[i]);
        *sl[i].lock().unwrap() = Some(r);
    };
    let job = new_job(n, Body::Owned(Box::new(run)));
    dispatch(&job, threads);
    Pending {
        job,
        threads,
        slots,
    }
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

    #[test]
    fn spawn_map_returns_in_order_and_runs_while_the_caller_works() {
        let items: Vec<u64> = (0..300).collect();
        let pending = spawn_map(items.clone(), 3, |&x| x * 7);
        // The caller is free here; the work is on the pool.
        let mine: u64 = (0..1000u64).sum();
        assert_eq!(mine, 499_500);
        let out = pending.wait();
        assert_eq!(out, items.iter().map(|&x| x * 7).collect::<Vec<_>>());
    }

    #[test]
    fn spawn_map_with_no_items_and_a_panic_both_finish() {
        let empty: Vec<u8> = spawn_map(Vec::new(), 4, |&x| x).wait();
        assert!(empty.is_empty());
        let r = std::panic::catch_unwind(|| {
            spawn_map((0..20u32).collect(), 2, |&x| {
                if x == 3 {
                    panic!("three");
                }
                x
            })
            .wait()
        });
        assert!(r.is_err());
    }
}
