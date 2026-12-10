---
type: Gotcha
title: "A Right Dock panel's keys outside the dock: keys_leave_panels_not_drawn takes them back"
description: "Why Edit Areas Together's keys did nothing in its tab (BR89), and what a KEYED panel drawn outside the Right Dock needs."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-09T06:54:45Z }
touches: ["crates/mg-ui/src/shell.rs:keys_leave_panels_not_drawn", "crates/mg-ui/src/tool_sections.rs:tab_drawn"]
asks:
  - "Why do a tool's keys stop working when it is drawn in a tab?"
  - "What takes a Right Dock panel's keys back each frame?"
  - "How does Edit Areas Together's tab keep its keys?"
  - "Where does Edit Areas Together open, and how is that remembered?"
fingerprint: v2-3297212bc34ff4aa
created: 2026-12-09
author: augustaugur
---
shell::keys_leave_panels_not_drawn runs each frame: a Panel::KEYED owner of the keys whose dock section (or window bar) was not drawn hands them to the editor (editor_keys). Edit Areas Together drawn as Tab::AreasTogether (BR89) lost its keys this way, though take_keys gave them each frame. Fix: tool_sections::tab records the pass it drew in (Tools::tab_pass) and tab_drawn counts as drawn in that function. Any other Right Dock panel moved into a tab needs the same. BR89 ruling B: the tool opens in its tab at first; Settings::areas_together_in_dock (true after Move to Right Dock) keeps the dock. Tests of the dock section set areas_together_in_dock = true (together_harness, claimed_harness, areas.rs, frame_perf).
