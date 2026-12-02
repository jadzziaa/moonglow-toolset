---
type: Decision
title: Palette Delete with instances
description: "How the palette's Delete removes a blueprint's placed instances and why its button says Delete with N Instances."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T14:17:07Z }
touches: [crates/mg-ui/src/palette_delete.rs, crates/mg-module/src/instances.rs, crates/mg-ui/tests/app/palettes.rs]
asks:
  - Why does Delete on a palette blueprint ask about instances?
  - Why is the button Delete with N Instances and not Delete Blueprint and N Instances?
  - "Why are a read-only area's objects left when a blueprint is deleted with its instances?"
  - Does deleting an item blueprint remove items held in chests and stores?
fingerprint: v2-a2eee08bb3ad4e84
created: 2026-12-02
author: augustaugur
---
* Pick::Delete takes the selection (sel.bulk, filtered to the module's own keys). Moonglow::delete_blueprints asks (DeleteDraft in app.palette_delete) only where mg_module::instances::placed_from finds objects; with none it is one command as before.
* delete_blueprints_now finds the objects again at apply time (widgets::modal is no barrier to other edits; the window recounts on a revision change), builds mg_area::edit::delete_edits per area plus SetResource None per blueprint, applies through apply_or_ask, then clears the touched views' selection, tree_object(s) and edits_in tabs as the tree's Delete does.
* Areas read-only by claims are left out of the command (claims::gate refuses a whole command that touches one) and counted apart in the window. Held items are never removed (owner's ruling). Locked objects are removed, as Update Instances touches them.
* The main action is Delete Blueprint Only (Enter). The brief's 'Delete Blueprint and N Instances' made the dialog 443 points wide, over the dialog pattern's least window (420): the button is 'Delete with N Instances'.
* A test fixture that writes blueprints with set_gff must rebuild the custom palette (rebuild_custom_palette) or their palette rows are missing.
