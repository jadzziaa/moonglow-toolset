---
type: Decision
title: "2DA bookmarks follow rows by RowId in table_edit::Editing; session-only store; Ctrl+F2 in three editors"
description: "How the 2DA editor's row bookmarks keep to their rows through delete, add, Undo and Redo, where they are kept, and why the keys are what they are."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T16:17:02Z }
touches: ["crates/mg-module/src/table_edit.rs:RowId", "crates/mg-ui/src/table_view.rs:take_bookmarks", "crates/mg-ui/src/outliner.rs:table_bookmarks", crates/mg-ui/src/keys.rs]
asks:
  - How do 2DA bookmarks survive a row deleted or Undo?
  - "Where are a table's bookmarks stored, and are they saved?"
  - Why is next bookmark Ctrl+F2 and not F2?
  - Why did a refused paste leave rows behind in a 2DA?
fingerprint: v2-83c32f8d488f6236
created: 2026-12-02
author: augustaugur
---
## Decided
- Row identity lives in mg_module::table_edit::Editing: ids: Vec<RowId>, one per row, made by new_ids for rows added (add_rows, add_row_of, paste_into, take). Change::Rows keeps the ids it added and Change::Dropped the id it removed, so back/again put the SAME ids back. TableDoc keeps bookmarks as BTreeSet<RowId> and maps them to rows with rows_of; a cache (marked, marks_revision) holds the row numbers.
- A read-again (the file changed outside) carries bookmarks over by row number, not id: the Editing is new.
- Session only, never Settings: Moonglow::table_bookmarks, a HashMap<String, Vec<usize>> of row numbers, keyed 'table:{module path}|{name}' (or 'table:{widths_key}' for a hak's or file's), and 'view:{key}|{layer}' for the resource browser's read-only grid. take_bookmarks on open, keep_bookmarks after each frame's grid, keep_all_bookmarks before a table is dropped (module close, side_doc forget_side).
- Keys (owner's rulings): F5 toggles (TableBookmark), Ctrl+F2 / Ctrl+Shift+F2 next/previous, and the script and conversation editors got their own Next/Previous commands on the same keys (Conversation ones in the Conversation group, as DialogBookmark is). Plain F2 is Complete/type-into-cell, so it was never a candidate; all seven new commands are in GIVES_WAY. Read-only views take the keys but have no Outliner list. The band stays on the current row (selected.0), not the range's first.
- The Outliner draws a Bookmarks group over the table's columns (table_marks_at is the keys' place among them; Up from column 0 enters, Down past the last goes to column 0).

## Watch out
- paste_into used to leave rows it had added when put() refused a line break; it now truncates them (and their ids). A test covers it.
- The gutter widens (look::number_width) at 10,000+ rows so the mark fits before 5 digits.
