---
type: Gotcha
title: Journal moves must carry pending text and talk table questions
description: A move can reach the workspace in the frame a journal field loses focus. The displayed question and any waiting edits can still refer to the old row.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2027-01-01T22:15:33Z }
touches: ["crates/mg-ui/src/journal_view.rs:held_places", "crates/mg-ui/src/journal_view.rs:retarget", "crates/mg-ui/src/talk_typed.rs:retarget"]
asks:
  - Why did the neighbor get my journal text after Move Up?
  - How do pending talk table answers follow a journal entry through a move?
  - How can journal reordering preserve duplicate entry IDs?
fingerprint: v3-b3b4a2dd18c207e9.e453cc8ff11ea052.6bf4e680447b02d1.9d471a5f2d7f20d4
created: 2027-01-01
author: august
---
Move the adjacent struct around the selected one with RemoveItem and InsertItem in the same command. Replacing the list from the frame's old snapshot can discard a text edit made as the pointer left the panel. The entry ID and quest tag belong to the builder. They need not be unique.

Follow the actual paths through the command for the selection, expanded quests, text buffers, open talk table question and waiting commands. After deleting an entry drops its question, the next command can already be back in the action queue when another edit moves its target. Follow queued answers before resuming any others to avoid moving one twice.

Test two entries with the same proposed text, move one before the first answer, use the existing line for the first entry and keep the other text in the file. Check each entry by its stored ID.
