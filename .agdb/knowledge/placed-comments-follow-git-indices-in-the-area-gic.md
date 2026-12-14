---
type: Decision
title: Placed comments follow GIT indices in the area GIC
description: "How instance notes, object moves, plugin replay and Cancel preserve area metadata."
tags: []
status: stable
generated: { by: agdb/0.2.1, at: 2026-12-14T12:08:08Z }
touches: ["crates/mg-edit/src/comments.rs:prepare", "crates/mg-ui/src/blueprint/mod.rs:instance_comment", "crates/mg-plugin/src/runtime.rs:apply_all", "crates/mg-area/src/reshape.rs:rotate"]
asks:
  - Where does a placed object keep its comment?
  - Why does a plugin edit of GIT also change GIC?
  - How do rotation and resize keep sound comments on the correct object?
  - How does Cancel restore a missing or short area comments file?
fingerprint: v3-fba4c48cce70186d.f72e6cdac7270cf2.f8be6702aa8af1ca.f3bbe37682453a05.294530ac5c3b2557
created: 2026-12-14
author: August
---
The nine top-level GIT lists have parallel GIC lists by index with the same struct IDs (mg-schema generated gic.rs). A stock scan found exact alignment in 986 matched areas and 476 GITs without a GIC. Encounter rows can be empty. Sound rows have PlayInToolset as well as Comment. Preserve the whole row. A legacy field on the GIT, a blueprint comment and an inventory item are separate.

Expand only forward Workspace commands. Inverses already include both documents. An explicit parallel list owns its changes. Preserve the plugin runtime's individual calls in the replay. Prepending the net list change to a batch that writes A then removes A writes to B. Ambiguous raw edits need explicit companion list edits or separate commands.

Rotate changes fields at the original index. Two otherwise identical sounds exchanging positions look exactly like a permutation. Resize removes cut indices before translating survivors. The clipboard and prefabs carry rows even after Cut. Cancel reverses fields and discards only unused generated padding. An outside replacement invalidates paired history and the affected Cancel notes.
