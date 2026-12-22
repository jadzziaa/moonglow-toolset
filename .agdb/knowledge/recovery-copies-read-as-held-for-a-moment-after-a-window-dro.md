---
type: Gotcha
title: Release the recovery lock before closing its file
description: "Why modules::unsaved_work_survives_a_crash once found 0 recoveries: a child process another thread was starting had a copy of the lock's open file; fixed in the product by unlocking before closing, as mg-update's staging lock."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T08:20:35Z }
touches: ["crates/mg-ui/src/recovery.rs:try_hold", "crates/mg-ui/src/recovery.rs:a_copy_let_go_of_is_offered_while_a_program_has_its_lock_file", "crates/mg-ui/tests/app/modules.rs:unsaved_work_survives_a_crash"]
asks:
  - Why did unsaved_work_survives_a_crash find no recovery copy?
  - Is the recovery flake real data loss?
  - How should a UI test look for a recovery copy a dropped window left?
  - "Why does recovery::find skip a copy right after its window is gone?"
fingerprint: v3-a309458f53999b18.d36bfb69cb3b6368.1837972fba3ff353.c415aa75487b7466
created: 2026-11-25
author: augustaugur
---
## Cause
A recovery copy's lock (`<name>-<id>.lock`, flock via `File::try_lock`, `recovery::hold`) belongs to the open file description. A program another thread starts (fork/clone, then exec) has a copy of every open file until it runs its program. If the window's `Lock` is only closed in that moment, the child's copy keeps the lock held, and `recovery::find` skips the copy as another window's. Same for `held()`'s own probe lock, which another look then saw as held. Seen once in a full test run (2026-11-25, 0 recoveries where 1 was expected); the running app starts programs too (the compiler, the external editor, `mg serve`).

## Not data loss
The copy stays on disk and is offered once the child execs.

## Fix
Both `hold` and `held` use `try_hold`. When the resulting `Lock` drops, it calls `unlock()` before closing the file. This releases the lock across copies of the same open file description. See [[update-staging-lock-held-on-by-programs-starting-on-other-th]].

## Tests
`a_copy_let_go_of_is_offered_while_a_program_has_its_lock_file` keeps a `try_clone` of the open file alive after the window drops. Without the explicit unlock, no copy is offered. A separate launch loop once counted 359 refusals in 2,000 probes. The duplicate handle reproduces the overlap deterministically without launching programs.

## Ruled out
- A child started on the test's own thread: `Command::spawn` returns only after exec, so it can't reproduce it.
- Shared scratch folders: `ui-recovery` is the test's alone.
- A stand-in lock on a new open of the lock file: it is a separate holder, not the child's copy, so unlocking can't free it.
