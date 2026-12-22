---
type: Gotcha
title: A soft break joins words in a manual link
description: How to preserve spaces in link text in the embedded User Manual and check the displayed wording.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T11:58:09Z }
touches: [crates/mg-ui/src/manual.rs, docs/manual/]
asks:
  - Why does the manual show Paintingplaceables without a space?
  - Can I wrap the label of a long Markdown link in the manual?
  - Why does a valid chapter link have two words stuck together?
fingerprint: v3-f79e82bbc50af27f.f7f1a463acbf05e7/5c99759469f49cb4/5b63f17a267e03eb.missing
created: 2026-12-22
author: august
---
Keep the label between [ and ] on a single source line. A soft break within it sends the space to the layout outside the link in egui_commonmark 0.26.0. The link still goes to its heading, so checking destinations alone misses this.

In the Areas chapter look at the links in The header. Splitting Painting from placeables produced Paintingplaceables. The same renderer joined words in all 63 split labels. Reflowing the labels kept their targets and produced the expected text in every case. The existing links_between_chapters_resolve test checks the source. If the renderer changes, try soft breaks with its CommonMarkViewer before dropping that check.
