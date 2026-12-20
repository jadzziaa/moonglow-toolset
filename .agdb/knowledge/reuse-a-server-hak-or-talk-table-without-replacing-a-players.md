---
type: Gotcha
title: "Reuse a server hak or talk table without replacing a player's file"
description: "How mg serve --real-user-dir places files, what a second run may reuse, and how to test NWSync copies on a machine that can make links."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T20:29:44Z }
touches: ["crates/mg-module/src/server_dir.rs:place_with", "crates/mg-module/src/links.rs:symlink_file", "crates/mg-module/src/attach.rs:same_bytes", "apps/mg/src/serve.rs:a_second_run_accepts_the_same_hak_and_talk_table_as_files"]
asks:
  - Why does mg serve --real-user-dir refuse to replace an earlier copy?
  - "How do we test the server's copy fallback when Windows allows symbolic links?"
  - "Why does the test of an archive's NWSync cache pass the project folder too?"
fingerprint: v3-9340a4b5c8320b31.b1b17d572041fb98.4e0064877469e85e.dd60982c171c43c7.e78fb663e85fc6ba
created: 2026-12-19
author: august
---
The server can link a file into its own directory with a hard link. In the player's folder such a link would be indistinguishable from a regular file on the next run. Try a symbolic link first, including on Windows. If permission is denied, copy once. If a subsequent run needs the same regular file, compare all bytes in bounded blocks and leave it and its timestamp alone. If any byte differs, stop before replacing the file. The earlier decision still applies upstream of placement. A local file newer than the manifest wins and a link into the cache is excluded from that comparison.

Exercise both paths. The module test forces permission denied and changes the last byte past 128 KiB. The command test gives an archive its project folder, as watch does, then makes the two talk tables and hak into regular files older than the manifest. A cache path in the team's TOML is ignored. Specify it in the project's private user.toml so the test uses the scratch cache and its origins file. Without the origins a hak on disk can be skipped even when the manifest changes.
