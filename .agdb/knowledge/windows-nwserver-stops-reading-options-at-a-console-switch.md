---
type: Gotcha
title: Windows nwserver stops reading options at a console switch
description: "Why the Windows server ignored the private flag and passwords, and how to tell a running module from a failed load."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-19T21:35:56Z }
touches: ["crates/mg-serve/src/lib.rs:arguments", crates/mg-serve/src/window.rs, "apps/mg/src/serve.rs:window_event"]
asks:
  - Why did the Windows server list a game even with publicserver zero?
  - How does mg serve tell whether a Windows server loaded the right module?
  - Where does nwserver.exe write its logs?
  - Why can the first script marker arrive before the ready event?
fingerprint: v3-59f3d2e7e12ec3a9.7a962261278803ba.4e3a60ddd4c0989c.2aec70b83c9a75ea/834b16375b93f594/425d5349a0cb075b
created: 2026-12-19
author: august
---
On 19 December 2026, tested the Windows dedicated server under Wine 11.23 in a disposable user folder with only loopback networking. Always use `mg_serve::Server::start` with its private defaults and isolate the network for these checks. With the old `-interactive` before `-publicserver 0` the Internet listing box was checked and the password flag had no effect. `-quiet` had the same effect. Both switches worked at the end. Omitting them let all the option and value pairs take effect, including an extra player limit. Even a prior public setting in the scratch profile stayed overridden by the private flag. Windows has its own server window. Keep the two switches for the Linux console and quiet modes.

The Windows server writes in `logs`, Linux in `logs.0`. A game can already be writing in the Windows folder. Start each reader with the same snapshot from before launch. Deleting the player's log or treating a later append as a whole new log can corrupt a check.

A failed load still wrote `Loading Module` and answered the session query `BNES`. Ask for server information with `BNXI` after this start's loading line. Check the port and the length-prefixed file stem in `BNXR`. The failed load said `No Module`. Confirm the engine error with that reply while the server runs. For an early `--until` marker, leave time for the reply before closing the server. Keep the Linux console checks at every drain.

These tests established the settings and replies on loopback. They did not send a public registration or test native Windows Ctrl+C.
