---
type: Decision
title: nwn.ini aliases under Proton and Wine
description: "How Moonglow resolves user folders, translates Wine paths and loads haks through directory links when aliases change."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-27T01:06:19Z }
verified:
  - { by: codex/gpt-6.3-astra, at: 2026-12-27T01:06:02Z }
  - { by: codex/gpt-6.3-astra, at: 2026-12-27T01:06:33Z }
touches: ["crates/mg-resman/src/install.rs:native_path", "crates/mg-resman/src/install.rs:GameInstall::user_folder", "crates/mg-resman/src/install.rs:ResMan::mount_haks", "crates/mg-resman/src/install.rs:GameInstall::hak_in", "crates/mg-resman/src/install.rs:nwn_ini_s_aliases_name_the_user_s_folders", "crates/mg-ui/src/options.rs:user_folder_seen", "crates/mg-ui/src/lib.rs:Moonglow::options_reload", "crates/mg-ui/src/settings.rs:Settings::install", "crates/mg-ui/tests/app/options_and_keys.rs:options_say_the_folders_nwn_ini_puts_elsewhere", "apps/mg/src/main.rs:install", docs/manual/10-options.md, docs/manual/11-command-line.md]
asks:
  - How does mg translate Windows paths in nwn.ini under Proton or Wine?
  - Why did versions 3.10.0 through 3.12.0 join a Windows drive path to the user folder?
  - Does the Options cache affect a missing hak under a symlink or junction?
  - What must options_reload compare for alias changes to take effect?
fingerprint: v3-ed23fbbd17d4011e.fdafbedc42c79264.d17061d798c266a1.f9256b7ba00946d0.0418dff03c63a6d1.d29975ddb86a6475.b9ed021f278b346a.00cdba0332824cc5.71edd180b2d1c3f7.6e286b55d1d1a31b.4473f92831475953.e3411e841b22cd8c.2bb2998abb4898a7
created: 2026-11-06
author: August
---
## Decided
- nwn.ini alias values are read as the game wrote them. Under Proton or Wine those are Windows paths (`C:\users\steamuser\Documents\Neverwinter Nights\hak`). On Linux and macOS, `mg_resman::install::native_path` translates them through the prefix the user folder sits in: walk up the folder's ancestors to `dosdevices/<letter>:` (or, for C:, a `drive_c` ancestor). A drive that can't be found falls back to the default `user/<sub>`. On Windows the value is used as is.
- `GameInstall.aliases` (on by default) is the switch: `Settings.no_nwn_aliases` in the window, `mg --no-aliases` on the command line. dafena asked for it so a builder can opt out.
## Watch out
- `Moonglow::options_reload` must compare `Settings::install()` as a whole, not only the root, user folder and language. Otherwise switches that change the install (Workshop, userpatch, aliases) apply only at the next start.
- On Unix, a Windows path given to `Path::join` counts as relative and gets glued onto the user folder: that was the 3.10.0 to 3.12.0 bug.
- The OS resolves a link at `user/hak` independently of the alias switch. `GameInstall::user_folder` reads an enabled alias on each lookup. `ResMan::mount_haks` obtains the folders once per mount and tests each joined file. The two-second cache in `user_folder_seen` only supplies the Options display. Reopen the module and check a resource in the hak to distinguish a mounted copy from the current file.
