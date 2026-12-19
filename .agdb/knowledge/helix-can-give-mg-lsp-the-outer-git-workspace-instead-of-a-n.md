---
type: Gotcha
title: Helix can give mg lsp the outer Git workspace instead of a nasher project
description: How to recognize and verify the LSP root for a project inside another repository in Helix.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T02:43:12Z }
touches: ["apps/mg/src/lsp.rs:Server::scan", docs/manual/11-command-line.md]
asks:
  - Why does hover miss an unopened NWScript include in Helix?
  - What folders does mg lsp skip when scanning for NWScript?
  - Which Helix roots setting works for a nested nasher project?
fingerprint: v3-b120370ed91e4efa.ae63e1cb28dcf5fa.7797b26d67764434
created: 2026-12-19
author: august
---
Helix 25.07.1 sent the outer Git repository to mg lsp for a nested project, even with both nasher.cfg and .git in roots. Server::scan skips target and dot directories. In our test under target, the main file opened but an include outside the open buffers was missing. Adding roots = ["nasher.cfg"] alone under [[language]] sent the project directory. Giving that directory a .helix folder also worked. A standalone folder and a project with its own .git both worked with the original example. Check the initialize params including rootPath when rootUri is null, hover and go to definition in the unopened include, and error appearance and removal across edits. Neovim 0.11.5 and 0.13.0 both found the nested project's nasher.cfg with the documented snippet.
