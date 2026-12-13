---
type: Decision
title: Desktop editors keep their live dock surfaces
description: "How native editors retain drafts, split groups, rendering jobs and focus, and why a missing viewport rectangle is normal."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-13T13:52:20Z }
touches: [crates/mg-ui/src/desktop.rs, crates/mg-ui/src/open_tabs.rs, vendor/egui_dock/src/widgets/dock_area/show/mod.rs]
asks:
  - How do editors travel to a second monitor?
  - Why does a native window need the main viewport pass number?
  - When is it safe to transfer a tab to an OS window?
fingerprint: v2-3d03204752a12075
created: 2026-12-13
author: August
---
Only extract the editor in an immediate viewport callback. A renderer that cannot create the window may never call back. Wayland can show a focused window without reporting its global rectangle. Propagate panics inside the callback, including transfer itself.

Keep the same dock inventory across hosts so plugin jobs, close prompts and undo state follow the same document. The desktop marker belongs to the live surface alone. Make a docked projection for session storage. Preserve a split source's side and share when extracting a pair from a larger group.

Use the root pass number for state collected from multiple windows and swept by the main frame. Keep dialogs and text menu input local to their viewport. A child editor's unsaved question belongs over that editor.
