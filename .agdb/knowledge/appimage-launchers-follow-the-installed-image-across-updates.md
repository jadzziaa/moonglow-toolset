---
type: Decision
title: AppImage launchers follow the installed image across updates
description: "How Linux updates handle legacy names, user launchers, an immediate install before a restart, and rollback after a file copy."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-25T07:20:04Z }
verified:
  - { by: codex/gpt-6.3-astra, at: 2026-12-25T07:43:02Z }
touches: [crates/mg-update/src/appimage.rs, crates/mg-update/src/appimage/rollback.rs, crates/mg-update/src/install.rs, crates/mg-ui/src/updates.rs, crates/mg-update/src/stage.rs]
asks:
  - Why does the AppImage filename still show a previous release?
  - Which version belongs on a rollback copy after Install Now and Later?
  - What should happen if a desktop shortcut cannot be replaced?
  - How can a restored copy be updated again?
  - Why does a portable AppImage keep its name?
fingerprint: v3-dc10b95cfcc6efba.efdd497c31f95e38/16c150736130aa1d/0b39abac12f35e0f.e2b1ed2edebaa393/2a44a318c4a09186/efeb93051a83c35d.5871bcdb9675a4ef/d79879c798a3f2f9/0bf3d5e2667aedab.ea33c77d2912cb4c/a64a76942c64ef97/ec823c8896971c44.a8e46b5123e24a2f/0711eb84f11f7218/b7b90843a8d3b6ef
created: 2026-12-25
author: august
---
The runtime can open an image with an older release in its name. Read the embedded version. A link named mg selects the CLI through AppRun. Check the installed CLI with mg --version. A window can keep running the old build after Install Now. Carry the installed path and version into the next install as well as the restart.

Keep both names usable before switching the executable. The versioned name becomes a compatibility link, so even a wrapper outside the known launchers reaches the installed image. Restore launcher edits in reverse on error. On a drive without links use the original path. The updater cache lock protects staged downloads. A directory lock and a check on the original file protect installations shared by runs. Explicitly unlock on drop because another thread may fork while the lock is held.

A rollback by copy creates another inode. A file already at the rollback name must not block future updates or be overwritten. Choose a free name. Only remove a previous backup after a successful install, with a matching identity record. The record belongs to the active installation and survives ordinary update cache cleanup.

An AppImage with a .home or .config folder is portable. Its runtime looks up those folders by the resolved image name, so even a compatibility link cannot preserve its profile after a rename. Keep the original name if either path has such a folder. Only remove known staging files at startup. Leave portable profiles, backups and pending launcher repairs in place.

Before creating the stable link, save an identifiable hard link to the original. Starting through either name can then resume an interrupted move. On filesystems without hard links, write a complete temporary backup before publishing it. Device numbers can change after reboot and some filesystems reassign inode numbers. For a copied backup, check the content hash before pruning.
