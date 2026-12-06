---
type: Decision
title: "Project field names ([fields.<type>]): how forms resolve labels, and the gotchas"
description: "How a project's [fields.door/placeable/creature] reach the Properties forms (Form::field/row, Undo in setting), how known_fields is kept true to the forms, and why long project labels wrap."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T13:35:05Z }
touches: ["crates/mg-module/src/project_file.rs:known_fields", crates/mg-ui/src/project_fields.rs, "crates/mg-ui/src/blueprint/mod.rs:Form::row", crates/mg-ui/tests/app/project_fields.rs]
asks:
  - "How do I add a new row to the door, placeable or creature form so a project can rename or hide it?"
  - Why does adding a form row make a debug assertion or the_forms_draw_the_fields_the_project_can_name fail?
  - "Why does a long project label wrap, and why did a field lose its accessible name?"
  - "Where is the Undo name of a Properties change taken from the project's label?"
fingerprint: v2-7bebf3caf238f3cc
created: 2026-12-06
author: augustaugur
---
## Decided
- `[fields.<type>]` (door/placeable/creature, keyed by GFF label) lives in `project_file::FieldRules`, read in the team's file and beside a `.mod` (as `[palette]`: team words, run nothing); in `.moonglow/user.toml` it is "the team's".
- Every row of the three forms goes through `Form::row(ui, text, gff, |f, ui, name| ...)` (label cell with project name and tip, the widget, `end_row`; nothing when hidden), `Form::field` for hand-rolled rows (returns `None` when hidden and records the name for the page note), `check_row`/`check_row_if` for grid checkboxes; `check_if`/`check_taking` take the project caption themselves. A hidden check returns the stored value: rows it gates (TrapFlag, Static, HasInventory) follow the file.
- Undo: `Form::setting` maps `what` through `field_name(what, label)`; `set_fields`/`set_many` take `what` as given, so a row passes its resolved `name` (the closure's third argument) and a preset passes its own (Alignment). Renaming in `set_fields` by its first field was tried and dropped: it named the Alignment preset by the project's name for `GoodEvil` and Load Script Set by the first script's. Edit GFF's own Undo stays "Set <GFF label>".
- Load Script Set skips scripts the project hides (their values are kept); Save Script Set writes all.
- `field_rule` only looks up types with `known_fields` non-empty, so shared helpers (situated::scripts/trap, name_and_tag) used by triggers, sounds etc. are untouched.
- Rows that set two fields are keyed by the first (`HP`+`CurrentHP`, `HitPoints`+`CurrentHitPoints`, `GenericType_New`+`GenericType`). Not nameable: list pages, Visuals, Scale (VisualTransform), tint.
- A section whose fields are all hidden is skipped with its heading (`Form::any_shown`); a page stays on the rail and shows only the note.

## Watch out
- `known_fields` must equal what the forms ask for: `project_fields::drawn` debug-asserts each label asked for is known, and `--test app project_fields::the_forms_draw_the_fields_the_project_can_name` draws every page (door nw_door_ttr_01, placeable plc_chest1, creature nw_bandit001 made Appearance_Type 6 so Body Parts draw; nw_bartender is appearance 234, a single model) and compares both ways. A new row means a new entry in the list.
- Project labels wrap at 160 pt (`RENAMED_WIDTH`): a wider label column put short labels like Tag more than `mg_uikit::FieldLabels`' 200 pt BESIDE from their field, which then lost its accessible name (kittest's accessibility check fails).
- In kittest a Label's text is its node's value; `get_by_label("Armor class")` finds the number field the label names, not the label: hover the Label node (role Label, by value) for its tip.
