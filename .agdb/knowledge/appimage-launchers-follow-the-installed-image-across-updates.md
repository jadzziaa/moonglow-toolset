---
type: Decision
title: AppImage launchers follow the installed image across updates
description: "How Linux updates handle legacy names, user launchers, an immediate install before a restart, and rollback after a file copy."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-25T06:55:40Z }
touches: [crates/mg-update/src/appimage.rs, crates/mg-update/src/appimage/rollback.rs, crates/mg-update/src/install.rs, crates/mg-ui/src/updates.rs]
asks:
  - Why does the AppImage filename still show a previous release?
  - Which version belongs on a rollback copy after Install Now and Later?
  - What should happen if a desktop shortcut cannot be replaced?
  - How can a restored copy be updated again?
fingerprint: v3-8c0c100dafd9974e.efdd497c31f95e38/16c150736130aa1d/0b39abac12f35e0f.d6e6c3dbda169b70/c99dd3a67c1b1010/4f6de1c667417382.1e273fee35c26de6/33da11d11d9b4197/9e52966afb404d04.ea33c77d2912cb4c/a64a76942c64ef97/ec823c8896971c44
created: 2026-12-25
author: august
---
The runtime can open an image with an older release in its name. Read the embedded version. A link named mg selects the CLI through AppRun. Check the installed CLI with mg --version. A window can keep running the old build after Install Now. Carry the installed path and version into the next install as well as the restart.

Keep both names usable before switching the executable. The versioned name becomes a compatibility link, so even a wrapper outside the known launchers reaches the installed image. Restore launcher edits in reverse on error. On a drive without links use the original path. The updater cache lock protects staged downloads. A directory lock and a check on the original file protect installations shared by runs. Explicitly unlock on drop because another thread may fork while the lock is held.

A rollback by copy creates another inode. A file already at the rollback name must not block future updates or be overwritten. Choose a free name. Only remove a previous backup after a successful install, with a matching identity record. The record belongs to the active installation and survives ordinary update cache cleanup.
