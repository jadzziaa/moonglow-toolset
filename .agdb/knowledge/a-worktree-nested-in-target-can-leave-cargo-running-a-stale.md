---
type: Gotcha
title: A worktree nested in target/ can leave cargo running a stale test binary
description: "Why cargo test reports Fresh, runs a stale binary or fails on unresolved imports after another worktree built into the same target directory, and the fixes."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T13:17:03Z }
touches: [crates/mg-ui/tests/app/main.rs]
asks:
  - why does cargo test run 0 tests after I added a test file
  - why is mg-ui Fresh after I touched its sources
  - why did clippy miss a warning in my new test
  - why does a test write its output under a removed worktree
fingerprint: v3-ab7a3a00286a7466.c5d2a0090fbf1e82/e02aad93b2155652/67bd889c23ef4f5d
created: 2026-11-26
author: augustaugur
---
On 26 Nov 2026 another agent's worktree at target/r9-wt built into this checkout's target/ (the build-dir layout target/debug/build/<crate>/<hash>/out hashes workspace-relative paths, so both trees' units share hashes and fingerprints). cargo then said mg-ui was Fresh even after touch, ran app-<hash> built from the other tree (no new test module: 'running 0 tests'), and clippy --all-targets passed while the real tree had a type_complexity warning. Fix: give your runs their own CARGO_TARGET_DIR (e.g. target/sb-target; sccache made the rebuild about a minute) and re-run tests and clippy there before trusting a green result. Check: the Running line's binary should list your new file in its .d file.

Again on 8 Dec 2026: a base-commit worktree (target/base-wt, since removed) had built into a branch's target/cargo-main. mg-ui then failed with unresolved imports of mg_uikit::menu_groups, and mg-testkit still held the other tree's CARGO_MANIFEST_DIR, so test output went under target/base-wt. Touching every source rebuilt them: git ls-files -z crates apps vendor | xargs -0 touch --no-create.

On December 19 a scratch copy of mg-plugin shared the main target. Cargo 1.100.1 reused its integration test even after the main sources changed. Inspect the executable from the Running line, then the dep-* files in its sibling fingerprint directory. The binary dep-info still named the scratch sources. Touching the main crate alone can miss the file Cargo is checking. In this case touching the old scratch Rust sources as well as the real entry points made Cargo rebuild. Checked the new dep-info and test counts. Separate target directories avoid the collision. For isolated experiments sharing dependencies, different temporary package versions for each copied crate also gave distinct build paths. Check each executable and its libraries.
