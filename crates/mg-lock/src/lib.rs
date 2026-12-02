//! The machine's locks (`docs/locks.md`): what keeps the machine quiet
//! for a timing run ([`quiet`]), the off-screen display's turns
//! ([`display`]), the GPU slots tests open devices in ([`slots`]), and the
//! places a process's tests take turns at ([`places`]), in their order
//! ([`order`]: the quiet lock, then the display, then a GPU slot).
//!
//! `flock(2)` advisory locks on files, std alone: the same files
//! `tools/locks.sh` takes, so scripts, tests and other programs take turns.
//! mg-testkit-gpu and mg-testkit re-export these modules
//! (`mg_testkit::quiet`, `mg_testkit::display`...), so a process has one set
//! of them whichever path it reaches them by; a client of the crates takes
//! them all from one release.

pub mod common;
pub mod display;
pub mod file;
pub mod order;
pub mod places;
pub mod quiet;
pub mod slots;
