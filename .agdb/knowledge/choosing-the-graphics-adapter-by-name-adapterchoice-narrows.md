---
type: Decision
title: "Choosing the graphics adapter by name: AdapterChoice narrows the list, pick_adapter picks in it"
description: "Why a named adapter is picked by Automatic's rules among those named, why a name of none is an error, and why wgpu's WGPU_ADAPTER_NAME is not used."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-01T02:10:12Z }
touches: ["crates/mg-render/src/backend.rs:pick_chosen"]
asks:
  - How does a program choose which GPU mg-render draws with?
  - Why is WGPU_ADAPTER_NAME ignored?
  - Why does AdapterChoice have no backend or power preference?
  - What happens when the named graphics adapter is not there?
fingerprint: v2-d6bb5df8868933ec
created: 2026-12-01
author: augustaugur
---
A name says the GPU, and one GPU is listed once for each backend, so the name must not win over the rules: "Radeon" would take OpenGL, or Vulkan on an AMD GPU on Windows. `pick_chosen` narrows the list (a whole name first, or "Radeon RX 9070" could never be chosen beside "Radeon RX 9070 XT") and calls `pick_adapter` on it. No match is an error with the list, never a fallback: who names an adapter measures on it or works around one. Only the name was asked for (Moonglow Client, two GPUs); `non_exhaustive` leaves room. `ScreenError` is a public enum others match on, so the message goes into `NoAdapter` rather than a new variant. `wgpu::util::initialize_adapter_from_env` panics without a match and skips the rules.
