---
type: Decision
title: "Save As in the conversation editor: what it does to the original"
description: "What Aurora's conversation Save As does, and how Moonglow leaves the original conversation when its editor moves to the copy."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T12:14:46Z }
touches: [crates/mg-ui/src/dialog_view.rs]
asks:
  - Does the conversation editor have a Save As?
  - "Why does Save As revert the original conversation's edits?"
  - What does Aurora do on Save As to an existing conversation name?
  - Which editors lack Save As?
fingerprint: v2-fe4137ad20ebdaf2
created: 2026-12-12
author: August
---
Aurora 89.8193.37 (oracle, 2026-12-12): toolbar Save As (no key) opens Save Resource, name filled in and cut to a ResRef, asks 'already exists... overwrite?', the editor becomes the copy, the original stays as saved. Moonglow's edits go into the workspace as typed, so Moonglow::save_conversation_as copies, then sets the original back with the window's Cancel command; where the module was saved with the window open (WindowChanges::saved) it sets the saved bytes back instead, or the next module save would undo what is on disk. One Undo step. Undo and Redo move the editor between original and copy (dialog_view::SavedAs, by step of Undo, with the window's Cancel record). One only looked at is copied from the workspace's document. The owner ruled the overwrite stays a warning, as Save Script As. NameWindow::own prefills without a taken warning.
