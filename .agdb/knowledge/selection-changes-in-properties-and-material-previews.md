---
type: Gotcha
title: Selection changes in Properties and material previews
description: "What distinguishes selected-object identity in the preview scheduler, area headers, and multi-object tabs."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T09:08:00Z }
touches: [crates/mg-ui/src/preview_values/target.rs, crates/mg-ui/src/tabs.rs, crates/mg-ui/src/blueprint/scale.rs]
asks:
  - Why do 5000 selected objects make an idle frame expensive?
  - When should a reordered selection rerun a shader provider?
  - How does a multi-object Properties tab follow a GIT edit?
fingerprint: v3-9940ff6a4cdd7d9f.3ac7eab76e3865d4/2a40a3146cbd111f/9f2e60fd1d5d8e4c.b110f69667638853/c20e94571b5a3495/d534514899b59234.53fb86ab39c8bed1/a035c51c6c7b2815/00acceb02708014d
created: 2026-12-22
author: august
---
Providers see selected membership, even for a model whose area is behind another tab. Reordering the same objects must leave that input unchanged. Use the same per-kind membership masks as the area view. Cache the header note by its own selection and provider answer version because the header can draw before the scene.

Properties does care about order. The first object supplies its fields and the list can span several areas. The tab's immutable paths are hashed when formed and compared in full on a hit. Replacing the list after edits or Undo also replaces the cached hash. Never use only the length or first path for equality. The Scale controls need transforms and static flags on redraw, not a copy of every object and inventory.
