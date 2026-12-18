---
type: Decision
title: New GIC rows have empty Comment strings except for encounters
description: How Aurora represents blank instance comments and how to preserve sparse existing or copied rows on edit and Cancel.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-18T06:34:54Z }
touches: ["crates/mg-edit/src/comments.rs:blank", crates/mg-edit/src/comments/tests.rs, crates/mg-ui/tests/app/properties_panel.rs]
asks:
  - Which new GIC rows omit Comment?
  - Why distinguish missing and empty CExoString on Cancel?
  - Should PlayInToolset change with blank comments?
fingerprint: v3-6fcf4920b1ba434d.f007a1ccdd8f55fe.1540b7144a0ef910/a58c38d51b8263df/9bc4d9861953b15d.66646583ca897ee8/ca05d287a8aa9420/53feecae453304b2
created: 2026-12-18
author: August
---
The paired JSON files on issue #75 show an empty CExoString on eight kinds in Aurora. Encounters have only the struct ID. The seven missing fields were on creatures, doors, ground items, placeables, stores, triggers and waypoints. Both sound rows have Comment. Their PlayInToolset values differ, which alone does not establish a new default.

Create empty strings in blank, including generated padding. Keep existing and copied rows verbatim. Padding::initial_comment and restore must agree on that shape so Cancel can remove generated rows while restoring the absence of Comment on an existing sparse row. Test the serialized type and value independently of blank.
