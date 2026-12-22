---
type: Decision
title: Mixed SET line endings survive edits and undo
description: "Why each changed line in a SET undo step needs its own separator, including when an edit moves later sections."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T05:46:00Z }
touches: ["crates/mg-set/src/edit.rs:SetFile", "crates/mg-set/src/edit.rs:Step", "crates/mg-ui/src/tileset_view.rs:undo_keeps_the_lines_a_step_changed"]
asks:
  - Why does resaving a tileset change unrelated line endings?
  - How do SET edits preserve mixed CRLF and LF during Undo and Redo?
  - Why keep a separator on the last line of a file without a trailing newline?
fingerprint: v3-4620aa6568cabb24.12ed30413eabe455.0b51d7c116f880c3.a4ab0c3d9116459e
created: 2026-12-22
author: August
---
An untouched SET with both LF and CRLF used to come back with every separator changed to CRLF. A final bare carriage return was lost too. Keeping separators at fixed line numbers preserved key edits, but adding a door before another section then changed the untouched section's endings. A text-only line diff also cannot restore a removed separator or distinguish equal lines ending differently.

Keep a CRLF flag alongside each line and the file's final-newline flag separately. The last line's flag supplies its separator if another line follows later. Structural edits compare the line and separator together. Step takes only the changed span and restores the file's ending policy when applied. An existing key retains its separator, so the key path can move just its old line into the same type of step. The editor regression adds a door before LF lines and an unterminated final key, then undoes and redoes both edits.
