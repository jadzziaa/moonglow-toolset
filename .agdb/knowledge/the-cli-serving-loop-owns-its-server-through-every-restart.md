---
type: Gotcha
title: The CLI serving loop owns its server through every restart
description: "Why mg serve, mg watch --serve and mg test use the Linux parent-death signal as well as graceful console shutdown."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T07:03:19Z }
touches: ["apps/mg/src/serve.rs:serve", "crates/mg-serve/src/lib.rs:die_with_parent", "apps/mg/tests/serve.rs:a_restarted_server_dies_with_mg"]
asks:
  - Why can a private server outlive a killed mg serve?
  - Which CLI callers can use die_with_parent safely?
  - Does the parent-death signal interfere with a server restart?
fingerprint: v3-70d670e22c11a6c0.dee55c566d12d242.3ec15b086fd1326e.0f41b428992ffd5b
created: 2026-12-22
author: August
---
A caught interrupt stops the private server through its console. When the CLI is killed outright, no handler or Drop runs. The child has its own process group and can survive. The scratch server in a_restarted_server_dies_with_mg took exit on /restart but the restarted child survived an abrupt end of the CLI before the fix.

On Linux the parent-death signal follows the thread that starts the server. The CLI serving loop starts and stops each server synchronously on that same thread. mg serve, mg watch --serve and mg test all use that loop. Enable die_with_parent there and preserve normal exit handling. A caller that hands the server off from a short-lived starter thread cannot use this setting.
