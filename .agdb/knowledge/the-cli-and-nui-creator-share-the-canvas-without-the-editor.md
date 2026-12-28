---
type: Decision
title: The CLI and NUI Creator share the canvas without the editor
description: "Where to change NUI preview behavior, run a Quick Open test alone and check that the CLI stays independent of the editor."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T11:40:20Z }
touches: [crates/mg-nui-preview/src/lib.rs, crates/mg-search/src/lib.rs, crates/mg-ui/src/nui_view.rs, apps/mg/Cargo.toml, crates/mg-ui/tests/one_gate.rs, tools/ci/clippy.sh]
asks:
  - "Where did the NUI canvas, headless renderer and skin move?"
  - How can I test Quick Open ranking or NUI rendering without linking mg-ui?
  - "Which checks protect the CLI dependency graph and the editor's dropdown and edit rules?"
fingerprint: v3-f4dd0907e64e45c7.1dd67b102e761fcc.611077a0cfdf902c/cc446d18ede3d50e/cea848095efb7110.67062fb21cb99483/c02e61788a6fb91a/e3f1e7268bc8662d.7694053f339df64b/9f20439d62642a15/3965fa2932fca36b.657230c8e733d198/4fdbca69b36e2f15/bb2d1cb9a77a3e11.0945dad1e9007dcf
created: 2026-12-28
author: august
---
The CLI now takes its default nui-preview feature from mg-nui-preview and mg-render. The former holds the headless frame and the NUI Creator canvas, including skin, interaction, layout and font fixtures previously under mg-ui/src/nui_view. mg_ui::nui_render still re-exports the same public API. Keep window management, document editing, undo and source panels in mg-ui. Both paths use the font generation in mg-uikit.

For ranking and incremental filtering use cargo test -p mg-search --lib. For the canvas use cargo test -p mg-nui-preview --lib. Check both consumers with default features at integration. With --no-default-features, mg omits the preview commands and the GPU stack. tools/ci/clippy.sh checks each normal dependency graph independently because a workspace build unifies features. Extend crates/mg-ui/tests/one_gate.rs to cover future extractions from these crates too. It scans the shared code for raw combo boxes and edits bypassing the module gate.
