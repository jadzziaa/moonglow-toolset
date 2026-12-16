---
type: Decision
title: Filtering a plugin choice must not run its command
description: Long plugin choices share the menu filter. Searching and moving the cursor do not change the choice until a builder confirms it.
tags: []
status: stable
generated: { by: agdb/0.2.1, at: 2026-12-16T11:31:16Z }
touches: ["crates/mg-ui/src/plugins.rs:choice_box", "crates/mg-ui/src/widgets.rs:Dropdown::show_filtered_choice", crates/mg-ui/tests/app/plugin_kinds.rs]
asks:
  - Why did typing the start of a name run a panel command?
  - How do I filter plugin choices with swatches?
  - How does Escape dismiss a dropdown without canceling the form?
fingerprint: v3-e54c33c49dbc25b5.43d259e1cea1aa77.4c43fc14449345c1.6da43d296e789d1e/d5099274e1be37a1/9f0126bf042ce25e
created: 2026-12-16
author: august
---
The plain dropdown jumps by prefix and changes the field immediately. A panel can run its command on that change. Custom swatch rows had no such jump. Setting filtered alone on either path did not narrow the rows.

Above 30 entries both paths now use the menu's Filter and keyboard cursor. Match the full option text, even when the row is too narrow to show it. Return the original index on a click or Enter and send only a changed text. Keep the panel selection from the start of the edit. When closed, the box still takes the arrow keys. The modal footer checks whether a popup owned Escape at the start of the frame because the popup may have closed by the time the footer runs.

The long_plugin_choices tests cover a 2,000-entry panel, a 1,000-character option, the 30 and 31 boundary, a form with swatches, and the command target.
