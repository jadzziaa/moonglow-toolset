---
type: Gotcha
title: "Lock holder lines: /proc/locks shows the flock utility's PID, so check who has the file open (review 5.16 LK7)"
description: "Why mg-lock and tools/locks.sh decide a holder line is live by the line's PID having the lock file open, not by /proc/locks."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T15:09:55Z }
touches: ["crates/mg-lock/src/common.rs:holder", "crates/mg-lock/src/slots.rs:has_file_open", tools/locks.sh]
asks:
  - why does the lock wait message name a process that is gone
  - how does mg-lock tell a stale holder line
  - why not use /proc/locks for the lock holder
fingerprint: v2-c557c83fc37b445e
created: 2026-12-05
author: augustaugur
---
A holder line (PID and command written beside the lock) goes stale when its holder dies; showing it named a process that no longer holds anything.

First attempt: trust the line only if its PID appears in `/proc/locks` for the file. That failed `display::the_script_and_the_module_share_one_lock`: when the shell takes the lock through the `flock` utility, `/proc/locks` shows flock's PID, not the shell's that wrote the line.

What works: the line is live if its PID has the lock file open (`slots::has_file_open`, `/proc/PID/fd`); the shell keeps the fd open for the hold. Otherwise the message names the PIDs `/proc/locks` gives (`lock_holders`), or "someone". `tools/locks.sh`'s `mg_lock_holder` does the same check.
