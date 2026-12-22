---
type: Gotcha
title: 2DA names and empty columns follow Get2DAString
description: "How the EE server distinguishes quoted headers, empty columns, DEFAULT and unusual whitespace."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T06:59:33Z }
touches: [crates/mg-2da/src/lib.rs, crates/mg-corpus-tests/tests/engine_2da.rs]
asks:
  - Does the game accept a 2DA column name with a space?
  - Why do columns shift after an empty name or four stars?
  - "Why does quoting DEFAULT: fail to make it the first column?"
  - Do a no-break space and a vertical tab end a 2DA cell?
fingerprint: v3-962227596cc30aaa.929a502bb9ce60ad/a9a317f499303e88/41a7d82eefedaae7.1de6c453b1df0129/d682b97395edf92c/6bb123709cf84f77
created: 2026-12-22
author: august
---
A private server probe called Get2DAString and Get2DARowCount on edited and hand-written tables. In the header, a quoted A B is one column, an empty quoted name and **** can each be looked up, and the name after them keeps its original position. In data, both empty spellings still give an empty cell. Use the token count for the header, including parse_size and overlong_rows.

The first token DEFAULT: has its special meaning even in quotes and in lower case. To make it a name, write an empty DEFAULT: directive on the line before the header. DEFAULT:x is a name without that directive. Spaces and tabs separate fields. No-break space, vertical tab and form feed at the end of data count in the length. A no-break space on its own final line counts as a row. The server reads CR, CRLF and LF. The combined engine_2da test checks these together with the shipped random_hostile row, compact and aligned saves, and trailing blank rows.
