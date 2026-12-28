---
type: Decision
title: The CLI and NUI Creator share the canvas without the editor
description: "Where to change NUI preview behavior, run a Quick Open test alone and check that the CLI stays independent of the editor."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T12:24:42Z }
touches: [crates/mg-nui-preview/src/lib.rs, crates/mg-search/src/lib.rs, crates/mg-ui/src/nui_view.rs, apps/mg/Cargo.toml, crates/mg-ui/tests/one_gate.rs, tools/ci/clippy.sh, crates/mg-ui/tests/support/editor_sources.rs, crates/mg-nui-preview/Cargo.toml, apps/mg/tests/groups/cli.rs]
asks:
  - "Where did the NUI canvas, headless renderer and skin move?"
  - How can I test Quick Open ranking or NUI rendering without linking mg-ui?
  - "Which checks protect the CLI dependency graph and the editor's dropdown and edit rules?"
  - Why does a workspace test report unrecognized subcommand layout or render after another CLI check?
fingerprint: v3-2acdfe667ef8b9de.1dd67b102e761fcc.42746c71547bfbd6/a36d09a16094daa8/ec9bcc0c80c815c9.b00353ba229c7db6.611077a0cfdf902c/cc446d18ede3d50e/cea848095efb7110.67062fb21cb99483/c02e61788a6fb91a/e3f1e7268bc8662d.7694053f339df64b/9f20439d62642a15/3965fa2932fca36b.fdda56890bf407d5/8275f901a26723b7/04e324d15ff1e320.ecbe68c6c878b8b2/c33774026546008c/80b900d2578e368d.0945dad1e9007dcf
created: 2026-12-28
author: august
---
The CLI takes its default nui-preview feature from mg-nui-preview and mg-render. The former holds the headless frame and the NUI Creator canvas, including skin, interaction, layout and font fixtures previously under mg-ui/src/nui_view. mg_ui::nui_render still re-exports the same public API. Keep window management, document editing, undo and source panels in mg-ui. Both paths use the font generation in mg-uikit. A standalone CLI needs epaint's color_fonts feature directly because the editor gets it through eframe.

For ranking and incremental filtering use cargo test -p mg-search --lib. For the canvas use cargo test -p mg-nui-preview --lib. Check both consumers with default features at integration. With --no-default-features, mg omits the preview commands and the GPU stack. tools/ci/clippy.sh checks each normal dependency graph independently because a workspace build unifies features.

crates/mg-ui/tests/support/editor_sources.rs finds crates with a direct egui or mg-uikit dependency and also scans mg-search. Include other editor code with no UI dependency there explicitly. The checks for menus, dialogs, icons, colors and one_gate's dropdown and module edits share that source list. A hard-coded color allowance must follow a moved file. Keep preview labels consistent with the View menu in both editing and interactive mode.

The CLI tests start CARGO_BIN_EXE_mg. Cargo can finish building the workspace, release its build lock and run the tests while another command changes target/debug/mg. A concurrent --no-default-features build replaced that executable during all six NUI preview tests here. Some reported an unrecognized subcommand and others empty JSON. The two runs had separate MOONGLOW_TEST_OUTPUT directories. Use different CARGO_TARGET_DIR roots as well, or run the two commands in sequence.
