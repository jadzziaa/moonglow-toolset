---
type: Gotcha
title: Two isolated path deviations in steps_by_the_engine (miss and step_001)
description: "What the two path failures showed, how the same binaries behaved on repeat runs and which evidence to save before rerunning."
tags: [tests]
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-13T15:20:52Z }
touches: ["crates/mg-corpus-tests/tests/engine_walk_query.rs:walk_corridors"]
asks:
  - Why did steps_by_the_engine stop step_001 at 23.3?
  - Why did miss stop at 24.9?
  - Is the engine walk test flaky under load?
  - What do I keep when an engine_walk_query walker stops elsewhere?
fingerprint: v2-904676679cfa24d5
created: 2026-11-30
author: augustaugur
---
On 2026-11-30 the walker `miss` stopped at (57.600, 24.900) in a whole suite on 3de409fa at load about 15. It followed a different path from the first half second. The same binary reached (57.400, 26.000) in all 116 repeats, including 10 alone, 24 with 48 busy loops (load about 60), 80 on 16 servers at a time and two engine group runs. The ticks looked normal. The module, probe and walkmesh matched byte for byte.

On 2026-12-13 `step_001` started at X 45.800, moved to 45.670 in half a second and stopped at (45.400, 23.300) by sample 4, where it remained through sample 40. The other seven walkers reached their usual endpoints. Workspace tests ran at the same time as the release corpus. The exact load is unknown. All three repeats with the same binary held X 45.800 and reached Y 24.000. The failed run's module, walkmesh, probe source and bytecode matched all three repeats.

The two paths differed early. A longer wait or a looser bound would hide that difference. The cause is unknown. Before rerunning, copy the entire `engine_walk_query_steps` scratch folder and its adjacent `engine_walk_query_steps_failed_PID.log`. Record the revision, executable digest, load and concurrent work. Compare the first divergent sample as well as the endpoint.
