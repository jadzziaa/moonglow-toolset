---
type: Decision
title: "Add Category's place is found by ID and by names, and Name is emptied"
description: "Why the Custom palette's Add Category… passes a place (an ID, or a group's names and the category IDs under it) instead of a path, empties Name, and keeps another kind's window."
tags: [palettes]
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-01T13:50:46Z }
touches: [crates/mg-ui/src/palette_categories.rs, crates/mg-ui/src/palette_view.rs]
asks:
  - "How does Add Category on the palette's right click find where the new category goes?"
  - "Why does Add Category not use the palette's node path?"
  - Why is Name emptied when Add Category opens Palette Categories?
  - What happens if Palette Categories is already open when Add Category is clicked?
fingerprint: v2-c02658ade8ff31d9
created: 2026-12-01
author: augustaugur
---
Decided:
- The window's list is the skeleton, sorted by name where the module has none of its own, with placeholder nodes; the palette shown is the custom palette, sometimes grouped. Their index paths differ, so Place is an ID (Beside), or a group's names from the top with the category IDs under it (In: two groups of one chain are told apart by their categories; still two or none: the top).
- Name is emptied: the name of a row clicked earlier is in it, and Add Category would make a second of it. Enter adds nothing; the field takes the keyboard once.
- A window up on that kind keeps its changes; one with changes to another kind stays and the log says so; where the kind asked for can't be opened nothing is chosen (open returns early and leaves the old window, so check w.kind == kind).
- place() runs at the click, not for each row drawn: it used to clone every blueprint under a group each frame.
