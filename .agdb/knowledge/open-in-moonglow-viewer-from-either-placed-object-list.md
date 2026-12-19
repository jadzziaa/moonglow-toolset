---
type: Decision
title: Open in Moonglow Viewer from either placed object list
description: Where the module tree and Outliner share object menu eligibility and preserve the original instance through a filter.
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T09:39:37Z }
touches: ["crates/mg-ui/src/tree.rs:contents_ui", "crates/mg-ui/src/tree.rs:act_on_object", crates/mg-ui/tests/app/open_in_viewer.rs]
asks:
  - How does a filtered row open the correct instance?
  - Which placed objects can open in Moonglow Viewer?
  - Does viewing a hidden object reveal it?
fingerprint: v3-ecb3043fc3f6f501.5f60ff25fdc7fb48.f6f4418c048a30dc.ecd66fb2c01574b8/14141761acbed0a7/00e17e401ba7a743
created: 2026-12-19
author: August
---
Both lists pass the cached viewer_found through ContentKeys. Use the same single model-bearing target as Preview (creature, door, item or placeable), even on a read-only area. Multi-object operations omit it. The index in the row loop is the original GIT list index, not the filtered position. Queue OpenInViewer with Source::Instance at that path. Only Go, Select and Adjust reveal a hidden kind. The Unix tests use a stand-in script and check the Tag in the scratch blueprint, so no installed Viewer is needed.
