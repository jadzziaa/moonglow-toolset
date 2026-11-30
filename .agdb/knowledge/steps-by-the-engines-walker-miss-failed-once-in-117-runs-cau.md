---
type: Gotcha
title: "steps_by_the_engine's walker miss failed once in 117 runs: cause not shown"
description: "What is known of the one failure of the engine walk test's miss walker, what did not bring it back, and what to copy at the next one."
tags: [tests]
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T23:21:44Z }
touches: ["crates/mg-corpus-tests/tests/engine_walk_query.rs:walk_corridors"]
asks:
  - "Why does steps_by_the_engine fail with miss: stopped at 24.9?"
  - Is the engine walk test flaky under load?
  - What do I keep when an engine_walk_query walker stops elsewhere?
  - "Was the server's path for the walker miss ever different between runs?"
fingerprint: v2-579d0695eba84fe5
created: 2026-11-30
author: augustaugur
---
The walker `miss` of `steps_by_the_engine` (engine_walk_query.rs) failed once, in a whole suite on 3de409fa on 2026-11-30 at load about 15: it ended at (57.600, 24.900) where it otherwise ends at (57.400, 26.000) (bound 26), going there from its first half second and standing there to the end. Repeated 116 times with the same test binary without a failure: 10 alone, 24 under 48 busy loops (load about 60), 80 as 16 servers at once, the engine group twice. The failed run's module, probe and walkmesh were byte for byte the good runs', its ticks normal. Not shown: the cause. Ruled out as sufficient: load, many servers at once, a different input.

At the next failure, copy the scratch folder engine_walk_query_steps whole before any run empties it, and the kept engine_walk_query_steps_failed_PID.log beside it. Don't widen the bound: the walker was held at another place, not stopped short.
