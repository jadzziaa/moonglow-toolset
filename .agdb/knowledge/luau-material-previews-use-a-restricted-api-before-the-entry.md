---
type: Decision
title: Luau material previews use a restricted API before the entry loads
description: "Preview jobs share registration and deadline handling with ordinary scripts. They construct only the restricted API and return checked display values. Exact numeric checks also need Luau's signed zero."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-21T11:32:13Z }
touches: ["crates/mg-plugin/src/preview.rs:run_preview", "crates/mg-plugin/src/runtime.rs:start_with", "crates/mg-plugin/tests/preview.rs:the_handler_runs_anew_even_when_the_source_is_unchanged"]
asks:
  - Why does print or mg.twoda fail at the top of a preview plugin?
  - How can a command register alongside a read-only material preview?
  - Why did a preview reject an integer set to negative zero?
  - "Where do I check a preview's budget before cloning fields?"
fingerprint: v3-f337644d2b078ddd.767f106e962a12ff.1005554bc6036943.ac4a43671fcb6b32
created: 2026-12-21
author: August
---
The entry script and its imports can keep references to anything they see. Giving the handler a smaller context alone would leave those references alive. A preview builds the registration table alone, drops print before sandboxing, loads the approved source and runs only its preview callback. Put any code that needs command privileges inside the command handler.

Use preview_field_bytes before cloning. The job charges fields, script text, settings, table reads and returned values against the space left for the Luau machine. The host callback sees the lookup before a missing table raises an error. A script may catch that error, so a miss is still a dependency.

The signed-zero regression failed with as_i32 alone. mlua keeps -0.0 as a Number, since converting to the integer 0 loses the sign bit. A numeric value that round-trips through i32 exactly is valid too. Do not coerce strings or booleans. The two branches are tested with the signed limits, fractions, overflow and -0.0.
