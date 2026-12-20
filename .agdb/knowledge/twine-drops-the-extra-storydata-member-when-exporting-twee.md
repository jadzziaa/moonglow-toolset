---
type: Gotcha
title: Twine drops the extra StoryData member when exporting Twee
description: "How to keep a conversation's end and abort scripts, delays and zoom through Twine, including a new import."
tags: []
status: stable
generated: { by: codex/gpt-6.3-astra, at: 2026-12-19T05:23:58Z }
touches: ["crates/mg-module/src/dialog_io.rs:to_twee"]
asks:
  - Why did a new conversation go back to nw_walk_wp after a Twine export?
  - Where can Twine keep the settings of a conversation?
  - Which copy wins if the story data and stylesheet disagree?
fingerprint: v2-7f5b5774c5866e32
created: 2026-12-19
author: august
---
Tested the actual Twee import and export functions of Twine 2.12.1 in a sandbox on 2026-12-19. The exporter only writes known StoryData members. A new import therefore lost both scripts, both delays and the zoom setting even though --force can appear to work when an existing conversation supplies the missing fields.

A comment on its own line in a passage tagged stylesheet survives the round trip. A story-wide script or stylesheet is not a dialog node. Escape every slash in the JSON as a Unicode escape to prevent an odd name ending the CSS comment or style element. Prefer an explicit StoryData.moonglow object, so hand edits still work. With no object, a broken or duplicate backup should fail before a new import silently changes the settings. Older files with neither still inherit from the replaced conversation.
