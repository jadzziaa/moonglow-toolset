---
type: Fact
title: "A mounted skeleton (pmh3) has no lforearm, so Composed draws no shield on a rider"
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
Stock pmh3 (a mounted human man's skeleton) has lforearm_g and lforearm_h but no lforearm; pmh0 has lforearm. Composed (97faa6b9, first in v1.9.0) draws no part whose node the base lacks. held_items.rs paints the items flat magenta/green by override textures and takes pixels painted with the item and not with it destroyed: the body's motion adds none. MG_HELD_CLIENT=1 runs the client; MG_HELD_REPLAY reads a run's pictures again.
