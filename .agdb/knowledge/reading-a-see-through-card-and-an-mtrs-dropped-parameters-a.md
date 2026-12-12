---
type: Gotcha
title: "Reading a see-through card and an MTR's dropped parameters: a two-tone backdrop, a black spec map"
description: "Why item 6's B reads veils over a two-tone backdrop (a flat one leaves the blend ratio unknown) and why D's positive control uses a black specular map (a white one hides dropped parameters)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T15:21:53Z }
touches: [crates/mg-corpus-tests/tests/client_render/item6.rs]
asks:
  - "why can't a card's alpha be measured over a flat backdrop?"
  - "why does item 6's P5 use a black specular map and not a white one?"
  - what did the client draw for the lava DDS with the rippling TXI?
  - "why did Moonglow's kept and dropped MTR predictions not differ for a NormalAndSpecMapped card?"
fingerprint: v2-571d4469fb9f1953
created: 2026-12-12
author: August
---
Two traps met building item 6's start 2 (client_render/item6.rs):

- A card blended over a flat backdrop can't be read for its ratio: p = a c + (1 - a) g is one equation per channel and four unknowns, so any a fits with its own c (start 1's L0, (78, 78, 190) over (28, 27, 251), fitted every a from 0.24 to 0.95). B's backdrop is therefore bands of two saturated tones (B_BANDS, B_TONES), each tier's cards over both, and veil_fit pools the ground's slope over the channels (a = 1 - slope). Taking c as neutral on start 1 gave a 0.49-0.50 and c 128 for L0, L4 and F0: the client seems to draw the lava DDS under its TXI (less any group but distort) as mid-gray at half alpha. K3, our own gray TGA at alpha 128, is the control (Moonglow: a 0.502, c 130).
- In the game's inc_material, Specularity > 0 wins; else, with a specular map bound (texture2 under a render hint), specularity is the map's red channel and roughness mix(fGeneratedRoughnessMin, Max, (1 - spec)^2). A white map gives a card with its parameters dropped specularity 1 and roughness 0.125/0.175, against the kept 0.1: Moonglow's kept and dropped predictions were 0 px apart (2 levels at most). A black map (D_SPECULAR) gives the dropped card specularity 0, roughness 0.55: all of P5's 10,140 px decidable.
- The stock slots' order (Renderer::slots, STOCK_SLOTS 6): diffuse, normal, specular, roughness, height, self-illumination; without a render hint the stock programs read only texture0.
