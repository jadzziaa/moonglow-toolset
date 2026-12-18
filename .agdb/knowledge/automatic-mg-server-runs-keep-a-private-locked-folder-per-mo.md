---
type: Decision
title: Automatic mg server runs keep a private locked folder per module
description: "Where serve, test and watch retain server state, how they share locks and why a failed allocation must stop before use."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-18T07:19:11Z }
touches: ["apps/mg/src/serve.rs:run_dir", "apps/mg/src/test.rs:run_on", "apps/mg/src/main.rs:cmd_watch", "crates/mg-module/src/server_dir.rs:unlink_development"]
asks:
  - Why does mg watch report that it cannot lock a run folder?
  - Where do mg serve and mg test keep logs when --dir is absent?
  - When can two watch or serve runs use the same module?
  - Why does a run folder need a stable name across Rust releases?
fingerprint: v3-8589df99e9a5f8e5.9c7130012473c67f.2f2451b17d6d9d5e.12644e8ed7850b3b.fd902844787e4a6b
created: 2026-12-18
author: August
---
August approved D192 on 2026-12-18. Server vaults, databases and logs survive a run, so use mg_module::build::data_dir() with runs/serve and runs/test. The shared temporary tree is left alone. For a stable canonical module name, hold the Scratch file for the whole run, including restarts. Only WouldBlock selects another slot (-2 through -99). Missing data directory, failed creation or locking, and exhausted slots all stop allocation. An explicit --dir bypasses this allocator.

Watch holds the serve lock before removing a prior development link and writing any output. Keep unlink_development before create_dir_all to avoid following a link to the player's files. Nested tests hold a separate test lock through run_on. The outer caller passes the selected directory to serve so it must retain the guard. CLI tests set MOONGLOW_DATA_DIR on the child process.

Resolve the existing module path before making a persistent folder. A missing module must not create a new vault. Use mg_core::fnv::Fnv1a over the canonical path's encoded bytes with all 16 hex digits. DefaultHasher can change between Rust releases and silently hide the previous run's vault. The fixed-name test guards the spelling for a.mod. Private permissions and the held file lock protect the directory independently of its name.
