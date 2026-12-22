---
type: Decision
title: Palette and module tree Delete with instances
description: "How both deletion dialogs count editable and read-only instances, refresh on project changes and delete in one command."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T10:36:46Z }
touches: [crates/mg-ui/src/palette_delete.rs, crates/mg-ui/src/references.rs, crates/mg-module/src/instances.rs, crates/mg-ui/tests/app/palettes.rs]
asks:
  - Why does Delete on a palette blueprint ask about instances?
  - "Does the module tree's Delete of a blueprint remove its placed objects?"
  - Why is the button Delete with N Instances and not Delete Blueprint and N Instances?
  - "Why are a read-only area's objects left when a blueprint is deleted with its instances?"
  - Why does Delete track project reads as well as module edits?
fingerprint: v3-2cf826e04b1b104b.2ab4712b4736bd85/9d417f6f5bcd9e7e/48f8bdcbfedb9c39.924e90307d9938a5/cfe64935a67e7141/da559d2c7c29268e.f6843542f08e011c/a2156a1a25482dd2/6e44e4b2fb5a8450.4883283068cc6e22/09bfb836181a2707/7fd9ddb1e641e3a8
created: 2026-12-02
author: augustaugur
---
The palette asks when a module blueprint has placed objects. The module tree also offers both choices for a mixed selection. Delete, Keep Instances is the main action (Enter). Delete with N Instances fits the 420-point dialog. The longer label made it 443 points wide. With instances to choose from the dialog always asks, even if the builder normally skips confirmation.

Both dialogs count editable instances and list objects in read-only areas separately. The counts and remaining references share palette_delete::Counted, covering workspace identity, revision and Module::project_reads. The tree shares its Found list across frames. A claim or builder code can change outside Undo. Before tracking project reads, both buttons still offered two while deleting three. Ignore a click on the old count when refreshing. Check both directions with deleting_a_blueprint_leaves_a_read_only_area_s_instances. Rebuild the custom palette when seeding blueprints with set_gff.

At apply time both paths find placements again. The tree's DeleteResourcesAndInstances keeps its choice through the Protected Area question. Deletion and its instance edits are one command. Skip areas being deleted whole, leave read-only areas alone, and preserve inventory and store items. Locked placed objects follow Update Instances. After removal clear the affected views' selection, tree objects and multi-edit tabs. The reference list filters only the placed object's own template, so stock inside a listed store still appears.
