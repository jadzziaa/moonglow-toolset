---
type: Decision
title: Creature Appearance keeps the filter for this form and selection
description: How the closed creature picker steps through the same matches as the open list without retaining other dropdown filters.
tags: []
status: stable
generated: { by: agdb/0.2.1, at: 2026-12-16T11:22:23Z }
touches: ["crates/mg-ui/src/widgets.rs:RowChoice", "crates/mg-ui/src/blueprint/mod.rs:choice_shown", crates/mg-ui/tests/app/blueprints.rs]
asks:
  - Why does Creature Appearance keep its filter after choosing a row?
  - Where is the query for grouped creature appearances reset?
  - How do keyboard choices follow the available appearance models?
fingerprint: v3-0c064e76d121a30b.968d7da0ca6fe0b0.df4c9bd5db17606b.ab334273af8e6c56/256ff1f57822b8da/bdf11457a2ee5c0d
created: 2026-12-16
author: August
---
Only Appearance_Type opts into RowChoice::show_retaining. The form owns a temporary query keyed by workspace identity and field id (including host and primary target). Also holds the other targets. Discard the query on a different group or a gap in drawing the form. A workspace revision would wrongly discard it on every step and Undo.

Use the open list's ordered matches for the closed box too. ChoicesSig checks the eligible list again because game data and model availability can change. Don't store row indices against the query alone. Request focus on picking a row or clearing the query. A click elsewhere must leave the destination field in charge. The existing SearchField handles Escape and the normal form edit handles the group and Undo.

Run the app tests filtered by appearance_filter and the ignored creature_filtered_appearance screen. The stock minot search has three rows. Down from Minotaur should reach Minotaur, Chieftain.
