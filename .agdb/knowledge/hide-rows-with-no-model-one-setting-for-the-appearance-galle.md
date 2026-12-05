---
type: Decision
title: "Hide rows with no model: one setting for the Appearance Gallery and the appearance lists, judged by the row's own model"
description: "Why the gallery and Properties appearance lists hide by GameData::appearance_row_problem (row model only, not parts, not the label), how it is cached (appearance_gallery::shown_rows), the negated setting, and which tests had to turn it off."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T21:46:26Z }
asks:
  - Why are rows hidden from the Appearance Gallery or the appearance dropdown?
  - How is show_rows_without_model stored and why negated?
  - "Why does a test that looks at a '(no model)' row fail or need the setting off?"
  - Where is the hidden-row list cached and what invalidates it?
created: 2026-12-05
author: augustaugur
---
RulesOfOverwatch asked to hide genericdoors/doortypes rows with no model (2026-12-05, owner: as recommended). Rule: GameData::appearance_row_problem (AppearanceRow::model only: NotARow, NamesNone, Reserved USER, Missing in the resman). NOT appearance_problem, which also reports parts (a creature body of parts would be hidden for a missing part), and NOT the label: genericdoors' OS_RESERVED rows with real door models stay. Setting: Settings::show_rows_without_model (false = hidden, the default; skip_serializing_if is_false so old files hide). One setting for the gallery's header check box 'Hide rows with no model' and Form::appearance_rows (placeable, creature, waypoint, door doortypes; door doortypes row 0 never hidden) plus door.rs generic_doors (genericdoors pick list). Cache: appearance_gallery::shown_rows(app, ctx, (judged_id, shown_id), list, kept, object): the hidden set kept_for the list Arc and app.load_order under an id shared per kind; the filtered list per window id keyed by the set's pointer, load_order and kept (current value; gallery also the row taken to place). The gallery's header count uses last frame's kept (state.drawn.kept) because it is drawn before current is known. Tests relying on rows with missing models now set settings.show_rows_without_model = true (appearance_tab's 5,000 mg_none placeables, blueprints' Missing_Thing); door_editor_sets_appearance_lock_and_transition picks rows with models and scrolls (the 30-row list has no Filter field). In a narrow floating gallery the check box goes into More: UI tests use appearance_tab::gallery_in_tabs.
