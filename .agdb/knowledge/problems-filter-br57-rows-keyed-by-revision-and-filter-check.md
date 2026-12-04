---
type: Decision
title: "Problems' filter (BR57): rows keyed by revision and filter, check IDs, the saved file's first line, and the Ctrl+F clash"
description: "How Problems' filter is built and why: the rows cache keyed on the filter without a revision bump, Problem::check from Verify and tileset checks, the saved file's '# Filter:' line but none on the clipboard, and why Ctrl+F reaches the box before the editors."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-04T22:10:48Z }
touches: [crates/mg-ui/src/problems.rs, crates/mg-ui/src/dock_reports.rs, "crates/mg-ui/src/lib.rs:verify_places", crates/mg-ui/tests/app/problems_filter.rs]
asks:
  - how do I filter Problems or Verify findings
  - "why does a saved Problems file start with # Filter"
  - where does a Problems finding get its check id
  - who takes Ctrl+F when Problems has the keys and a script or conversation is in front
fingerprint: v2-24f22ee83614d7af
created: 2026-12-04
author: augustaugur
---
- The filter (`Problems::filter`: text, `hide_errors`, `hide_warnings`) applies only in `Problems::rows()`. The cache key is (revision, Filter clone), and the filter does NOT bump `revision`: `drawn` and the row-build count test (`tileset_panels.rs`) rely on revision meaning "the findings changed". `Row::Problem { at }` stays the index into the unfiltered `Set::problems`. `Listed` also carries each set's shown count (a heading whose findings are all hidden says `NONE_SHOWN` and stays, for Remove) and N of M. The toggles carry no counts (the tab bar says them once, and stale sets would make them disagree). M counts every listed finding, stale sets too. The badge and the tab bar's `detail` stay unfiltered (`dock_tabs` counts test).
- `rows()` clears `selected` when the filter hides it: otherwise Ctrl+C, Mark as Used and the hints act on an unseen row, and a Shift+F10 menu (`menu_keyed`) is never drawn, so the body asks a repaint every frame.
- `Problem::check` (empty by default in `Problem::new`, which ~17 callers use): Verify's comes through `verify_places`, which returns (ResKey, check) in the same order as `verify_report_fixes` (the fix list resolves the check only for findings with a fix). A tileset's from `doctor::Finding::check`. Build's results and Verify's missing references have none (the category is already in the message). The row does not show it, so the message's tip ends "Check: id".
- Copy/save while filtered (decision): the heading menu's labels change (`COPY_SHOWN`, `SAVE_SHOWN`); `row_copy::COPY_ALL` is shared by every list, so only its tip changes. `saved_text` adds a first line `# Filter: ... N of M findings shown.` (`FILTER_LINE`) only when a filter is in force: a file outlives the panel; '#' is passed by a grep for Error:/Warning:. The clipboard gets no such line: copied lines stand alone and say their source. Unfiltered output is byte-identical to before.
- Ctrl+F: the box is `widgets::SearchField` with `find_when(keys_are(Keys::Problems))`, which uses `keys::find_pressed` (Cmd::Find's keys) and removes the event. `Keymap::conflicts` cannot see a SearchField and finds nothing, but there IS a run-time clash, left for the requester's decision: the Bottom Dock is drawn before the editors, so while Problems has the keys (a click in it, or Verify's or Build's `take_keys`/`hold_keys` after the command) the box takes Ctrl+F before the script's unfocused-text Find and the conversation's pointer-over DialogFind, which took it before (`ctrl_f_after_verify_by_its_menu`). Ctrl+R still reaches the conversation. A fix either way: add `Keys::Problems` to `palette_view::a_list_has_the_keys` (the editors defer for every key, as for the module tree), or make the box take Ctrl+F only with the pointer over Problems.
- Tests: the dock at 720 high had room for 3 rows once the bar took a line: `problems_filter.rs` calls `dock_high(320)`. Fix All is anchored to the first finding of its check: hidden with it, and a shown Fix All also fixes hidden findings of its check (left as is).
