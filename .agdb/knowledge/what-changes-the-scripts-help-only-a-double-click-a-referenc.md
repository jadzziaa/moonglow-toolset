---
type: Decision
title: "What changes the script's Help: only a double click, a Reference click and Definition, as in Aurora (BR92)"
description: "Which actions change the script editor's Help panel in Aurora 8193.37 (measured on the oracle) and in Moonglow since BR92, and why typing must not change it."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-09T13:49:48Z }
touches: [crates/mg-ui/src/script_view.rs, "crates/mg-ui/src/script_reference.rs:help", crates/mg-ui/tests/app/script_help.rs]
asks:
  - Why does the script Help not follow the cursor or what I type?
  - "What does Aurora do to its script Help pane on a double click, a click, or typing?"
  - Should Help show the function under the caret while its arguments are typed?
  - "Does Aurora's script editor have a completion list?"
fingerprint: v2-9cbb5b47a94b8ddb
created: 2026-12-09
author: augustaugur
---
BR92 (a builder): Help switched to whatever name was just typed, losing the function whose arguments were being filled in. Measured on the Aurora oracle (Aurora 8193.37; captures in ~/.local/share/moonglow-oracle/captures/scripthelp/, not committed):

- Typing a name, its "(", its arguments, a single click on a name, caret keys: Help unchanged, nothing brought forward.
- Double click on a function or constant in the text: Help shows it and comes to the front of the panels under the text (also from Compiler in front).
- Double click on a word that names nothing in Aurora's lists (main, void, a local, OBJECT_SELF): Help emptied, the front panel left as it was.
- Single click in the Functions/Constants list: shows it, Help forward. Double click there: also inserts the bare name ("acos", no "(", where Moonglow inserts "Name(": an observed difference, not changed).
- Aurora has no completion list (Ctrl+Space types a space); its list does not scroll to the double-clicked name.

Moonglow since BR92 (script_view.rs, the editor's cursor block): only `out.response.double_clicked()` sets `ScriptTools::help` (the found symbol or None) and, if found, `help_forward`. `changed()`/`clicked()` no longer touch Help, so F2 completion does not either. Reference click and Definition (`go_to_declaration`) still set it. Supersedes the 5.2.0 note's "caret moves only change what Help shows".

Left as rulings (not built): keep Help on a double click of an unknown word instead of emptying it; show the function whose parentheses hold the caret; show a completed function. Tests: mg-ui --test app script_help (both fail on the old code); pictures: --test screens script_help_while_typing.
