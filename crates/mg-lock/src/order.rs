//! The order of the machine's locks: the quiet lock, then the display,
//! then a GPU slot (`docs/locks.md`). Nobody upgrades a lock, and nobody
//! waits for an earlier lock while holding a later one: two runs doing so
//! could each wait for the other.

use std::cell::Cell;

thread_local! {
    /// Whether the calling thread's test holds a place on the GPU (set by
    /// mg-testkit-gpu's hold, which owns the places).
    static GPU: Cell<bool> = const { Cell::new(false) };
}

/// Says whether the calling thread holds a place on the GPU now: the GPU
/// hold calls it as it takes and gives back its places.
pub fn note_gpu(held: bool) {
    GPU.with(|g| g.set(held));
}

/// Whether the calling thread holds a place on the GPU ([`note_gpu`]): the
/// display is never taken while it does.
pub fn gpu_held() -> bool {
    GPU.with(Cell::get)
}
