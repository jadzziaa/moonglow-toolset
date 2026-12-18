---
type: Decision
title: Palette and module tree Delete share the reference report
description: How both Delete windows distinguish placed templates from inventory references and wait for a complete report.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-18T07:01:40Z }
touches: ["crates/mg-ui/src/references.rs:names_of", "crates/mg-ui/src/references.rs:named_ui", "crates/mg-ui/src/palette_delete.rs:window", crates/mg-ui/tests/app/palettes.rs]
asks:
  - Why does the palette delete without asking when no instances are placed?
  - Where are placed objects excluded from the reference report?
  - Why must an item held by a selected store still be counted?
  - What disables both Delete choices while references are read?
fingerprint: v3-df1f25341bf80981.13234ac24e91090c.8033106540b5f7a3.ea23e200e6319825.4883283068cc6e22/f0e139a4cfcf1728/45f9bb06b21a7a7e
created: 2026-12-18
author: August
---
The palette opens Delete Blueprint only for a selection with placed objects. With none it deletes immediately. Delete Category moves any blueprints to another category. Neither path should acquire a reference read or a new question.

Both Delete windows give names_of the Found list for this selection. When building Named, exclude the exact (area, list, index) rows already shown as placed instances. Keep references from read-only areas and held items. Cache the result by workspace identity, revision and keys. A background read returns None until ready, so render named_ui with the pending state and disable both delete choices. Cancel stays available. Find References closes the question without running the delete command.

Use the palette_delete_with_instances screen and the app tests in palettes.rs. The gate has three placed waypoints. The screenshot fixture also names it twice in make_gate.nss. The item has no other references in the picture, but the app test has a chest and a store.

Usage::instance returns the enclosing GIT object for nested references too. Suppress only the object's direct TemplateResRef or ResRef at a path two steps deep. A selected store's stock can name another selected blueprint, so its ItemList reference must still be reported. The regression selects the store and torch together and expects both the chest and store to count.
