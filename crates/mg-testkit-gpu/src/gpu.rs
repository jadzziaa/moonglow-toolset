//! A few GPU devices at a time in a test binary.
//!
//! libtest runs a binary's tests on many threads; tests that each open a
//! wgpu device (the area viewer, the renderer, previews) would otherwise
//! have a dozen or more Vulkan devices open at once, a load that once
//! brought a developer's machine down (a kernel panic during the test
//! suite, cause unlogged). A test calls [`hold`] before it opens a device
//! and keeps its place until it ends; past [`places`] at once, the other
//! GPU tests wait their turn. Tests that do not use the GPU run in
//! parallel as before.
//!
//! One device at a time made the UI tests one long queue (each opens and
//! draws in about a fifth of a second: 42 s of the UI tests' 42), so a few
//! share the GPU now: `MG_TEST_GPUS` sets how many (1 for one at a time).
//!
//! Test binaries run at once (several worktrees, several suites) would add
//! those counts up, so each test also takes a slot of the machine, a lock on
//! one of `MG_TEST_GPUS` files ([`crate::slots`]): at most that many devices
//! are open machine-wide by tests. [`alone`] is alone in its process only
//! (it is about process-wide render state): it takes one slot.

use std::cell::RefCell;
use std::sync::OnceLock;

use crate::places::{Places, Taken};
use crate::slots::{self, Slot};

static GPU: Places = Places::new();

/// How many tests may hold the GPU at once: `MG_TEST_GPUS`, else 4
/// ([`slots::count`]); 1 under an ancestor's GPU slot (`gpu` in
/// `MOONGLOW_LOCKS_HELD`, [`Hold::tell`]): it shares its parent's slot;
/// it opens one more device (and a grandchild it tells in turn, one
/// more again).
pub fn places() -> usize {
    static PLACES: OnceLock<usize> = OnceLock::new();
    *PLACES.get_or_init(|| if slots::held_by_ancestor() { 1 } else { slots::count() })
}

/// The calling test's hold on the GPU ([`hold`]). Dropping it gives
/// nothing back (the place is the test's to its end, or to [`release`]);
/// it stays on the thread that took it.
#[derive(Debug)]
pub struct Hold {
    _thread: std::marker::PhantomData<*const ()>,
}

impl Hold {
    /// Tells `command` that its GPU slot is held: `gpu`, and the quiet
    /// lock this process shares, added to its `MOONGLOW_LOCKS_HELD` (the
    /// command's own where it sets one, else what this process was told),
    /// each once. Nothing is set process-wide: a child another thread
    /// starts meanwhile is told nothing of it. The child then takes no
    /// slot of the machine and one place ([`places`] is 1): it shares
    /// this test's slot; it opens one more device. A told child that
    /// tells a grandchild adds another device again.
    ///
    /// Only for a child the holder waits on: the slot is this test's, and
    /// the hold (this guard, and the test that took it) must outlive the
    /// child, or the child runs on with a slot nobody holds. So not for a
    /// `spawn()` that outlives the guard or the test (a server left
    /// running), and not after [`release`]: a hold given back tells a
    /// child of a slot nobody holds.
    ///
    /// Inside a told child, with one place, a thread that holds it while
    /// a worker it waits on calls [`hold`] too waits for ever (the places'
    /// wait has no bound). There is no `Hold::run`: start and wait for the
    /// command yourself.
    pub fn tell<'c>(
        &self,
        command: &'c mut std::process::Command,
    ) -> &'c mut std::process::Command {
        let own = command
            .get_envs()
            .find(|(k, _)| *k == "MOONGLOW_LOCKS_HELD")
            .and_then(|(_, v)| v.map(|v| v.to_string_lossy().into_owned()));
        let mut held: Vec<String> = match own {
            Some(list) => {
                list.split(',').map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
            }
            None => Vec::new(),
        };
        for lock in crate::quiet::held_list().into_iter().chain(["gpu".to_string()]) {
            if !held.contains(&lock) {
                held.push(lock);
            }
        }
        command.env("MOONGLOW_LOCKS_HELD", held.join(","))
    }
}

thread_local! {
    /// This thread's places, while its test holds them; given back when
    /// the test's thread ends (libtest runs each test on its own thread),
    /// also when it fails.
    static HELD: RefCell<Option<Held>> = const { RefCell::new(None) };
}

/// A test's places and its machine slot, given back together (the slot
/// first: it is the one another process waits for).
struct Held {
    _slot: Option<Slot>,
    taken: Taken,
}

/// Whether the calling thread's test holds a place on the GPU now. The
/// display lock (`mg_testkit::display`) is never taken while it does: the
/// order of the machine's locks is the display, then the GPU.
pub fn holding() -> bool {
    HELD.with(|held| held.borrow().is_some())
}

/// Takes a place on the GPU for the rest of the calling test, waiting while
/// [`places`] others have one. Calling it again in the same test does
/// nothing.
pub fn hold() -> Hold {
    take(1);
    Hold { _thread: std::marker::PhantomData }
}

