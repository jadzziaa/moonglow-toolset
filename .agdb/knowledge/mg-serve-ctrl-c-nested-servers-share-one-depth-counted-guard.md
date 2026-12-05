---
type: Decision
title: "mg serve Ctrl+C: nested servers share one depth-counted guard"
description: "Why serve::SERVING counts running servers and why INTERRUPTED is never cleared, so Ctrl+C under mg watch --serve --test stops the outer server too."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T08:35:59Z }
verified:
  - { by: agdb/0.2.0, at: 2026-12-05T10:26:38Z }
  - { by: agdb/0.2.0, at: 2026-12-05T10:26:46Z }
touches: [apps/mg/src/serve.rs]
asks:
  - Why is SERVING a counter and not a bool in apps/mg/src/serve.rs?
  - Why does Ctrl+C under mg watch --serve --test stop the outer server too?
  - When is INTERRUPTED cleared in mg serve?
  - What happens to a Ctrl+C pressed while mg serve restarts the server?
fingerprint: v2-db3e409c612da349
created: 2026-12-05
author: augustaugur
---
mg watch --serve --test runs the tests' server (test::run_on calls serve::serve) inside the served server's event callback, so two Serving guards are alive at once. With a bool guard, the inner one's drop set it to false while the outer server still ran: the next Ctrl+C went to process::exit(130) and left the outer nwserver (own process group, die_with_parent false) running. Review 5.16, CL1.

Rules now: SERVING is a depth (AtomicUsize). INTERRUPTED is never cleared (it was cleared when a server started with none running, until Review 5.16's third wave: mg watch --serve --test runs its first tests before the served server starts, so a Ctrl+C in that first run was cleared by the served server's start and lost; mg watch --test without --serve lost one in every test run the same way). mg watch checks serve::interrupted() after each test run outside a server and ends ("stopped"). Each serve loop only reads it (never swaps it), so a Ctrl+C the inner server took stops the outer one as well. after_stopping(flow) turns a Restart into End::Stopped when INTERRUPTED is set: a Ctrl+C while server.stop ran during a restart was otherwise forgotten (CL2). Between a restart's drop and the next start the depth can be 0 again; Ctrl+C there exits mg at once, which is fine because no server is running then.

The unit test ctrl_c_is_kept_for_the_outer_server_and_across_a_restart is one test on purpose: the statics are process-wide.
