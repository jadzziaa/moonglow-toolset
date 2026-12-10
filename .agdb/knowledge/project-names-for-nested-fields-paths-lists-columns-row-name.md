---
type: Decision
title: "Project names for nested fields: paths, lists, columns, row: names (issue 63, part 1, nested fields)"
description: "How [fields.<type>] names struct fields, lists, list columns, and rows of several fields; which columns cannot be hidden; how hidden pages leave the rail; and the gotchas met."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T16:09:06Z }
touches: ["crates/mg-module/src/project_file.rs:known_fields", "crates/mg-module/src/project_file.rs:kept_shown", crates/mg-ui/src/project_fields.rs, "crates/mg-ui/src/blueprint/mod.rs:Form::column", crates/mg-ui/tests/app/project_fields.rs]
asks:
  - "How do I let a project rename a list's column or a field inside a struct?"
  - Why does a hidden page disappear from the rail and where is it noted?
  - "Why can't a project hide ClassList/Class or VarTable/Name?"
  - Why did codemode edits to a file get lost?
fingerprint: v2-e1f8f108653a3b47
created: 2026-12-06
author: augustaugur
---
## Decided (owner's ruling NF-1: A, NF-2: A)
- Keys stay strings in `FieldRules`: a struct field and a list column are GFF paths with `/` (`MiscVisuals/MouseCursor`, `ClassList/Class`, no entry number); a list is its own label (titles its page or section, `hidden` hides it); a row that SHOWS two or more fields is `row:<Moonglow's name>` (Scale, Tint, Highlight color, Text bubble, Domains). Part 1's rows that keep a second field in step (HP+CurrentHP) keep their first field's key.
- `project_file::kept_shown` refuses `hidden` on identity/essential columns (ClassList/Class, SpecAbilityList/Spell, SkillList/Rank, VarTable/Name|Type|Value): a note in the reader, label/tooltip still apply.
- Pages: `project_fields::page_lists` maps a page to its lists; `shown_pages` drops a page whose lists are all hidden (one page always stays) and titles a one-list page by the list's name. Applied at the window (`blueprint::project_pages`) and the Properties panel; the hidden pages are added to the FIRST page's note (`FormShown::hidden_pages`). Page ids stay the static names; only titles change (`form_pages::list_titled`/`scroll_titled`).
- Form API: `field` (row), `column`, `column_kept`, `section_shown`/`list_heading`, all via `shown_as(kind)` so the note counts pages, sections, columns, fields. `known(label)` records a key the form has but does not draw here (row:Scale on a creature blueprint, row:Tint with no tintable material) so the both-ways test does not depend on data.
- Classes: the class column's name is in each row's label ("Path 1"); the level column gets a heading only when the project renames or explains it (no default look change). Variables' column names come from `project_fields::var_columns` inside `widgets::var_body` (the Variables window too).
- Undo: column/row changes use the project's name only when renamed (`ClassColumns::what`); add/remove entry keep their own names.
- GFF views: `project_fields::gff_key(file_type, labels, label)` builds the path from the path's labels (GIT: first label is the object list).
- Not named (deferred): class spell lists, Feats/inventory columns, Visuals tables' columns.

## Watch out
- codemode `edit()` returns a promise: unawaited edits to one file race and only the last write survives, silently. Always `await` each edit and check the count.
- `git checkout FILE` to undo a debug change reverts ALL uncommitted edits in that file.
- Edit GFF on plc_chest1: the Description LocString box had no accessible name after a long talk-table string (kittest fails); named by label now. A GFF test clicking a nested header must `scroll_to_me()` first.
