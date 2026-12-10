---
type: Gotcha
title: A worktree nested in target/ can leave cargo running a stale test binary
description: "Why cargo test reports Fresh, runs a stale binary or fails on unresolved imports after another worktree built into the same target directory, and the fixes."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-08T22:34:25Z }
touches: [crates/mg-ui/tests/app/main.rs]
asks:
  - why does cargo test run 0 tests after I added a test file
  - why is mg-ui Fresh after I touched its sources
  - why did clippy miss a warning in my new test
  - why does a test write its output under a removed worktree
fingerprint: v2-5fd6899785f9a8d4
created: 2026-11-26
author: augustaugur
---
On 26 Nov 2026 another agent's worktree at target/r9-wt built into this checkout's target/ (the build-dir layout target/debug/build/<crate>/<hash>/out hashes workspace-relative paths, so both trees' units share hashes and fingerprints). cargo then said mg-ui was Fresh even after touch, ran app-<hash> built from the other tree (no new test module: 'running 0 tests'), and clippy --all-targets passed while the real tree had a type_complexity warning. Fix: give your runs their own CARGO_TARGET_DIR (e.g. target/sb-target; sccache made the rebuild about a minute) and re-run tests and clippy there before trusting a green result. Check: the Running line's binary should list your new file in its .d file.

Again on 8 Dec 2026: a base-commit worktree (target/base-wt, since removed) had built into a branch's target/cargo-main. mg-ui then failed with unresolved imports of mg_uikit::menu_groups, and mg-testkit still held the other tree's CARGO_MANIFEST_DIR, so test output went under target/base-wt. Touching every source rebuilt them: git ls-files -z crates apps vendor | xargs -0 touch --no-create.
