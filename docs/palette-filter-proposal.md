---
type: Proposal
title: 'A combined palette filter: a design'
description: How a builder could narrow the palette by groups from more than one grouping at once (Kind = Tables and Property = Large, or a Property filter on top of Group by Kind) - the control (a Filter button with a popover and chips under Group by), AND across groupings and OR within one, Other as a value, where the filter is kept, a filtered-out selection, the cost on TDoD's 31,346 placeables, mg find --palette-group given several times, the cases the owner will meet, and the questions for the owner, each with a recommendation and a one-word answer.
tags: [proposal, palettes, blueprints, project-file, tdod]
status: stable
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-06T05:51:50Z }
sources:
  - id: owner
    resource: human:august
    title: 'The owner, through TDoD, 5 December 2026: "A combined filter would be useful, have the Toolset build it."'
  - id: groupings
    resource: palette-groupings-proposal.md
    title: 'Palettes grouped more than one way: a design (design A, built)'
  - id: code
    resource: crates/mg-module/src/palette_groups.rs (Grouping::sort, Sorted, entries, group_palette), crates/mg-ui/src/palette_view.rs (Group by, the Grouped cache, the search and Favorites, the selection) (read 2026-12-05, at 5.18.0)
  - id: manual
    resource: manual/05-blueprints.md
    title: 'Blueprints: "Grouped another way (Group by)", "Favorites and Recent"'
  - id: ruling
    resource: human:august
    title: 'The owner''s ruling, relayed by the orchestrator on 6 December 2026: "Filter: 1A 2A 3A 4A 5A 6A 7A 8A"'
  - id: prototype
    resource: crates/mg-ui/tests/screens.rs (palette_combined_filter), crates/mg-ui/src/palette_view.rs (prototype_filter), branch palette-filter
    title: The prototype that drew the pictures (not for merge)
---

# A combined palette filter: a design

The owner wants a builder to narrow the palette by groups from more than one grouping at
once.[^owner] For example, Kind = Tables and Property = Large, or Property as a filter on top
of Group by Kind. This proposal gives the design and a recommendation for each question.
A prototype drew the design's pictures; it was not merged.

## The owner's ruling (2026-12-06)

**Every question as recommended** ("Filter: 1A 2A 3A 4A 5A 6A 7A 8A").[^ruling] Built on the
branch `palette-filter-build`: the manual's [Only some groups
(Filter)](manual/05-blueprints.md#only-some-groups-filter) and `mg find` on the [command
line](manual/11-command-line.md) say how it works now.

Measured on TDoD's 31,346 placeables, a release build under the quiet lock
(`palette_filter_timing`): the first frame of a filtered palette, its two groupings' sorts made,
117 ms; a change of the groups chosen, 2.0 ms (median of 20, at most 3.7 ms); a frame with
nothing changed, 0.5 ms.

## What holds today

- A project's **groupings** (`[palette.<id>]`) put each blueprint in zero, one or several
  groups. A blueprint that no group takes is in **Other**.[^groupings]
- **Group by** shows the palette under ONE grouping, or under its categories. **Then by
  Category** nests the categories inside each group.
- `Grouping::sort` already gives, for each group and for Other, the blueprints in it.
  The pane keeps its grouped palette until the palette or the rules change (the
  `Grouped` cache, compared by fingerprint).[^code]
- The search hides Favorites and Recent while it has words. It does not change the
  selection: what you are placing stays chosen when its row goes out of sight.[^code]

## The design

### The control: a Filter row under Group by (recommended)

```
Group by  [ Category                    v ]
[ Filter (2) ]  [Kind: Tables x]  [Property: Large x]
```

- **Filter** is a button with the filter icon. It shows the number of groups chosen.
- Its **popover** lists each grouping offered in the palette as a section: the
  grouping's title as a heading, then a check row for each group and for Other. Each row
  shows how many blueprints it would leave, given the other groupings' choices. **Clear
  Filter** ends the list.
- Each group chosen is a **chip** after the button: `Kind: Tables` with a cross that
  takes it out. In a narrow pane, the chips wrap to the next line.
- The toolbar's count reads `25 of 31,346 items` while a filter is on.

Why this control, against the two tightest constraints (Kind's 30 groups, and a pane under
300 points):

| Control | 30 groups | Pane under 300 | Tables AND Large, Group by Category |
| --- | --- | --- | --- |
| **Filter button, popover and chips** | The popover scrolls; the chips show only what is chosen | The chips wrap | Yes |
| A second "Filter by" dropdown | One grouping at a time: Kind AND Property needs two dropdowns, and two Kinds a third | Each dropdown takes a full row | Only with two dropdowns |
| Nesting (Group by Kind, then by Property) | 30 × 6 branches to open | Deep indents | No: a tree, not a narrowing |

### AND across groupings, OR within one (recommended)

- **Within one grouping, OR:** Tables and Seats chosen shows every blueprint in either.
  This is the normal reading of two choices from one list.
- **Across groupings, AND:** Kind: Tables and Property: Large shows the blueprints in
  both. That is the owner's example.

