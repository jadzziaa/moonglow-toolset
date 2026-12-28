---
type: Decision
title: Develop dependency fills are separate from CI verification
description: "How to preserve six dependency caches when tested promotions skip every Rust job, and how to tell whether a partial hit saved work."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T11:00:01Z }
verified:
  - { by: agdb/0.3.0, at: 2026-12-28T11:16:13Z }
touches: [.github/workflows/cache.yml, .github/workflows/ci.yml, tools/ci/report.py, tools/ci/clippy.sh]
asks:
  - Why did a successful develop promotion save no caches?
  - Why did a partial restore compile every package again?
  - "How do I compare cache transfers, runner time and time to first failure?"
fingerprint: v3-3ccb3ef2f78a4ca5.216ab43fc98ea474.e4660c9951dc53d3.0f3f03d103c4f72b.981aa969dd2b5b13/491169785ebfde56/09bfacb0b86d4a85
created: 2026-12-28
author: august
---
Only successful push runs of ci.yml can supply an earlier test result. Keep cache fills in their own workflow. A successful cache-only run of ci.yml would let the next push skip verification. The promotion checks require the current trusted develop SHA and the actual skipped matrix jobs. A full run already wrote its dependencies.

Use the action’s lookup-only mode with saving disabled, then restore on a miss. A matching key can appear between those steps. Build only if the restore also misses. Keep job IDs, Rust components, Cargo environment, runner labels, features and commands aligned. The stable compiler can change without a manifest edit.

In test jobs 50610734967 and 50805424327 on Windows the same inexact key pair compiled 75 and 406 packages. The action prunes old target entries on partial hits. In 52249278561, after develop rebuilt all six caches, each test job compiled 41. Use tools/ci/report.py to count actual compiles and include the fill run when measuring costs. Runner time varies independently.