/// [`hold`], then the device `open` makes (`mg_render::Gpu::headless`,
/// say); `None`, and the test said to be skipped, where there is no
/// GPU adapter to make one on.
pub fn open<T>(open: impl FnOnce() -> Option<T>) -> Option<T> {
    let _ = hold();
    let device = open();
    if device.is_none() {
        eprintln!("skipped: no GPU adapter");
    }
    device
}

/// Takes the GPU alone for the rest of the calling test, waiting for every
/// other GPU test to end: for a test that changes what every render does
/// (`mg_render::guard::fail_on`). Called after [`hold`], it waits for the
/// others too.
pub fn alone() {
    take(places());
}

fn take(wanted: usize) {
    HELD.with(|held| {
        let mut held = held.borrow_mut();
        if held.as_ref().is_some_and(|h| h.taken.count >= wanted) {
            return;
        }
        // (What it held is given back while it waits for more, so that two
        // tests waiting to be alone do not wait for each other.)
        *held = None;
        mg_lock::order::note_gpu(false);
        // (The quiet lock first, shared for the rest of the process: the
        // order is the quiet lock, the display, a GPU slot.)
        crate::quiet::share();
        let taken = GPU.take(wanted, places());
        // (After the places: a test of this process never waits for a slot
        // of the machine while others of it wait for its place.)
        *held = Some(Held { _slot: slots::take(places()), taken });
        // (The display is never taken after this: mg_lock::display.)
        mg_lock::order::note_gpu(true);
    });
}

/// Gives the places back before the test ends (for a test whose GPU part
/// is over); [`hold`] takes one again.
pub fn release() {
    HELD.with(|held| held.borrow_mut().take());
    mg_lock::order::note_gpu(false);
}

#[cfg(test)]
mod tests {
    /// The GPU hold itself marks the thread, so the display is refused
    /// after it with the rule named; given back, the mark goes.
    #[test]
    fn hold_marks_the_thread_so_the_display_is_refused_after_it() {
        assert!(!mg_lock::order::gpu_held());
        super::hold();
        assert!(super::holding() && mg_lock::order::gpu_held());
        let why = std::panic::catch_unwind(mg_lock::display::try_hold).unwrap_err();
        let why = (why.downcast_ref::<String>().cloned())
            .or_else(|| why.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default();
        assert!(why.contains("the display is taken before the GPU"), "{why}");
        super::release();
        assert!(!mg_lock::order::gpu_held());
    }

    const PLACES_CHILD: &str = "MG_GPU_TEST_PLACES_CHILD";

    /// The child's side of [`one_place_under_an_ancestors_slot`].
    #[test]
    fn the_child_counts_places() {
        if std::env::var_os(PLACES_CHILD).is_some() {
            println!("PLACES {}", super::places());
        }
    }

    /// A process told `quiet,gpu` has one place; without `gpu`, the
    /// count `MG_TEST_GPUS` gives.
    #[test]
    fn one_place_under_an_ancestors_slot() {
        let places = |held: &str| {
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "gpu::tests::the_child_counts_places", "--nocapture"])
                .env(PLACES_CHILD, "1")
                .env("MOONGLOW_LOCKS_HELD", held)
                .env("MG_TEST_GPUS", "3")
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&out.stdout).into_owned();
            text.lines().find_map(|l| l.strip_prefix("PLACES ").map(String::from)).unwrap_or(text)
        };
        assert_eq!(places("quiet,gpu"), "1");
        assert_eq!(places("quiet"), "3");
    }

    /// What the child the command starts is told is held.
    #[cfg(unix)]
    fn told(command: &mut std::process::Command) -> String {
        let out = command.output().unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A child started under one thread's hold is told `gpu` (with the
    /// quiet lock, and what the command already said, each once); one the
    /// other thread starts at the same time, with no hold, is not.
    #[cfg(unix)]
    #[test]
    fn a_hold_tells_its_own_child_alone() {
        let echo = || {
            let mut c = std::process::Command::new("sh");
            c.args(["-c", "echo \"$MOONGLOW_LOCKS_HELD\""]);
            c
        };
        let both = std::sync::Barrier::new(2);
        let (held, bare) = std::thread::scope(|s| {
            let held = s.spawn(|| {
                let hold = super::hold();
                let mut c = echo();
                c.env("MOONGLOW_LOCKS_HELD", "theirs,gpu");
                hold.tell(&mut c);
                both.wait();
                let told = told(&mut c);
                both.wait();
                super::release();
                told
            });
            let bare = s.spawn(|| {
                both.wait();
                let told = told(&mut echo());
                both.wait();
                told
            });
            (held.join().unwrap(), bare.join().unwrap())
        });
        let list: Vec<&str> = held.split(',').collect();
        assert_eq!(list.iter().filter(|l| **l == "gpu").count(), 1, "{held}");
        assert!(list.contains(&"theirs") && list.contains(&"quiet"), "{held}");
        assert!(!bare.split(',').any(|l| l == "gpu"), "{bare}");
        let outer = std::env::var("MOONGLOW_LOCKS_HELD").unwrap_or_default();
        assert!(!outer.split(',').any(|l| l == "gpu"), "nothing set process-wide: {outer}");
    }
}
