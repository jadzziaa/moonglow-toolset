---
type: Decision
title: TRUE and FALSE use the configurable script Constant color
description: Issue 74 clarified that boolean identifiers use Constant independently of Keyword in the script editor and its preview.
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-19T01:18:45Z }
touches: ["crates/mg-ui/src/script_view.rs:element", "crates/mg-ui/src/script_layout.rs:line_job"]
asks:
  - Which color should TRUE and FALSE use in NWScript?
  - Why does the lexer still return Ident for TRUE and FALSE?
  - How do I verify Constant and Keyword independently in the script display?
supersedes: [true-and-false-share-the-script-keyword-color-as-exact-ident]
fingerprint: v3-16cd85588f1de337.6cb0c3ce649b8cc6.99386a4551c83154
created: 2026-12-19
author: August
---
The follow-up on #74 supersedes the 5.32.0 choice of Keyword for TRUE and FALSE. Use Constant (slot 6) as for OBJECT_SELF. The eight engine type names still use Keyword (slot 3). Classify the complete case-sensitive identifier in script_view::element before clipping a wrapped row. Keep lexer and Outline semantics unchanged.

The script_editor capture script-constants uses cyan keywords and pink constants. Separate custom colors in the whole-source, preview and incremental tests expose the wrong slot even if two theme colors match. Test an edit that adds and removes a suffix and a split inside the token.
