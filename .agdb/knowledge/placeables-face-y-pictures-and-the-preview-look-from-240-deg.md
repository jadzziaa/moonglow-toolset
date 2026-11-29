---
type: Decision
title: "Placeables face -Y: pictures and the Preview look from 240 degrees"
description: "Why thumbnails and the Preview see a placeable from yaw 240 (−Y) and a creature from 60 (+Y), how it was settled against the client and Aurora, and which TDoD models are turned in their content."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T08:42:40Z }
touches: ["crates/mg-ui/src/model_view.rs:front_yaw", "crates/mg-ui/src/model_view.rs:thumbnail_yaw", crates/mg-ui/src/appearance_gallery.rs]
asks:
  - "Why do palette thumbnails show a placeable's back?"
  - Which way does a placeable model face at Bearing 0?
  - "Is a backwards TDoD placeable picture Moonglow's fault or the model's?"
  - Which camera yaw does the Preview open on for a placeable?
fingerprint: v2-70a8de1e6c190cfe
created: 2026-11-29
author: augustaugur
---
Settled 2026-11-29 (owner's report: the Palette's Gallery showed TDoD's Manor: Bench 01 and Camp: Castle Chair 01, and stock thrones and chairs, from behind).

- Convention: creatures face +Y; a placeable at Bearing 0 faces −Y. The game client (a scratch module, thrones and chairs placed at Bearing 0, camera SetCameraFacing 90 looking north) shows their fronts; Aurora's Placeable Properties preview shows Throne, Throne - Good and Throne, Wood from the front; Aurora's area arrow for a new placeable points south. Moonglow's area view and placement ghost already matched the client (they draw by Bearing).
- The fault was Moonglow's: thumbnails (`draw_composed`, `usual` 60 degrees) and the Preview (`ModelView::open`, 60) looked from +Y for everything. The `best` side heuristic (vertex normals, x1.5) happened to flip some (Throne - Good, the evil throne) to the front, so stock looked mostly fine and the bug hid.
- Fix: `front_yaw(placeable)` 240 for placeables, 60 otherwise; `Source::is_placeable` (UTP resource, placed placeable, Appearance{UTP}); `Pictured::Placeable(mdl)` for placeables.2da rows' models (Appearance Gallery, the Appearance row's hover picture), since an MDL alone can't tell. Light turned by yaw − 60 so the seen side is lit (ModelView keeps `lit_from`). Doors, items, tiles untouched (no evidence). No disk cache of thumbnails exists (memory only), so nothing to version.
- TDoD content: `dd_mem_bench1` is modeled facing −X (mgv --yaw 180 shows its seat); a sample of 137 TDoD benches/sofas from −Y found seats with backs turned a quarter (dd_mem_bench1, dd_mtw_bench1, dd_mch_chabechbe, dd_mch_chbebrch), backless benches modeled along Y (dd_dme_bench, dd_hvl_bench, dd_lhp_bench1/2, dd_w3g_benchinn/2, dd_wpk_bench, dd_fge_bench1, dd_mca_tablbenc2/3, dd_w3g_wheelbenc), and BG3 pieces lying flat (dd_bg3_sofa731/733/735, bench665/789/791). The castle chair dd_wca_caschava1 is conventional.
- Watch out: `mgv render --view front` already uses −Y for placeables; for a bare model prefer `--yaw=-90` (note the `=`, a leading minus is read as a flag otherwise).
