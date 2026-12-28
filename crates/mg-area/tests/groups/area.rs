//! Integration tests for `mg-area`: creature looks from values, visual effects,
//! live animated scenes, and incremental scene updates.
//!
//! Grouped into one binary so the tests link once and share a single headless
//! GPU device and its built-in shader pipelines.

use std::sync::OnceLock;

use mg_render::Gpu;

#[path = "../creature_values.rs"]
mod creature_values;
#[path = "../effects.rs"]
mod effects;
#[path = "../grass_controls.rs"]
mod grass_controls;
#[path = "../live.rs"]
mod live;
#[path = "../scene_updates.rs"]
mod scene_updates;

/// A fresh GPU handle sharing one headless device and its cached built-in
/// pipelines across the group's tests.
pub(crate) fn gpu() -> Option<Gpu> {
    mg_testkit::gpu::hold();
    static BASE: OnceLock<Option<Gpu>> = OnceLock::new();
    let base = BASE.get_or_init(|| {
        let g = Gpu::headless();
        if g.is_none() {
            eprintln!("skipped: no GPU");
        }
        g
    });
    base.as_ref().map(Gpu::fresh)
}

/// This crate's tests are not found by Cargo (`autotests = false`): a file
/// in no group would not be compiled.
#[test]
fn every_test_file_is_in_a_group() {
    let left_out = mg_testkit::ungrouped_tests(env!("CARGO_MANIFEST_DIR"));
    assert!(left_out.is_empty(), "in no group of tests/groups/: {left_out:?}");
}
