---
type: Decision
title: "Workspace::run rollback: the module's bytes go back, not the keys into edited"
description: "Why a failed command in mg-edit restores the module's own data for each resource it replaced (Workspace::replaced) instead of keeping those keys in edited, and the trap with a document edited before the command."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T08:47:58Z }
touches: ["crates/mg-edit/src/lib.rs:Workspace::run", "crates/mg-edit/src/lib.rs:Workspace::replace", "crates/mg-edit/src/lib.rs:Workspace::write_back"]
asks:
  - what does a failed command leave in the module
  - "why does Workspace::run keep the data of the resources it replaced"
  - why is edited reset after a failed command
  - how does the rollback keep unflushed edits of a replaced document
fingerprint: v2-4530921167217749
created: 2026-12-05
author: augustaugur
---
- Two edits write a document into the module part way through a command: a root field removed that is not the last (`removed_in_place` calls `write_back`) and `SetResource` (it calls `write_back`, then sets the data). The inverses bring the document back, but not the module's bytes; the 5.1 fix (ccfb8cfe) reset `edited` after the rollback, so a later save wrote the half-applied command (review 5.16 AR1).
- Choice: while `run` runs, `Workspace::replace` keeps the module's `Arc` each resource held before its first replacement (`replaced`). On failure, after the inverses, each goes back (the very `Arc`, so `ptr_eq` with the saved copy and lossless bytes hold), and the cached document of a key that was not in `edited` before is dropped (read again from those bytes). `edited` is still reset to the saved set: `failed_command_rollback_preserves_rewrites_edited_and_saved_copies` pins `unflushed() == 1`.
- Rejected: keeping the replaced keys in `edited`. The save would then write Moonglow's layout of a document the user did not change, and `differs_from_saved` / `is_modified` would disagree.
- Trap: a key edited (unflushed) before the command and then replaced by `SetResource` has its edits only in the bytes the inverse `SetResource` put back (`docs` was emptied for it). Read the document (`doc_mut`) before restoring the module's old bytes, or the edits are lost (`failed_commands_change_nothing` covers it).
- Not fixed: a resource removed by a failed command comes back at the end of the module's order (`Module::set` of a removed key appends); the inverse did that before too.
