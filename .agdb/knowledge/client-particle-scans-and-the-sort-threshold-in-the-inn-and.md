---
type: Decision
title: Client particle scans and the sort threshold in the inn and marsh
description: A bound on caching particle metadata and a check on the apparent thread cost in the two small client scenes.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T12:08:40Z }
touches: ["crates/mg-area/src/scene.rs:particles_with", "crates/mg-render/src/renderer.rs:SORT_APART"]
asks:
  - How much would caching emitter lookups save?
  - Does the marsh start the separate sort worker?
  - Why is time in thread scope not time spawning a worker?
fingerprint: v3-730b4f594eed3011.16f99f6381e9a3fb.0dddf0ee400dfcf5
created: 2026-12-19
author: august
---
On December 19 the release client_scene_counts probe at 60 frames after 144 to settle reported 190 solid game draws in the inn and 246 in the marsh. Neither reached SORT_APART (2048). With both shadow settings off there is no plan to spawn either. The mesh loop also runs inside the scope. Removing the scope loses overlap in the toolset's large scenes.

The scan ratio in client_scene_counts counts work units, not elapsed time. For a timing bound, instrument particles_with around the kept emitters, nearest list, animation keys and flames. Sum those four durations per frame before taking the median. Three separate quiet holds with 600 release frames each gave 4.74–4.82 µs in the inn and 6.56–6.66 µs in the marsh including timer overhead (20 ns median for an empty timer). The whole function took 25.31–25.38 and 194.58–197.92 µs respectively. Do not credit the larger total to caching these scans. Simulation and camera-facing quads still change. See the settled section of docs/deferred.md.
