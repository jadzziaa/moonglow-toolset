---
type: Decision
title: "mg test's early exit is opt-in per test (format 3), not a flag"
description: "Why mg test ends early only for tests that call TestFinished(), and how many calls a test needs."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T16:54:09Z }
touches: [crates/mg-module/src/testing.rs, crates/mg-module/src/mg_test.nss]
asks:
  - Why does mg test still wait for --settle on some modules?
  - How many times must a test call TestFinished()?
  - "Why is there no flag for mg test's early exit?"
  - What fails when a pending part never calls TestFinished()?
fingerprint: v2-10197474cbdfd3de
created: 2026-12-05
author: augustaugur
---
NWScript cannot see the DelayCommand queue, so mg test cannot know by itself that a test has made its last assertion (TDoD ruling R1268 A). Format 3 of mg_test adds TestPending() and TestFinished(). A test is through when its main() has returned and finished > pending: one TestFinished() for main(), one more for each TestPending(). The run ends when every test that BEGIN counted is through, or has errored.

Watch out:
- A test that calls neither still waits for --settle, so no late assertion is lost. That is why there is no flag: the default is safe.
- An N-call rule (finished >= pending, at least one) was dropped. The natural shape (TestFinished() at the end of main() and one in the delayed part) would end the run before the part asserted.
- A pending part never finished fails at --settle (the case 'TestFinished()'). An assertion after the finish fails, since the run may already have stopped.
- A module with its own format-2 mg_test.nss keeps the full wait.
