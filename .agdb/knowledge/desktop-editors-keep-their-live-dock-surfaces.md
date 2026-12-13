---
type: Decision
title: Desktop editors keep their live dock surfaces
description: "How native editors retain drafts, split groups, rendering jobs and focus, and why a missing viewport rectangle is normal."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-13T14:18:32Z }
touches: [crates/mg-ui/src/desktop.rs, crates/mg-ui/src/open_tabs.rs, vendor/egui_dock/src/widgets/dock_area/show/mod.rs, crates/mg-ui/src/side_doc.rs]
asks:
  - How do editors travel to a second monitor?
  - Why does a native window need the main viewport pass number?
  - When is it safe to transfer a tab to an OS window?
  - "How do Save, Undo and area commands reach the right native editor?"
fingerprint: v2-ddfcae6deeddd266
created: 2026-12-13
author: August
---
Wait for the immediate viewport to return and, with a GPU, for a paint callback on its first render pass before extracting an editor. A renderer that cannot create the window may never call back. A UI callback alone can still leave a surface that cannot draw. Wayland can show a focused window without reporting its global rectangle. Only catch creation failures before callback entry.

Keep the same dock inventory across hosts so plugin jobs, close prompts and undo state follow the same document. The desktop marker belongs to the live surface alone. Make a docked projection for session storage. Read a source split's live side and share on return. Keep the original division for a source that traveled alone.

Use the root pass number for state collected from multiple windows and swept by the main frame. Keep dialog, text and grid input local to their viewport. Finish a held edit in its own viewport before a queued project save or close. Ask about an edited 2DA before closing its HAK since saving the table can dirty a clean archive.

A compositor can leave the main window minimized despite a restore request. The focused editor can show the project question there and resume typing on Cancel. Choose one area by focus for the Outliner, commands and sound before drawing the views. A docked area can draw last even when a native area has focus.
