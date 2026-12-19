---
type: Fact
title: A NUI text scroll press can fall between frames
description: "The client samples a held scroll button each frame, and list drawings wait for a whole row."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T08:25:08Z }
touches: ["crates/mg-corpus-tests/tests/client_render/nui.rs:reading_scrollbar_end_buttons", "crates/mg-ui/src/nui_view/preview/node.rs:end_button_scroll"]
asks:
  - Why did a text press scroll nothing?
  - How far does a held scroll button move a text or a group?
  - Does the client snap a list by row?
fingerprint: v3-faf56ac6808df1bc.e29c1da039956a4b.478666c610c6b23f
created: 2026-12-19
author: august
---
On the Linux workbench on 19 December 2026 the client saw neither 40 ms
press at 10 fps. At 30 fps it saw one for two frames and the text moved
four pixels. The other missed. Use MG_SCROLL_SET=kinds and
MG_HOLDS=0.04,0.30,0.30,0.84 in the client test. For a clear comparison
use MG_SCROLL_FPS=60 and MG_HOLDS=0.4,0.64. A passive X11 observer read
the pointer mask at each full window damage, counted presents and aligned
the content rows. The 300-high text moved 52, 80 and -78 pixels over
26, 40 and 26 frames. The group moved 48, 80 and -72 over 24, 40 and
24 frames. Lists moved in steps of row height plus four, 34 and 54.
The preview keeps fractions, uses elapsed time at 60 fps and scrolls
lists smoothly. Changing those two choices awaits the owner.
