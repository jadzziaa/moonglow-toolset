---
type: Decision
title: "Tools › Script Editor: untitled script, key and focus"
description: "Why Tools › Script Editor opens an untitled script, what Aurora does, and why opening it needs script_tools.jump for the keyboard."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T12:10:23Z }
touches: [crates/mg-ui/src/script_field.rs, crates/mg-ui/src/keys.rs]
asks:
  - "What does Aurora's Tools › Script Editor open, and what does its Save and close do?"
  - Why does Ctrl+Alt+S open the Script Editor and not New Script?
  - Why does a script tab opened from a menu command not take typed keys?
fingerprint: v2-abb8fbd42f419665
created: 2026-12-12
author: August
---
Aurora (oracle, 12 Dec 2026): Tools › Script Editor, Ctrl+Alt+S, opens untitled000 (void main()) with no prompt; Save opens Save Resource; closing typed text asks 'Save changes to untitled000?', untouched closes silently. Moonglow reuses the script fields' untitled script (Moonglow::open_script_editor). Ctrl+Alt+S moved from New Script (no key now); Cmd::ScriptEditor is in GIVES_WAY so a builder's own binding wins. Action::OpenTab(Tab::Script) alone does not give the editor the keyboard: set script_tools.jump = (key, offset).
