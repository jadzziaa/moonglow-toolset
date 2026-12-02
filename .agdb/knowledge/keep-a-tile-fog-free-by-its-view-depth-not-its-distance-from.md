---
type: How-to
title: "Keep a tile fog-free by its view depth, not its distance from the eye"
description: "How to place objects in a client comparison so the client's fog (always on) leaves them alone, given that both Moonglow and the client fog by planar view depth."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T10:22:57Z }
touches: ["mg_area::fog_from"]
asks:
  - "How far can a tile stand before the client's fog touches it?"
  - Is the fog by distance from the eye or by view depth?
  - Why does a tile 34 m from the eye stay unfogged?
fingerprint: v2-ac5f67c0ab380f2f
created: 2026-12-02
author: augustaugur
---
Moonglow and the client both fog by planar view depth (the client's inc_fog; Moonglow's WGSL shader likewise), linear, mixed in gamma space, from min(30 - FogAmount + camera - 20, FogClipDist - 1) to FogClipDist (mg_area::fog_from). So the test for 'no fog here' is the depth along the camera's view axis, not the eye distance: at the script's 20 m camera, pitch 65, a place whose deepest point is under 30 m of view depth is fog-free even where its eye distance is more. The tile run (Dec 2026) chose places by view depth (27.8 m at the deepest) and still found pixels the fog changed (standing geometry reaching deeper than the ground's corners): judge only pixels where every picture with fog equals its twin without (an unfogged mask), and prove it per region.
