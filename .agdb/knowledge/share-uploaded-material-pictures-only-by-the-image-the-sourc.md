---
type: Decision
title: Share uploaded material pictures only by the image the source resolves
description: How several materials can share a GPU picture without sharing their sorting or texture lookup rules.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T06:08:22Z }
touches: ["crates/mg-render/src/assets.rs:Assets::image_name", crates/mg-render/src/renderer/pictures.rs, crates/mg-render/src/renderer/kept.rs]
asks:
  - Why do several MTRs with the same texture0 take one upload?
  - Can two PLTs or map slots share a GPU texture?
  - Why must an old reader request keep its original era?
fingerprint: v3-4bd4d26a06cc9395.c4804df3051052e0.b36ec3f93fcd4313/a69821b15f493a10/a22b5f8b8822bbb1.086d1e2fbe3233cb/3176bab6b62c3669/b0af4ac68bff8159
created: 2026-12-19
author: august
---
The source must opt in. The resource manager uses the same image lookup for a name and for the load. Inferring the result from material() in the renderer is wrong when a provider prefers a texture with the material's own name. Keep the PLT choices and their lookup order, role, compression and texture limit in the identity. Cube maps stay separate. So does the mean used for sorting each material's own name.

One weak table per source serves both frame and worker reads. Bind it and the era to the request at enqueue time. Binding at worker startup can repopulate a cleared cache with an old request. The last name used sets the image's age. Charge it once and retire all its names together. In the shared_textures test, ten aliases plus the picture name give one read and one upload against eleven for separate images. Their pixels match.
