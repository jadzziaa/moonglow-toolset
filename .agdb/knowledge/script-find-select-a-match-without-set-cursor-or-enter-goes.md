---
type: Gotcha
title: "Script Find: select a match without set_cursor, or Enter goes to the editor"
description: "Why the Find window selects matches through script_view::select, and how Ctrl+F reaches a floating script"
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-28T12:13:35Z }
touches: [crates/mg-ui/src/script_view.rs]
asks:
  - Why does Enter in the script Find window move focus to the editor?
  - How does the script editor show a selection without focus?
  - Why does Ctrl+F not open Find from a floating script window?
  - What is script_in_front for?
fingerprint: v2-46c0379092324e2d
created: 2026-11-28
author: augustaugur
---
Builder's 5.5.0 report: Enter in Find Text typed a line break over the match. Cause: find_in_script called set_cursor, which requests focus on the editor; that request came after the dialog's own request to give focus back to Find What, so the editor won. Fix: script_view::select stores the cursor range in the TextEditState without focus (code_edit paints a selection unfocused when the state holds a range; script_tools.scroll reveals it). Only the editor's own F3 passes focus=true. Test script_find.rs fails with set_cursor ("the keys still in the field").
Ctrl+F: Cmd::Find was consumed only while the text had focus. app.active_editor() is not the script for a floating script window (it is the area), so script_in_front also checks front_tab, the pointer over the window (window_tabs_next's over flag) and the last press's layer (app.last_press).
