---
type: Decision
title: "A client run takes its pictures when the camera check passes, not at fixed times"
description: "Why the tile run's client pictures are tried from MG_READY and taken only where the cards are where the camera has them, with a void timeout."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-02T10:22:50Z }
asks:
  - When should a client test take its screenshots?
  - "Why were run A's first two pictures void?"
  - How does the tile run decide a picture is ready?
created: 2026-12-02
author: augustaugur
---
Decided 2 Dec 2026 (design 5's amendment (b); code on branch tile-order-run, tile_bucket.rs's take_passing and run_client).
- Run A took pictures at fixed times (3, 8 and 15 s after MG_READY); pictures 0 and 1 were void by the camera check, the area still being drawn in (INFERRED).
- The rule: from MG_READY a picture is tried every 0.5 s; a try is taken only where the camera check passes on the reference cards (at least 4 of 6, each within 2 px of where the asked camera has it); three such pictures, or the run is VOID at 60 s. Every try is kept (try_<ms>.png) and logged, the pictures taken copied to client_<i>.png; a replay folder of tries goes through the same rule, which is how the rule is shown working with no client (a failing-then-passing case and a timeout case).
- Design 5's frozen day run took its three pictures this way.
