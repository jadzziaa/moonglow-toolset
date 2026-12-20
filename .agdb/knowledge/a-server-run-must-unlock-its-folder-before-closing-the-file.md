---
type: Gotcha
title: A server run must unlock its folder before closing the file
description: A starting child can keep a shared file description alive after the last Rust owner drops its lock file.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-20T09:25:47Z }
touches: ["apps/mg/src/serve.rs:run_dir_in"]
asks:
  - Why can mg serve use a third folder after the first run finished?
  - How can we reproduce an inherited run lock without relying on timing?
  - Why does Scratch call unlock when the file will close on drop?
fingerprint: v2-5d38de40e3bd311c
created: 2026-12-20
author: august
---
On Unix, a child started by another thread inherits a copy of the open file between fork and exec. Close-on-exec still leaves a window when the child holds the same file description. A close in the parent then leaves the lock in place. This made the concurrent runs test intermittently choose the third folder on macOS.

Scratch explicitly unlocks the file when the run ends, before the file closes. Keep a try_clone of the file alive while dropping the first run and taking its folder again. This reproduces the shared description on every Unix run. Keep the other run active and check a further request avoids both busy folders. A separate Linux check with a child held between fork and exit confirmed that close alone left the folder busy and unlock made it available.
