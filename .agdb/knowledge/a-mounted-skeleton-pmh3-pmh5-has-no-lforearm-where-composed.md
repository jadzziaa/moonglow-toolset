---
type: Fact
title: "A mounted skeleton (pmh3, pmh5...) has no lforearm; where Composed put a rider's shield by version"
description: "Why Moonglow draws no shield on a rider, and how held_items measures held items, scale chains and tails without a client."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T00:10:41Z }
touches: [crates/mg-preview/src/compose.rs, crates/mg-corpus-tests/tests/client_render/held_items.rs]
asks:
  - "Why is a mounted creature's shield not drawn?"
  - Which phenotype skeletons have the lforearm node?
  - "How do I measure a held item's pose apart from the body's idle motion?"
fingerprint: v2-aa2bbabd010893f4
created: 2026-11-30
author: augustaugur
---
Stock p?{h,e,d,o,a,g}3 and p?h5 skeletons have lforearm_g and lforearm_h but no lforearm; jousting pmh6/pmh8 have it. Composed (97faa6b9, v1.9.0) draws no part whose node the base lacks; up to v1.8.0 such a part stood at the model's origin (on the ground), never on the arm. held_items.rs paints the items flat magenta/green by override textures and takes pixels painted with the item and not with it destroyed: the body's motion adds none. MG_HELD_CLIENT=1 runs the client; MG_HELD_REPLAY reads a run's pictures again.
