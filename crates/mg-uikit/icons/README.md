# Moonglow's icon set

`icons.json` is the one source of the suite's icons: each icon's name and
its SVG markup in a 24 by 24 box, drawn as strokes 1.5 wide with round caps
and joins and no fill, at 16 px. `build.rs` makes it into Rust (the `Icon`
enum and each icon's strokes as polylines); `src/icons.rs` paints them with
egui. Edit the set here, and only here.

## Where the icons come from

The set was drawn for Moonglow's UI redesign in the manner of
[Lucide](https://lucide.dev) (ISC license). The object-kind icons (creature,
door, encounter, item, placeable, sound, store, trigger, waypoint, start
location, area, conversation, script, journal, faction, 2DA table, talk
table, NUI window, model, texture, tile, and the like) are Moonglow's own.
Where an icon's shape matches one of Lucide's, Lucide's ISC license
applies to it: its text is in `LICENSE-lucide.txt` beside this file.

Added after the boards (M2 of the redesign): `restore` and `extract-all`,
Lucide's `minimize` and `folder-output` shapes.

Added in M4's U29 review: `custom-light` (Lucide's `lamp` shape) and
`bake` (Moonglow's own: a walkmesh pressed down onto a tray), each the
Right Dock's tab of its tool alone.

Redrawn for the owner's ruling of 2 December 2026 (the properties forms'
pages as icons alone): `class`, once a figure with chevrons beside it
and close to `appearance`, is a shield with two rank chevrons
(Lucide's `shield` shape with chevrons of Moonglow's own).

Added for the owner's request of 3 December 2026 (the area view's
alignment guides): `align-guides`, Lucide's `align-start-horizontal`
shape.

Added for the owner's request of 3 December 2026 (the area view's Ruler):
`ruler`, Lucide's `ruler` shape.

Added for the owner's request of 5 December 2026 (the area view's Sky):
`sky`, Lucide's `cloud-sun` shape.

Added for the Project Variables page of Properties (issue 63, part 3):
`project-variables` (Moonglow's own: the `variables` braces with two
lines of fields between them).

Added for a builder's request of 12 December 2026 (the area view's Stick
to Ground, a drag that keeps what it moves on the floor):
`stick-to-ground`, Lucide's `arrow-down-to-line` shape.
