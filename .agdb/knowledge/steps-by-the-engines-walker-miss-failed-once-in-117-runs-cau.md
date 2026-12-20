---
type: Gotcha
title: Two isolated path deviations in steps_by_the_engine (miss and step_001)
description: What the two path failures showed and where the automatic snapshots save the inputs and paths for comparison.
tags: [tests]
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-19T04:55:48Z }
verified:
  - { by: codex/gpt-6.3-astra, at: 2026-12-19T05:15:23Z }
touches: ["crates/mg-corpus-tests/tests/engine_walk_query.rs:walk_corridors", crates/mg-corpus-tests/tests/engine_walk_query/evidence.rs]
asks:
  - Why did steps_by_the_engine stop step_001 at 23.3?
  - Why did miss stop at 24.9?
  - Is the engine walk test flaky under load?
  - What do I keep when an engine_walk_query walker stops elsewhere?
fingerprint: v3-0441667ce3294bd5.c9d897c2d38372b9.7f6354726a6531f0/110f3ca264b4ac52/1882ad18fbef1561
created: 2026-11-30
author: augustaugur
---
On 2026-11-30 the walker `miss` stopped at (57.600, 24.900) in a whole suite on 3de409fa at load about 15. It followed a different path from the first half second. The same binary reached (57.400, 26.000) in all 116 repeats, including 10 alone, 24 with 48 busy loops (load about 60), 80 on 16 servers at a time and two engine group runs. The ticks looked normal. The module, probe and walkmesh matched byte for byte.

On 2026-12-13 `step_001` started at X 45.800, moved to 45.670 in half a second and stopped at (45.400, 23.300) by sample 4, where it remained through sample 40. The other seven walkers reached their usual endpoints. Workspace tests ran at the same time as the release corpus. The exact load is unknown. All three repeats with the same binary held X 45.800 and reached Y 24.000. The failed run's module, walkmesh, probe source and bytecode matched all three repeats.

The two paths differed early. A longer wait or a looser bound would hide that difference. The cause is unknown. On December 18 a baseline and three serial private-server runs with the same four input hashes gave 41 samples each. For both walkers Y after half a second varied from 21.751 to 21.803, but neither X changed and the endpoints were Y 26 and 24. This did not reproduce or explain the two rare deviations.

A corridor assertion now saves a private sibling engine_walk_query_steps_failed_PID_TIME (or welds) under MOONGLOW_TEST_OUTPUT before a new run can empty the scratch tree. Keep it local because the server generates private user files. Compare paths.txt from the first sample onward, server.log, scratch/ and context.txt (checkout HEAD when available, test executable digest, pre-run input digests and Linux load and workload counts). Passing runs print input digests with --nocapture. No automatic retries. A simulated failure checks independent read-only files after removing the original scratch.
