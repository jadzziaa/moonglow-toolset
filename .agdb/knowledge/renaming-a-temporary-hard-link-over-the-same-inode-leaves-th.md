---
type: Gotcha
title: Renaming a temporary hard link over the same inode leaves the temporary name
description: Repeat NWSync exports and plugin Undo need success-path cleanup of hard links.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T09:18:39Z }
touches: ["apps/mg/src/nwsync_read.rs:put", "crates/mg-plugin/src/kept.rs:put_back"]
asks:
  - Why are .mg-part files left after a second export?
  - Can a successful rename leave both names?
  - Why does putting the same hak back twice leave .moonglow-tmp?
fingerprint: v3-fc60eb8464e27fd2.16238d707ffb196b.bd61e2e1d434fcdb
created: 2026-12-19
author: august
---
On Linux two different hard links canonicalize to different paths. If the exported hak is still linked to the cached file, making another temporary link and renaming it over the output succeeds without removing the temporary name. Clean up that name on success as well as on failure. Do the same when restoring the same file for a plugin. Keep the temporary name beside the destination so replacing an unrelated file or link remains atomic.

The small offline fixture reproduced the leak. The regression tests count folder entries after repeat writes. The larger storage check used a real flat export in generated storage with 154,017 keys. A separate fixture using synthetic data reached 16.6 GiB and exercised size-based repacking into nine haks. It refused eight. Neither is a database written by the client.
