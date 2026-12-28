---
type: Gotcha
title: Stack overflow in unoptimized mg-ui area test fixtures
description: "Why nested kittest setup for Properties, Palette deletion, transitions, tiles and triggers overflows a normal test thread at opt-level 0."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T11:14:57Z }
touches: ["crates/mg-ui/tests/app/common.rs:area_ui_harness_with", "crates/mg-ui/tests/app/properties_panel.rs:props_area_with", "crates/mg-ui/tests/app/transition_setup.rs:read_only_world", "crates/mg-ui/tests/app/tile_edges.rs:harness", "crates/mg-ui/tests/app/tile_properties.rs:two_tiles_set", "crates/mg-ui/tests/app/transition_triggers.rs:two_areas"]
asks:
  - Why does a_change_applies_at_once_and_undo_takes_it_back abort with a stack overflow?
  - Why do the area panel tests fail only when mg-ui is unoptimized?
  - "What makes tile_edges::edge_angled overflow before drawing the area?"
  - How can I keep a new area fixture from overflowing the test thread?
fingerprint: v3-64c22d225af0d7a1.f4cc2a5355839ae1.f7558c8be6b7434f.08a5bc3a221c18d3.f2f92f808003f7c2.b66e4adcf7a5d9d6.8e19f7d9b64c6de8
created: 2026-12-28
author: August
---
A kittest harness owns the whole Moonglow application by value. At opt-level 0 the compiler can reserve a separate slot for each intermediate tuple, including values passing through `?` and both sides of an `if`. Those slots stay on the stack while the next setup function runs. The innermost call can fault before its first statement.

On Linux x86-64, GDB showed the Properties fixture chain reserving 1,890,864 bytes before entering `area_app_with`. Calling the shared setup directly and using `Option::map` to start each stage only after its input is ready reduced those same outer frames to 202,704 bytes. The read-only transition fixture also builds two windows in succession. Keep construction of the second in a separate call after the first returns.

GPU fixtures can hit the same limit. Box a window carried through several large results, as the tile edge tests do through `Set` and `Done`. For simple stages such as selecting two tiles or finding the other area, `map` or `and_then` keeps the next step out of the constructor's frame.

With game data available, use the workspace test build with mg-ui at opt-level 0 and debug 0 and a normal test thread. Check Properties undo, Palette deletion and read-only transitions, then tile edges, tile properties and trigger corners on a GPU. Run the full app suite too. A stack overflow aborts the binary at its first failure. Without game data the cases can skip, and a larger stack can mask the problem.
