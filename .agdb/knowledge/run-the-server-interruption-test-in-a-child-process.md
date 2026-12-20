---
type: Gotcha
title: Run the server interruption test in a child process
description: Why the parallel Linux server tests could leave SERVING nonzero during the Ctrl+C simulation and how to test nested restarts independently.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-19T21:58:23Z }
touches: [apps/mg/src/serve.rs]
asks:
  - Why did the nested Ctrl+C test still see a server after dropping every guard?
  - What else uses the process-wide SERVING count in CLI tests?
  - Why does the Ctrl+C simulation run this binary again?
fingerprint: v3-68268772913f1f7f.553539646f21353e/c26ded7133395374/eb5858f07cd759f3
created: 2026-12-19
author: august
---
The CLI test that checks which environment a module gets starts a stand-in server on Linux. It enters the production `serve` loop and holds a `Serving` guard. When that test runs in parallel with the nested Ctrl+C simulation, the process-wide count can remain positive after the simulator drops its own guards. The simulated interruption can also end the other test's server. A Linux CI run on December 19 caught the first failure.

Keep the simulated signal and count assertions in one child process. Run the test binary with its exact test name and a marker in the child's environment. Check that the child passed one test. A successful exit alone can mean that the name matched nothing. This preserves the shared count and the sticky interrupt across real restarts.
