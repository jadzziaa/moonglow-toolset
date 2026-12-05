---
type: Decision
title: "Test Module stops what a test command left running by its process group, safely by POSIX PID rules (review 5.16 VW2)"
description: "How Moonglow notices and stops processes a project test command leaves behind after its shell ends, why signalling the old group is safe, and why Windows is not covered."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T15:36:44Z }
touches: ["crates/mg-ui/src/project_commands.rs:stop_group", "crates/mg-ui/src/project_commands.rs:group_running", crates/mg-ui/src/test_command.rs]
asks:
  - why does the next Test kill processes from the last test command
  - is it safe to kill a process group after its leader exited
  - why are test command leftovers not stopped on Windows
fingerprint: v2-5550d6534546eaad
created: 2026-12-05
author: augustaugur
---
Ruling Q9 = a. The command's shell is started as a process-group leader; when the shell ends, `group_running` checks whether the group still has members (kill(-pgid, 0)). If so, `Running` is kept (`left`), the log says the next test stops them, and the next Test, closing the window, or `Drop` sends the group SIGTERM then SIGKILL (`stop_group`).

Safe: POSIX does not reuse a PID while it is still in use as a process group ID, so the old PGID cannot belong to an unrelated group while any member lives; once none lives, the check reports nothing.

Windows: no process group; after `cmd` exits, `taskkill /T` finds no tree. A job object per command would fix it but changes how every project command starts and cannot be checked here: deferred (docs/deferred.md).
