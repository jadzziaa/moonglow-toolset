---
type: Gotcha
title: First Conversation needs the player before a one-line greeting ends
description: "In a replyless NWN:EE greeting, GetPCSpeaker loses the player between the condition and the end script. Quick Scripts counts a visit at the end."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2027-01-01T22:00:14Z }
verified:
  - { by: agdb/0.3.0, at: 2027-01-01T22:08:29Z }
touches: ["crates/mg-ui/src/dialog_view/quick.rs:first", "crates/mg-ui/src/dialog_view/quick.rs:finish"]
asks:
  - Why does a first greeting repeat when no reply follows it?
  - When can a conversation script use GetPCSpeaker?
  - Why does the First Conversation condition store an object before the end script runs?
fingerprint: v3-c3b2aebc070109ab.94c1f8f08445aee9.519cf956b8b783bc
created: 2027-01-01
author: august
---
With ActionStartConversation in a scratch module, the game supplied the player to StartingConditional. With no replies it returned OBJECT_INVALID from GetPCSpeaker in both the line action and the normal end script. GetLastSpeaker was invalid too. With a reply the player was still valid at the end.

Keep the pending player on the conversation owner for the replyless case. Mark a visit only in the end script so checking a condition cannot consume the first visit. The flag belongs to the player, conversation and owner. Check a first greeting, a return to that owner and a new owner with the same dialogue. The expected choices are first, return, first. Test the compiled scripts in the game. The editor's Test window lets the builder choose which conditions pass.
