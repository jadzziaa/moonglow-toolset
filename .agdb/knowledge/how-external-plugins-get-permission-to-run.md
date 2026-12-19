---
type: Decision
title: How external plugins get permission to run
description: "The program identity, the separate approval for each location and the execution checks made before a job."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T12:32:23Z }
touches: ["crates/mg-plugin/src/external/permission.rs:approved_program", "crates/mg-plugin/src/external/stage.rs:prepare_in", "crates/mg-ui/src/plugin_programs.rs:cleared_to_run"]
asks:
  - "Why can't Allow All run a program plugin?"
  - Which files does an external plugin approval cover?
  - Why keep both the interpreter path and its target?
  - What happens if a plugin is replaced while it is enabled?
fingerprint: v3-265b638e9462c30f.fa555902c6f35655.0ee3492a14602c29.8b9e1580b475a13e
created: 2026-12-19
author: august
---
API 0.17 runs programs with the user's rights. A Luau permission, an enabled id, Allow All, --yes and --allow-project-plugins all leave the program unapproved. Keep the separate external-programs.toml answer tied to the canonical location, project or installed status, id, files and interpreter. Lock across the read, change and write so one grant can't undo another withdrawal. At the window, read again before dispatch. A missing or changed answer must also be visible when it prevents a save check.

Keep the interpreter's absolute path as found on PATH for launch. Resolving the link before launching would bypass virtual environments and programs that depend on their invoked name. Compare the target too. A one-run CLI pin names the id and file digest. Its caller controls PATH. Neither choice freezes a system interpreter or its libraries.

Check the permission again when making the handler and staging it. Run only the frozen files in a private job folder. The source folder may include unapproved contents. Inspecting, listing or packing a program reads its declaration without launching it. A failed or interrupted job leaves no API edits. A program can also write files itself outside the API. Undo cannot recover those writes.
