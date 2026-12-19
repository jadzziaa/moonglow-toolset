---
type: Decision
title: TRUE and FALSE share the script Keyword color as exact identifiers
description: "The live and whole-source script views color the two uppercase constants through script_view::element without changing tokenization."
tags: []
status: deprecated
generated: { by: agdb/0.3.0, at: 2026-12-18T06:37:44Z }
touches: ["crates/mg-ui/src/script_view.rs:element", "crates/mg-ui/src/script_layout.rs:line_job"]
asks:
  - Why are TRUE and FALSE the Keyword color?
  - Where do boolean constants get their colors after an incremental edit?
  - Do JSON_TRUE and JSON_FALSE or longer identifiers also change color?
fingerprint: v3-16cd85588f1de337.6cb0c3ce649b8cc6.542e0de0a76adfeb
created: 2026-12-18
author: August
---
Match TRUE and FALSE on the full Ident span alongside the engine types in script_view::element. This preserves lexer behavior, the colors of JSON_TRUE and JSON_FALSE, comments and strings, and the normal identifier color on TRUE_COUNT or a different case. Both live layout and whole-source display use the user's Keyword color. Check custom colors after adding and removing a suffix as well as on initial display. The script_editor screen shows the positive and negative examples together.
