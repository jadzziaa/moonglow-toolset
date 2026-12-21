---
type: Gotcha
title: Saved material floats take their width from the shader uniform
description: A Type 2 ShaderParams entry stores four floats even when a shader reads just one. The renderer needs the reflected uniform type to choose the right value.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-21T10:24:49Z }
touches: ["crates/mg-render/src/game.rs:param_value", "crates/mg-preview/src/lib.rs:shader_params", "crates/mg-render/src/game.rs:saved_shader_floats_follow_the_uniform_type"]
asks:
  - Why does a saved material float draw as zero even when the MTR default works?
  - How does Float1 reach a scalar uniform from ShaderParams?
  - Can I drop trailing zeros from a saved material vector?
fingerprint: v3-1cbedac68d72db5d.8d87b2ea0b062838.eb707375bccafacc.3e48efb9481a628e
created: 2026-12-21
author: august
---
The editor's **Vector** choice stores Type 2 with `Float1` through `Float4`. Keep all four in `mg_preview::shader_params`. Even a vector ending in three zeros can be a real color or direction.

In `mg_render::game`, `fill_member` passes the reflected member type to `param_value` for both plain and defaulted parameters. A scalar gets `Float1` and follows the existing numeric conversions. A vector keeps its components. Selecting by the number of stored values alone produced a vector for every Type 2 entry. The scalar writer skipped it, leaving a zero in the uniform buffer.

For a visual check, give a custom shader a nonzero MTR width. Compare a mesh using that default with one carrying an equal saved value and one carrying half the width. Check a real color vector in the same view. The renderer test `saved_shader_floats_follow_the_uniform_type` checks the bytes without a game install.
