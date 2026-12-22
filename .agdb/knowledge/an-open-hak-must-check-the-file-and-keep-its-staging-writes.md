---
type: Gotcha
title: An open hak must check the file and keep its staging writes separate
description: "Why replacing another writer's hak can lose data even if a final file check refuses the editor save, and how to preserve Save As."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T06:15:36Z }
touches: ["crates/mg-module/src/hak_edit.rs:Saving::write", "crates/mg-module/src/hak_edit.rs:Opened", "crates/mg-module/src/lib.rs:replace"]
asks:
  - "How can a plugin's new resource disappear even when the hak editor save fails?"
  - Why are time and length insufficient for an open hak?
  - Can Save As recover an open hak after it was replaced or deleted?
fingerprint: v3-74de73a31e2b8ed8.792b26ffddcf50cc.13a565b05644e2a8.218419f5cdd7c7fc
created: 2026-12-22
author: August
---
The hak editor holds an open ERF and offsets. An atomic replacement can keep the old length and modification time, while the open file still supplies the previous resources. An ordinary save used to replace the new file with the old list. Compare the destination's file identity with the original, including paths through links, and check the held file's modification time and length before streaming and after flushing. Save As to a different file can read the old handle after rename or unlink. An in-place edit can invalidate those offsets even for a copy.

The two a_stale_hak_save tests reproduce the losses. The final check alone still lost a plugin entry in a nested write_into. Both saves opened the same .moonglow-tmp. The inner save renamed it, then the outer writer flushed into the now live file. Create an exclusive staging file and use a separate name on collision. These checks do not lock out other programs between the last check and rename or detect an in-place rewrite that restores both size and modification time.
