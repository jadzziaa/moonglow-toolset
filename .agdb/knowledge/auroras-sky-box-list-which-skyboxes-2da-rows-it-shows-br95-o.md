---
type: Fact
title: "Aurora's Sky Box list: which skyboxes.2da rows it shows (BR95); oversize sky textures on an 8192 device"
description: "What Aurora 8193.37's Customize Environment Sky Box lists of skyboxes.2da (read on the oracle with an authored table), and why TDoD's skies were white tiles in Select Sky Box on the tests' device."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-09T23:00:29Z }
touches: ["crates/mg-rules/src/rows.rs:named_row", crates/mg-ui/src/sky_picker.rs, "crates/mg-render/src/texture.rs:upload", crates/mg-ui/tests/app/sky_box_list.rs]
asks:
  - Which skyboxes.2da rows does Aurora list in the Sky Box dropdown?
  - Why does Select Sky Box show empty or white tiles?
  - Does Aurora sort the sky box list or show STRING_REF names?
  - "What happens to a texture larger than the GPU's max texture size?"
fingerprint: v2-73a58c1db83d1a86
created: 2026-12-09
author: augustaugur
---
Read 2026-12-09 on the oracle (Aurora 8193.37), an authored skyboxes.2da in the oracle userdir's override (Aurora reads it; removed after), captures in ~/.local/share/moonglow-oracle/captures/skybox/ with the table (skyboxes-edge.2da).

## Aurora lists
- Each row with a STRING_REF: its text; 0 shows 'Bad Strref'; one no talk table has shows 'BadStrRef(16777216)' (even with LABEL ****).
- Else each row with a LABEL, with models or not ('Reserved', a row of the label alone).
- Leaves out a row whose LABEL is **** or "" and that has no STRING_REF, whatever models it names (padding rows like TDoD's 7-99).
- Sorted by name: '(None)' is first only by the sort; a '-' label came before it.

## Moonglow
- GameData::named_row already leaves out the same rows: BR95's 'empty entries' were not reproduced in the list (game table, TDoD's tdod_top table, authored edge tables, a 90-row table). The owner's rulings (2026-12-09): SB-1 A, the Sky Box list and Select Sky Box sorted as Aurora sorts (sky_picker::sorted: folded, '-' and apostrophes passed over, whatever the length; other lists keep ORDERED_CHOICES); SB-2 A, an unknown custom StrRef with a **** label stays dropped, not 'BadStrRef(N)'.
- Select Sky Box: a named row with no model was an empty tile like (None)'s; now Picture::Missing ('No picture'). Row 0 stays empty.
- TDoD's skies (tdod_sky.hak, _b textures 16384x2048 DDS) were white tiles: test devices have max_texture_dimension_2d 8192 (the app's window asks for the adapter's, 16384 on radv), and try_upload refused anything over the device max before upload's own texture-limit step-down. Now the device max joins the limit: the first stored level within it, else halved.

## Watch out
- Driving Aurora: the recovery question (answer Yes), Ctrl+O and type the module name, right-click the area > Properties > Visual > Customize Environment; the Sky Box combo opens scrolled to the chosen row, so scroll up to see rows sorted before it.