### Other is a value (recommended)

**Other** of a grouping is a check row like a group. `Kind: Other` finds the placeables
that no Kind rule takes, which is useful when the lists are maintained.

### The filter with Group by

- The filter **narrows** the palette before it is grouped. Group by, Then by Category, the
  search, the Gallery, the keys, drag, and the right-click menu work on what is left,
  unchanged.
- **Same grouping in both** (Group by Kind, and a Kind filter): a blueprint in Tables and
  Seats, with Tables chosen, passes the filter, so it shows under **both** Tables and
  Seats. The filter decides which blueprints show, and Group by decides where they go.
  The other way would hide the Seats branch. Recommended: show it under both. It is the
  same rule as "a blueprint shows once per group".

### Where the filter is kept (recommended: per type, as Group by)

- Each blueprint type has its own filter, kept for the next start in the settings, beside
  Group by (`palette_filter`). Standard and Custom share it.
- Groups are kept by **grouping id and group name**, not by place.
- **A stale group** (a pull renamed or removed it, as TDoD's tool-written lists can do):
  its chip stays, grayed, with the tip "No such group now". The filter treats it as
  empty. The palette then shows nothing where that grouping is the only one filtered,
  and the builder sees why. Recommended: never drop it silently, because that would
  widen the palette without saying so.

### Where the row shows

- The Filter row shows wherever Group by shows (the project offers a grouping for the
  type). It does not show for a type with no grouping offered.
- **An empty result** says "No blueprints in Kind: Tables and Property: Lit" in place of
  the list, with **Clear Filter**.

### Favorites, Recent and the selection

- **Favorites and Recent** show only the blueprints that pass the filter. They stay in
  sight (unlike while searching), because a filter can stay on for a whole session.
- **What you are placing** stays chosen when the filter hides its row, as the search does
  today. The cursor of the keys goes to the first row shown.
- **Row keys and open groups**: the filtered palette keeps each category's path, so the
  rows, the open groups that are remembered, and the Custom palette's drag onto a
  category all point at the same places as without the filter. Two checks are in the
  plan: `At` and `Grouped.origin` keep the original paths.

### The cost on 31,346 placeables (no work per frame)

- For each grouping in the filter: one `Grouping::sort`, kept until the palette or the
  rules change (the fingerprint, as the `Grouped` cache does).
- A change of the filter: a union and an intersection of sets, one per grouping (31,346
  entries: well under a millisecond). The build does not prune the palette: it gives the
  list the blueprints that pass, as the search does, so every path stays the same.
- Measured since (the ruling above): 117 ms for the sorts, once per palette or rules
  change; 2.0 ms for a change of the groups chosen.
- The prototype did all of this every frame. The build does not.

### The command line

`mg find --palette-group` takes several values, with the same rule as the pane:

```sh
mg find tdod.mod --palette-group Kind/Tables --palette-group Property/Large   # AND
mg find tdod.mod --palette-group Kind/Tables --palette-group Kind/Seats       # OR
mg find tdod.mod --palette-group Kind/Other                                    # Other
```

Groupings are named by id or title, as today. The JSON output keeps its fields and adds
`groups`, with each group chosen.

## Pictures

From the prototype (`palette_combined_filter` in `crates/mg-ui/tests/screens.rs`), on
TDoD's 31,346 placeables, with a grouping of Kind and an authored grouping of Property:

- `palette-filter-dark.png`, `palette-filter-light.png`: Kind: Tables and Property: Large,
  Group by Category.
- `palette-filter-open-dark.png`, `palette-filter-open-light.png`: the popover open.
- `palette-filter-narrow.png`: the pane under 300 points, the chips wrapped.

## Questions for the owner

Each has a recommendation, and an answer you can give in one word.

1. **The control:** Filter button with popover and chips (**A**, recommended), a second
   dropdown (B), or nesting (C).
2. **The logic:** AND across groupings and OR within one (**A**, recommended), or AND
   everywhere (B).
3. **Other as a value:** yes (**A**, recommended) or no (B).
4. **Same grouping in both:** a blueprint shows under every group it is in (**A**,
   recommended), or under the chosen groups only (B).
5. **Kept:** per type, for the next start (**A**, recommended), or for the session only (B).
6. **A stale group:** a grayed chip that matches nothing (**A**, recommended), or dropped
   silently (B).
7. **Favorites and Recent:** filtered (**A**, recommended), or always whole (B).
8. **`mg find`:** `--palette-group` given several times, same rule (**A**, recommended), or
   one value as now (B).

Answer line: `Filter: 1A 2A 3A 4A 5A 6A 7A 8A`

[^owner]: The owner, through TDoD, 5 December 2026.
[^groupings]: [Palettes grouped more than one way](palette-groupings-proposal.md).
[^ruling]: The owner's ruling, relayed by the orchestrator on 6 December 2026.
[^code]: `palette_groups.rs` and `palette_view.rs`, read on 5 December 2026 at 5.18.0.
