---
type: Decision
title: "Walkmesh face past its vertices: kept as a zero-area stand-in for the AABB tree"
description: "Why mg-mdl's binary and text readers keep a walkmesh (aabb) face that names a vertex past the mesh's as a [v,v,v] face instead of dropping it, and why not a remap or a rebuild of the tree."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-05T10:26:38Z }
touches: [crates/mg-mdl/src/binary.rs, crates/mg-mdl/src/ascii.rs]
asks:
  - Why does mg-mdl keep a walkmesh face whose vertex index is out of range?
  - "Who reads an AabbEntry's face number in Moonglow?"
  - Why not remap or rebuild the AABB tree when a face is dropped?
  - What happens to a walkmesh with faces but no vertices?
fingerprint: v2-557b8c17a223d302
created: 2026-12-05
author: augustaugur
---
A walkmesh's AABB tree names faces by number. Review 5.16 PV1 made the compiled reader drop a face naming a vertex past the mesh's (the text reader already did), which left every later leaf naming the next face and the last leaf past the list (the test showed: a leaf names face 2 of 2). No Moonglow reader takes a face by a leaf's number (mg-area walk, mg-module ground, mg-render and mgv only match the variant; walk code iterates mesh.faces); only binary_write and ascii_write copy AabbEntry::face, so the stale tree reached the game through decompile, compile and binary writes.

Fix (third wave): on aabb nodes both readers keep such a face in place as [v,v,v] (v: one of its own in-range corners, else vertex 0; material kept); other meshes still drop it. The text reader inserts the stand-ins after the vertex merge (a [v,v,v] face inside the loop feeds beside/face_keys and changes how real faces merge) and keeps SourceMesh.faces in step (face_data_written goes by number). A walkmesh with faces but no vertices keeps no faces and an empty tree.

Not a remap: the writers take the tree's shape from face < 0 (an inner entry has two children after it), so a dangling leaf can neither become -1 nor be deleted without splicing its parent. Not a rebuild (compile::aabb_tree): it would throw away the file's own tree. Zero-area faces are safe for the readers: height_on guards |d| < 1e-9, ray_triangle guards det, and the walk query test a_face_with_no_area_changes_no_query holds it. Same idea as MDL-MESH-024 (degenerate walkmesh faces kept for the tree).
