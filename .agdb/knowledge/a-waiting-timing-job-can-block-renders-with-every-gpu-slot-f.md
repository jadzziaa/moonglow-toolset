---
type: Gotcha
title: A waiting timing job can block renders with every GPU slot free
description: How to tell quiet gate contention from GPU slot exhaustion or a busy display.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-28T09:17:18Z }
touches: [crates/mg-lock/src/quiet.rs, tools/locks.sh, docs/locks.md]
asks:
  - Why is a headless render waiting with free GPU slots?
  - Can a waiting benchmark block renders before it starts?
  - Will increasing the slot count unblock a quiet gate?
fingerprint: v3-0fdd6e393fafbc25.f14137dbc15490c9/94358b83ef69d7a9/c575f2a0a765c0b7.fe84aa9f27925555.87476e89a2a2c779
created: 2026-12-28
author: August
---
The exclusive timing request takes quiet.gate before waiting for active shares. New display and GPU jobs stop at this gate even with every GPU slot free. A display holder on its own allows headless GPU holds. An optional measurement can retry with a zero wait, dropping the gate each time. Keep writer priority for required timings. Verified with isolated locks, a live shared holder and the installed tools.
