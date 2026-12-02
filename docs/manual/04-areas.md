---
type: Manual Page
title: Areas
description: Areas - the viewer's header and its popovers, minimaps and camera, selecting, arranging and placing objects, Setup Store, duplicate tags, claimed and protected areas, painting placeables, painting terrain, tiles, Area Properties, area sounds and making tilesets.
tags: [manual, areas, terrain, tiles]
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-02T20:51:59Z }
---

# Areas

Double-click an area in the module tree (or right-click it › **View
Area**) to open it in the **area viewer**, which draws its tiles and
objects with the area's lighting, fog and sky, by day or night. Areas open
looking straight down at their middle, north up, as in Aurora, the
camera aimed at the ground there, at its own height where an area's
ground is built above its tiles' base, so that zooming in goes toward
it and not under it (Numpad 5 aims there again). The sky
is around the camera, as the game draws it. The game's camera stays
within 25 m of what it looks at (the farthest a script can set it; a
player enters with it at 20 m, which the fog is drawn for); where the
view's camera is farther off
(as when an area is seen whole), the sky is raised with it, so that the
camera stands as high over the sky as the game's would at the same
angle, and the horizon, and the fade in the fog's color under it, look
as in the game.

## The header

The row over the view is the area's **header**: on the left what you do
(which objects show, how they are placed; while Paint is the tool in
hand, the brush's settings: [Painting placeables](#painting-placeables)),
on the right how the view looks (day or night, and the **Lighting**,
**Overlays** and **Audio** popovers), then **Area Properties** and **…**
(More). The tools are on the [tool shelf](#the-tool-shelf-and-the-compass)
at the view's left, the compass at its top right. It never wraps:
where the editor is narrow it gives way, a step at a time, and every
control stays on the row, as an icon (its name in its tip) or in More:

- Under 990 points of editor (with the docks at their first widths, a
  window under about 1300 points, or under about 1600 while the Left Dock
  stands open beside it), it goes compact: the ten Show toggles become one **Show** popover whose button
  says how many kinds are shown ("Show 5 of 10", the count in gray), Day and Night one moon
  toggle (**Night**), and Lighting, Overlays, Audio and Area Properties
  icons.
- Under 550, **Snap** and **Turn** show their icon alone, their value in
  their list.
- Under 490, **Together** and **Onto Objects** move into More.
- On a wide screen (a window from 2560 points wide), the popovers unfold
  into the row where it has room, from the left, those that fit (the
  area some 1700 points wide holds all three):
  **Day** and **Night** side by side, **Lighting**, **Shadows**, **Fog**,
  **Player's light**, **Grid**, **Minimap**, **Walkmesh** and **Sound ranges** with their
  words, **Fade Geometry** a list, and Animations, Grass, Tile border,
  Shaders and the three Audio switches icon toggles.

A popover opens under its button and stays open while you check its rows;
a click outside it, its button again or **Escape** closes it (that
Escape does nothing else: what you hold in the view stays in hand, a
window's Cancel isn't pressed). The header yields to its width: it gives its words up first, then
its controls, into its More.

**Right-click** the header, anywhere on it (but on the wide row's
**Shadows** and **Walkmesh**, which open their own), for the list of its controls
with a check mark each: uncheck one to hide it, from the row, its popover and
the wide row alike (**Tools › Options › Area › Header** has the same
list, and **Show All** checks them all back). Hiding **Walkmesh…** hides
both walkmeshes.

What the keys and the mouse do in the view, and what you hold, are in
the **Status Bar** at the window's foot, as key caps and a word each
(see [The Status Bar](02-main-window.md#the-status-bar)): they change
as you select, hold Shift, drag, or take a tool (a blueprint, Paint,
Select Tiles, a tile brush), each tool's after a note of what is in
hand. Its right end shows the area's size and how many objects it holds
("11 by 11 tiles", "192 objects"), and before them what is selected
("1 selected": rest the pointer on it for the object's tag, blueprint,
place and facing; while you drag or turn the one object, where it is
now leads the hints, read as it moves). The view's keys (Q and E, G,
Page Up and Page Down, B) act while the pointer is over the view; the
hints say what they do there wherever the pointer is, and show nothing
while a dialog, a menu or a job's window is in front, which takes them.

### Show

- **Creatures, Doors, … Waypoints, Start** (the icons at the left; in
  the compact header the **Show** popover): show or hide each kind of
  object and the start location marker; **All** and **None** on the
  arrow after them (the Show popover's last rows). What you
  hide is hidden in every area view, as in Aurora: the other open ones
  and those you open later, until Moonglow is closed (the next time it
  starts, every kind shows again, as in Aurora).
  The Outliner's eyes, beside each kind in the Left Dock, are these
  toggles too: one state, either control changes the other (see [The
  Outliner](02-main-window.md#the-outliner)).
- **The start location** (where a player's character enters the module)
  is marked as in Aurora: a blue ring on the ground with a red arrow the
  way the character faces. To set it, right-click the ground where it
  should be and choose **Set Start Location Here**, or choose **Start
  Location** among the palette's types (Aurora's Paint Start Location)
  and click where it should be (the marker follows the pointer until
  then; Shift + click keeps it for another try, a right click or Escape
  puts it down): it faces the way the view looks, in the area clicked,
  which is how it goes to another area (a drag keeps it in its own).
  The pointer is a hand over the marker. Click the marker to select it (a yellow box, as round an
  object; the game's invisible object, which has nothing to draw, has
  the box its model holds undrawn, 0.6 m across, as Aurora outlines it). Drag it by its ring or its arrow to move it; selected, the
  arrow's tip has a round handle that turns it (both follow the snapping grid and
  angle; Escape lets go; an object standing on the marker is taken first).
  Selected, **Q** and **E** turn it as they turn an object, and its menu
  (a right click on it) has **Adjust Location…** for its exact X, Y, Z
  and bearing (0 faces north, as an object's). **Go to Start Location** brings the view to it; with the start in another area, it opens that area there. **View › Go to Start Location** does the same with no area open: move the start location to where you are working, and it is a bookmark.
  The Outliner lists it too, as its first row (**Start Location**, in
  the area the module starts in): a click there selects it as a click
  on the marker does, a double click goes to it, and its menu has **Go
  To** and **Adjust Location…** (see [The
  Outliner](02-main-window.md#the-outliner)). In an area another builder
  holds it can be selected, not moved.

### Placing

- **Snap** and **Turn** (a magnet and a turning arrow, each with its
  value): the grid moved and placed objects snap to and the angle they
  turn by (see [Snapping](#selecting-and-arranging-objects)).
- **Together** and **Onto Objects** (one group of two toggles): turn several selected objects about
  their middle as one, and place onto the placeable or door under the
  pointer.

### Day and Night

- **Day** | **Night** (one moon toggle, **Night**, in the compact header):
  show the area by day or at night.

### Lighting

The **Lighting** popover: its switch at the top is the area's lighting,
then the shadows, the fog and how the scene is drawn.

- **Lighting** (the popover's switch, named "Use the area's lighting"): the area's lighting: the sun or moon colors of Area
  Properties, the tiles' main and source lights (Tile Properties), the
  light of each placeable whose appearance has one (placeables.2da's
  `LightColor`, unless its **Illuminated** is off) and the light nodes of
  every object's models (a builder's lamps and braziers), and a
  creature's light from its items' Light property (a torch, which it
  holds up, a cloak, a ring: the brightest, ahead of its head, as the
  game puts it), as the game lights them: each with its color and reach, a light node's
  `multiplier` lengthening its reach, and each surface lit by the 32
  most important lights that reach it (by their priority, then their
  nearness), as the game's client is by default. Compared with Aurora an
  interior looks darker and its colors deeper: Aurora's lighting isn't
  the game's, Moonglow's is checked against the game's own pictures.
  Switched off, everything is evenly lit, whatever the area's colors and
  lights: for working in a dark area. Areas opened later open as you left
  it.
- **Shadows**: the shadows the game draws, where the area has them
  (Area Properties' **Shadows**, sun and moon, and its **Shadow
  Opacity**), so that you can set the opacity by eye. The popover has a check box for
  each kind and a choice of quality; in the wide row they are one
  **Shadows** toggle, whose click turns them all off, and on again as
  they were, and which shows the kinds to choose from when held a
  moment or right-clicked:
  - **Sun and moon shadows**: the sun's by day and the moon's at night,
    falling away from the sun (to the south-west, as the game's sun stands
    for every area), cast by the tiles and the **static** placeables (a
    model's meshes flagged `shadow`, including shadow-only meshes that
    aren't drawn). They fall on the tiles and the static placeables, the
    grass and their see-through leaves and road decals included, as in
    the game. Water takes none of its own, as in the game, where a
    shallow pool's floor shows them through the water, as it does in
    Moonglow with the Shaders switch on (with it off, Moonglow's own
    water hides its floor).
  - **Creature shadows**: creatures, dynamic placeables and doors cast the
    sun's and moon's shadows too, posed as they stand, as the game's
    Creature Shadow Detail at Best has them (its default; at Fast or Off,
    none of them casts).
  - **Light shadows**: where the area has no sun's or moon's shadows at
    the time (an interior, or night without Moon Shadows), the lights
    that cast shadows cast the creatures' shadows, as in the game: a
    light with `shadow 1` and a radius of 10 m or more (a placeable's
    light, a lamp post; the tiles' torches, 7 m, cast none), from a little
    above it (its `verticaldisplacement`: a placeable's light 3 m). As in
    the game, by night the three such lights nearest the player cast
    (the camera's focus stands in for the player), by day only the
    nearest (the header's **Night** toggle says which). With Fast, each
    casts the shadow of every creature, door and dynamic placeable in its
    reach; with High, of every creature in its reach and of the six doors
    and dynamic placeables nearest it that have a shadow to cast, so that
    a crowd of them by a lamp stays quick. A creature between two lamps
    casts two shadows by night; where they lie over each other, the
    darker shows. Static placeables cast none, and a lamp post casts none
    from its own light, as in the game.
    They are the creatures' shadows, so they need **Creature shadows**
    too, as the game's Creature Shadow Detail Off takes them away: with
    Creature shadows unchecked, Light shadows is grayed out and no light
    casts, its check kept, and checking Creature shadows again brings them
    back as you left them.
  - **Quality**: **Fast** or **High**, as in Tools › Options › Area (and kept
    there): Fast, a shadow map standing in for the game's shadows; High,
    the game's own stencil shadow volumes, their edges sharp up close,
    dearer in the largest areas (see
    [Options](10-options.md#area)).

  All three are on at first. Every shadow darkens the tiles and the
  static placeables, not dynamic ones or creatures, as in the game.
  Opacity 100 is as dark as the game makes them; like the game, Moonglow
  fades them toward the top of the picture (from a camera looking
  straight down, not at all), so they look as dark as in the game from
  the same angle; a light's shadow fades with the floor's distance from
  the light, as the game's: dark near a lamp, fainter farther off, and
  gone where the light's `shadowradius` ends (a lamp post's, 15 m, from
  3 m above its light), as dark in a bright area as in a dim one and
  whatever the light's color. Grass stays bright
  in a shadow, and with **Fade Geometry** on the roofs it leaves out
  still cast their shadows, as in the game. Switched off (or with
  **Lighting** off) there are none; areas opened later open as you left
  them. Changes to the shadow fields in Area Properties show at once.
- **Fog**: the area's fog. It is drawn as the game's camera would see
  it from where the view looks, standing where it does as a player
  enters (20 m from the player; a script may set it farther, up to the
  25 m above), so a
  view from farther off isn't lost in it; zoomed in nearer than 20 m,
  the fog starts nearer, as the game's does for a camera zoomed in.
  The tile grid fades into the fog with the ground, but never wholly:
  its far lines stay faintly there to count tiles by.
- **Player's light**: in a dim area, the light the game's player carries,
  given to the module's start location, so that the area looks about
  the start as it does to a player who arrives there. In the game every
  player carries a vision light, and in a dim area it is much of the
  light there is (in a dark area nearly all of it). Moonglow gives the
  one read from the game's test character, an elf with low-light vision:
  a pale blue light (0.3, 0.3, 0.4) that lights every surface whatever
  way it faces, out to 22 m, from 0.64 m ahead of the player and 2.65 m
  up, turning with it. Another race's light (a dwarf's darkvision, a
  human's) has not been read and may differ. It is on only while the
  area's ambient and diffuse colors (Area Properties, the sun's by day
  and the moon's at night, as the view shows them) add up to less than
  128 of 255, as in the game, so a night view can have it where the day
  doesn't; for colored light, which hasn't been read in the game,
  Moonglow takes the mean of the three channels. It is drawn only in the
  area that holds the start location, whether or not **Start** shows its
  marker, and follows the start location as you move or turn it (and as
  Adjust Location tries it out). It casts no shadows (in the game the
  player's light casts the shadows of the creatures about the player).
  With **Lighting** off there is none.
  Off by default; in every area view, and it stays as you leave it.
- **Fade Geometry**: draws the tiles without the parts that fade in the
  game to show a character behind them (roofs, upper walls, trees'
  crowns; the black caps and strips under and beside them stay, as in
  Aurora), to see and place what is under them (Aurora's Environment ›
  Fade Geometry):
  **Never**, **Object Mode Only** (while you work on objects: not with
  Select Tiles on or a terrain brush chosen) or **Always**. The choice
  is kept for the areas opened after. This list, **Snap** and **Turn**
  take the arrow keys once clicked or reached with Tab, as every list
  of choices does (Up and Down choose; the camera stays where it is
  meanwhile, and Escape gives the keys back to the view); so do the
  lists of Resize Area, Find Instance and Edit Areas Together.
- **Animations**: creatures and other placed objects play their
  animations, and those with particles show them (a campfire's flames,
  magic sparks, a portal: placeables that are only an effect show
  nothing otherwise; a creature's wings or tail that is an effect, as
  CEP's `@VFX` rows are, and a torch it holds, as in the game; the
  models a chunk emitter throws, rubble), as do the tiles: a chimney smokes with its
  animation loop on in Tile Properties, and a torch on a wall burns where
  its source light has a color (Tile Properties). Particles show as they
  do once going from the moment the area is shown, a forge's fire as
  much as a campfire's. Switched off, they hold
  still (tiles' water and flames go on), in every area view; it stays as
  you leave it. While Moonglow's window is behind another program's
  (it has not the focus), the views hold still and draw nothing, and go
  on as you come back to it: an area left open costs the GPU nothing in
  the background (unless **Keep animating behind other windows** is
  checked in [Tools › Options › Area](10-options.md)). Where the GPU
  takes longer over the area's picture than a frame at 144 a second
  gives it, the animations move on less often (down to five times a
  second), so that the rest of the window stays quick; what they show
  at a moment is the same. An area whose tab is closed, or behind another tab,
  lets go of what its picture took of the GPU's memory after a couple of
  seconds, and of its models too once closed (it is read again, where
  its camera was, when it is opened again).
- **Grass**: the grass the area grows, as the game grows it on the
  tiles' walkmesh faces: the tileset's, and the area's own (Area
  Properties › Grass). It is drawn wherever the view shows grass ground,
  out to the far edge of the view, as dense as the game's near the
  camera and thinner further off, a little at a time rather than at a
  line (dense grass, more than 10 tufts a square meter, from 45 m to
  about 56 m and again further off; the tilesets' own from 180 m to
  225 m). The game draws it within 30 m of its camera
  by default (its `Grass Render Distance` setting, up to about 170 m).
  From high above a field a tuft is a pixel or two, and the grass shows
  little. It sways in the area's wind (Area Properties › Wind Power) as
  the game's does, the tops of all its tufts together, north and south,
  some 8 cm either way in a strong wind and half that in a weak one; in
  no wind it stands still. Switched off, in every area view; it stays as
  you leave it.
- **Tile border**: past the area's edge, what the game draws there
  (its Enable Tile Border option, on by default in the game; a module
  turns it off for an area with `SetAreaTileBorderDisabled`): the
  tileset's edge tiles (`<tileset>_edge.2da`), five deep beyond each
  edge tile and five by five beyond each corner, darkened. Each carries
  on the edge tile's side, its two corners' terrains and the road,
  stream or wall that crosses it, so that grass goes on as grass, water
  as water, a road runs out to the horizon, and a city's houses or a
  dungeon's floor go on past the edge; an interior's walls have a black
  cap there, as in the game. They are lit as the area is, in half its
  sun's (or moon's) light, as the game lights them. Beyond them is the
  area's skybox, if it has one, and otherwise its fog color, as in the
  game (whatever the fog's amount, and whether or not **Fog** is on).
  Off, nothing is drawn past the edge and it is black, as in Aurora.
  They can't be selected or painted.
  Off by default, as Aurora shows the edge; in every area view, and it
  stays as you leave it.
- **Shaders**: draws with the game's own shaders, compiled on your
  machine from the game and the module's haks, as the game draws: a
  material's custom shaders (its MTR's `customshaderVS` and
  `customshaderFS`: grass and leaves that sway in the wind, water that
  flows, roofs that show only to a low camera indoors), and for the rest
  the game's own programs, each mesh with the one the game chooses for
  it (a decal unlit, a reflecting mesh's, a normal-mapped one's where
  its model or material has a render hint), with a hak's changes to them
  (a hak that replaces `inc_lighting` lights every surface its way). A
  custom shader gets what the game gives it: the MTR's `parameter` lines
  as its uniforms, every texture coordinate set of the model (`tverts`,
  `tverts1`, `tverts2`, `tverts3`, its `vTcIn`…`vTcIn3`; zeros for a set
  the model doesn't have), and tangents only where the model has them or
  a render hint (the model's or the MTR's): without, a normal map draws
  black, as in the game. (A uniform a script sets in the game, with
  `SetMaterialShaderUniformInt` and the like, keeps the MTR's value
  here.) What moves by
  itself moves while the view is open. The wind is the area's (Area
  Properties › Wind Power), the indoor and outdoor flags its own. Off,
  Moonglow draws with its own shader, which looks like the game's stock
  lighting and moves no custom shader's mesh (two that builders' tilesets
  use, `vertexalpha` and NWN Mapper's `mzlm`, it draws its own way). A
  program that doesn't compile is drawn with Moonglow's shader and named
  in the log, once (the game draws it magenta; Verify names its file and
  line). A material that names one custom program alone is drawn with
  the game's lit shaders, as the game draws it. The sky, the area's
  grass, additive meshes and particles are drawn with the game's programs
  too (the grass a touch darker and yellower, lit at its corners as the
  game lights it). So is shiny water: the game's water shader shows what
  lies under the water and mirrors what is around it, through a copy of
  the picture drawn so far, as in the game; with the switch off it is
  Moonglow's own water. Particles fade where they meet the ground or a
  wall, as the game's do (with the switch off too). On by default. The programs are compiled
  while the view goes on, the first time an area needs them (a fraction
  of a second each), and kept in Moonglow's cache folder for the next
  time (one not read for a month, as those of an older release soon
  are, is removed from it): until they are ready, what they draw is drawn with Moonglow's own
  shader, so an area may change its look a moment after it opens. What
  a module's areas drew with is remembered (in the cache folder too) and
  made again as the module opens the next time, so an area opened after
  that first moment draws with the game's shaders from the start. It is
  one switch for every 3D view (the model viewer has it too) and it stays
  as you leave it: switched off, it stays off. The pictures already made
  (the galleries', a hovered row's preview, a tile's variants) are made
  anew with the shaders it switches to.

### Overlays

The **Overlays** popover: what is drawn over the area. Its switch at the
top (**Show overlays**) hides all five at once, each kept as you checked
it (its row grayed), and shows them again as they were. It stays as you
leave it, for the areas opened after, and while it is off the Overlays
button stays on the header even with all its rows hidden (the header's
right-click menu), so that it can be turned back on. **Bake Walkmesh to
Transform** turns it on, to show the walkmeshes before and after.

- **Grid**: the tile grid. The grid is faint from above; as the view comes down to
  look along the ground from the area's edge it turns Aurora's red, to
  count tiles by and line areas up, and under raised ground it is drawn
  at the area's foot as well.
- **Minimap**: the area's map in the view's bottom right corner, as the
  game's map draws it ([Minimaps](#minimaps)), with where the camera
  looks (a white dot, and a wedge the way it faces) and the selected
  objects (yellow dots). Click or drag on it to look there: the
  camera's target goes to that place, the camera keeping its turn and
  distance. Areas opened later open as you left it.
- **Ground walkmesh** and **Object walkmeshes**: the ground's walkmesh
  over the area (Aurora's Render AABB Nodes), walkable faces green, the
  others red; and where placeables (their `.pwk`, orange) and doors (their
  `.dwk`, blue, for the state they're placed in: closed or open) keep
  creatures out, whatever their faces' material (the game goes round a
  placeable's walkmesh of Dirt as round one of Nonwalk). The selection's
  are brighter. In the wide row they are
  one **Walkmesh** toggle: a click shows the ground's (or hides what is
  shown), held or right-clicked it shows the two to choose from. They stand where the
  object stands, turned by its Bearing, and not by its visual
  transform: the game doesn't scale, turn, tilt or move a walkmesh with
  its model (see Adjust Location below).
- **Sound ranges**: two spheres of dots around each placed sound that
  is heard from where it stands, as Aurora draws them: at full volume
  inside the inner one (its minimum distance), not at all outside the
  outer one (its maximum), with a circle at the sound's height where the
  outer one meets it. The ground and what stands in front of them hide
  them, as they hide the tile grid; a sphere far off has fewer dots. The
  selection's are brighter; a sound heard everywhere in the area has none.
  A sound that plays from a random place has a rectangle too, where it
  may play: its random ranges wide and deep, about where it stands, as
  Aurora draws it. Areas opened later open as you left it.

### Audio

- **Sounds**, **Ambient**, **Music**: play the placed sound objects, the
  area's ambient sound and its music, heard from where the camera looks. (The Audio popover; **Sounds** is named "Play
  Sounds", apart from the Show toggle of the placed sound objects.)

### Area Properties, More and the warning

- **Area Properties**: the area's properties ([Area
  Properties](#area-properties)).
- **…** (More): **To Scratch** and **Save N as Prefab…** (several
  objects selected; see [Prefabs](#placing-objects)). More holds what
  the row has no room for, too, in the row's order.
- A **warning** sign with a count, at the right group's end, when
  something could not be read for the view: its tip lists what (the
  area's own problems, and the models not found).
- **To Scratch**: copy the area as it is now (its `.are`, `.git` and
  `.gic`) into the scratch folder (chosen the first time; Tools › Options
  › Folders changes it), with the module's own blueprints, scripts
  (compiled first where they changed) and conversations it uses, as
  Export's **Include the resources they use** takes them.

## The tool shelf and the compass

The strip at the view's left is its **tool shelf**: one tool is in hand
at a time, its button lit, however it was taken (its button, its key, a
brush chosen in the palette), and taking one puts the others down. A
tool's button clicked again puts it down too (Select Objects is in hand
again). The buttons are reached with Tab, and their tips name their
keys. In a view too short for them, those that don't fit go into **More
Tools** (three dots) at the shelf's foot.

- **Select Objects**: select, move and place objects (no other tool in
  hand).
- **Select Tiles** (F10, with the pointer anywhere over the area's
  editor: its view, its shelf, its header): select tiles rather than
  objects (Aurora's Select Terrain); the Tiles palette has it too, at the
  top of its tools.
  A double click on the ground selects its tile (Select Tiles comes on),
  and a click on an object while tiles are selected selects it (Select
  Tiles goes off). Taking it puts down the terrain brush and Paint, and
  choosing a brush puts it down, but for Next and Previous Tile
  Appearance and Rotate Tile with tiles selected, which step those tiles
  and leave Select Tiles on (see [Painting terrain](#painting-terrain)).
  **Escape** with the pointer over the view does one thing at a time:
  during a box drag it drops the box alone (the tiles selected and Select
  Tiles stay), then it selects no tiles, and with none selected it turns
  Select Tiles off.
- **Paint** (B): paint the placeables chosen in the palette onto the
  ground (see [Painting placeables](#painting-placeables)).
- **Terrain**: paint terrain with the tiles palette's brushes. It is lit
  while one of them is in hand (choosing one in the palette lights it);
  a click shows the Palette on its Tiles type to choose one from, and
  while it is lit, a click puts the brush down.

In a read-only area (another builder's), Select Tiles, Paint and Terrain
are grayed, and F10 does nothing (there is no tile mode there); Paint
taken in another area shows neither its settings, its hints nor the
palette's Brush section there. The header's right-click list hides Select Tiles and Paint
from the shelf, and Reorient Camera and Go to Start Location from under
the compass (their keys and View › Go to Start Location still work).

The **compass** at the view's top right shows where north is, its red
needle turning with the camera. Under it:

- **Reorient Camera** (Ctrl+Alt+R): turn the camera to face north again,
  as the area first opened. It is a command, in Quick Open too (Ctrl+P,
  then `>`), and acts on the area shown last wherever the pointer is.
- **Go to Start Location**: look at the module's start location, or open
  the area it is in at it (View › Go to Start Location does the same).

The [minimap](#overlays) stands at the view's bottom right, 132 points
at most (in a view too short for it under the compass, it is left out);
where the view is too narrow for it and the coordinates' line at the
bottom left side by side, the line is cut short before it.

## Minimaps

**Export › Export Minimap…** (an area's right-click menu in the module
tree) saves the area's map as a PNG, as the game's map draws it: each
tile's picture (the tileset's `ImageMap2D`) turned as the tile is, north
up, unsaved tiles included. A tile without a picture is black, as in the game. `mg
minimap` does the same from the command line. Each picture keeps its own
size unless `--size` sets one; the game's are mostly 16 pixels.

**Export Minimap with Map Notes…** marks the area's map notes too, as
the game's map marks them: each waypoint whose map note is enabled gets
the game's own pin (the `ctl_map_pin` GUI model's picture, a hak's if it
has one), centered on the waypoint and sized as on the game's map (12
pixels where a tile is 16); a waypoint whose note is disabled, or that
has none, is left out, as the game leaves it out. The note's text isn't
drawn, as the game's map draws none of it (`mg minimap --map-notes
--json` lists each note's text and where its pin is in the picture). Unsaved waypoints are included. The game places a
pin at a whole pixel and spreads the area over its map less two pixels,
so its pins can sit a pixel or two from where Moonglow marks the
waypoint itself.

Several areas chosen together in the module tree have **Export ›
Export Minimaps…** and **Export Minimaps with Map Notes…**: they ask for
a folder and write each area's map into it as `NAME.png` (its ResRef),
asking once, with the files named, before writing over any of that name
there; the log says how many were written. `mg minimap MODULE AREA…
--to FOLDER` (or `--all`) does the same from the command line.

The same map shows in the area view's corner with the Overlays
popover's **Minimap**, and in **Setup Area Transition**, where a door's or
trigger's destination is picked on it ([Blueprints](05-blueprints.md#placeables-and-doors)).

## The camera

Aurora's bindings, plus a few of Moonglow's (change the keys in Tools ›
Options › Keyboard):

| Do | To |
| --- | --- |
| Ctrl + drag | move the camera over the area, the ground following the pointer (a closed hand shows it held; a tileset brush paints nothing with it) |
| Right drag, or middle drag | turn the camera (W A S D move it meanwhile) |
| Alt + middle drag, or Alt + drag with nothing selected | move the camera (with a selection, Alt + drag raises or lowers it, wherever the drag begins, as in Aurora); with Paint on and placeables chosen, in Select Tiles and with a tile brush in hand, Alt + drag always moves it, and paints or selects nothing (Paint with none chosen is as Select Objects: Alt + drag raises the selection) |
| Middle drag, Alt + middle drag, with Tools › Options › Area › **Middle drag moves the view** | move the camera, turn it: the two middle drags swapped ([Options](10-options.md#view)) |
| Alt + middle click | look at the ground clicked: the camera's focus goes there at once, at the ground's height (on its walkmesh, else on the tile's floor), its distance, turn and tilt kept, as Alt + middle click in Blender; a click on the sky or off the area does nothing |
| Wheel, or a pinch on a touchpad | zoom (slowly with Shift, or with Ctrl unless the pointer is on a selected object that takes a scale; when painting tiles, Shift is the brush's) |
| Sideways scroll (a tilted wheel, a second wheel, two fingers sideways on a touchpad) | move the camera left and right, as the screen has it |
| Arrow keys, W A S D, or numpad 4, 6, 8, 2 | move the camera |
| Numpad 7, 9 | turn |
| Numpad 1, 3 | tilt |
| Z, C | move the camera up, down |
| Ctrl + Shift + wheel, or Ctrl + Shift + middle drag | move the camera up and down, finely |
| Numpad 5 | look straight down at the whole area (and back to the ground) |
| F, . | Focus Selection: center the camera on the middle of what is drawn of the selected objects (their models' boxes, the yellow box a selected object shows, not the point at their feet; an encounter's or trigger's outline; for a sound or anything without a model of its own, where it stands; or the start location), drawing back far enough to see a tall one whole; `.` also works right after clicking a row in the Outliner or module tree, where letters go to the rows |
| F10 | select tiles or objects (Aurora's; with the pointer over the area's view, shelf or header) |
| B | Paint on or off |
| Ctrl+Alt+R | Reorient Camera: face north again (wherever the pointer is: the area shown last) |
| X, T, N, Shift+N, R, Shift+R | the tile tools: the Eraser, Refine Tile, Next and Previous Tile Appearance, Rotate Tile and clockwise ([Painting terrain](#painting-terrain)) |
| Double-click an object in Find Instance's hits (Search Results), or Enter on it | go to it |

The keys drive the area view the pointer was in last, also while the
pointer is over the palette or the module tree (not while you type in a
field). The letters and digits among them don't while a tree goes to its
lines by them: the module tree under the pointer, a conversation's tree
while it has the keys ([Conversations](06-conversations.md)).

## Selecting and arranging objects

| Do | To |
| --- | --- |
| Click | select an object (the one whose model is under the pointer: a click through an arch reaches what is behind it). An object standing inside a trigger's or an encounter's outline is clicked, dragged and right-clicked as itself, the outline selected or not; where outlines alone are under the pointer, repeated plain clicks cycle through the overlapping triggers and encounters, and a right-click keeps the one selected (for Add Spawn Point) |
| Shift + click | add the object to the current selection (Shift + click on empty ground keeps the current selection) |
| Ctrl + click | add it to the selection, or take it out |
| Drag on the ground | select the objects in the box (**Shift + drag** adds the boxed objects to the current selection) |
| Drag the selection | move it over the ground |
| Alt + right drag | turn the selected objects |
| Drag the ring around them | turn them as the pointer goes round |
| Shift + drag a tilt ring | tilt their models about X (red) or Y (green) |
| Shift + drag the square handle | scale their models: away from the object larger, toward it smaller |
| Ctrl + wheel, the pointer on one of them | scale their models, as in Aurora: up larger, down smaller |
| Shift + drag an arrow | move them along one axis alone: east (red), north (green) or up (blue) |
| Q, E | turn them 15° left or right (or by the snapping angle); with Shift, 90°. Shown at once, and one step of Undo once the keys rest, however many presses (Escape drops it before then). Pressed while you drag the selection, the turn goes with the drag: one step as you let go, and Escape drops both |
| G | drop them to the ground |
| Shift+G | drop them onto the placeable below |
| Page Up, Page Down | move them up or down to the next flat surface: a placeable's top, a floor, the ground (also a blueprint about to be placed) |
| Alt + drag | raise or lower them (not creatures, which stand on the ground) |
| Delete | delete them |
| Escape | select nothing (it drops a drag, a brush or a paste first) |
| Ctrl+C, Ctrl+X, Ctrl+V | copy, cut, paste (in this area or another): the copies follow the pointer, each outlined by its model's box, and Q and E turn them together before the click puts them down |
| Double-click | open the object's Properties in the Right Dock's Properties panel, the object selected ([Blueprints](05-blueprints.md#instances)); on overlapping triggers and encounters, one of them already selected, that one's (the first click's cycling is taken back); a double click on a row in the module tree or the Outliner focuses the camera on the object instead, and a triple click there opens its Properties in a tab or window |
| A row of the Outliner or module tree (the Left Dock) | single-click selects its object without moving the camera (with Ctrl and Shift as in the view); double-click goes to (focuses) it, and a third click opens its Properties, as its menu's Properties does. While shown, the Outliner follows the view's selection and leaves the module tree where you left it: see [The Outliner](02-main-window.md#the-outliner) |

Every move, turn and deletion is one undoable step. The view's corner
shows the pointer's position in the area, to the centimeter, and the
tile there: its model's name (`ttr01_a01_01`), its column and row, and its
height and turn when it has them. With one tile selected (Select Tiles),
it names that tile too.

**How the handles look**: every handle is drawn as a fine line over a
thin dark edge, so that it reads over grass, snow or a bright floor
alike, and over the object too (the handles are drawn over everything,
whatever stands in front). A white dot marks the object's place, the
point the handles are about; the selected object's box is a thin amber
line under them, drawn with the picture: over every model, but under
what is drawn over the view (the handles, trigger and encounter
outlines, a light's sun, the door arrows). The handle under the pointer is lit, brighter and
thicker, the rest of that object's handles fade to half (with several
selected, the others' stay as they are), and a small chip beside the
pointer names what a drag on it does: **Turn**, **Move East or West**,
**Move North or South**, **Raise or Lower**, **Tilt (Y Rotation)**,
**Tilt (Z Rotation)**, **Scale** (on an encounter's spawn point, **Turn
Spawn Point** and **Move Spawn Point**; on the start location's marker,
**Turn Start Location** and **Move Start Location**, its ring and arrow
lit and thicker). The pointer becomes an open hand over any handle and
a closed one while you hold it. A handle is lit, named and given the
hand only where a press would take it: not with Ctrl held (the
camera's) or Alt (which raises or turns the selection by the drag), nor
with Shift over a spawn point (Shift takes the other handles), nor while
a blueprint, an appearance, a light, the start location or a paste is
being placed, an outline drawn anew, Select Tiles, Paint's brush or a
terrain brush is in hand (a tile or group brush leaves a press on a
handle to it).

While a handle is dragged, a chip beside it says the value it sets,
with a strip in the handle's color at its left: the facing in degrees by
the turning ring's triangle (`182°`), the angle by a tilt ring's grip
(`Y Rotation 12°` for the red one, `Z Rotation 12°` for the green: the
game's own field names, Adjust Location's **Y rotation** and **Z
rotation**, though the red ring
turns the model about its X axis; within half a turn either way, as the
field holds it, so that from 170 a turn of 30 reads `-160°`), the
coordinate by an arrow's tip (`X 28.00 m`), and the size beside the
pointer (`Scale 1.25`). What the drag has done shows too: a turn fills a
faint wedge from where the object faced to where it faces now, with a
hollow triangle where it began, and with **Turn** set, small ticks on
each object's ring at the facings a snapped turn brings it to (the first
selected object snaps to the angle, the others turn by as much); a tilt
the same wedge in its ring, the other ring hidden while it is led, with
a hollow dot where it was taken; an arrow a faint line along its axis
across the view and a hollow dot where the object stood; the scale
handle a hollow square where it began. The Status Bar says the snap
where the drag snaps: the Turn snap for a turn, a tilt and the start
location's turn; the grid for a move and for a scale, in steps of 0.05.
The chips follow the light or dark theme; the handles look the same in
both, over the same picture.

**The turning ring**: an amber ring lies around the
selected object, with a small triangle on it the way the object faces. Take the
ring anywhere along it (near it is enough) and lead it round: the object
turns with the pointer, its facing shown in degrees; with several
selected, each has its ring (and with Shift its tilt rings and arrows),
any of which leads them all: each turns about itself by the same angle. With
**Together** on (beside Turn on the header), they turn about their
middle as one instead, keeping their places among themselves, like a
prefab turned whole; Q and E turn them so too. A trigger or an
encounter turns by its outline: alone about the outline's middle (an
encounter's spawn points go round with it), and with the others when
they turn together. **Turn** on the
header snaps it. **Tools › Options › Area** switches the ring off.
The ring, and the tilt rings, arrows and scale handle below, keep their
size on screen however near or far the camera is (about a tenth of the
view's height, or of its width where it is narrower): looking closely
at something small, a piece of fruit on a table, they are as small as
it and stay in the view.

**The tilt rings**: hold **Shift** and two upright rings take the turning
ring's place, red and green, the half of each that is behind the object
(seen from the camera) fainter, so that you can see which way it leans. Lead the red one round to tip the model
about its X axis, the green one to lean it about its Y axis; the angle
shows in degrees, and **Turn** snaps it. This is the rotation of EE's
visual transform (the one **Adjust Location…** has as numbers): the red
ring sets its **Y rotation** and the green one its **Z rotation**, which
is how the game reads them (see Adjust Location below). It is the
model that tilts, not the object: what it blocks (its walkmesh) stays
as it was.
Creatures, items, doors and placeables that aren't **Static** have the
rings; the game draws a static placeable without its visual transform,
and its right-click menu has **Make Dynamic** to clear Static. A dynamic one's
has **Make Static**, which also takes its visual transform away, as
Aurora does. (The game draws static placeables, and finds paths around
them, more cheaply: keep scenery that needn't tilt static.) A ring
seen edge-on (from straight above, both are lines over the object) is
led along its line.

**The scale handle**: with **Shift** held, a white square stands on a
stalk up and to the right of the selected object. Pull it away from the
object to make the model larger and push it toward the object to make it
smaller: twice as far from the object's feet, twice the size. The
square follows the pointer as you drag (the other selected objects'
handles move out or in along their stalks as far), and the size shows
beside it; with **Snap** on it goes in steps of 0.05. The model grows
from its feet, so it stays on the ground, and every way alike, as the
game draws it: the game scales a model by one number (`ScaleX`), the
same every way, whatever its file's `ScaleY` and `ScaleZ` say, and
Adjust Location's Scale is that number (a placed creature's
Properties have it too, on their Appearance page). Like the
tilt, it is the model that changes, not what it blocks, for the objects
a tilt works on;
several selected objects each scale about their own feet. Escape drops
the drag.

**Ctrl + wheel** scales the selected objects too, as Aurora's does: with
the pointer on one of them, turn the wheel up to make their models
larger and down to make them smaller, about a twentieth a notch. With
the pointer anywhere else, Ctrl + wheel zooms the view slowly, so that
the wheel turned while Ctrl still moves the view (Ctrl + drag) leaves
the selection's size alone; with nothing selected it does nothing, as
in Aurora. The
size shows beside the pointer and in the Status Bar; it becomes one
step to undo when Ctrl is let go or the wheel rests (Escape, or Undo
meanwhile, drops it). It works on what a scale works on: creatures,
items, doors and placeables that are not static. A static placeable
takes no scale (the game ignores one): clear **Static** in its
properties first; the Status Bar says so, and the wheel zooms the view
slowly, as it does with nothing selected that takes a scale.

**The arrows**: with **Shift** held, three arrows stand out from the
selected object: red to the east, green to the north and blue upward,
each with a solid head. Take an arrow's head and lead it along: the object moves along that axis
alone, however the pointer strays, with its place on the axis shown in
meters. East and north keep its height as it is (a raised placeable
stays where it was raised, whatever the ground below; a trigger's
corners go onto the ground under their new places), and **Snap**
snaps along the axis; up raises or lowers it, as Alt + drag does. A
click or a drag on a handle (an arrow, a ring, the scale handle) is the
handle's, even where another object lies behind it or stands on it,
with one exception: a selected trigger's or encounter's ring gives way
to an object standing on it (not another outline), which is clicked and
dragged as itself. A click on a handle leaves the selection as it is.
They move the object itself, so they work for static placeables too;
creatures stand on the ground and have no blue arrow. An arrow pointing
at the camera (the blue one, from straight above) is led up and down
the screen.

**Lights**: right-click the ground and choose **Add Light Here**, then
a color, or choose a color in the palette's **Lights** and click
where it goes (Shift + click places more; a right click or Escape over
the view stops). Moonglow puts one of the game's invisible light placeables
there ("Light, White" and the six others of placeables.2da), a little
above the ground: it lights what is around it in the game and needs no
custom content. It shows as a small sun in its color; select, move and
raise it as any placeable. **Light Color** on its right-click menu gives
it another of the colors. Selected, a ring in its color shows how far
it reaches: where the game's light ends, 20 m out, the light fading
all the way there. These are the game's fixed lights: seven colors, one
reach. A hak that adds rows of the same kind (a `LightColor`
on the model `dag_invisible`) adds to the list.

### Lights of any color and reach

With **Tools › Options › Area › Lights of any color and reach, written into a
hak** on (off by default, so that nobody writes into a persistent
world's haks without meaning to; a project's `moonglow.toml` can say it
for the team: `[lights] generated`), **Add Light Here** and the
palette's **Lights** have **Custom Light…** too. It opens a **Custom Light**
section in the Right Dock (not a window; it shows the dock if it was hidden
or folded, with the section in front), which takes the
light's **Color**, **Radius** (its light ends at twice it), a
**Multiplier** that lengthens its reach (the game lengthens a model
light's reach by it, not its brightness), its **Priority** (1 to 5:
where more lights shine at one place than the game draws, those of
priority 1 are kept), its **Flicker**, whether creatures' shadows are
cast from it, and whether it lights creatures and placeables as well as
the ground.

**Flicker** is **None** (a steady light, as the game's own are) or one
of four: **Candle** (slight and quick), **Torch** (deeper), **Fire**
(deep and quick, as flames leap) and **Pulse** (a slow, even swelling
and fading). A flickering light's model keys its light's color in its
`default` animation, a short cycle the game plays over and over. The
game plays a placeable's `default` only where the placeable is
dynamic, and holds a static one's still, so a flickering light is
placed as a dynamic placeable (its placed instance's **Static**
unticked, and its placeables.2da row's `Static` 0), and the section
says so under the settings. It is placed **Plot** too: a static
placeable can't be destroyed, but a dynamic one can (a fireball takes
placeables), and a light should not be. A dynamic placeable costs the game more
than a static one (the game merges static ones into the area's tiles as
it loads: [Static placeables, many at
once](#static-placeables-many-at-once)), so keep flicker for the lights
that need it. Ticking
**Static** on a flickering light stops its flicker, in the area view
as in the game; **Make Placeables Static** leaves flickering lights
dynamic, and says so. A blueprint made of a flickering light's row
must have **Static** unticked too. A steady light writes exactly what
it wrote before lights could flicker.

Two actions are at the top of the section: the main one and **Cancel**.
The main one is **Write and Place**, or **Place** where a light of the
same settings is in the hak already (its row is used again); on **Change
Light…** it is **Write and Change** or **Change**. Beside them the
section says where the light goes (at the point clicked, placed with a
click, or how many lights it changes). Where the main action is grayed
out, why is said right under the two (choose the hak, say). While the
section holds the keys (outlined in the accent), **Enter** does the main
action (from the new hak's name field too) and **Escape** is Cancel;
**Escape** in the new hak's name gives up the field alone, and a second
one cancels. A click anywhere else, Properties included, takes the keys
from it. The section closes with its area's tab, when generated lights
are turned off, and when another module is opened.

**Written Into** chooses the hak: one of the module's own (not the
game's), or a new one, by the name typed, made in your user folder's
`hak` and put at the top of the module's hak list. Nothing is chosen
at first (but the project's `[lights] hak`, where that is one of the
module's), and nothing is written until one is. Before anything is
written the section says what: the model (`mgl_` and twelve letters and
digits, named by the settings) and placeables.2da with its row, into
which hak, from which copy of the table, and that the module's players
must have that hak (a persistent world ships it to them, by NWSync or
by hand). **Write and Place** writes them (a hak that is there is first
kept beside itself as `.bak`), has the game data read them again, and
puts the light where the menu was opened (from the palette: where you
click next).

The placeables.2da written is the copy the game reads now (another
hak's, or the game's; never one in the module file itself, which the
game does not read), with the light's row added at its end, or at the
project's `[lights] first_row` (a range the team keeps for lights). So
the hak must be the one whose copy the game reads, or above it: a hak
below another that has placeables.2da is refused, and the section says
which to choose. A light of the same settings as one written before is
the same model and row: nothing is written again. A hak open in the
hak editor is refused too (close it there first). So is a light whose
row would be past 65535, the last the game can carry (a table that
long, or a `first_row` past it): the game would draw another row's
model.

A light made so shows as the game's do: a small sun in its color, a
ring where its light ends when it is selected, and the view lit by it.
Lights made so are listed on the palette's Lights, under the game's,
and on Add Light Here. **Change Light…** on a selected one gives it
other settings: another row (and model), written as Custom Light writes
them, the light made dynamic where it now flickers and static again
where it no longer does; Undo gives it its row back (what was written
stays in the hak). The area view plays a dynamic light's flicker while
**Animations** is on.

**An encounter's spawn points**: each spawn point is drawn as a
3D wireframe prism oriented the way what spawns there faces, with its
facing arrow on the ground. With the encounter selected, the tip of each
spawn point's arrow is a handle (lead it round the point to turn, snapped
with **Turn**) and the square at the foot of its prism is another (lead
it over the ground to move the point while the encounter stays where it
is). A right-click where overlapping encounters or triggers alone are
under the pointer keeps the one already selected, so **Add Spawn
Point** adds to the selected encounter.

**An encounter's outline color**: encounters are outlined in orange, and
so are their spawn points. To tell overlapping encounters apart, give
one a color of its own: **Outline color** on a placed encounter's
Properties › Basic (a swatch, or any color from the picker). Each pick
is stored at once as one Undo step, a drag on the picker when you let
go, and closing the picker, Escape too, keeps it. Selected, an encounter of its
own color keeps it, drawn wider over a dark edge; one without turns the
selection's color, as before. **Default** takes the color off. Moonglow
keeps the color in a field of its own on the placed encounter
(`MG_OutlineColor`), which the game ignores. Aurora drops it when it
saves, and the outline is orange again. Unlike a lock, a nasher
project's files keep it, so a team shares the colors. Copy and paste,
Update Instances and Replace Selected keep it; Add to Palette and
Export as Blueprint… leave it out of the new blueprint.

What you are dragging stays in hand while another button turns the
camera (hold the middle button too and swing the view, or move it with
**Middle drag moves the view**), until you let go
of the button that holds it. **Escape** drops the drag: nothing moves.

**Snapping** (the header's **Snap** and **Turn**):
- **Snap** moves objects to a grid of 0.25 to 5 m as you drag, place or
  paste them.
- **Turn** turns them in steps of 5° to 90°, or of any number of degrees
  typed beside **Other** in its list.

With several selected, the first selected snaps and the others keep their
places and turns around it.

**Right-click** the selection for its menu (a right-click on an object
not selected selects it first; where the outlines of triggers or
encounters alone are under the pointer, one already selected stays so;
Properties last, as in Aurora):

- **Find in Palette** (one object at a time, left out with several selected; in a read-only area too):
  the Palette shown (unfolded, in front of the Preview), on the object's
  type, with the blueprint it was made from (its `TemplateResRef`)
  selected: in the Custom palette where the module's custom palette has
  it, else in the Standard one. Its categories open down to it and its
  row is brought to the middle of the list; a search that would hide it
  is cleared, one that finds it kept. The blueprint is then in hand, as
  a click on its row puts it: a click in the view places another, and
  Escape or a right click lets go of it. Where neither palette has that
  blueprint (one taken out of the module, or from a hak the module no
  longer lists), or the object names none, the Log says so and the
  palette stays as it was. The Outliner's and the module tree's menu of
  a placed object have it too. Aurora has no such command.
- **Adjust Location…**: an exact position and bearing, and the visual
  transform that EE added (scale, rotation and offset of the model) for
  creatures, doors, items and placeables that aren't Static. While open,
  Adjust Location stays live: selecting another object (or nothing)
  saves what you changed and not yet applied, each save one step to
  undo, and the window goes on with the new selection (or says to select
  an object), and a click anywhere outside the window saves it too,
  the window staying open. In an area another builder holds, in a
  project that keeps those read-only, nothing is saved: the window keeps
  what you changed, on the same object, and says why, with OK and Apply
  off. Dragging the object in the view while clean updates
  its numbers live. The area view previews what you change before it is
  applied. The fields are in a grid of four columns (X, Y; Z, Bearing
  (°)), and the visual transform has its own under **Visual Transforms**:
  Scale, Animation speed; X rotation, X translation; Y rotation, Y
  translation; Z rotation, Z translation. The footer has **OK** (the main
  button, which Enter presses), which sets what you changed and closes
  the window, **Apply**, which sets it and keeps the window open (each is
  one step to undo), and **Cancel** (**Cancel** and **Escape** take back
  what was changed since the last save, not what was saved when the
  selection changed or you clicked away: Undo takes that back). The
  rotations are
  named as Aurora names them and the game reads them, which is not by
  the axis each turns about: **X rotation** turns the model about its
  upright axis (as Bearing does), **Y rotation** tips it forward or
  back about its own X axis (east at Bearing 0), and **Z rotation**
  leans it to one side about its own Y axis; the game makes them in
  that order, X outermost. **Scale** scales the model every way alike
  (the game reads one number, `ScaleX`, and Moonglow writes the three
  alike, as Aurora does; a file whose `ScaleY` or `ScaleZ` differs,
  set by hand or by another tool, keeps them until Scale is changed,
  and the window says so), and the offsets move it along the
  object's own axes, turned by its Bearing but not by the rotations.
  With several objects selected, only the visual transform's fields you
  changed are set on each: a new Scale leaves each object's own
  rotations and offsets as they were, and a new X rotation its Scale.
  The area view draws all of this as the game client does. None of it
  changes what the object blocks: the game keeps a placeable's or a
  door's walkmesh where the object's position and Bearing put it, at
  its own size, whatever the visual transform (a static placeable's,
  and one a script sets, alike), and **Object walkmeshes** draws it
  there. A placeable scaled up blocks no more than it did; for one that
  blocks more, its model needs a larger walkmesh, which **Position ›
  Bake Walkmesh to Transform…** makes (below). A static
  placeable is offered none, as in Aurora: the game draws a static
  placeable without its visual transform, whatever its file has (the
  server keeps it, but players don't see it). The window says so;
  uncheck **Static** in its Properties to transform it. Checking Static
  (in Properties, or Make Static) takes the transform off, as Aurora
  does, so a static placeable with one in its file was made elsewhere:
  the window says so, and Verify warns of it (`static-transform`), with
  a **Take the transform off** button.
  **Animation speed**, beside Scale, is how fast the model's
  animations play (1 as made, 2 twice as fast: the script's
  `OBJECT_VISUAL_TRANSFORM_ANIMATION_SPEED`). What a script can give an
  object besides, the window shows under the fields and keeps as it is:
  a creature's head, tail, wings or cloak transformed alone
  (`SetObjectVisualTransform`'s scopes, kept in a saved game or a
  module made from one), which the area view draws on that part, about
  the node it hangs from, the rest of the creature as it is, as the game
  draws them; an item's (a weapon of three parts lying in the area: the
  whole item, its middle, its top), drawn on those parts; and a lerp
  in progress (a value on its way from one to another over some
  seconds), drawn at its end. Setting that value here ends the lerp; a
  value left as it is keeps it.
- **Focus Selection** (F or `.`): centers and zooms the camera onto the
  selected objects or start location: the middle of their models' boxes
  (a tree's crown and trunk, not its foot), a trigger's or encounter's
  outline, or where an object without a model stands. A double click on
  an object's row in the module tree or the Outliner frames it the same
  way.
- **Position**, the quick ways of setting where the selection stands
  and how it faces:
  - **Position › Drop to Ground** (G): puts raised objects back on the
    ground under them. A trigger or an encounter comes down (or up) as a
    whole, until its lowest corner is on the ground.
  - **Position › Drop onto Object** (Shift+G): sets each selected object
    on the placeable or door below its center (a skull on an altar, a
    book on a table), by that object's model, up to 2 m above it; with
    nothing there, on the ground. Not creatures, which the game stands on
    the ground. **Onto Objects** on the header places them so in the
    first place.
  - **Position › Up to the Next Surface** (Page Up) and **Down to the
    Next Surface** (Page Down): move the selection up or down to the
    next flat surface straight above or below the first object
    selected: the top of a placeable or door (by its model: a market
    stall's counter, the shelf behind it, its awning), a bridge or an
    upper floor, the ground. Drag a fruit to a food stand, press Page
    Up, and it sits on the counter; again, on the shelf. Only faces that
    face up and slope less than about 45° count (not a counter's
    underside, a sloped roof or a cliff), and the selected objects
    themselves don't. The others selected move with the first, by as
    much. Creatures, triggers and encounters stay, as the game stands creatures on
    the ground: with one of them selected first, the log says so. With
    nothing higher or lower there, the log says that too. They move a
    blueprint about to be placed as well, before it is laid (chosen in
    the palette, or dragged from it or from the Placeable Gallery): its
    ghost goes up or down a surface from where the pointer puts it, keeps
    to that as the pointer moves (two up stays two up), and is placed
    where it shows. A blueprint chosen anew starts where the pointer puts
    it.
  - **Position › Random Facing**: turns each selected object to face a
    way of its own, at random (by the snap angle, if one is set): for
    trees and rocks placed in numbers.
  - **Position › Bake Walkmesh to Transform…** (placeables): makes a
    placeable block as it is drawn. The game never moves a walkmesh by
    a visual transform, so a large stone scaled down to sit on a desk
    still blocks the floor around the desk. A bake gives the object a
    copy of its model under a new name (`mgbk_0001`): the same model,
    animations and textures, only its own name changed, compiled again;
    its walkmesh (`.pwk`) is the original's moved as the game draws the
    model (scaled, turned, tilted and moved by the visual transform),
    and a `placeables.2da` row that copies the object's row with that
    model. The object's **Appearance** becomes that row; its visual
    transform stays, so it looks as before. The models go into the
    project's hak, which the module lists (the first bake adds it), and
    the rows into the project's rows file, for the project's own build
    to add to the `placeables.2da` it writes: the project file's
    `[bake]` says which hak, which rows and which file (see [The project
    file](03-modules.md#the-project-file-moonglowtoml)). Without `[bake]`, or on a
    static placeable or one with no visual transform, the item is
    grayed out and its tip says why. It opens a **Bake Walkmesh to
    Transform** section in the Right Dock (not a window), which says what
    it will make before anything is written (the name, the row, the hak, the rows
    file, or an earlier bake taken again) and turns on **Object
    walkmeshes**, which draw the selection's walkmesh as it is (orange)
    and as baked (green). **Bake** makes it: one step to undo, which
    takes the hak and the rows file back too. Two placeables of one
    model and one transform (within a millimeter and a tenth of a
    degree) share one bake, so baking five stones the same way makes
    one model; several selected are baked together. **Bake** and **Cancel**
    are at the top of the section, above its plan lines, the two color
    chips (the walkmesh as it is, and as baked) and its note. Where it
    can't bake, **Bake** is grayed out and why is said right under the
    two buttons. While the section holds the keys (outlined in the
    accent), **Enter** bakes and **Escape** cancels; a click anywhere
    else, Properties included, takes the keys from it. The section
    closes with its area's tab, and when another module is opened. A
    model with no walkmesh has nothing to bake, and the section says so. Until the
    project's build adds a row, the game has no such row, and Verify
    says so (`bake-row-pending`); Moonglow draws the object as the
    build will make it meanwhile. Rows are never ones the game's table
    (the haks', the game's) holds already, and never past 65535, the
    last row the game can carry. A module can't carry its own
    `placeables.2da` (the engine reads none of a module's, measured), so
    the rows reach the game only through a hak.
  - **Position › Unbake Walkmesh** (on baked placeables): sets each
    back to the row its bake copies: the walkmesh is the model's own
    again, the visual transform as it is. The baked model stays in the
    hak until a save tidies it (below).

  When you save, Moonglow looks for baked models and rows no placeable
  of the module (placed, or a blueprint) uses any longer, and asks:
  **Tidy Up** takes them out of the rows file and the hak (kept beside
  itself as `.bak`), **Keep Them** leaves them (and isn't asked of the
  same ones again). It checked this module alone: another module, or a
  blueprint in a hak, may still use one, so nothing is taken out unasked.
  `mg bake-walkmesh` does the same from the command line.
- **Arrange** (several selected; the first selected leads):
  - **Line Up West–East** or **South–North**: on a line through the first.
  - **Space Evenly**: evenly spaced between the two farthest apart.
  - **Face Alike**: facing as the first does.
  - **Mirror West–East** or **South–North**: mirrored about the
    selection's middle, facings too.

  Objects keep their height above the ground.
- **Lock**: locked objects can't be selected by a click or a box, so you
  can work around them: a click on one picks what is behind it. **Unlock All** (on any part of the area) frees
  them. Moonglow marks a locked object with a field of its own
  (`MG_Locked`), which the game ignores. Aurora drops it when it saves,
  unlocking the object. A nasher project's files don't carry it: Moonglow
  keeps the project's locks in its own folder (see
  [nasher projects](03-modules.md#nasher-projects-version-control)), so
  locking never shows in a diff. A blueprint made of a locked object
  (**Add to Palette**, **Export as Blueprint…**) is not locked.
- Doors: **Reverse Door**, **Initial State** (open or closed, locked).
  Placeables: **Initial State** (open, active…). Sounds: **Mute** or
  **Turn On**. Triggers and encounters: **Redraw Polygon**; encounters:
  **Add Spawn Point** (at the point you right-clicked).
- **Conversation**, **Inventory** (creatures, placeables with an
  inventory, stores).
- **Reuse**, what is selected kept to place again:
  - **Reuse › Add to Palette**: the instance as a new custom blueprint
    (its ResRef after [your builder
    code](03-modules.md#your-builder-code), where you have one), named as
    Aurora names it: a creature's or an item's its blueprint's numbered
    past those in use (`w2guard` gives `w2guard002`, `nw_wswls001`
    `wswls003`); a placeable's, door's, trigger's, sound's or waypoint's
    its blueprint's without a reserved prefix (`nw_`, `plc_`, `x0_`…)
    where that name is free (`nw_waypoint001` gives `waypoint001`), else
    numbered (`mgp_utd001`). The new blueprint opens in its window: OK
    keeps it, and its Cancel (or Escape; its tab's close button too with
    Options' **Closing a window cancels its changes**) takes it back,
    the instance naming its blueprint as before, as in Aurora.
  - **Reuse › Export as Blueprint…**: the instance written into an
    archive (`.erf`) as a blueprint of its own, made and named as Add to
    Palette makes one (with the items it holds, each an item blueprint),
    but not added to the module; with the module's resources it uses (its
    scripts, its conversation), for another module's **File › Import…**.
    The module tree's menu of a placed object has it too (at its top level).
  - **Reuse › Save as Prefab…**: the selected objects, kept under a name
    to place again (see below): a group of placeables to copy around, in
    this area or another.

  Add to Palette and Export as Blueprint… are for one object at a time.
- **Test › Test From Here**: starts the game at the point you
  right-clicked, facing the way the camera looks, with the module as it
  is now (see [Build, verify and test](09-build-and-test.md)). **Test ›
  Test From Here, Choose Character** does the same through the game's
  character selection.
- **Create Waypoint**: a waypoint where the object stands. **Create Set…**
  (waypoints): name the selected waypoints `<name>_01`, `<name>_02`…
- **Levelup Wizard…** (creatures), **Setup Store…** (a creature or
  placeable as a shopkeeper: its conversation, a store and the script that
  opens it; see [Setup Store](#setup-store)), **Add Popup Text…** (a
  placeable that speaks a line when clicked).
- **Variables…**: the object's local variables (with the project's
  [described variables](03-modules.md#described-variables) offered).
- **Properties**, the last item: the object's properties as placed in
  the area (an instance can differ from its blueprint), in a tab or a
  window of their own with OK and Cancel, as the Properties panel's
  **Open in Tab** opens them (the panel, the Right Dock's lower section,
  shows them for what is selected without either:
  [Blueprints](05-blueprints.md#instances)). With several
  objects of one kind selected, one window edits them together: a field
  changed there changes in all of them. It shows the first one's values,
  with **≠** before a field where the others have another (so too for
  blueprints edited together from the palette): every field set on each
  has the mark (names in every language, descriptions, sliders, colors,
  appearances, the conversation, the variables, each of an area's flags),
  and the pointer resting on it says what it means. The note over the
  fields says so ("≠: they differ there"); with more than 65 objects
  selected the others are not compared with the first, no field is
  marked, and the note says "more than 65 selected: mixed markers
  omitted". A list the Visuals
  page sets whole (texture and animation replacements, shader
  parameters) says so under its heading where they differ. The pages
  of lists (inventories, classes, skills, feats, spells and the rest)
  are edited on each, as for blueprints edited together ([Blueprints](05-blueprints.md),
  "Lists edited together"): an entry some have is marked ≠ with how
  many, one added goes to each that lacks it, one removed is taken from
  each.

### Setup Store

**Setup Store…** asks what Aurora's Store Setup Wizard asks: the
shopkeeper's lines, the store blueprint, and a friendlier faction for a
hostile shopkeeper, on three steps (Conversation, Choose Store, Finish) listed at the
window's left, with a page bar over each page and the footer's **< Back**, **Next >**,
**Finish** and **Cancel**; the window is resizable. **Finish** makes, as one step to undo, the
conversation (`store001`), the script that opens the store
(`openstore001`, which calls the game's `OpenStore`, or
`gplotAppraiseOpenStore` with appraise checks), the store placed where
the shopkeeper stands with its blueprint's tag, and the shopkeeper's
conversation. A conversation or a script of the name typed that the
module has already is replaced, and the first page says so under the
name.

A server with its own way of opening stores (its prices, its
reputation, its logs) says so in the [project
file](03-modules.md#the-project-file-moonglowtoml)'s `[store]`:

- `open_script`: the reply that opens the store runs this script, and
  no `openstoreNNN` is written (the wizard's page says so; the log warns
  when neither the module nor the game has the script);
- `tag`: the store's tag, `{area}` the area's tag and `{n}` the first
  number no other object of the module has (`{area}_STORE_{n}`), or of
  the area, for a tag `[tags] unique_in_area` names; without
  a pattern the blueprint's tag, with a number where another object has
  it. Either way no two stores share a tag, and the last page says it;
- `blueprint`: the store blueprint chosen at first;
- `keeper_variable`: a String variable set on the shopkeeper to the
  store's tag, where the project's script reads it.

## Placing objects

Choose a blueprint in the palette and click in the area to place it, or
drag it onto the area from the palette or the module tree. Until it is
placed, a see-through copy in a blue box follows the pointer where it
would go (on the snapping grid; a door on the hook in reach, see below). Nothing is
placed or pasted on the void around the area, where no copy shows, and
a drag leads what it moves no further than the area's edge. **Q** and
**E** turn it as they turn a selection (Shift + Q and E by 90°), and it is
placed facing that way; a door on a hook faces as the hook does. With **Onto
Objects** on (the header, beside Together) it goes onto the top of the
placeable or door the pointer is on, by that object's model (a book on a
table, a skull on an altar), as Drop onto Object sets it after; where
that top is more than 2 m above the ground (a tree's canopy) it goes on
the ground, as with the switch off. Shift + click places it and keeps it
chosen for another; a right click or Escape over the view lets it go
(over a window in front of the view, the window takes Escape, and the
copy and the coordinates in the view's corner wait for the pointer to
come back to the view).

**Doors** go on a tile's door hook when you click or drop them within
4 m of one: the hooks show as short green lines across the doorways
while a door is chosen, the one it would go on bright, and the door
faces as that hook does (of the tile under the pointer, where a doorway
between two tiles has a hook in each). With no hook in reach, the door
is placed where you click or drop it, on the ground as a placeable is,
and **Q** and **E** turn it. Hold **Alt** (Option on a Mac) to place it freely near a hook
too (no hook is lit then; on Linux, where the window manager takes Alt
+ click to move windows, press Alt after the button, before you let
go). The Status Bar says which it will be: *On a
door hook* or *Free*. Dragging a placed door moves it freely and snaps
it onto a hook once it comes within reach of one, facing as the hook
does; hold Alt (pressed after the drag begins, since Alt + drag raises
the selection) to keep it off the hook. A door placed freely turns as
any object does (Q and E, its ring, Adjust Location). Aurora places
doors on hooks alone, and builders moved one off its hook with Adjust
Location; Moonglow places them anywhere. A tile changed (painted,
replaced, Change Tileset, Resize Area) takes away only the doors that
stand on its own door hooks; a door placed freely stays where it is.

Triggers
and encounters are drawn point by point: click each corner, double-click
to close the outline. For a rectangle, click one corner, press Alt (the
rectangle to the pointer shows), then click the corner opposite: its
sides run east and north, and it is placed at once (the same in
**Redraw Polygon**). Alt may be held for the click or let go before it:
on Linux, many window managers keep a click with Alt held for
themselves, to move the window, and there it is let go first. Escape
drops the outline, to begin again point by point. Turn the rectangle
after, by its ring, if it is to lie another way.

However you click the corners, a trigger is saved as Aurora saves it:
its corners counterclockwise seen from above, from the westernmost one,
and the trigger standing at the first corner you clicked; each corner
0.025 m above the ground under it. That matters for area transitions:
the game shows one under the pointer, and lets a player click it, only
when its corners run that way and lie on the ground. A trigger drawn,
drawn as a rectangle the way you like, or redrawn is always so.
**Redraw Polygon** also puts the trigger itself at height 0 with every
corner on the ground, as Aurora's does: the cure for a transition that
was raised or left off the ground. Verify's `transition-hidden` finds the
transitions saved clockwise, and those left at another level, a meter or
more off the ground (see [Build and Test](09-build-and-test.md#verify-module)).

A trigger moved across the ground (dragged, led by the east or north
arrow, given a new X or Y in **Adjust Location**, turned with Q and E)
or pasted, in its own area or another, has each corner put back on the
ground under its new place, in the same step to undo. Raised or lowered
on purpose (Alt + drag, the blue arrow, Adjust Location's Z), it stays
where you put it; and when the ground changes under a trigger that
doesn't move (the terrain brush, a tile's height, Change Tileset), the
trigger is left as it was, as in Aurora: for an area transition, run
Verify, which says which ones are left at another level, where the
game may hide them.

**Edit › Find Instance…** opens the Bottom Dock on **Search Results**,
with the search form as the panel's header: **Search For** (the kinds),
**In Area**, **From Blueprint** and **With Tag**, and the buttons **Search**
(the main button) and **Clear**. The hits are listed under it as a table
(Type, Tag, Area, Blueprint); the form's line says how many were found
("No objects found", "1 object found", "12 objects found"). Enter in
a field searches, and Escape in a field closes the Bottom Dock. Tab goes
through the form to the table's heads; there the arrow keys choose a hit,
and Shift+Tab goes back into the form (after Enter in a field, back to
that field). In the least window the form
scrolls by whole lines, and a field reached by Tab is scrolled into
sight. The search
is a job, with progress and **Cancel**. Click a column head to sort by it,
and again to sort the other way. Click a hit to choose it; the arrow keys,
Page Up, Page Down, Home and End move the choice; Enter or a double click
goes to the object, and Ctrl+C copies the row. Opened by its command over
an area, the table keeps the keys until you click elsewhere, even with the
pointer over the area; the Status Bar shows its keys. Where objects were added
to or removed from its area since the search, going to one searches again
instead (the log says so): the list is then of the area as it is. Closing
the module clears the search.

**Prefabs** are groups of placed objects saved under a name, such as a
camp, a market stall or a furnished room: the way to copy a group of
placeables around.
- **Saving one:** select the objects (a click, Ctrl+click for more, or a
  box dragged around them), then **Save N as Prefab…** in the area
  header's More (it shows when several are selected), **Reuse › Save as
  Prefab…** on the selection's right-click menu, or **Save Selection as
  Prefab…** in the palette's **Prefabs**.
- **Placing one:** choose it in the palette's **Prefabs** (beside the
  blueprint types), or under **Edit › Prefabs**. It follows the pointer
  like a paste. A click places it, with the objects in their places
  around each other and at their heights above the ground.
- **What one holds** shows while the pointer rests on it in the
  palette's Prefabs: how many objects of each kind, and their tags.
- **By the keyboard:** after a click in the list (or F6), the list is
  outlined and Up, Down, Page Up, Page Down, Home and End move a cursor
  through the prefabs; Enter places the one it is at, as a click does.
- **Renaming one:** right-click it there and choose **Rename…**.
- **Deleting one:** right-click it and choose **Delete**. A prefab isn't
  the module's, so Edit › Undo doesn't bring it back: **Undo Delete**,
  above the list, does (for the one deleted last, until Moonglow is
  closed).
- **Copy and paste** do the same without a name: Ctrl+C on a selection,
  Ctrl+V in this area or another; **Q** and **E** turn what is being
  pasted (a prefab too) about where it goes, before it is put down.
  (Copying leaves a line of text on the
  system's clipboard, "Moonglow Toolset: 3 objects": Windows gives Ctrl+V
  nothing to do with an empty clipboard.) A paste that puts a tag on a
  second object says so: see [Duplicate tags](#duplicate-tags). A
  pasted trigger lands with its corners on the ground where it is put
  down (Aurora's paste leaves it as high in the air as the ground is
  there).
- **Any area, any module:** prefabs are kept in Moonglow's data folder, in
  `prefabs` (see [Troubleshooting](13-troubleshooting.md)). Copy the
  `.prefab.json` files to share them.
- **Blueprints:** an object keeps everything it had when it was saved,
  and works without the blueprint it came from.

## Duplicate tags

A copy keeps its original's tag, and a script that looks an object up by
its tag (`GetObjectByTag`) finds only one of them: in the game, the one
loaded last, which is the copy placed later, or the one in the area that
comes later in the module's list of areas. A copied start waypoint, rental door or store then takes
its original's place, or the original its copy's, with no error.

With **Tools › Options › General › Show duplicate tags warning after a paste
or a copy** on, a change that puts a tag on more than one object of the
module (its areas and the objects placed in them) is said in the log and
the **Duplicate Tags** window: "KREZK_RENTAL_DOOR is now on two
objects". It is weighed so whatever gives the tag: a paste (Ctrl+V, a
prefab placed), an object placed from the palette, a tag typed in
Properties (once you leave the field), **Create Set…** (which numbers
its waypoints apart from the other waypoints, not from the area's other
objects), Find and Replace's Tags, Advanced Search's **Set a field**,
Edit Together, a plugin's change. The window names the change
("“Paste” put tags on more than one object of the module"). An Undo or
a Redo asks nothing, nor a tag set to what it was. They say it of the tags a
builder set: a tag that isn't the object's blueprint's own (as the
module, its haks or the game have the blueprint; one whose blueprint
isn't found counts as set), and those the project wants unique. Every
kind of object is weighed so: a creature, a waypoint, a trigger or a
store pasted with its blueprint's tag asks nothing, and any of them with
a tag typed in asks. A spawn system's waypoints, whose tags are typed
in, ask; the creatures placed from their blueprints don't. A static
placeable (scenery) never asks.

The option is **off by default**: Aurora has no such warning, and
builders put one tag on many objects on purpose (a spawn system's
waypoints, generic triggers). **Don't warn again** in the window turns
it off (Tools › Options › General turns it back on). A project that wants the
warning says so in its project file (below), which wins over the
option: its `paste_warning` is followed whatever the option says, and
the window then offers no Don't warn again. Where the project file
doesn't set `paste_warning`, the option on warns as above, and off warns
only of the tags the project wants unique (`unique`, `unique_in_area`),
the team's own rule; without those, nothing.

- **Retag**, the main button (Enter presses it), gives each new object with such a tag one of its own, the
  tag with a number that no object has (`LAMP_2`; `STORE_7` becomes
  `STORE_8`; `Patrol_01` becomes `Patrol_02`, its number as wide as it
  was), as one step to undo. A door or trigger made with them whose
  **Linked To** names one of those tags (a door pasted with its
  waypoint, an area copied with its transitions) names the new tag, so
  the copy's transitions lead within the copy and the original's within
  the original (where only one object made in that area had the tag).
- **Retag All**, for an area copied where the project warns of any tag
  (below), retags the tags only counted too.
- **Keep Tags** leaves them (objects that no script looks up). It is the
  window's last button and leaves it, as there is no Cancel.

The window doesn't stop the editor. Where the module was changed behind
it (another object deleted, an Undo), Retag retags nothing and the log
says so: the objects may no longer be where the window found them.

Scripts that spell one of the tags (a string `"KZ_INN_EXIT"`, as Find
References finds it) are named in the window ("Spelled in scripts (1:
kz_exit.nss line 1)"), and in the log after a Retag: a script is the
original's and the copy's alike, so Retag leaves it as it is, and it
finds whichever object the game finds first.

An area copied with **Copy…** in the module tree has every tag of its
original's objects, and its ResRef as its own tag (the Copy window's Tag
follows the ResRef as you type it, until you change the Tag): with the
option on, the window lists the area's own tag where it is another's
(an area has no blueprint), the tags a builder set and those the project
wants unique.

A blueprint copied (the palette's **Edit Copy…**, **Copy…** in the
module tree) with a tag another of the module's blueprints has is said
in the Copy window and in the log, not stopping the copy: "KZ_GATE is
kz_gate.utw's tag too: what is placed from either has it". With the
option on, a tag typed there is weighed; the original's kept asks
nothing, as Aurora's Edit Copy keeps it. Where the project wants the
tag unique, or warns of any tag, the original's kept is said too.

`mg set`, `mg apply` and `mg areas --set Tag=…` say the same in their
warnings ("warning: WP_DOOR is now on two objects: a script finds one of
them by it (GetObjectByTag)"), by the project's `paste_warning`, else of
each tag the command sets and those the project wants unique. An object
`mg apply` places whose blueprint isn't the module's is taken to have
its blueprint's tag.

The [project file](03-modules.md#the-project-file-moonglowtoml) says
which to warn of (`[tags] paste_warning`: `"custom"`, as above;
`"any"` for every tag but a static placeable's, an area copy's
then listing only its own tag and the unique ones and counting the
rest, which **Retag All** retags; `"unique"` for only the tags it names in `unique` and
`unique_in_area`; or `"off"`), and Verify Module warns of a tag it wants
unique that is on two objects.

A tag a script looks for in its own area only (a store's, which a
vendor's script finds as the nearest of that tag) may be on one object
of each area: the project names those in `[tags] unique_in_area`. A paste then counts such a tag in the area it was
pasted into ("KZ_SQUARE_STORE_1 is now on two objects in kz_square (the
project wants \*_STORE_\* unique in each area)"); one that is in other
areas only is as meant, and said only where `paste_warning` is `"any"`,
as any other tag on two objects ("KZ_SQUARE_STORE_1 is now on two
objects"). A copy of a whole area is quiet about them, and Verify Module
warns of one that is twice in one area.

## Painting placeables

Trees, rocks, bushes, rubble: **Paint** on the [tool
shelf](#the-tool-shelf-and-the-compass) (or **B** with the pointer over
the area) turns the placeable brush on, and the placeables chosen in the
palette are painted onto the ground rather than placed one a click.
Choose them in the **Placeables** palette, the game's or the module's: a
click on one, **Ctrl + click** on more (Ctrl + click again takes one
out). The brush picks among them at random. While Paint is on, the
palette's **Brush** section under its list names them ("2 chosen"), a
row each with **×** to take it out of the brush.

Paint paints placeables alone. With Paint on and no placeable chosen,
the Status Bar says to choose some ("Paint: choose placeables in the
palette", or "Paint works with placeables: choose some in the palette"
where a door, a waypoint or another kind is chosen), and the view works
as with Select Objects: clicks and boxes select, a drag moves, Delete,
copy and paste act on the selection, and a double click on the ground
goes to Select Tiles, turning Paint off. What is in hand to place (a
door or waypoint from the palette, an appearance or a light from the
gallery, the start location) is not placed: a click places nothing
(and selects nothing), and no see-through copy follows the pointer;
boxes, drags and keys work as before, and so do a paste's click, an
outline drawn anew and Select Tiles' clicks. Escape or a right click
turns Paint off, except that while a paste or an outline drawn anew is
in hand it drops that first and Paint stays on.

Its settings take the header's left group while it is on (the Show
toggles, Snap, Turn, Together and Onto Objects come back with Select
Objects; the Show popover, with Start, All and None, is in More
meanwhile, and the Outliner's eyes show and hide the kinds too):
**Scatter**, **Row**, **Fill** and **Erase** side by side, **Radius** and
**Density** where the mode takes them (Scatter both, Erase the radius
alone), and the **Brush** popover with the rest: **Count all**,
**Spacing** and **By size**, **Flow**, **Turn** and **Scale** in
Scatter, **Gap** in Row and Fill, **Height** and **Lock** in all but
Erase, and under "Placing, as with the Select tool" the header's **Snap**
and **Turn**. Its title says the mode. Where the header has no room,
they go into More with the rest. They are kept for the next time.

- **Scatter** paints in a green circle on the ground. Press to lay a dab,
  drag to go on laying them. Hold the button still and it keeps laying
  until the circle is full. **Shift + wheel** sizes the circle (the
  **Radius**).
- **Density** is how many placeables a tile's ground (10 by 10 m) holds
  once painted. The brush adds placeables until the circle has its share,
  counting those of the chosen blueprints already there (with **Count
  all**, every placeable there: trees painted among rocks, the rocks
  counted). So going over a painted place again fills its gaps and adds
  no more.
- **Spacing** is the least distance between two placeables: those the
  brush puts down, and any placeable already in the area. Between their
  middles; with **By size**, between their sides, each by its model's box
  (as scaled): a large tree keeps further from the next than a shrub.
- **Flow** is how much of what the circle lacks each dab adds: at 100% a
  click fills the circle at once; lower, it fills as you go over it.
- **Turn**: each placeable faces the way **Q** and **E** turned the brush,
  give or take half this (360°, the default, is any way at all; 0° all
  alike). With the snapping angle on, facings snap to it.
- **Scale**: each placeable's scale is picked between the two, times its
  blueprint's own (the rest of the blueprint's transform, a tilt or an
  offset, stays). Static placeables take none: the game draws them at their own size.
- **Height** raises them above the ground (or sinks them, below 0): roots
  into a slope, rocks half buried.
- Placeables go only on **walkable ground** (the walkmesh's walkable
  faces, as **Ground walkmesh** shows them green), at the level nearest the
  pointer's: not into water, onto roofs or inside walls.
- **Row** lays pieces end to end instead: drag from where the row
  begins to where it ends (floor tiles, a fence, a line of benches). Each
  piece faces along the row; **Q** and **E** turn the pieces on it
  (Shift + Q by 90°, for a piece that is long the other way). A piece
  takes up its model's length along the row. **Gap** adds room between
  pieces, or overlaps them when below 0: a model's box takes in whatever
  sticks out of it, so a little overlap may be what makes floors meet.
  The row begins on the snapping grid, and its direction snaps to the
  snapping angle. It follows the ground (walkable or not, so a walkway
  can cross water), raised by **Height**. Of several placeables chosen,
  each piece is a random pick. A row's end is ringed in green: a drag
  begun at it (within a meter) goes on from there, the next leg's first
  piece against the last one's, so a fence goes round corners in legs.
- **Fill** covers a rectangle instead, in rows (a floor): drag from one
  corner to the opposite one, whichever way. **Q** and **E** turn the
  grid, and the rectangle's sides with it (by the snapping angle, if on;
  Shift + Q by 90°), each piece facing along it. A row lays its pieces end
  to end, each by its own length and **Gap**, their middles in a line
  across it (a shallow piece centered on a deep one's row, not against
  its near side); the next row begins past the deepest piece of the one
  before, and Gap. So pieces of different sizes pack as they are. The first piece's corner is where you pressed (on the
  snapping grid), and pieces go on until the rectangle is covered, so the
  last row and piece may reach a little past it. It follows the ground as
  Row does, raised by **Height**.
- **Erase** takes placeables out instead: its circle (red, sized as
  Scatter's) takes out the chosen blueprints' placeables it is dragged
  over, each marked with a red cross until you let go; then they go as
  one step, **Erase Placeables**. Locked placeables stay, and so do other
  blueprints'.
- **Lock** locks what the brush puts down, as the selection's **Lock**
  does: later clicks and boxes pass through it to what is beneath, and
  the eraser leaves it (**Unlock All** frees it).

Before a press, the dab a click would lay (with Row or Fill, the first piece)
shows see-through under the pointer, and a click lays exactly that. What
a stroke lays shows see-through until you let go; then it goes into the area as one step,
**Paint Placeables**, which one Undo takes away. Escape or a right click
during a stroke drops it. Otherwise it turns Paint off, and the
placeables stay chosen. Of a very large dab or stroke the first four
hundred show see-through, and the Status Bar says how many more are
laid than are drawn.

## Painting terrain

Choose **Tiles** in the palette (the Right Dock) to paint the area with its tileset,
as Aurora's Terrain tab does:

- **Terrain brushes** (grass, water, cliffs… whatever the tileset has)
  and **Raise/Lower** act on the tile corner nearest the pointer;
  Raise/Lower's right button lowers, and a terrain's right click opens
  the [tile menu](#tiles) for the tile under the pointer, the brush kept
  (Aurora's right click puts the brush down: here Escape does, or the
  menu's first item, **Put Down**). Drag to mark every corner the pointer passes
  (yellow; running the drag back unmarks them), or Shift + drag to mark
  the whole rectangle from where the drag began. Letting go paints them
  all, and one undo takes the whole drag back. The cursor shows the four
  tiles a stroke changes.
- **Crossers** (roads, streams, walls, doorways) go on a tile's edges.
  Click near a side of a tile to put one on that edge, as in Aurora: a
  doorway in a wall is one click on the wall where it goes. The cursor
  is the quarter of the tile by that side, red where no tile fits the
  crosser there. Drag to lay one along a way: it follows the
  pointer through the tiles it passes, and where the tileset has no tile
  for it (a road into a wall, a corridor through a room) it is passed
  over there and laid on either side, as Aurora lays it; those quarters
  are red while you drag. A stream across a road is laid as a bridge. A drag straight across a tile may
  wander up to 2.5 m off its middle. To turn within a tile, head for the
  side it should leave by. Running the drag back over its path lets go of
  what it passed. Shift + drag lays it round the outline of the rectangle
  from the tile where the drag began (straight along a rectangle one tile
  wide). Right-click a quarter the crosser already crosses (the
  cursor is blue there) to take that crosser off the tile, as the Eraser
  would, leaving other crossers (a road goes, the stream it crosses
  stays) and the brush chosen.
- **Groups** (buildings, big features) are placed whole; right-click to
  turn one before placing it. It stays chosen, to place another. Over
  part of another group or feature it is refused, as Aurora refuses it:
  the cursor is red there, and a click flashes the other's tiles red and
  says so in the Status Bar (erase that one first). With **Allow
  editing tiles of groups and features** on (Tools › Options › Area), it
  takes the other away whole instead.
- **A group or a feature is one thing.** Its tiles are the tileset's
  group's, as the area holds them (the area's file doesn't say which
  tiles a group placed: Moonglow knows them as the tileset's group
  standing whole, each tile at its place, turned and raised alike). Next
  and Previous Tile Appearance, Rotate Tile, Refine Tile, the Eraser's
  Shift + click, a terrain's Shift + click and Shift + right click leave
  its tiles as they are, and a terrain painted where it would change one
  of them is refused; the Status Bar (the log, from the area's own
  menu) says why and how (the Eraser takes
  all of it away), and its tiles flash red. Painting beside it, where
  its tiles still meet the terrain, is as ever. With **Allow editing
  tiles of groups and features** on, each of its tiles can be changed
  alone; the Status Bar warns when a change leaves a group part
  changed (Undo puts it back).
- The **Eraser** takes the crossers off a tile, and on a tile of a group
  or a feature takes the whole of it away (its tiles become ground that
  fits there); Shift + click steps the
  tile through the other tiles that fit there. Dragged, it marks the
  tiles it passes, as a terrain brush marks corners (run back, Shift for
  a rectangle), and erases them when you let go.
- **Refine Tile** (Moonglow's own) steps the tile you click through the
  other tiles that fit there, whatever it holds, and never paints. It
  goes in Aurora's order, as Shift + right click does: each tile's turns,
  then the next tile's, so the tile's look and its rotation change
  together (it isn't random: click on to come round again).
  Dragged, it does that to the first tile, and every tile it passes of the
  same kind (the same terrain at its corners and the same crossers, so
  that tile fits there) becomes that tile too, turned to fit: a whole run
  of wall made alike in one stroke. Tiles of another kind are left as
  they were, and the area's line says how many.
- The Tiles palette has the blueprint palettes' tools: a **search** (a
  brush's name, or a tile's model: a group or feature is found by the
  models of its tiles too, and shows as itself, one picture in the
  Gallery; what it finds shows opened out as it is typed, each heading
  can be closed again after, and cleared, each heading is open or closed
  again as it was before), **Expand All** and **Collapse All**,
  how many there are, and **List** or **Gallery**, the same switch
  as the blueprint palettes', with **Exact Tile** after them. In the
  List the arrows and the count come first; in the Gallery the switch,
  Exact Tile and the pictures' size slider (in the room left, on a row
  of its own where too little is) come first, the arrows and the count
  at the row's end. Over
  them, the palette's name row says the area's tileset (**City Exterior
  (tcn01)**); each folder (Features, Groups, Terrain) has its count at
  its row's end, and in the Gallery each terrain and crosser the count of
  its tiles; a tool with a key shows it after its name (**Eraser X**).
- **By the keyboard** (click a row, Down from the search, or F6), the
  list is outlined and has a cursor ringed on a row: Up and Down go
  through the rows as they are drawn (the rows of a closed folder are
  not among them), Page Up, Page Down, Home and End a list's height or
  to its first and last row, Right opens a closed folder (or goes into
  an open one), Left closes it (or goes out to the folder a row is in),
  and Enter does what a click does: it chooses the brush, or opens or
  closes the folder. In the Gallery the folders and each terrain's and
  crosser's heading are the rows; its pictures keep the arrow keys of
  their own while one has the focus.
- In the **Gallery**, each terrain and crosser is a heading that opens and
  closes, with every tile it can make under it as pictures: each variant,
  and each transition to another terrain (none of a group's). A tile is
  seen from the south-west, as an area opens, or from the corner that
  shows much more of it (a chasm's wall, which faces into the chasm), its
  model's name under it on one line (cut short with an ellipsis where the
  picture is narrower). Its name
  still chooses the brush. With the keys (click a picture), the arrows
  choose the next picture as the blueprint Gallery's go. Click a picture to paint with that tile itself:
  a click places it, a drag places it in every tile the pointer passes,
  and a right click turns it a quarter, as a group. Drag a picture into
  the area to place it where you drop it. The tiles around fit themselves
  to it (a tile with a bit of road brings the road into its neighbors).
  A press on an object stays the object's (**A press on an object**,
  below).
  Double-click a picture for the tile's view: its model to turn and zoom,
  and what the tileset says of it (each corner's terrain and height, each
  edge's crosser, its lights, loops, doors and sounds), with **Paint with
  It**, and its textures ([A tile's textures](#a-tiles-textures)). Chosen from its picture, **Refine Tile** chosen next (it then
  reads **Refine Tile ->** and the tile's model) makes the tiles you click
  or drag over that tile, wherever it fits as they stand, and leaves the
  rest. Click the picture again, or another brush, to let it go.
- **Exact Tile**, beside List and Gallery (always there, grayed but with
  the Gallery or a tile or group chosen from it), puts a tile chosen from the pictures in
  **alone**: a click (or a drag, in every tile it passes, or a picture
  dropped) puts exactly that tile there, turned as the right click
  turns it, at the height of the tile it replaces, and nothing else
  changes: no neighbor, corner terrain, height or crosser around it is
  adjusted, so it may not meet them (a wall's end in open ground, the
  lip of a castle by itself, as builders otherwise did by hand in the
  area's `Tile_List`; [Verify](09-build-and-test.md#verify-module) names
  a tile that doesn't fit a neighbor, `tile-seam`). The preview and the
  cursor show that one tile.
  A press on an object stays the object's, as with any tile or group in
  hand (**A press on an object**, below).
  Its lights are chosen afresh, as a painted tile's, and the doors its
  hooks call for come and go as a painted tile's do (as the plugin
  API's `set_tile` puts a tile). Over a group of one tile (a staircase
  of Fort Interior) it goes in, the group replaced; over a tile of a
  larger group or a feature it is refused, as any stroke is (the group
  flashes red), unless **Allow editing tiles of groups and features** is
  on, when the Status Bar warns of the group left part changed. Each
  click, or drag, is one step to undo. A **Groups** or **Features**
  picture chosen with the switch on goes in the same way, as it is: its
  tiles in their cells, turned as the right click turns it, at the
  height of the tile under its first, nothing around fitted to it (a
  staircase among walls), and refused where it would leave part of
  another larger group. The
  switch is off at first and remembered; with it off,
  painting is as above. A tile placed so is a tile like any other after:
  a terrain painted beside it chooses it again where its corners change.
  To raise or lower it, use Tile Properties' **Height**; to put in a
  tile the Gallery doesn't show (a piece of a group), its **All tiles
  (ignore fit)** ([Tiles](#tiles)).
- In the Gallery, **Features** and **Groups** are pictures too: each as
  it stands once placed in open ground, its tiles together with the tiles
  around that its placement changes (a castle's gate, a single tile, in
  the castle its corners call for; a boat in its water). Click one to
  place it (a right click in the area turns it), or drag it into the
  area. A press on an object stays the object's (below).
- **A press on an object**, with a tile or a group in hand (from the
  Gallery, Exact Tile on or off), is the object's, as with no brush: a
  click selects it (Ctrl + click adds it or takes it out), a drag moves
  it (the selection with it), and its rings and arrows turn and slide
  it; the brush stays chosen. Over an object nothing is previewed and
  the Status Bar says a click or drag there goes to the object. A
  press on bare ground places as ever, and a drag begun there paints
  every tile it passes, those under objects too: to put a tile or a
  group under an object, start on the ground beside it (a tile: drag
  over it), or hide the object's kind (the header's Show toggles) or lock
  it first. An object hidden, locked or seen behind a raised tile
  doesn't take the press: what is seen there is placed on. A right
  click still turns the tile or group, a picture dropped on an object
  still places it, and Ctrl + drag and Alt + drag move the camera. The
  painting brushes (the terrains and crossers, Raise/Lower, the Eraser,
  Refine Tile and the tile tools below) take every press, an object's
  too.
- **Next Tile Appearance** and **Previous Tile Appearance** (Moonglow's
  own) give the tile you click another tile of the same kind: the same
  terrain at its corners and the same crossers, so it still fits, turned
  as the old one was where it fits so. Its lights are chosen afresh, as a
  painted tile's.
- **Rotate Tile** (Moonglow's own) turns the tile you click a quarter
  counterclockwise (Shift + click: clockwise), the same tile, keeping its
  lights and loops. A tile turns only where it still fits its neighbors:
  open ground turns every way, a tile with a corner of another terrain or
  a crosser at one side fits only as it lies (turned, it would no longer
  meet its neighbors' terrain), so the area's line says so and the tile
  flashes red; a tile whose opposite sides match turns a half. To turn the
  terrain itself, paint it. A group's or a feature's tile turns only with
  that option on (above), where it still meets its neighbors.
- **With tiles selected** (Select Tiles on), a click on **Next Tile
  Appearance**, **Previous Tile Appearance** or **Rotate Tile** in the
  palette steps the selected tiles at once, each on its own, as the tile
  menu's items do ([Tiles](#tiles)): one step to undo for all of them.
  The tool isn't chosen: Select Tiles stays on and the tiles stay
  selected, so another click steps them again (Next Tile Appearance
  clicked three times: three appearances on), and a click in the area still
  selects. Shift + click on Rotate Tile turns them clockwise. A tile
  that can't step (no other appearance, a tile that doesn't turn, a
  group's tile) is left as it is; when none of them can, the status
  line says why (at the start of the line, where a narrow view doesn't
  cut it off) and they (a group's, the whole group) flash red.
  **Refine Tile** clicked there refines the selected tiles as its drag
  over them would (the first the next tile that fits, the others of its
  kind made that tile too; with a tile chosen in the Gallery, that tile
  wherever it fits), and the **Eraser** deletes them, as Delete does:
  each one step to undo, the selection kept. With no tile selected, the
  tools are chosen as above, and you click the tiles.
- **Keys** (Tools › Options › Keyboard changes them): **X** the Eraser,
  **T** Refine Tile, **N** Next Tile Appearance, **Shift+N** Previous
  Tile Appearance, **R** Rotate Tile and **Shift+R** Rotate Tile
  clockwise, with the pointer over the area view. With tiles selected
  they work on them, as the palette's clicks do; with none, the key
  chooses the tool, and pressed again puts it down. Their tips in the
  palette name them.
- Select Tiles, the Eraser, Refine Tile, the three tools above and
  Raise/Lower head the Terrain list, whatever the tileset's order.
  Raise/Lower is there wherever the tileset's palette
  (`<tileset>palstd.itp`) lists it, as in Aurora, whatever the `.set`'s
  HasHeightTransition says. A name the talk tables lack (a custom
  string, without the module's talk table) shows as its resref. A
  right click with the Eraser, Refine Tile or the three opens the tile
  menu.

Under the pointer, the area shows the tiles a click would make, slightly
see-through (their nearer surfaces over their farther ones, a bridge
over its water), in place of those they replace: a feature or group, a
terrain's or a raised corner's tiles, the Eraser's or Refine Tile's
choice. While you drag a terrain, a crosser or the Eraser, it shows what letting go
now would paint. The click or drag puts down exactly the tiles shown:
where several fit, the one shown.

The cursor is green where a click paints and red where the tileset
refuses it. Click there all the same and the tiles in the way flash red
for a moment, as in Aurora: those that have no tile fitting what the
stroke would make of them, or belong to a group it would break. It is blue where a click only chooses tiles again: a crosser
over a quarter it already crosses, the Eraser with Shift, Refine Tile, the
appearance and rotate tools (red where the tile has no other appearance,
or doesn't turn), and a corner of the brush's own terrain (with Shift,
the next tiles that fit).

Each stroke is one undoable step. Moonglow paints as Aurora does: the
same strokes give the same tiles, heights and crossers.

## Tiles

With **Select Tiles** on, a click selects a tile (a click past the
area's edge selects none, as a click on bare ground does objects),
**Shift + click** adds one to those selected, Ctrl + click adds one or
takes it out, and a drag selects a box of them (one begun or ended past
the edge, the tiles it covers); **Shift + drag** adds the box's tiles to
those selected. (With Shift or Ctrl, a click on an object stays with
the tiles: without, it selects the object, back to objects.) **Delete** takes the selected tiles'
crossers away, and a group or a feature with a tile among them whole, as
the Eraser does (Aurora's Delete takes the tile alone, leaving the rest
of the group: Moonglow does so with **Allow editing tiles of groups and
features** on). **Shift + right click** steps the tile under the pointer
through every tile that fits, each of its turns and then the next tile's
(Aurora's order, as Refine Tile steps); it does so in object mode too,
and with a tile brush in hand, on the ground where no object is, as
Aurora's does (no menu opens then). Ctrl+C and Ctrl+V copy and paste
tiles.

While Select Tiles is the tool in hand, the **header**'s left group is
its commands, in place of the Select tool's Show toggles, Snap, Turn,
Together and Onto Objects (the Show toggles wait in **More**):
**Refine Tile** (the sparkles; T), **‹ Appearance ›** (Previous and
Next Tile Appearance; Shift+N and N), **Rotate** (Rotate Tile; R, and
Shift + click or Shift+R clockwise), then three icons joined, **Cut
Tiles**, **Copy Tiles** and **Paste Tiles** (Ctrl+X, Ctrl+C, Ctrl+V;
Paste waits for tiles of this tileset copied, then a click places
them), **Delete Tiles** (the bin icon; Delete, and the Eraser's X), and
the **Tile Properties** toggle. They act on the
selected tiles as the tile menu's items and the keys do, each one step
to undo, and are grayed with no tile selected. As the header narrows
they give up their words, then move into More, as its other controls
do. The tiles palette's tools stay there too, as brushes for clicking
tiles without selecting them.

A right click on a tile opens the **tile menu**: **Show Another Tile…**
([below](#another-tile-shown-as-settile-shows-it)), **Next Tile
Appearance**, **Previous Tile Appearance** and **Rotate Tile**, as the
Tiles palette's tools of those names do (each one step to undo), then
**Delete** (in Select Tiles), the plugins' commands for tiles, and last
**Tile Properties**. In Select Tiles they act on the selected tiles (each on
its own), as the Tiles palette's three do when clicked with tiles
selected; with a terrain brush or a tile tool chosen, on the tile
clicked (and the menu starts with **Put Down** and the brush's name).
Without either, a right click on the ground where no object is starts
the area's menu with the tile's items (Tile (x, y), the three, Tile
Properties), as Aurora's menu has Tile Properties for a tile; on an
object, the object's menu. **Tile Properties** takes Select Tiles
(putting a brush down) with the tiles it was opened on selected, and
shows the Right Dock's Tile Properties panel (turning its header toggle
on).

The Status Bar says why a step was refused, in Select Tiles as with a
brush: a note at the head of its hints.

### Tile Properties

While Select Tiles is on, **Tile Properties** is the Right Dock's lower
section, under the Palette and the Preview, in place of the objects'
**Properties** that every other tool shows there (in a window under 1400
points wide, a tab beside them; in an area dragged out into a window of
its own, that window's right pane). Its header says what it shows,
**Tile (4, 4)** or **6 tiles**, and it follows the selection as you
click and drag tiles: with none selected it says how to choose some.
The header's **Tile Properties** toggle hides the section and shows it
again (remembered); the tile menu's Tile Properties always shows it.
There is no OK or Cancel: what you change is written at once (below).
**F6** stops at it (after the Palette, or in a dragged out area's
window after its view) and gives its first control the keyboard; Tab
goes on through its controls.

Tile Properties shows the **variants**: every tile that fits the tile
chosen, as pictures, the one there now framed (not for a group's or a
feature's tile, which changes only with its group, unless the option
above is on). Click another and it is put there at once (one step to
undo), the panel showing the new tile. With several tiles chosen, it
shows the tiles that fit every one of them ("Variant (48 fit every tile
chosen)"), framing the one there only where all have it, turned alike;
a click puts that tile in each, at each one's own height, in one step. Widen the Right Dock and
the pictures fill it. The **Size** slider
beside the variants makes the pictures larger, to tell tiles much alike
apart (64 to 224 points, 84 at first); it is
remembered. Each picture has its model's name under it, on one line.
Under the pointer, a picture shown smaller shows at its largest beside
the panel, never over the pictures. The same model turned another way
is listed again, its picture turned so (seen from the south-west) and
the turn written under its name. The arrow keys move among the
pictures once one is clicked, and Enter puts the one they reach there.

Above them, under **Lights and Loops**, are the tiles' **Main light 1**
and **2** and **Source light 1** and **2** colors and their **Animation
loop 1** to **Animation loop 3** checkboxes, as Aurora shows them: a control is there for what the tile's model has (a light
node named `<model>ml1` or `ml2`, a node `<model>sl1` or `sl2` where a
source light's flame burns, an animation `animloop01` to `03`), and
grayed out, a loop unchecked, for what it hasn't. The tileset's own
`MainLight1`…`AnimLoop3` flags don't tell (the game's tilesets have them
for every tile; a model that can't be found or read falls back on those
flags, every light and loop, and a model's loops are looked for in the
model itself, not its supermodel, as the game's tile models have them). With several tiles chosen, a control is
there for what any of them has, and it shows the first tile's value; a
control you change (a color chosen, even the one shown) goes to every
tile that has it, and the ones you don't touch keep each tile's own
value. Each tile is given only what its own model has: a
value already in the area for a light the model hasn't is kept as it
is. **Defaults** puts back the lighting scheme's colors and the loops.

**Replacement texture**, under the Height, is Enhanced Edition's field
that Aurora's window hasn't got (`Tile_ReplaceTex`): what a mesh of the
tile's model drawn with a texture named `replace_tex` is drawn with
instead, a row of `replacetexture.2da`. It is there for a tile whose
model has such a mesh, and grayed out for the others (of the game's own
tiles, only `tms01_c08_01`, which no tileset uses, has one: it is for
your own tiles). It shows the row the tile is drawn with: a tile without
the field draws row 0. The game reads the field as the row plus one, and
Moonglow writes it so; a tile whose value is 0, or past the table, shows
it in red, as the game crashes as it loads the area (Verify finds such a
tile: `tile-replace`). **Defaults** leaves it as it is.

Every change in Tile Properties is written into the tiles **as you make
it**, and shows in the area at once: a light, a loop, the Height (each
click of - or +, a number typed), Defaults, a replacement texture. Each
is **one step to undo**, on every tile chosen (Edit › Undo names it
Tile Properties), and **Ctrl+Z** is how you take one back: there is no
OK or Cancel. A height **dragged** on its number is one step for the
whole drag, however many heights it passed through. Only the control
you change is written: a control you don't touch writes nothing, and a
value every chosen tile already has writes no step at all.

A tile put in from the panel's pictures (a variant, a tile of All
tiles, or the tiles turned by its Turn, below) is a step of its own too.
After any change to its tiles (yours, Undo and Redo, a brush, a paste, a
plugin), the panel reads them again and shows them as they are now.

**Height** (Moonglow's own) is the tiles' `Tile_Height`, in the
tileset's height steps (the meters are written beside it): **-** and
**+** (Lower Height and Raise Height) lower and raise them a step, and any number of steps can be typed
or dragged, below 0 too. It is set on the tiles alone: no neighbor,
corner or terrain around them changes, so a tile raised alone stands
above the tiles around with gaps between (to build up a single tile),
and the area view draws it, its walkmesh
and what stands on it there. What stands on a tile (an object whose
position is over its square) rises or falls with it, as far. The game
stands a tile where its `Tile_Height` says, whatever its neighbors'
heights: tested from 3 steps below 0 to 1000 above (5 km on Rural's
5 m steps), the walkmesh with it; Moonglow takes from -1024 to 1024.
With several tiles chosen of different heights it shows **Mixed** until
one is set, which they all take (**-** and **+** step from the first's).
It changes at once, a step of its own, as above. A tile of a group or a feature changes
height only with the whole group chosen (in Select Tiles, all its
tiles), so that the group stays whole; otherwise the control is grayed
out and says why under it, "(a group's tile, without the rest of its
group)" (unless **Allow editing tiles of groups and
features** is on). The minimap shows a tile's picture whatever its
height, as the game's does.

How high a step is comes from the tileset: the `Transition` in its
`.set`, which the game reads too, and a custom tileset's can be
another than the game's own use. Changing it moves every raised tile of
every area that uses the tileset, players need the same `.set`, and
tiles modeled for one step don't meet at another.

**Shift Height…** (Moonglow's own, after a builder's request) raises or
lowers tiles by so many height steps, each from its own height: in the
tile menu (a right click on a tile in Select Tiles, or with a tile
brush) and in **Edit › Shift Height…** for the area shown last. Its
window takes **By** (steps up, or down below 0) and **Tiles**:
**Selected** (the tiles selected in Select Tiles, or the tile clicked)
or **All** of the area's; with none selected, All is the only choice.
OK is **one step to undo**, and what stands on the tiles goes with
them, as far: creatures, doors, placeables, items, sounds, stores,
waypoints, encounters (their spawn points too) and triggers (area
transitions too), and the module's start location. An object stands on
the tile under it, or the edge tile nearest it when it is past the
area's edge (an area transition drawn along the edge); each point of a
trigger's or an encounter's outline goes with the tile under it, so an
outline across shifted and unshifted tiles keeps to the ground. Like
Height, a shift of selected tiles fits nothing around them: steps
(gaps) are left at the selection's border, and the log and the status
line say so. A shift that would take a tile past the -1024 to 1024
steps Moonglow reads is refused, with nothing written, and the window
says which tile and why (the game stands a tile at any height tested,
from 3 steps below 0 to 1000 above). A group's tile is shifted only with
the rest of its group, as Height has it. The
game's client draws a shifted area as before: its lights and shadows
are the same (Rural and an interior, seen 3 steps up), and its tile
border goes up or down with it, as the area view's **Tile Border**
does.

**All Tiles (Ignore Fit)** (Moonglow's own; off until you check it, and
kept while the same tiles stay selected) shows every tile of the tileset in place of the variants, in the
tileset's order, groups' pieces too, with **Turn** (0°, ↺90°, ↺180°,
↺270°) and the same **Size** slider; only the rows in sight are drawn,
however many tiles the tileset has (a hak's of 1,872 tiles as readily as
the game's). Its **search** narrows the pictures to the tiles whose
model's name or number in the tileset has what you type (`a04`, `117`),
the count saying how many of all; Escape in it clears it. Scrolled to
its end (the wheel over the rows above the pictures), the panel shows
the switch, these rows and the pictures alone. **Expand**, beside the
switch, shows just these from then on, the lights, the height and the
textures hidden, and **Collapse** shows the whole panel again; with the
switch off, or a group's tile selected, the panel is whole, and Moonglow
remembers the choice until **View › Reset Layout**. Choosing a Turn turns the tiles
chosen at once: each keeps its own tile and its lights and loops, and
lies as the Turn says, put in as it is, whether it fits its neighbors
or not (none of them changes); each Turn chosen is one step to undo.
The pictures show the tiles turned so. Click one and it is put in the
tiles chosen as it is, turned so, at the height they have, whether it
fits its neighbors or not: none of them changes (as **Exact Tile** puts
one in). It is one step to undo, the panel shows it, and its lights are
chosen afresh, its doors come and go, and
what stands on it moves with a new height, as above. Off, the variants
are only the tiles that fit, as ever, and Next and Previous Tile
Appearance and Rotate Tile only ever give a tile that fits. Not for a
tile of a larger group or a feature, unless the option above is on; a
group of one tile (a staircase of Fort Interior) is changed or turned
as any tile is. A piece
of a group put in alone is taken, after, for what is left of a group
(see above: only the Eraser or the option changes it).

### Another tile shown, as SetTile shows it

To see what a script's `SetTile` would make of a tile (a building that
goes up, a wall that falls), right-click the tile › **Show Another
Tile…**: every tile of the area's tileset, as Tile Properties' All tiles
shows them. Click one and the view shows it there at once, with its
lights, its grass and the area's edge; **Turn** and **Height** lay it as
you set them. The area does not change: nothing of it is in the area's
files, in Undo or in what Test Module runs, and it is gone when Moonglow
closes, when the area is closed or read again (Reload Resources), and
when it is resized, rotated or given another tileset (the Log says so).
A read-only area can show other tiles too. They are all of the area's
own tileset.

While an area has some, a bar over the view says how many: **Show them**
hides them and shows them again, **Clear** forgets them all, and the
tile menu's **Stop Showing** forgets one. While they show, nothing is
painted: the tile brushes, paste, the tile steps, Shift Height and Tile
Properties wait until you hide them. Objects can be placed and moved as
ever. They stand on the area's own ground, and those under another tile
stay where they are, so some may be inside it or in the air. The grid,
the start location's marker and what the Status Bar says of the tile
under the pointer are the area's own too.

**Copy as SetTile** (with several tiles, **Copy as SetTileJson**) puts
the script lines that set them on the clipboard, with the lighting
worked out again, and the grass and the border where the tiles have
them. The lines change `GetArea(OBJECT_SELF)`, the area of the object
that runs the script: put another area there if it is not the one to
change. The animation loops and lights are left as each tile has them:
the copied lines set none, so `SetTileAnimationLoops` and the others are
yours to add.

### A tile's textures

Tile Properties (folded under **Textures of** the model until you open
it), a tile's view and the tileset editor's **Textures** panel (Tools ›
Tilesets, for the tile chosen) list the textures the tile's model draws, as the game finds them.
The heading says how many there are and how many are missing; with
several tiles chosen in Tile Properties, it is the first one's, and a
variant put in shows its own at once. Each texture has a small picture
(a PLT's in its first colors, a cube map's first face) and:

- its **name**, with **Copy** beside it; a right click on it also offers
  to read the material (`.mtr`) it is drawn through and its `.txi` as
  text. A name longer than 16 characters says the name the game reads
  (its first 16).
- what the file is: **DDS**, **TGA** or **PLT**, its size in pixels, how
  it is kept (**DXT1**, **DXT5**, **BC5**, **uncompressed**, **24-bit**…)
  and its size on disk; and **where it comes from** in the load order:
  **Game data**, **Hak:** and its name, **Override folder**,
  **Development folder**, **Module** (the layer's own label on hover, as
  `mg which` prints it). **TXI** says it has one. A DDS beats a TGA of
  the same name within the folders, the haks and the game's archives in
  turn, as in the game.
- what draws it, a line each way: as which slot (**diffuse**,
  **normal**, **specular**, **roughness**, **height**, **illumination**,
  a custom shader's **texture6** and on) of which mesh nodes, and through
  which material: the one its `materialname` names, else one named like
  its bitmap, whose textures stand in slot by slot for the mesh's own (a
  bitmap so stood in for is listed as **not drawn**); the **environment
  map** a texture's TXI names (`default` is the tileset's `EnvMap`, else
  `chrome1`; water's `bumpyshinytexture` too); an emitter's
  **particles**, and the models it throws; a light's **lens flare**. On
  hover, every node and where the materials come from. The tileset's
  own `EnvMap` is listed too: what the meshes reflect where their
  textures name none.
- **Missing**, in red, with a mark for its picture: drawn, and no DDS,
  TGA or PLT of the name is anywhere in the load order.

Meshes the model doesn't draw (`render 0`) are left out, and so are the
walkmesh (a `.wok` isn't drawn) and the doors on the tile's door hooks,
which are door objects of their own (their textures are on the door's
Visuals page). The tileset editor reads the model from the game data, as
its Preview does (the module's haks, override, development): a model
beside the `.set` alone isn't read.

**Edit › Resize Area…** grows or shrinks the area at its north and east
edges, as Aurora does, or at the two you choose there (east and south,
south and west, west and north): what is in the area keeps its place
against the two edges that stay; **Edit › Rotate Area…** turns it by 90° steps, objects and all.

**Edit › Change Tileset…** lays the area anew in another tileset, all the
rest of it kept: its objects, sounds, lighting, variables, scripts and
size. Choose the tileset; below it, each of the area's terrains and
crossers is listed with the new tileset's it becomes, the one of the same
name where the tileset has it (Grass, Water, Road), else its Default
terrain and no crosser, and you can choose another for each. The layout
is then painted in the new tileset as you would paint it, its placement
rules fitting the tiles around: the terrain, the heights (where the
tileset has height transitions; flat where it hasn't) and the crossers,
as far as its tiles fit them. What it couldn't lay, the old tileset's
groups (buildings and other set pieces, laid as plain terrain) and the
doors it changed (those on the old tiles' door hooks go, the new tiles
bring their own, as painting does) are said in the log. It is one step,
which **Undo** takes back; to try a tileset and keep the area as it is,
copy it first (the module tree's **Copy…**) and change the copy.
**Build › Area Statistics** counts the area's tiles and objects and the
memory its models take, in the **Resources Used** tab of the Bottom Dock
([Build and test](09-build-and-test.md#area-statistics)).

## Claimed and protected areas

In a project that keeps a [claims table](03-modules.md#claimed-areas),
an area another builder claimed says so above its view (and its
Properties), with who and since when: its changes are either refused
(the project keeps others' areas read-only) or asked about before a save
writes them. A read-only one is there to look at: you move about it,
select its objects and open their Properties, but its tools are off. A
drag selects or moves the camera and moves no object; there are no
rings, arrows or scale handle; Delete, Q, E and G do nothing; Paint and
Select Tiles are grayed, and the palette's blueprints, tiles and pastes
aren't placed (one dropped on it says so in the log); its menu has
Preview and Properties, and its objects' menus in the module tree and the
Outliner have no **Adjust Location…**. Its Properties and its objects' are gray, with
**Close** for OK and Cancel: what you type in them is dropped, and their
Variables… button is off. (The module's start location may still be
moved there: it is the module's, not the area's.) An unclaimed one says
so too where the project warns of those, with **Claim This Area**
beside it. The area's tab menu and its
menu in the module tree have **Claim This Area** or **Release Claim**,
which write the table. A merged (or protected) area says its Tag and
ResRef are kept; changing either, or deleting it, is
[asked about first](03-modules.md#protected-areas), with a copy offered
instead.

## Area Properties

Right-click the area in the module tree › **Properties**, or **Area
Properties** on the viewer's header. Its pages are a rail of icons at
its left (each named in its tooltip) and stand one after another on one
scroll, as a blueprint's do ([the editors](05-blueprints.md#the-editors)):
a page clicked on the rail comes to the top. **OK** and **Cancel** are at the right end of its
header, which shows the area's name and ResRef:

- **Basic**: name, the tileset (fixed once made) and the size.
- **Visual**: the lighting scheme, day and night (or always one), the sun and moon colors,
  fog colors and amounts, shadows (the sun's and the moon's, and how dark
  they are: the view draws them, see **Shadows** above), the skybox, lightning, rain and snow
  chances, as Aurora's Customize Environment sets them. The schemes are
  listed in as many columns as the page is wide; once one is clicked
  (or reached with Tab), the arrow keys choose another: Up and Down down
  the columns, Left and Right to the column beside, Home and End the
  first and last. Under them:
  - **Copy From Area** gives this area what another's Visual page holds
    (its lighting, fog, shadows, sky and weather), as one undoable step.
    The tiles' own lights are left as they are.
  - **Saved Lighting** keeps this page's settings under a name (**Save
    This Lighting…**), with the colors of the area's tiles' lights, and
    gives lighting kept so to this area: its settings. The tiles' lights
    are left as they are unless **Tiles' Lights Too** is checked in the
    menu (it starts unchecked each time Moonglow starts): then every
    tile's main and source lights are picked at random from the colors
    kept, the colors used most the most often, as a lighting scheme
    picks them from its own. Yours from any module, as small files in
    Moonglow's data folder (`lighting`), easy to share (`mg areas
    --lighting` gives them from a terminal). Lighting kept by Moonglow
    2.13 or older has no tiles' colors. In the same menu, **Rename** and **Delete** (**Undo Delete**
    there puts the last one deleted back), and **Make a Lighting
    Scheme**: the lighting as a scheme of the module's own, a row of
    `environment.2da` added where you choose (the module's own table, a
    copy of the game's in the module, the table of one of its haks, a hak
    open in the hak editor, or a file), open in the 2DA editor to look at
    and save. Saved there (a hak's own Save then writes the hak) and with
    **Tools › Reload Resources**, it is listed with the schemes by its
    label (it has no talk-table name), and the game's
    `SetAreaLightingScheme` takes its row. A scheme has no sky box or fog
    distance: choosing it sets those back to none and 45 meters.
  With several areas edited together, both give each of them the
  lighting.
  - **Sky Box** shows each sky as a picture beside the list's row the
    pointer rests on, and its **Gallery…** opens **Select Sky Box**: every
    row of `skyboxes.2da` as its day sky, seen from the ground toward the
    horizon as the area view draws it (**(None)** an empty tile), the
    one chosen at dawn, day, dusk and night beside them. Click one and
    **OK** (or double-click it, or Enter) to give it to the area, and to
    each area edited with it, as one undoable step; **Cancel** or Escape
    leaves the sky as it was. Aurora's Sky Box is a plain list.
- **Grass**: the grass the area grows, by surface material (see
  [Grass](#grass)).
- **Audio**: day and night ambient sounds and their volumes, music, battle
  music, the environment's sound effects, and the music's playing delay
  in seconds, as Aurora shows it: the file keeps milliseconds, so 90
  is stored as 90000, and a delay that isn't whole seconds shows its
  whole seconds (47500 as 47) until it is changed.
- **Events**, **Advanced** (the tag, the loading screen, Variables; flags
  such as interior, underground, natural, no rest, PvP; **Shader Flags**, the area flags past those three, which
  custom shaders read from their `areaFlags` uniform: they do nothing
  with the stock shaders, and each bit means what a hak's shader makes
  of it), **Variables** (the area's local variables, edited in place, as
  the Advanced page's Variables button opens them), **Comments**.
- An area's **Variables** are kept in its GIT, where the game reads them
  (a script's `GetLocalInt` on the area). Variables written into an
  area's ARE are not read by the game, so a script reads them as 0:
  opening the area's Variables moves them to the GIT (one step to undo;
  a variable of the same name already there keeps its value), and
  **Verify Module** lists the areas that still hold some in their ARE.
  An area's `tdod_wallpaper` (`"#rrggbb"`, with a color swatch in the
  Variables window) is the color The Domains of Dread's scripts give
  its wallpaper as a player enters (`SetShaderUniformVec`'s
  `SHADER_UNIFORM_1`, which the wallpaper materials' shader reads as
  `scriptableVec1`): with **Shaders** on, the view draws the area's
  wallpaper in it. The other script uniforms (`SetShaderUniformFloat`,
  `SetShaderUniformInt`, `SetShaderUniformVec`, which a module's custom
  shaders read as `scriptableFloat1` to `scriptableVec16`) are zero in
  the view, as no script runs in the editor.

### Grass

The game grows grass on the walkmesh faces of an area's tiles, by their
surface material (a row of `surfacemat.2da`). The tileset's grass (its
`[GRASS]` section: a texture, density, height and colors) grows on
**Grass** faces (material 3). An area can turn it off and grow grass of
its own on any material: on Grass in place of the tileset's, or on dirt,
sand, snow, even the wood floor of an inn. These are what the game's
`SetAreaGrassOverride` and `SetAreaDefaultGrassDisabled` set while it
runs; the Grass page sets them from the start, and the area view grows
them as you change them (while a value is dragged or a color picked, as
it goes; each change is one step to undo).

- **Grow the tileset's grass on Grass faces**: off, the tileset's grass
  is gone (`SetAreaDefaultGrassDisabled(oArea, TRUE)`). Under it, what
  the tileset grows, its texture's picture beside it. A tileset without
  grass (an interior) says so.
- **The Area's Own Grass**: a box for each material with grass of the
  area's own, and **Add Grass to…** for another (it starts as the
  tileset's grass). Its list has the materials the area's tiles have
  first, the most of the ground first (rest the pointer on one for how
  many square meters of the tiles' walkmesh faces are of it), then the
  others, dimmed: grass on a material no tile has grows nothing, and its
  box says so. In each: the **Surface Material** (one already
  growing the area's grass isn't offered twice), the **Texture** (a
  ResRef, its picture beside it; the game's are four tufts, two by two:
  `grass`, `ttz_grass`),
  the **Density** (tufts to a square meter of the faces), the **Height**
  (meters), the **Ambient Color** and **Diffuse Color** (the light they
  take, as the tileset's are), and **Remove**.

**Where it is kept.** In the area's GIT (`area.git`), in its
`AreaProperties` struct, where the game reads it when the module loads
(the same fields in the ARE are not read; Moonglow's engine test
`engine_grass` saves a game on the server and reads them back):

| Field | Type | |
|---|---|---|
| `GrassDefDisabled` | BYTE | 1: the tileset's grass is off |
| `GrassOverrides` | struct (id 101) | holds `GrassOvrList` |
| `GrassOvrList` | list of structs (id 0) | one for each material |
| `GrassMaterialId` | BYTE | the surfacemat.2da row |
| `GrassTexture` | CExoString | the texture's ResRef |
| `GrassDensity`, `GrassHeight` | FLOAT | as on the page |
| `GrassAmbientX`, `Y`, `Z` | FLOAT | the ambient color's red, green and blue, 0 to 1 |
| `GrassDiffuseX`, `Y`, `Z` | FLOAT | the diffuse color's |

**Aurora loses them.** An area saved in Aurora (any change to it, then
File › Save) is written without `GrassDefDisabled` and `GrassOverrides`:
the area grows the tileset's grass again and none of its own. Set the
grass again in Moonglow after a module has been through Aurora, or keep
it in a script (below).

They are no local variables: a script can't read them. A script that
changes grass while the game runs calls `SetAreaGrassOverride`,
`RemoveAreaGrassOverride` or `SetAreaDefaultGrassDisabled`; what it sets
lasts in a saved game (which keeps it in the same fields), and the module
starts again with what the GIT holds. A server that keeps grass settings of
its own (in its database, say) applies them in the area's OnEnter or the
module's OnModuleLoad, over what the GIT holds.

From the command line, `mg areas` sets them on many areas at once:
`--grass Dirt:grass:3:0.5:0.5,0.6,0.3` (the material by number or
surfacemat.2da label, the texture, density, height, then the ambient and
the diffuse colors, which may be left out), `--remove-grass Dirt` and
`--tileset-grass no`.

Moonglow draws the grass closely enough to judge an override by: a
tuft's size, the density and the colors match the game near its camera.
Its tufts gather in clumps with bare ground between them, as the game's
do, as dense on average as the Density says (a clump to every 5 square
meters or so, its tufts within 1.4 m of its middle; sparse grass has a
tuft or two a clump).

### Several areas together

**Edit › Edit Areas Together…** (or an area's right-click menu in the
module tree) opens an **Edit Areas Together** section in the Right Dock,
not a window: the command shows the dock if it was hidden or folded, puts
the section in front and gives it the keys. At its top are **Open in
Tab**, **Cancel All** and **Close**, and beside them how many areas are
checked ("3 areas checked"). A rail of pages at its left has **Areas**, which lists the
module's areas to check, and the pages that edit them (below). Narrow the list by a name
or ResRef, by tileset, by kind (interior or exterior, above or under
ground, natural or artificial), and by what they hold (**Holding**):
- **Music**: the areas that play it by day, by night or in battle (an
  `ambientmusic.2da` row, named as the game names it).
- **A variable**: by name, of a value if one is typed (`tdod_rental`,
  `kz_* = 1`; `*` as in tags, case ignored).
- **A field's value**: a field of the area or of its sounds and music, by
  label and value (`MusicDay = 57`, `Fog* = 0`, `OnEnter = kz_*`).

What they hold is read as it is now, unsaved changes too. **Check Shown**
checks what the filters leave, **Uncheck Shown** unchecks it, and **Uncheck
All** unchecks every area; Advanced Search's **Choose N Areas…**
opens the section with the areas of what it found checked (an area with a
creature of a class, an item property…).

The areas checked are kept under a name with **Save Set** (the name
typed beside it), for this module, in Moonglow's data folder's
`area-sets` (a small JSON file to share or write by hand: `{ "module":
"krezk", "areas": ["kz_square", "kz_inn"] }`); **Check a Set…** checks
a set's areas again, and **Delete Set** deletes the set whose name is
typed.

While the section has the keys (outlined in the accent: a click in it
gives them to it, a click anywhere else, Properties included, takes
them), **Up**, **Down**, **Page Up**, **Page Down**, **Home** and
**End** move the row chosen in the checklist and **Space** checks it
(the Status Bar shows these only while the list has rows and the
keys). **Enter** is Open in Tab on the Areas page alone, and **Escape**
is Close (never Cancel All: Escape leaves, and what was set stays). In a field, **Enter** commits it (on a shared page the change
is set on each area, and the section stays) and **Escape** gives up the
field alone: press **Escape** again to close. Opening another module
closes the section and forgets its checks.

**Open in Tab** (enabled with two areas or more checked; the module
tree's **Edit N Together**, with several areas chosen, opens the same
tab directly) opens one Area Properties for the areas checked, as a tab
or a window with OK and Cancel, shown as the first of them. The pages
**Visual**, **Grass**, **Audio**, **Events**, **Advanced** and
**Variables** of the section edit the same checked areas at once, as you
change them, without opening that tab: each change is one undo step
(**≠** after a field's label, or before a group of choices, marks what
the areas differ in; a screen reader says it as "mixed"). Where the dock is too narrow
for a page's labels and fields side by side, each field goes under its
label. Where Area Properties of any
of the checked areas is open, a shared page says so and offers **Show
It**.

Either way, in the tab or on the section's pages:

- A change is set on each area, as one undoable step: the lighting scheme
  (each area's tiles get its lights) and environment, fog, weather, day
  and night, the ambient sounds and music, the event scripts, the check
  modifiers, player vs. player, the loading screen and No Rest.
- **Copy This Page to Every Area**, at the top of each page,
  sets what the page shows (the first area's) on all the others, whether changed here or not: to make
  the areas alike in what they already have. On the Visual page, an area
  whose lighting scheme was another also gets its tiles' lights from the
  first's scheme, as choosing the scheme gives them (with the game's
  data, which the scheme's colors come from); an area of the same scheme
  keeps its tiles' own.
- **Loading Screen** (Advanced, and a door's or trigger's Area
  Transition page) shows the chosen screen's picture under the list, and
  each screen's when the pointer rests on its name in the list. The
  picture is put together as the game's loading screen panel
  (`pnl_loadscreen`) lays the texture out: a hak's own panel, laid out
  otherwise (a wide texture in three parts, say), is followed. A screen
  whose texture isn't found shows the small preview Aurora shows
  (`NAMEs`), where there is one.
- Interior, natural, underground and the shader flags change alone: each
  area keeps its other flags.
- **Variables**: the variables you add or change are set on each area,
  those you delete are deleted from each, and each keeps its others.
- **Grass**: turning the tileset's grass off or on is set on each area;
  a material's grass, added, changed or removed, is that material's in
  each area (one an area has for it already changes in place). Copy
  This Page to Every Area gives them the first area's grass as it is.
- Names, tags and comments are an area's own, and aren't offered.

**Cancel All** takes back every change the section's pages made since
the areas were last checked, as one step: **Edit › Redo** brings them
all back, and Undo takes them again. It never takes back a change it
did not make: it goes back only as far as the last change made
elsewhere (in a tab, a window or the area's view), and a change of the
section you took back yourself with Undo stays taken back, so what
Cancel All takes is the run of the section's own changes on top of the
history. It is disabled, its tip saying why, when nothing was changed
here since the areas were checked, or when Undo or another change came
after them; a field you are typing in counts, its text set and taken
back with the rest. Checking or unchecking an area starts again.

To give every underground area the same music: Underground in the
Areas page, Check Shown, then Audio. From the command line,
`mg areas` does the same (see [Command-line tools](11-command-line.md)).

## Static placeables, many at once

The game merges an area's **static** placeables into its tiles when the
area loads, so they cost less to load and draw than dynamic ones. An
area's right-click menu in the module tree has **Placeables › Make
Placeables Static** (several areas chosen there: the same, on them all),
and the **Areas** group's has **Make Placeables Static in Every
Area**: each sets Static on the placeables that lose nothing by it, as
one undoable step, and the log says how many it made static and how many
it left, and why. Left dynamic are placeables that:

- are **Useable**;
- are tilted, scaled or moved by a visual transform (a static placeable
  has none);
- have a script, a conversation, a trap or an inventory, or an animation
  switched on (a lit torch): a static placeable plays no animations and
  can't be destroyed;
- have saved shader parameters (Properties › Visuals), which a static
  placeable doesn't show;
- are lights Custom Light made that flicker (its **Flicker**), which a
  static placeable doesn't;
- have local variables: scripts set and read them (a lore stone, a
  lamp, a workbench), and what they do to the placeable a static one
  doesn't show. The server keeps a static placeable as an object, found
  by its tag with its variables, but made Plot, and players see it as
  part of the tiles: lit or put out, opened, destroyed, it stays as it
  loaded. The log names each kept for its variables;
- or the [project file](03-modules.md#the-project-file-moonglowtoml)
  says so (`[make_static]`): its tags or blueprints by name, and which
  variables count (all, unless it names them; a tint's, `tdod_tint…`,
  always: [Tint](05-blueprints.md#the-editors));
- have a tag one of the module's scripts names: the tag written in a
  script as text (`GetObjectByTag("GATE_LEVER")`, a constant
  `"LAMP_01"`), which it may destroy, animate or make usable. The log
  names the script and the line. Tags compare exactly, as the game's
  lookups do.

A tag a script makes up as it runs (`"LAMP_" + IntToString(n)`), or one
named only in a compiled script with no source (a hak's), can't be seen:
name such tags in the project file's `keep_tags`, or make the placeable
dynamic again from its menu in the area view. **Placeables › Make
Placeables Dynamic**, on the same menus, clears Static on every
placeable of the area or the module. From the command line, `mg areas
--static-placeables` and `--dynamic-placeables` do the same.

## Area sounds

With **Sounds** on, the placed sound objects play as you move around:
full volume within a sound's minimum distance, fading to nothing at its
maximum, each repeating, looping or playing once as set. **Ambient** and
**Music** play the area's ambient sound and music (by day or night, as the
view shows). Tools › Options › Sounds sets which play when an area opens, and the
music's volume.

The game is stricter than Moonglow about what a sound may be. An area's
music is a `.bmu` holding MP3, with the `BMU V1.0` header or without,
and also the MP3 inside a WAVE that some tools write (a WAVE of PCM
renamed to `.bmu` stays silent in the game). An ambient sound is a
`.wav` holding a PCM or ADPCM WAVE. Moonglow plays some files the game
does not, and says so in the log, once for each: a WAVE as music, a
music track that exists only as `.wav`, MP3 under `.wav` as an ambient
sound (or a WAVE under `.bmu`), and a sound that exists only as `.bmu`.
A placed sound and a Play button's sound is a `.wav` holding a WAVE or MP3
behind the `BMU V1.0` header (MP3 without it is silent, and Moonglow says
so too), and a positional sound in the game plays no stereo WAVE (make it
mono, or the sound area-wide).
[Verify Module](09-build-and-test.md#verify-module) says the same of every
area's music and ambient sounds and every placed sound (`sound-silent`).

## Making tilesets

**Tools › Tilesets** edits a tileset's `.set` file: **New Tileset…**
starts one, **Open Tileset…** opens one (a copy of a game tileset, or one
being made beside its models). A game's or a hak's tileset opened from the
Resources panel is only looked at, as its text. An edit changes only the
lines it is about, so comments, order and spacing stay.

The editor's **header** holds the five pages as a switch (General,
Terrains and Crossers, Painting Rules, Tiles, Groups), **Save** (the
tileset's file), **Make Palette**, **Check** and **Render Minimap
Pictures**, and **OK** (save and close) and **Cancel** (close as last
saved, asking first about unsaved changes) at its end. Where the editor is
narrow the buttons show their icons alone, then go into **…** (More), the
switch and Save last. **Undo** and **Redo** are the Top Bar's: they take
the tileset's steps while the pointer is over the editor or its panels, or
it was worked in last (Ctrl+Z and Ctrl+Y the same); saving the module
(Ctrl+S) saves open tilesets too, and closing one with unsaved changes
asks first.

Beside it, the **Right Dock** holds **Preview** over **Textures**:
Preview draws the chosen tile as a diagram, each corner's terrain and
height at its corners, each edge's crosser at its sides, the model's name,
orientation and doors in the middle (the name in red where the game data
has not the model), each door in a sentence under it ("Door 1:
doortypes.2da row 0, at (-0.58, 3.00, 0.20), turned 270°"), and, where
the panel is tall enough, the model in 3D under the diagram (paused at
first: its own Play animates its water and emitters, Pause stops them); the
icon at
its header's end opens the model in a tab of its own. Textures lists what
the model draws, a row a texture (red where it is missing; a click chooses
one and shows its Copy); its tip shows
its picture, its file, where in the load order it comes from, what draws
it and through which materials; a right click copies its name or views
its material or TXI ([A tile's textures](#a-tiles-textures)). The
**Outliner** lists the tileset's parts: General, Terrains, Crossers,
Primary rules, Secondary rules, Tiles and Groups, each with its count; a
group's arrow opens it, a click on a row goes to its page and row (a tile
or a group chosen), and its keys are those of the other Outliners (F6
reaches it). The Status Bar counts the tiles, groups, terrains and
crossers (the file's path in their tip) and says the keys: on Tiles,
Click Choose a tile, and Ctrl + F Find with the pointer over the page.
Ctrl+S is the module's Save (with no module open it saves nothing); the
header's Save saves the tileset alone. A floating tileset brings its panels into its window.

The pages:

- **General:** the name, the name players see, the height step, the
  border, default and floor terrains, interior, height transitions, and
  grass.
- **Terrains and Crossers:** the lists, and **Add Terrain** and **Add
  Crosser** by name. **Rename…** beside one renames it, and every place
  the file names it follows: the tiles' corners (a crosser: their
  edges), the general border, default and floor terrains and the
  painting rules (one step to undo). A name another terrain or crosser
  has, one with a space, or one longer than 16 characters (a palette
  names it as a ResRef) is refused, saying why. Areas name tiles by
  number, so they need nothing; when the file is saved, the palette
  beside it (`<tileset>palstd.itp`) follows the names changed since the
  last save, the rest of it as it was.
- **Painting Rules:** the primary and secondary rules. A primary rule is
  what the terrain brush changes beside the corners it paints: painting
  a corner *Placed* (at its height) beside one *Adjacent* (at its
  height) turns that one into *Changed* (at its height). The secondary
  rules are kept and edited as the file has them (Moonglow's brush
  follows the primary ones). Each terrain is chosen from
  the tileset's and each height typed. **Add Rule** adds one at the end
  (every terrain the first, at height 0) and **Remove Last Rule** takes
  the last away, the list's count following.
- **Tiles:** the tiles as a table (#, Model, Corners, Edges, only the rows
  in sight drawn), the bar over it holding **Find** (by model or terrain;
  Ctrl+F with the pointer over the page), **Duplicate Tile**, **Add Tile**
  and **Remove Last Tile** (the minus); a click chooses a tile and gives
  the table the arrow keys (Up, Down, Page Up, Page Down, Home, End; Down
  from **Find** chooses its first tile, and the table is outlined while it
  has the keys; Enter does nothing more, as choosing a tile shows it). The
  chosen tile's form is at the table's right (under it in a narrow
  editor). Per tile: model, walkmesh, minimap picture, path node,
  orientation, corner terrains and heights, edge crossers, lights,
  animation loops and its **Doors**: the hooks a door placed on the tile
  stands at (`[TILEnDOORm]`), each with its `doortypes.2da` row (its
  label beside it, from the game data), where it stands on the tile (X,
  Y, Z, in meters) and how it is turned (degrees). **Add Door** adds
  one at the tile's middle and **Remove Last Door** takes the last away,
  the tile's `Doors` count following (a count that is no count, as some
  custom tilesets have, becomes the doors there are). **Add Tile** and **Duplicate Tile** add at the end, and
  **Remove Last Tile** takes the last away: areas store tiles by number,
  so tiles in the middle stay where they are. The end is the file's last
  `[TILEn]` section (holes among them counted), not its `Count=`: a count
  that is no count (`Count=1869573190`), or short of the sections there
  are, numbers nothing, and the new tile is written after the sections the
  file has, with `Count=` set to match. Groups, terrains and crossers are
  numbered the same way; a painting rule goes by its count. What is typed in a field is
  set on its own tile as you leave it, a button pressed included.
  A **hole** (a tile the file has no `[TILEn]` section for, or one
  without `Model=`, as an old tileset merged by hand may have) is
  listed as one, in orange, and said over its fields: the game draws it
  as nothing, with no walkmesh, and painting never chooses it; a model
  typed into it fills it in. A tile chosen from elsewhere (Add Tile)
  is scrolled into sight in the list. The Terrains and Crossers and
  Painting Rules pages name the sections their lists lack, which the
  game leaves out.
- **Groups:** each group's name, size and tiles, the bottom row first.
  **Add Group** adds a group of one tile, the tile chosen on the Tiles
  page (make it larger with its rows and columns), and **Remove Last
  Group** takes the last away.

The header also has:
- **Make Palette** writes `<tileset>palstd.itp` beside the `.set`, the
  palette the painter offers: one-tile groups as Features, the others as
  Groups, the terrains and crossers, the eraser and (with height
  transitions, or any tile with a raised corner) raise and lower.
  Features and Groups are in a folder a
  terrain, as hand-made palettes keep them (Grass, Water, Castle…): the
  terrain most of a group's tile corners have, named as the terrain is;
  one whose corners name no terrain of the set goes in Special, and a
  category all of one terrain stays flat. For the game's own tilesets it
  holds every group their palettes place (theirs are arranged by hand,
  some in folders of their own: City, Cliff). `mg tileset-palette` does
  the same. Where the palette file is in the folder already, Make
  Palette asks first, as Options › General › Questions › **Files there
  already** says (**Replace 1**, **Skip Those** or Cancel, with **Always
  do this**); skipped, the log says so ("Wrote no palette into … (1
  existing skipped: …palstd.itp)").
- **Check** runs Verify's tileset checks: counts that disagree with the
  sections, tiles whose models are missing, groups that won't paint. What
  it finds goes to **Problems** in the Bottom Dock, under the tileset's
  file name with its counts, errors first, in place of what the last
  Check of that file found; the Bottom Dock opens on it when Check finds
  anything (nothing found is said in the log and in Problems, and opens
  nothing). A click on a finding's place ("Tile 17, Model", "Group 0,
  Tile0") brings the tileset forward, opened again if it was closed, on
  that page and row, the field it names taking the keyboard. While the
  text is not what was checked (open, or the file on disk once it is
  closed), its findings stay listed but say "Changed since the check" (or
  "Closed without saving", or "File not found" for a file no longer
  there) and are not counted; an Undo back to the text checked makes them
  count again. The Problems switch in the Status Bar counts the current
  findings, red where one is an error. A right click on a file's heading
  in Problems (or Delete with the heading focused) offers **Remove from
  Problems**; closing the module keeps a tileset's findings.
- **Render Minimap Pictures** draws each tile from above with Moonglow's
  renderer and saves it as its minimap picture (32 pixels, a TGA named
  by the tile's `ImageMap2D`, which tiles without one get as
  `mi_<model>`) beside the `.set`. Models and textures beside the `.set`
  are used before the game's. Where some of those pictures are in the
  folder already, it asks first, as Make Palette does: **Replace N**
  draws them all, **Skip Those** draws the others, and Cancel changes
  nothing (the tiles get their `mi_<model>` names only when drawing goes
  ahead, as one step of Undo). While other work holds
  the game data, nothing is rendered and the tiles keep their names; the
  log says "No minimap pictures rendered: the tileset folder can't be
  loaded while the game data is in use. Try again once it is done." The pictures are drawn a tile at a time
  in a progress window whose **Cancel** stops where it is ("Render
  Minimap Pictures canceled (3 of 40 written)"); the log says how many
  were written and how many skipped.

**Changed by another program**: a tileset open here whose file another
program saves is read again a moment after the last write (while
**Reload haks, override and development when they change** is on, in
Tools › Options › Folders › Game Content), keeping the tile chosen and the scroll where they
still are, and the log says so; Problems marks its findings as older
than the file until Check runs again. Where the tileset has unsaved
changes here, Moonglow's are kept and **Changed Outside Moonglow** asks
which to keep (**Keep Moonglow's**, **Take the Files'**, or **Later**,
until which the header's Save writes nothing and asks again). A file
half written, cut short or gone keeps what the editor has, and the log
says so once. The areas and the Tiles palette draw a tileset from the
game data, so one in the override, a development folder or a hak is
redrawn when that is read again; one kept inside the module is redrawn
when its `.set` there changes: imported, changed on disk in a module
folder or project, written by a plugin (once its command is done), or
put back or again by Undo and Redo.

To use the tileset, put the `.set`, palette, models, walkmeshes, textures
and minimap pictures in a hak (Tools › Haks › Build Hak from Folder…).
