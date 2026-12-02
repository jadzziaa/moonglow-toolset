---
type: Gotcha
title: "Script fields (Aurora's combo, Select Resource, untitled Edit): where they live and their traps"
description: "Where Moonglow's script field widget lives, how an untitled script's Save fills its field, and the egui and layout traps met building it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T18:25:02Z }
touches: [crates/mg-ui/src/script_field.rs, crates/mg-ui/src/script_view.rs, crates/mg-ui/src/side_doc.rs, crates/mg-ui/src/dialog_view.rs, crates/mg-ui/src/shell.rs, crates/mg-ui/tests/app/script_fields.rs]
asks:
  - where is the script field combo and its drop list drawn
  - how does Edit on an empty script field create and name a new script
  - why is an untitled script not saved with the module
  - why is the script field Edit button drawn outside its row
fingerprint: v2-63beb50408a171fc
created: 2026-12-02
author: augustaugur
---
## Where
- One widget for every host: `script_field::script_field` (combo with an 8-row drop list, "…" = Select Resource, Edit). Hosts: `widgets` (module/area events), `blueprint::Form::script` (Scripts pages, traps), `dialog_view` (line scripts, end scripts). Select Resource / Save Resource is `ScriptPicker` (Purpose::Select or Purpose::Save); the game-script warning is `warning_window`, silenced by `Settings::no_game_script_warning` (stored inverted: settings derive Default).
- The list is `.nss` of the module and its `hak:` layers only (`Moonglow::script_names`, cached by identity, revision and layer count).

## Untitled scripts
- Edit on an empty field opens `untitledNNN` (`ScriptBuffer::untitled`). Its `Fill` records each target's list `rewrites` count and the field's value at Edit time; `save_untitled_as` writes the script, then the field as a second undo step only if `Fill::holds`, else logs that the field was left.
- `ScriptBuffer::module_dirty()` (not `is_dirty`) is what the module's Save, recovery and plugin events count: an untitled or game-read buffer has no module file. Side-doc questions ask for it via `untitled_unsaved`; their Save (and the header's OK) opens Save Resource with `close: true`.
- `forget_closed` would drop the buffer before its tab first draws: `Untitled::shown` keeps it until then.

## Traps
- egui `show_rows` draws one row past the foot: 8 in sight means 9 nodes (tests' `SIGHT_DRAWN`).
- The arrow's accessible name "Show the scripts" is 16 chars and passes as a ResRef: tests filter drop rows to labels without spaces.
- Escape: egui takes the focus from the box at an Escape, and the list closes as any focus loss closes it; `drop_open_now` joins `d.popup` (from the frame before) so the window under it does not close too. An explicit Escape branch was redundant (a mutation removing it passed) and was dropped.
- `Action::CloseTab` bypasses `may_close_side`; tests use `CloseTabs` to see the question.
- Edit is drawn after the box-and-"…" row, in the host's `ui`, not inside it: a conversation's `resref_row` wraps its contents in a narrow dock and only then can Edit go to the next line (with Edit inside, the Data page's Edit ran past the dock's edge). `Form::script` wraps the call in its own `ui.horizontal`.
- A conversation's Conversation panel height (`dialog_conversation_heights`, read by `conversation_least` via `shell::Stack::editor`) is per conversation. It was one shared value: Edit's room beside the end scripts stacked one narrow window's labels (128 high) while a wider one's stayed beside (90), and the two took turns writing it, a repaint loop.
- The drop arrow is `mg_uikit::combo_icon` (the theme's chevron): a hand-drawn triangle broke the theme test that combos have no triangles.
- Select Resource stacks its "Resources to show" over the name grid on a screen under 560 wide (dialog_pattern's 420x320 check); the Name filter's blank first row carries the accessible name "No filter".
