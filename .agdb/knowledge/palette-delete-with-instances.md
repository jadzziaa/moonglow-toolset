---
type: Decision
title: Palette and module tree Delete with instances
description: "How the palette's and the module tree's Delete remove a blueprint's placed instances in one command, and why the button says Delete with N Instances."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T14:52:08Z }
touches: [crates/mg-ui/src/palette_delete.rs, crates/mg-ui/src/references.rs, crates/mg-module/src/instances.rs, crates/mg-ui/tests/app/palettes.rs]
asks:
  - Why does Delete on a palette blueprint ask about instances?
  - "Does the module tree's Delete of a blueprint remove its placed objects?"
  - Why is the button Delete with N Instances and not Delete Blueprint and N Instances?
  - "Why are a read-only area's objects left when a blueprint is deleted with its instances?"
fingerprint: v2-82e89a25ec6df713
created: 2026-12-02
author: augustaugur
---
* The palette's Delete: Pick::Delete takes the selection (sel.bulk, filtered to the module's own keys). Moonglow::delete_blueprints asks (DeleteDraft in app.palette_delete) only where mg_module::instances::placed_from finds objects; with none it is one command as before.
* The module tree's Delete... (references.rs delete_window) offers the same choice in its own window where blueprints with instances are among the keys (found through palette_delete::found_now, cached in app.delete_found by keys and module revision). Delete Blueprint(s) Only pushes Action::DeleteResources, Delete with N Instances Action::DeleteResourcesAndInstances; delete_resources(keys, with_instances) puts palette_delete::instance_edits first in its one command (skipping areas deleted whole), and the Protected Area window's follow-up keeps the variant. With instances, the Don't Ask check box is not shown (it is always asked then, and three buttons fill the footer), and the usages that are the listed objects are filtered out of what names them.
* Both find the objects again at apply time (the windows are widgets::modal, no barrier to other edits), then palette_delete::after_removed clears the touched views' selection, tree_object(s) and edits_in tabs as the tree's Delete of objects does.
* Areas read-only by claims are left out of the command (claims::gate refuses a whole command that touches one) and counted apart in the window. Held items are never removed (owner's ruling). Locked objects are removed, as Update Instances touches them.
* The main action is Delete Blueprint Only (Enter). 'Delete Blueprint and N Instances' made the dialog 443 points wide, over the dialog pattern's least window (420): the button is 'Delete with N Instances' (orchestrator's ruling: keep it).
* A test fixture that writes blueprints with set_gff must rebuild the custom palette (rebuild_custom_palette) or their palette rows are missing. The tree window says 'Nothing else in the module names it.' for one key, 'them' for several.
