---
type: Gotcha
title: "A body part's text skin of the body's bones is bound by name; aafcb4df had stopped drawing it"
description: "Why an ASCII body part whose skin names only the skeleton's bones was drawn until 2026-10-29 and not after, and how it is bound since."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T04:45:27Z }
touches: [crates/mg-preview/src/text_skin.rs, "crates/mg-mdl/src/lib.rs:NamedBones"]
asks:
  - Why is an ASCII skinned chest part not drawn in Moonglow or the viewer?
  - How does the game bind a text skin in a body part?
  - "What is Skin::named for?"
  - Is the bind pose of a text body-part skin confirmed in the client?
fingerprint: v2-2976c22fa6f29076
created: 2026-11-30
author: augustaugur
---
The ASCII reader drops bone names the model has no node of, so such a part's skin has no bones; aafcb4df (GpuModel::new empties a skin of no bones, right for c_wings2) then took the body parts the client draws. The without_skins unit test looked at the render flag only and missed it: test the index count or bounds of what is drawn. The client reading of 2026-10-11 (plain mesh where it hangs) could not tell a plain mesh from a skin bound to the skeleton: its one bone, torso_g, is the hang node. nwn-mdl-spec MDL-SKIN-010/-012/-014: bound by name to the creature's skeleton at first draw. Skin::named (kept only when the skin has no bone of its own) and text_skin::bound turn it into the compiled-against-skeleton form. Not seen in a client run: bending, the bind pose (rest is taken), mixed bones, the part alone, heads (spec: own tree).
