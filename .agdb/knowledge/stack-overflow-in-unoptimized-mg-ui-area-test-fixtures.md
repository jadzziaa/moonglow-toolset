---
type: Gotcha
title: Stack overflow in unoptimized mg-ui area test fixtures
description: "Why nested kittest setup for Properties, Palette deletion and read-only transitions overflows a normal test thread at opt-level 0."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T11:06:54Z }
touches: ["crates/mg-ui/tests/app/common.rs:area_ui_harness_with", "crates/mg-ui/tests/app/properties_panel.rs:props_area_with", "crates/mg-ui/tests/app/transition_setup.rs:read_only_world"]
asks:
  - Why does a_change_applies_at_once_and_undo_takes_it_back abort with a stack overflow?
  - Why do the area panel tests fail only when mg-ui is unoptimized?
  - How can I keep a new area fixture from overflowing the test thread?
fingerprint: v3-e60b971bc797604f.f4cc2a5355839ae1.f7558c8be6b7434f.b66e4adcf7a5d9d6
created: 2026-12-28
author: August
---
A kittest harness owns the whole Moonglow application by value. At opt-level 0 the compiler can reserve a separate slot for each intermediate tuple, including values passing through `?` and both sides of an `if`. Those slots stay on the stack while the next setup function runs. The innermost call can fault before its first statement.

On Linux x86-64, GDB showed the Properties fixture chain reserving 1,890,864 bytes before entering `area_app_with`. Calling the shared setup directly and using `Option::map` to start each stage only after its input is ready reduced those same outer frames to 202,704 bytes. The read-only transition fixture also builds two windows in succession. Keep construction of the second in a separate call after the first returns.

Use the workspace test build with only mg-ui at opt-level 0 and debug 0, a normal test thread and game data available. Without game data these tests can skip. Check the Properties undo test, `palettes::deleting_a_blueprint_takes_its_instances_in_every_area` and `transition_setup::a_read_only_target_area_takes_nothing`. A larger stack can mask the problem.
