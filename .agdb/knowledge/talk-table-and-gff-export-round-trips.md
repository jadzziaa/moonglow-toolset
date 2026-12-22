---
type: Gotcha
title: Talk table and GFF export round trips
description: "Where Moonglow must distinguish raw name bytes, encoded text and missing data in talk tables and GFF exports."
tags: []
status: stable
generated: { by: agdb/0.3.0, at: 2026-12-22T06:50:45Z }
touches: [crates/mg-gff/src/json.rs, crates/mg-tlk/src/json.rs, crates/mg-tlk/src/lib.rs, crates/mg-gff/src/nwnt.rs]
asks:
  - Why does tlk-diff omit a sound with bytes after a NUL?
  - Why are duplicate language keys refused in a nasher project?
  - How does a custom encoding.2da change ASCII letters?
  - Why not decode a GFF label as Latin-1 for JSON?
fingerprint: v3-9328e51adc313e19.4ac3773ad6a215ce/2b32a030c3ed2371/99db09fb915de2e9.809fdcdc89dfd2fc/46ed28a0920ca18b/507ad43ee8807012.e1ec55aa021c41a9/bf4f9d02cf960dcf/880f435b2fc19494.7318bf6c41201ad7/dd91dc159b51e9e1/77935279692c6f93
created: 2026-12-22
author: august
---
A TLK sound field with bytes 61 62 00 63 64 names the sound ab in the game. ResRef rejects the raw field because of the NUL. Use sound_name for the resource lookup. Keep the bytes after that NUL for binary saves and nwn_tlk JSON/CSV. Convert text via the codepage once per table on export. A custom encoding.2da can remap ASCII or assign a character to a second byte. The last byte wins on import. A blanket ASCII shortcut changed 61 62 C0 to 62 61 41 with a and b swapped and A assigned to C0.

nwn_gff copies the label bytes straight into JSON. A label containing C3 A9 must come out as é. A lone E9 produces invalid UTF-8 in nwn_gff. The Latin-1 display spelling of either cannot be used for writing and read back as UTF-8. Refuse invalid labels in UTF-8 project formats. Repeated language keys lose all but their final text in nwn_gff JSON and nwn_nwnt table order. Check those before project export and keep the original binary data.
