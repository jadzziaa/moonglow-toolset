---
type: Gotcha
title: The nested-scroll sweep pairs a scroll with its show by following the source
description: "form_pages.rs's every_scroll_inside_a_form_s_pages_keeps_the_wheel follows a ScrollArea through let, Some(...) and into a function it is handed to; page scrolls are exempt by their line, not their function."
tags: []
status: stable
generated: { by: agdb/0.2.0, at: 2026-12-12T08:09:33Z }
touches: ["crates/mg-ui/src/form_pages.rs:every_scroll_inside_a_form_s_pages_keeps_the_wheel"]
asks:
  - the nested scroll sweep fails with not followed to its show
  - "how do I exempt a wizard's page scroll from the nested scroll sweep"
  - which files does the nested scroll sweep read
fingerprint: v2-1c8acb5b60d86b14
created: 2026-12-12
author: August
---
The sweep reads the source as text. For each ScrollArea:: (a constructor, not the type) it finds the show: the chain's first show call before the statement ends; else the let-bound name's first use that shows it or hands it to a call (builder calls and name = name.x() are passed over); a call to a function of the scanned files or list_keys.rs is followed to its egui::ScrollArea parameter (or Option of one). Some(area) is seen through. A scroll it cannot follow fails as 'not followed to its show' rather than passing. Page scrolls (the outer ones that hold lists) are listed in OWN by file and the start of their line, each found exactly once: a function-wide exemption once excused the Store Wizard's stores list, which lives in the same window() function as its page scroll. A new outer page scroll goes into OWN; a new helper that takes a ScrollArea from these files goes into the helpers list.
