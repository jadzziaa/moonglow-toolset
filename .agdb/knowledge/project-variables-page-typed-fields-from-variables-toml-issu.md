---
type: Decision
title: "Project Variables page: typed fields from variables.toml (issue 63, part 3)"
description: "How form = true variables become typed fields on Properties › Project Variables, how their Verify checks run, and the traps around whole-list VarTable writes."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-06T15:02:47Z }
touches: [crates/mg-ui/src/blueprint/project_vars.rs, crates/mg-module/src/var_desc.rs, "crates/mg-module/src/doctor.rs:described_variables", crates/mg-module/src/tags.rs]
asks:
  - Where is the Project Variables page drawn and how do its fields pick an editor?
  - Why does a Project Variables field read pending actions before the document?
  - "How does var-tag get the module's tags when Verify runs per resource in parallel?"
  - Why is a bool variable an Int with a flag instead of a new VarType?
fingerprint: v2-3aae4636088b67a2
created: 2026-12-06
author: augustaugur
---
## Decided
- `type = "bool"` is `var_type = Some(Int)` plus `Described::boolean`: VarType stays the GFF enum, so `var-type`, `take_described_type`, and the Variables window work unchanged. `Described::type_word()` gives "bool" for plugins and `mg vars`. `Described::eq` is hand-written: every new field must be added there or a reread that only changes `form`/`label` compares equal.
- A description with no `on` goes on every kind (the page shows everywhere), matching `belongs_on` and the Variables window's offers.
- The page is `Form::project_variables(ui, target: FieldTarget, owner)` in `blueprint/project_vars.rs`, called from blueprint `page_ui`, `module_props` (Page::ProjectVariables, `pages_of`), `area_props::page_body` (target = the GITs from `variables_moved`, ARE leftovers moved first) — which also serves Edit Areas Together. Page lists add it with `project_vars::with_page` after "Variables"; the rail icon is `Icon::ProjectVariables` (icons.json `project-variables`; the icon test's `forms()` appends the page to every form).
- Bool not 0/1 is `var-value`, tested in `value_problem` before its `!has_list()` early return; the doctor's gate (`!typed || !(has_list || min || max)`) also lets `boolean` through. New checks `var-tag`, `var-resref` (warnings) run before that gate; added to `Check` table and `Once::Described`'s list.

## Watch out
- Both the Variables page and this page write the WHOLE VarTable list. Clicking a field here takes focus from a Variables row, which commits its list in the same frame; a command built from the doc would overwrite it. `var_lists` takes the last pending `SetField` of that (key, path, VarTable) in `app.actions` as the base. The UI test `a_value_typed_on_the_variables_page_is_kept_by_a_field_set_here` fails without it.
- With several objects, a command that changes only some targets is dropped by form_ui's guard; push its index to `form.together.each` first (as `apply_each`).
- `described_variables` runs per resource in parallel; the module-wide TagIndex is a `OnceLock` in `resources_once`, built (in parallel, `tags_of_module`) only when a tag variable is met.
- In kittest, a label and its text run both match `query_all_by_value`; count Label-role nodes. The check box needs an explicit `widget_info` name, and `RowChoice::name` names the list.
