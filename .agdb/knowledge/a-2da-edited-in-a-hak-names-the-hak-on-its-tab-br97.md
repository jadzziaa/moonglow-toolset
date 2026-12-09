---
type: Decision
title: A 2DA edited in a hak names the hak on its tab (BR97)
description: "How a table tab edited in a hak is named and tipped (always 'key from hak:stem', tip 'key in the hak file.hak') and the title() trap in tabs::name."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-09T23:03:30Z }
touches: ["crates/mg-ui/src/tabs.rs:name", "crates/mg-ui/src/table_view.rs:hak_label"]
asks:
  - How does a 2DA tab opened from a hak get its name?
  - Why does the tab name use d.key and not d.title()?
  - Which editors does the hak editor open in a tab of their own?
  - Why always name the hak and not only on a name clash?
fingerprint: v2-54a79ddcde3349c9
created: 2026-12-09
author: augustaugur
---
Only Tab::Table with Home::Hak changed (tabs::name, table_view::hak_label and hak_tip, tooltip in on_tab_button). Form follows ResourceCopy/ModelCopy: '{key} from {layer}', with the layer label hak:<stem lowercase>; always shown (existing precedent), clash-only was left as ruling option B. Trap: TableDoc has an inherent title() that appends ' *' when dirty; the SideDoc::title for TableDoc is the plain key. In tabs.rs, d.title() resolves to the inherent one, so use d.key. Other hak routes: View is inline in the hak editor, Open in Moonglow Viewer is another program, the Preview's open-model tab is Tab::Model of the load-order copy (same as from the module). The closing question (side_doc asked_about) and two unsaved haks ('New hak') or a/x.hak and b/x.hak still look alike.
