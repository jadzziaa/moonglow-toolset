---
type: Fact
title: "Aurora's Build Module remembers its boxes in nwtoolset.ini, global, written per click"
description: "What Aurora 8193.37's Build Module window remembers (each check box, Advanced Controls, height), where (nwtoolset.ini [Build Module]), scope (all modules) and when it writes (each click), and how Moonglow mirrors it (Settings::build_module)."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-09T05:35:37Z }
touches: [crates/mg-ui/src/build_view.rs, "crates/mg-ui/src/settings.rs:BuildChoices", crates/mg-ui/src/commands.rs]
asks:
  - Where does Aurora store the Build Module check boxes?
  - "Is Build Module's state per module or for all modules?"
  - Does Aurora keep Build Module changes on Cancel or only on Build?
  - Why does the Build Module window open with Advanced Controls already open?
fingerprint: v2-30189db92f426256
created: 2026-12-09
author: augustaugur
---
Measured 2026-12-09 on the oracle (BR90, issue 67; captures in ~/.local/share/moonglow-oracle/captures/buildmod/run1, ini diffs per step). Aurora keeps Build Module's state in the oracle user dir's nwtoolset.ini, section [Build Module]: Build Unused, Build Unused Scripts/Conversations/Blueprints, Build Missing, Build Missing Areas/Conversations/Creatures/Doors/Encounters/Items/Placeables/Sounds/Stores/Triggers/Waypoints, Build Compile, Build Compile Scripts/Creatures/Encounters/Palettes, Spell Check, Spellcheck <kind> x12, Build Module Advanced, Build Module Height (455 open, 200 closed). Not the registry. It writes the file at each click (ini mtime = the click's second, before Done/Escape/Build), so a change is kept however the window is left; there is no Cancel button (Build, Done; Escape closes). One section for all modules: changed in np_nothing, opened cr_ties, same boxes. Sub-boxes keep their ticks while their group is off (just grayed). Moonglow mirrors it: Settings::build_module (BuildChoices, serde default = Aurora's defaults, missing kinds kept as missing_off names so unknown names survive), BuildWindow::from_choices when Build > Build Module opens it, and build_view::window writes w.choices() into settings every frame it differs. Not kept: Spell Check (Moonglow has none) and the height. Build module on save still uses the defaults, not the kept choices (unmeasured whether Aurora's Verify On Save uses them). build_in_aurora.py sets each box itself because of this persistence.
