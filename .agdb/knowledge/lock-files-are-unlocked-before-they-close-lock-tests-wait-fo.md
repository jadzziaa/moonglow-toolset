---
type: Gotcha
title: Lock files are unlocked before they close; lock tests wait for real
description: "Why every mg-lock hold is a type that unlocks on drop, and why lock tests run their child holders with a real wait and a release file"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T07:24:52Z }
touches: [crates/mg-lock/src/file.rs, crates/mg-lock/src/quiet.rs, crates/mg-testkit/src/quiet_tests.rs]
asks:
  - Why did a quiet lock test say the machine is still busy after its shares were dropped?
  - Why does share_in return a FileLock and not a File?
  - "Why did the docs shell example test say never: the example shares the lock?"
  - How should a test start a child that holds a lock?
fingerprint: v2-864bfc529b973e44
created: 2026-12-04
author: augustaugur
---
flock locks belong to the open file description, not the descriptor. A child forked on another thread (every test binary spawns children) holds a copy of every descriptor until its exec, so a lock file that is only closed stays locked for that window; on CI's macOS runner a quiet hold right after dropped shares was refused. Every hold type unlocks in Drop before closing: Quiet, slots::Slot, file::FileLock; quiet::share_in and display::take_in return FileLock since 2026-12-04 (they gave a plain File). Do not hand out a bare locked File. Regression test: a_share_is_given_back_while_a_child_holds_a_copy (a copy passed as a child's stdin). Second gotcha: a test that polls a lock while a child example takes it must not run the child with MOONGLOW_LOCK_WAIT=0: the poll passes the gate (share_in takes it shared, hold_in exclusive) and a child that meets it refuses at once. quiet_tests runs held examples with a 60 s wait and a release file (run_example_held, Release, which releases on drop so a failed test leaves no child), not a fixed sleep, and until() allows a minute. Third: a test that asserts a waiter said its line again (said.len() >= 2) must not end the holder after a fixed sleep; send the say lines over a channel and end the holder after slots::tests::said_twice (recv_timeout 60 s). Upper bounds on 'refused at once' are 10-60 s, far from the wait they rule out.
