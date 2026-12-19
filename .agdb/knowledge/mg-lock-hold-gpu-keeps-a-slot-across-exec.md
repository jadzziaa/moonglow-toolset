---
type: Decision
title: mg lock hold gpu keeps a slot across exec
description: "Why Q3 permits the command now, how holds nest, and why the lock file must survive the Unix exec."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T09:38:07Z }
touches: ["apps/mg/src/lock.rs:run", "crates/mg-lock/src/order.rs:check", "crates/mg-lock/src/slots.rs:Slot"]
asks:
  - Why does a nested GPU command hang with MG_TEST_GPUS=1?
  - How do I hold a machine GPU slot for a command?
  - Was GPU slot inheritance vetoed by Q3?
fingerprint: v3-74440d49f1d8c5db.0846550587befcde.2ae66a6fd1d16ae9.84b5576faa50f29f
created: 2026-12-19
author: August
---
The original Q3 deferral in December 2026 explicitly covered that release. August authorized local deferred work on December 18. The command reserves one slot after sharing quiet. Only hold is meaningful. An existing gpu marker is exclusive and covers the nested command, just as a test's Hold::tell does. No gpu-alone marker is required.

Use slots::take_in so directory errors fail the command. The ordinary test helper can proceed without a machine slot on I/O errors. Keep the guard in Kept and clear close-on-exec for both its descriptor and quiet's on Unix. The marker alone cannot hold a file open. On Windows mg waits with both guards. Run siblings serially within one reservation. The CLI tests re-enter their binary with a private XDG_STATE_HOME, check contention without the marker, and exercise failed exec and reuse.
