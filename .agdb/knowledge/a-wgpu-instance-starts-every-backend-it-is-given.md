---
type: Fact
title: A wgpu instance starts every backend it is given
description: "Issue 69: making a wgpu Instance initializes each backend in its Backends (wgpu-core try_add_hal), so Windows OpenGL loads the display GPU's GL driver before any adapter is picked; Moonglow's instances therefore get backends from mg_render::backend::instance_backends (WGPU_BACKEND, else the Options choice alone if it has an adapter, else platform backends, GL only when those have no non-software adapter)."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T11:26:54Z }
touches: [crates/mg-render/src/backend.rs, crates/mg-ui/src/lib.rs, crates/mg-render/src/gpu.rs, crates/mg-render/src/present.rs]
asks:
  - Why did Moonglow crash at startup in atio6axx.dll on a hybrid AMD/NVIDIA laptop even with Direct3D 12 chosen?
  - "Which backends does Moonglow make its wgpu instance with, and when is OpenGL included?"
  - Why does choosing a backend in Options not help if the instance still lists other backends?
  - Why is adapters_of cached per process?
fingerprint: v3-d09e7531314d4eaa.99458095bb478a79/8c5b2ef1787c546e/b0490ea27510f1ac.1d285ed30e1d0340/3abbb4b1fc6bd802/585ec36bbb810b71.669d23b24ffd8fe1/2414e73c0a07e601/4067bfc02dba20e4.6d6fd276f8213c77/b21fd85a3ce61dbc/9b664a672e42cc51
created: 2026-12-12
author: August
---
## Decided
- Instance backends come from `mg_render::backend::instance_backends(env, wanted, platform, adapters_of)`, used by the window (`mg_ui::graphics_setup_for`, with the Options choice), `Gpu::headless` (`headless_pick`, reusing the last enumeration) and `present::instance`. The separate Viewer window at its 5.31 pin used egui's default, not `present::instance`. The Viewer command line used `Gpu::headless`.
- For `mg nui render --backend`, `AdapterChoice::headless_backends` restricts enumeration to the requested backend. A recognized `WGPU_BACKEND` wins. Without either, keep Automatic and do not read the Options file. Only the window falls back after an explicit backend is missing.
- Order: `WGPU_BACKEND` as is (GL allowed); else the chosen backend alone if it has any adapter; else the platform's backends; GL is added only when no platform-backend adapter is a non-software one (exactly when `pick_adapter` could take GL).
- In the window, a chosen backend with no adapter still falls back to Automatic (`Pick::missing`), since the instance then has the platform's backends.

## Why
- wgpu-core `Instance::new` calls `try_add_hal` for each requested backend; wgpu-hal `gles/wgl.rs` `init` loads `opengl32.dll` and `wglCreateContext`, which loads the vendor ICD (AMD `atio6axx.dll`). Selecting the backend in `native_adapter_selector` is too late. Proven by reading code; not reproduced (no hybrid Windows laptop on the bench).

## Watch out
- Narrowing to the chosen backend: if its adapters exist but none can present to the window, there is no fallback to another backend any more (the selector gets only that backend's adapters). `WGPU_BACKEND` is the way out.
- `adapters_of` is memoized per `Backends` for the process (0.1-0.3 s an enumeration on RADV), because every UI test window calls `graphics_setup`.
