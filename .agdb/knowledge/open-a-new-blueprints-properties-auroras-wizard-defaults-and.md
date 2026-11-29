---
type: Decision
title: "Open a new blueprint's Properties: Aurora's wizard defaults and which paths it touches"
description: "Why Options > General > Open a new blueprint's Properties is off by default, which wizards' Launch boxes Aurora checks, and which blueprint-making paths the setting changes (the wizards) and which open regardless or never."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-11-29T22:22:14Z }
touches: [crates/mg-ui/src/settings.rs, crates/mg-ui/src/blueprint_wizard.rs, crates/mg-ui/src/creature_wizard.rs, crates/mg-ui/src/commands.rs]
asks:
  - Which Aurora wizards have Launch Properties checked by default?
  - Why does the open-new-blueprint setting not change Edit Copy or Add to Palette?
  - Does an import or a plugin open the blueprints it makes?
  - Where are the blueprint wizards opened with the setting applied?
fingerprint: v2-1a7a372372238998
created: 2026-11-29
author: augustaugur
---
decided: Settings::open_new_blueprints (Options > General > Editors), off by default, the wizards' boxes then as they were (Sound alone checked). On, BlueprintWizard::opened / CreatureWizard::opened start the box checked (Wizards menu and palette New..., commands.rs); the box decides its run. The orchestrator's ruling (2026-11-29): an import opens none, even of one blueprint (not freshly created); plugins open none. Edit Copy and Add to Palette open one window either way. The palettes have no blueprint copy and paste (Copy ResRef / Copy Tag are text; the area view's Ctrl+C/V carry placed objects).
decided: form data (uiinv/forms.json): only dlgSoundWizard's Launch box has Checked. Seen in Aurora running: only the Item Wizard's, unchecked (captures/edit-copy-cancel/e6.png). The other wizards' runtime state was not looked at.
watch out: tests that build BlueprintWizard::new(kind) directly bypass the setting; test the setting through the palette's New... or the Wizards menu.
