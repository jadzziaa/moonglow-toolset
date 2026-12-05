---
type: Decision
title: NWSync server_key escapes bytes as _xx and migrates old cache names on first ask (review 5.16 FM3)
description: "How mg-nwsync names a server's cache file, why the old folding was replaced, and how old files are moved."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T15:09:55Z }
touches: ["crates/mg-nwsync/src/cache.rs:server_key", "crates/mg-nwsync/src/cache.rs:old_server_key", "crates/mg-nwsync/src/cache.rs:latest"]
asks:
  - why did two NWSync servers share one latest file
  - how is the nwsync cache file name made from the address
  - what happens to old nwsync cache files after the rename
fingerprint: v2-2350296ee499fecc
created: 2026-12-05
author: augustaugur
---
The old `server_key` folded `/`, `:` and `_` to one character, so distinct repositories could share one `latest/` file. The owner ruled (Q8 = a) to fix it and move old files.

New key: keep `[a-z0-9.-]`, write every other byte as `_xx` (so `_` itself is escaped and the map is injective), lowercase the host, escape a trailing `.` (`_2e`) and the first character of Windows device names (con, prn, aux, nul, comN, lptN) so the name is valid on every OS.

`old_server_key` is kept only to find old files: `latest()` renames the old file to the new name on first ask. Two addresses that collided under the old key: the first to ask takes the file, the other fetches again (documented, accepted).
