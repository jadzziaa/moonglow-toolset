---
type: Decision
title: "Project commands: releases_haks apart from writes; every command has the module read again"
description: "writes = false and releases_haks = false both keep the haks open (ProjectCommand::lets_haks_go); every project command has the module's files read again after it (run_steps let_go Some(_) -> reopened -> reload_project_files), and a changed module.ifo hak list is followed by sync_haks in outside.rs."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T17:01:41Z }
touches: [crates/mg-module/src/project_file.rs, crates/mg-ui/src/project_commands.rs]
asks:
  - Does writes = false stop Moonglow from reading the module again after a command?
  - "How do I keep the haks open for a command that merges into the module's files?"
  - Does Moonglow follow a hak list a project command changed in module.ifo?
  - What is the difference between writes and releases_haks in moonglow.toml?
fingerprint: v2-e601ad2f7e490abe
created: 2026-12-05
author: augustaugur
---
## Decided
- TDoD (R1264 follow-up) believed writes = false skips reading the module again; it never did. run_steps passes let_go = Some(lets_haks_go()), and any Some has the project files paused and read again in reopened(); only release_haks depends on the bool. The manual's wording ('writes none of the module's files') misled them.
- releases_haks = false (default true) is the honest name for 'keep the haks open'; writes = false keeps meaning the same as before. ProjectCommand::lets_haks_go() = writes && releases_haks is the one place that decides.
- A command that rewrites module.ifo's Mod_HakList: reload_project_files -> take_found -> sync_haks when module.ifo is among the keys (outside.rs), so the game data follows. Test: projects.rs a_command_that_keeps_the_haks_open_has_the_module_read_again (fd count of the hak from /proc/$PPID/fd, Linux only).
