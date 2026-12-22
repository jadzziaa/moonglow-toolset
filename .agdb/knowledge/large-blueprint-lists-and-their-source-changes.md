---
type: Gotcha
title: Large blueprint lists and their source changes
description: Which work belongs to a key press or an edit in Properties and which changes must invalidate a variable list.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T09:07:15Z }
touches: [crates/mg-ui/src/blueprint/project_vars.rs, crates/mg-ui/src/list_keys.rs, crates/mg-ui/src/widgets.rs]
asks:
  - Why did focusing the store list slow every redraw?
  - What changes a list of project variable choices?
  - How can a tree skip off-screen rows without breaking keyboard navigation?
fingerprint: v3-39fe70db8784ea34.ae27b980a4641a54/7aa538107a13be37/8047e02b803456af.56db63bd81106a10/7dbff7f8f00de338/f4af06a42817e783.96b5f6e393e53881/9a8002d48196c4cd/39d3d1e6de847545
created: 2026-12-22
author: august
---
ListKeys needs the name of each entry only for type-ahead. A store's normal row builder also decodes icons and computes prices. Pass a lazy iterator of names, keep held letters away from the camera, and draw a selected off-screen row when keys or a reveal request need it. Fixed-height lists must leave space and stable widget IDs for the skipped rows.

Project Variables can depend on an in-module 2DA or NSS. Keeping rows by project_reads and load order alone misses edits and Undo in that resource. Include its stored_stamp and the workspace identity. Share the Offered rows with RowChoice to skip hashing every string. Read pending VarTable commands before a borrowed document so a change on the Variables page and a project field set in one frame both survive.
