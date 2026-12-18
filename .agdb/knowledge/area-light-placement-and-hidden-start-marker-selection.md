---
type: Gotcha
title: Area light placement and hidden start marker selection
description: Why a light needs the water ray and where Show must clear a selected start.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-18T06:50:27Z }
touches: [crates/mg-ui/src/area_view.rs, crates/mg-ui/src/area_view/header.rs, crates/mg-ui/src/area_tools.rs]
asks:
  - How does Add Light Here put a light above water?
  - Why can Q or E turn a hidden player start?
  - Where does Adjust Location drop a hidden start?
fingerprint: v3-ac76646cbd88eec9.66d8be5a925a54fa/38d3c2a014546ce1/1479a845a2a029e4.4e56ec3addfb5701/08faab6cf7a6df47/3f20b22af81b95c2.15cf4d810baf917d/23372115d4c6f64d/9e724b34e12a4d90
created: 2026-12-18
author: august
---
A lake's walkmesh is its bed. The Rural test has bed Z -3.4 and drawn surface Z -1. Raising the bed point by 1.5 m still puts a light under water. Recompute the surface intersection with AreaView::afloat_at using the pointer that opened the menu or the palette click. This corrects X and Y at an oblique angle too. Only the light submenu uses this new point, including its custom light draft.

The current area is temporarily outside app.area_views while drawn. Apply retain_shown_selection both there in the header and in share for the other views. The Start is separate from selection. Hiding it also drops its drag and clears its Adjust Location target. Clicking the row explicitly shows it again.
