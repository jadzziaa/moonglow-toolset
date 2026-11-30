---
type: Gotcha
title: "Client order tests hold Moonglow to a generated record, tell a card not drawn from drawn first"
description: "How client_render's batch9 tiles and batch10 tests are held to the client's recorded draw order, how the record is generated, and why a missing card would read as drawn first."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-30T00:46:18Z }
touches: [crates/mg-corpus-tests/tests/client_render/batch10.rs, tools/nwclient/see_through_table.py]
asks:
  - Why did the batch10 see-through client tests fail?
  - "Where is the client's recorded order of see-through cards kept and how is it made?"
  - How do client readings tell a card not drawn from one drawn first?
  - What does replaying client pictures need besides client.png?
fingerprint: v2-502665c7f7da4770
created: 2026-11-30
author: augustaugur
---
Client order readings (client_render batch9, batch10) hold Moonglow AND the client picture to see_through_client.txt, never to the old predictions.
- The table is generated: tools/nwclient/see_through_table.py with the five client runs' logs (not in the repository); it names each log and its sha256 and refuses a replay log. Do not type entries.
- The mixed-pixel count cannot tell "nearer first" from "a card not drawn" (both 0; it passed pair 16, Shaders off, whose water is a dark card,): batch10::drawn counts each card alone in the half the other does not cover; reading() gives ? under DRAWN.
- A known Moonglow difference is a Known entry by side and pair; it fails when Moonglow becomes as the client, so a fix has to remove it.
- A replay needs the client log beside client.png (client_screenshot copies it and gives up without it). A log rebuilt by hand must carry [rebuilt in its MG_PC line; the test then says so and never "the client log".
- Keep the log with every client picture: batch9 has 38 pairs (computed 24+10+4) with neither left, unreplayable.
