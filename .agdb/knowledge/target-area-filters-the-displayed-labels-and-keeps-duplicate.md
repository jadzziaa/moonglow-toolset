---
type: Decision
title: Target area filters the displayed labels and keeps duplicate names distinct
description: Setup Area Transition counts eligible areas from the destination snapshot and takes only a confirmed match by its original index.
tags: []
status: stable
generated: { by: agdb/0.2.1, at: 2026-12-17T01:52:46Z }
touches: ["crates/mg-ui/src/blueprint/situated.rs:setup_transition", "crates/mg-ui/src/widgets.rs:Dropdown::show_filtered_choice", crates/mg-ui/tests/app/transition_setup.rs]
asks:
  - Why does the Target area filter appear in some modules only?
  - How does Setup Area Transition distinguish two identically named areas?
  - Does typing or pressing Enter in the area filter change a link?
fingerprint: v3-0ce297c9317ad499.13a9e7e55c1ec8ef.4c43fc14449345c1.732e0210b4ecdce9/6e1af489bb50c564/1cd523092a39c3be
created: 2026-12-17
author: August
---
Use the distinct areas of the tagged doors, waypoints and Type 1 triggers already gathered at dialog open. Count before Show and self exclusion. Through 30 areas the plain dropdown keeps its prefix jump. Above widgets::FILTERED_CHOICES use the same Filter as long plugin choices.

Cache the displayed label with its ResRef, sorted as before. The label follows Show Areas by Name. Pick by index in the full sorted slice, since several areas can have the same name. Keep the chosen endpoint separate from the area being browsed. Test Enter with a valid endpoint already chosen so an accidental modal OK would be visible. The long_target_areas tests include Escape, duplicates, a map pick and blueprint sources.
