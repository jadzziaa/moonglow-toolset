---
type: Decision
title: Area sound previews keep the row and the playback role
description: "How to preview one Audio choice without replacing the area view's channels or confusing rows that resolve to the same file."
tags: []
status: stable
generated: { by: agdb/0.2.1, at: 2026-12-14T06:51:07Z }
touches: ["crates/mg-ui/src/area_props.rs:audio_choice", "crates/mg-ui/src/viewers.rs:following", "crates/mg-ui/src/audio.rs:play_sound_as"]
asks:
  - Why can a music preview play the wrong WAV instead of BMU?
  - How does Stop distinguish equal day and night sounds?
  - Which area plays in Edit Areas Together?
fingerprint: v3-4d66c3b2099e97b9.38beeab62b8d65c5.377b14646ea7eaa8.adbc353be81f5578
created: 2026-12-14
author: August
---
Area Properties plays one shot on Preview. Its default role, Other, would prefer WAV for music and give the wrong warnings. Use the field's role in mg_module::sounds::AREA_SOUNDS, including BattleMusic. Resolve the 2DA row as in the area view. Check file presence while drawing and open the sound only on demand.

The same file can appear on two buttons or in multiple rows. The player identifies the workspace, area selection, editor, field and row. The shared viewer follows that owner on the root pass clock and releases it when the editor disappears, the sound ends or another preview takes over. Edit Areas Together displays the first area's values, so preview those values without copying them to the others.

The area_audio_preview tests in crates/mg-ui/tests/app/areas.rs inspect the speaker's actual bytes, gain and channels.
