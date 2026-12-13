---
type: Manual Page
title: Areas
description: Areas - the viewer's header and its popovers, minimaps and camera, selecting, arranging and placing objects, Setup Store, duplicate tags, claimed and protected areas, painting placeables, painting terrain, tiles, Area Properties, area sounds and making tilesets.
tags: [manual, areas, terrain, tiles]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-13T04:04:14Z }
status: stable
stale_after: 2027-03-13T00:00:00Z
sources:
  - id: dragging
    resource: "crates/mg-ui/src/area_view.rs, Drag::Move and AreaView::moved_by"
  - id: edge-tests
    resource: "crates/mg-ui/tests/app/drag_outside.rs"
---

# Areas

To open an area in the **area viewer**, double-click the area in the
module tree. You can also right-click the area and choose
**Edit**. The area viewer draws the tiles and objects of the area with the
area's lighting, fog, and sky, by day or by night.

An area opens with the camera looking straight down at the middle of the
area, with north up, as in Aurora. The camera aims at the ground there.
If the ground of the area is built above the base of its tiles, the
camera aims at the height of that ground. Thus, when you zoom in, the
camera goes toward the ground and not under it. Numpad 5 aims the camera
there again.

The sky is around the camera, as the game draws it. The game's camera
stays within 25 m of what it looks at. This is the farthest distance
that a script can set. A player enters with the camera at 20 m, and the
fog is drawn for that distance. The view's camera can be farther off
than that, for example when you see an area whole. Then Moonglow raises
the sky with the camera. Thus the camera stands as high over the sky as
the game's camera would stand at the same angle. The horizon, and the
fade in the fog's color under the horizon, then look as in the game.

## The header

The row over the view is the area's **header**. Each place around the
view holds one kind of control:

- The [tool shelf](#the-tool-shelf-and-the-compass), at the left of the
  view, holds the tools. A tool sets what a click in the view does.
- The left group of the header starts with the name of the tool in hand
  (for example, "Select Objects"). After the name come the settings that
  this tool reads, and only those:
  - **Select Objects**: **Snap to Grid**, **Snap to Angle**, and the
    **Placing** group (**Together**, **Onto Objects**, and **Stick to
    Ground**).
  - **Select Tiles**: the tile commands ([Tiles](#tiles)).
  - **Paint**: the brush's settings ([Painting
    placeables](#painting-placeables)).
  - **Ruler**: **Copy Measure** and **Clear** ([The Ruler](#the-ruler)).
  - **Terrain**: the brush in hand and **Eraser** ([Painting
    terrain](#painting-terrain)).
- The right group of the header holds what the view shows and how it
  looks. It starts with **Show**, for every tool. Then come **Day and
  Night**, the **Lighting** and **Overlays** popovers, **Walkmesh**, the
  **Audio** popover, **Area Properties**, and **…** (More).
- The compass, at the top right of the view, holds the camera's
  buttons.

The header never wraps. If the editor is narrow, the header gives way,
one step at a time. Every control stays on the row, as an icon (its name
is in its tip) or in More:

- First, the name of the tool in hand goes. The tool's button on the
  shelf stays lit.
- If the editor is under 990 points wide, the header goes compact. With
  the docks at their first widths, this is a window under about 1300
  points, or under about 1600 points while the Left Dock stands open
  beside the editor. In the compact header:
  - The ten Show toggles become one **Show** popover. Its button says
    how many kinds are shown ("Show 5 of 10"), with the count in gray.
  - **Day and Night** becomes one moon toggle.
  - Lighting, Overlays, Walkmesh, Audio, and Area Properties become
    icons.
- When a tool other than Select Objects is in hand, **Show** is always
  one popover button, so that the tool's settings have room. Show never
  goes into More.
- Under 550 points, **Snap to Grid** and **Snap to Angle** show only
  their button and the arrow of their list. Their value is in their
  list.
- Under 490 points, **Together**, **Onto Objects**, and **Stick to
  Ground** move into More.
- On a wide screen (a window from 2560 points wide), the popovers unfold
  into the row where it has room. They unfold from the left, and only
  those that fit unfold. An area editor about 1410 points wide has room
  for all four (Lighting, Overlays, Walkmesh, and Audio). Thus in a
  window 2560 points wide, all four unfold. They stay unfolded when you select an object and the Right
  Dock shows two columns. In the unfolded row:
  - **Day** and **Night** are side by side.
  - **Use Area Lighting**, **Shadows**, and **Fog** show with their
    words. Use Area Lighting shows the word "Lighting", the name of its
    popover. Its tip gives its full name.
  - An arrow is attached to the right side of **Use Area Lighting**.
    Click the arrow to open the Lighting controls that are not on the
    row: **Player's Light** and **Fade Geometry**.
  - **Shadows** is the same kind of control as Lighting: a switch with
    an arrow attached to its right side. Click the switch to turn the
    shadows off or on. Click the arrow to open the **Shadows** popover:
    the kinds of shadows and their quality.
  - Animations, Grass, Tile Border, Sky, Shaders, and the three Audio
    switches are icon toggles.
  - The Overlays switch (**Show Overlays**) is an icon, with an arrow
    attached to its right side. Click the arrow to open **Subdivide**.
  - After the arrow, the five overlays are one group of icons, in this
    order: **Grid**, **Minimap**, **Alignment Guides**, **Traps**, and
    **Sound Ranges**. Put the pointer on an icon to see its name and
    what it does.
  - Hold **Grid** to choose its squares. Its right-click menu has the
    same rows.
  - **Walkmesh** is an icon switch with an arrow attached to its right
    side. Click the switch to show or hide the walkmeshes. Click the
    arrow to choose them: **Ground Walkmesh** and **Object Walkmeshes**.
  - If the row becomes too short (for example, when you make a dock
    wider), the popovers fold back into their buttons from the right end
    of the row: first Audio, then Walkmesh, then Overlays, then
    Lighting.
  - If you hide the Use Area Lighting switch, the arrow is an icon with
    a chevron. If you hide all the controls that an arrow holds, the
    arrow does not show.

A popover opens under its button. It stays open while you check its
rows. To close it, click outside it, click its button again, or press
**Escape**. That Escape does nothing else: what you hold in the view
stays in hand, and Moonglow does not press the Cancel of a window. The
arrows of the wide row open and close in the same way. To open an
arrow with the keyboard, move the focus to it with **Tab** and press
**Enter**.

Every control has one name. The name is the same on the row, in a
popover, in its tip, in Quick Open, and in Options. A tip starts with
the name. If you give the control a key in **Tools › Options ›
Keyboard**, the tip shows the key in brackets.

### The header's menus

**Right-click** a control on the header, on the tool shelf, or under the
compass to open the menu of that control. The menu has the same groups
as the other menus of Moonglow:

- The settings of the control, if it has some. For example, the menu of
  **Grid** has its squares, and the menu of **Snap to Grid** has its
  steps.
- **Hide** and the name of the control (for example, **Hide Grid**).
  Moonglow then hides the control from the row, from its popover, and
  from the wide row alike. If you hide **Walkmesh**, Moonglow hides
  its button with both walkmeshes. If you hide **Shadows**, Moonglow
  hides its switch, its arrow, and the kinds of shadows.
- **Customize Header…**: opens **Tools › Options › Area** at its
  **Header** section.

Right-click the header where it has no control to get **Show Every
Control** (when a control is hidden) and **Customize Header…**.

**Tools › Options › Area › Header** lists every control under headings,
in the order of the row: Tools, Placing, Show, View, Lighting, Overlays,
Audio, Area, and Camera. Uncheck a control to hide it. **Show Every
Control** puts back all of them. A hidden control is still a command:
its key and Quick Open still work.

### The header's commands

Every toggle of the header is a command: each Show toggle, Day and
Night, each Lighting, Overlays, and Audio toggle, Snap to Grid, Snap to
Angle, Together, Onto Objects, Stick to Ground, and Tile Properties.

- At first, these commands have no key. To give one a key, use **Tools
  › Options › Keyboard**.
- **Quick Open** (Ctrl+P, then `>`) finds each command by its name. It
  also finds the command by the name that Aurora gave it, for example
  "Display Grid", "Display Shadows", "Render AABB Nodes", or "Show
  Merchants". The row then shows the Aurora name beside the menu.
- Quick Open also finds the tools (**Select Objects**, **Select
  Tiles**, **Paint**, **Ruler**, and **Terrain**) and the camera's
  commands. It finds Select Tiles as "Select Terrain" and Terrain as
  "Paint Terrain", as in Aurora.
- A command acts on the area view that you used last.

### The first-run card

The first time that you open an area, a card shows over the view. Four
notes point at the four places: the tool shelf, the left group of the
header, the right group, and the Status Bar.

- Click **Got It** to close the card. It does not show again by itself.
- Click **Coming from Aurora?** to read [Where Aurora's Toolbars
  Went](14-coming-from-aurora.md#where-auroras-toolbars-went).
- To see the card again, choose **Help › Area View Tour**.

### The Status Bar

The **Status Bar** at the foot of the window shows what the keys and the
mouse do in the view, and what you hold. It shows them as key caps with
one word each (see [The Status Bar](02-main-window.md#the-status-bar)).
The hints change when you select, hold Shift, drag, or take a tool (a
blueprint, Paint, Select Tiles, a tile brush). The hints of each tool
come after a note of what is in hand.

The right end of the Status Bar shows the area's size and how many
objects the area holds ("11 by 11 tiles", "192 objects"). Before them,
it shows what is selected ("1 selected"). Rest the pointer on that text
to see the object's tag, blueprint, place, and facing. While you drag or
turn one object, the hints start with where the object is now, and this
changes as the object moves.

The view's keys (Q and E, G, Page Up and Page Down, B) act while the
pointer is over the view. The hints say what these keys do there,
wherever the pointer is. The hints show nothing while a dialog, a menu,
or a job's window is in front, because that window takes the keys.

### Show

- **Show Creatures, Show Doors, … Show Waypoints, Show Start
  Location** (the icons at the start of the right group; in the compact
  header, or with a tool other than Select Objects in hand, the **Show**
  popover): these show or hide each kind of object and the start
  location marker.
  - **Show All** and **Show None** are on the arrow after the icons. In
    the Show popover, they are the last rows.
  - What you hide is hidden in every area view, as in Aurora. This
    includes the other open area views and those you open later.
  - It stays hidden until you close Moonglow. The next time Moonglow
    starts, every kind shows again, as in Aurora.
  - The Outliner's eyes, beside each kind in the Left Dock, are these
    toggles too. They have one state, and each of the two controls
    changes the other (see [The
    Outliner](02-main-window.md#the-outliner)).
- **The start location** is where a player's character enters the
  module. Moonglow marks it as Aurora does: a blue ring on the ground,
  with a red arrow that points the way the character faces.
  - To set it, right-click the ground where it must be and choose **Set
    Start Location Here**.
  - You can also choose **Start Location** among the palette's types
    (Aurora's Paint Start Location) and click where it must be. Until
    you click, the marker follows the pointer. Shift + click keeps the
    marker in hand for another try. A right-click or Escape puts it
    down.
  - It then faces the way the view looks, in the area that you
    clicked. This is how you move it to another area.
    A drag keeps it in its own area.
  - The pointer is a hand over the marker.
  - Click the marker to select it. It then shows a yellow box, as round
    an object. The game's invisible object has nothing to draw. It has
    the box that its model holds, which is not drawn and is 0.6 m
    across, and Moonglow outlines that box as Aurora does.
  - To move the marker, drag it by its ring or by its arrow. When the
    marker is selected, the tip of the arrow has a round handle. Drag
    the handle to turn the marker. A move snaps when **Snap to Grid** is
    on, and a turn snaps when **Snap to Angle** is on. Escape lets go. If an object stands on the
    marker, Moonglow takes the object first.
  - When the marker is selected, **Q** and **E** turn it as they turn an
    object.
  - Its menu (right-click it) has **Adjust Location…**, for its exact X,
    Y, Z, and bearing. A bearing of 0 faces north, as for an object.
  - **Go to Start Location** brings the view to it. If the start is in
    another area, the command opens that area at the start.
  - **View › Go to Start Location** does the same with no area open. If
    you move the start location to where you work, it is a bookmark.
  - The Outliner lists it too, as its first row (**Start Location**, in
    the area that the module starts in). A click on that row selects it,
    as a click on the marker does. A double-click goes to it. The row's
    menu has **Go To** and **Adjust Location…** (see [The
    Outliner](02-main-window.md#the-outliner)).
  - In an area that another builder holds, you can select it but you
    cannot move it.

### Placing

These controls show while Select Objects is in hand.

- **Snap to Grid** and **Snap to Angle** (a magnet and a turning
  arrow): each is a button that sets snapping on or off, with a list of
  values beside it. Both are off at first. **Snap to Grid** snaps moved
  and placed objects to the grid in its list. **Snap to Angle** snaps
  turned objects to the angle in its list. **Q** and **E** always turn
  by the angle in the **Snap to Angle** list. To flip the snapping for
  one drag, hold V during the drag (see
  [Snapping](#selecting-and-arranging-objects)). While Paint is in
  hand, the Brush popover has them.
- **Together**, **Onto Objects**, and **Stick to Ground** (one group of
  three toggles, named **Placing**): **Together** turns several selected
  objects about their middle as one. **Onto Objects** places onto the
  placeable or door under the pointer. **Stick to Ground** sets what you
  drag on the floor (see [Stick to Ground](#stick-to-ground)). All
  three are off at first, and Moonglow keeps them as you leave them.

### Day and Night

- **Day** | **Night** (in the compact header, one moon toggle, **Day
  and Night**): these show the area by day or at night.

### Lighting

The **Lighting** popover has the area's lighting switch at the top.
Under it are the shadows, the fog, and how the scene is drawn.

- **Use Area Lighting** (the switch at the top of the Lighting popover):
  the area's lighting. Moonglow lights the area as the game lights it,
  with these lights:
  - the sun or moon colors of Area Properties;
  - the tiles' main and source lights (Tile Properties);
  - the light of each placeable whose appearance has one
    (placeables.2da's `LightColor`), unless the placeable's
    **Illuminated** is off;
  - the light nodes of the models of every object (a builder's lamps and
    braziers);
  - a creature's light from the Light property of its items (a torch,
    which the creature holds up, a cloak, a ring). Moonglow takes the
    brightest one and puts it ahead of the creature's head, as the game
    does.

  Each light has its color and its reach. The `multiplier` of a light
  node makes its reach longer. Each surface is lit by the 32 most
  important lights that reach it, as the game's client lights it by
  default. Importance is by priority first, then by nearness.

  Compared with Aurora, an interior looks darker and its colors look
  deeper. The reason is that Aurora's lighting is not the game's, and
  Moonglow's lighting is checked against the game's own pictures.

  If you switch it off, everything is lit evenly, whatever the area's
  colors and lights are. Use this to work in a dark area. Areas that you
  open later open with the switch as you left it.
- **Shadows**: the shadows that the game draws, where the area has them
  (Area Properties' **Shadows**, sun and moon, and its **Shadow
  Opacity**). With them, you can set the opacity by eye. The popover has
  a check box for each kind and a choice of quality. In the wide row,
  **Shadows** is a switch with an arrow, as Lighting is. A click on the
  switch turns all of them off, and another click turns them on again
  as they were. Moonglow remembers what they were for the areas that you
  open after. A click on the arrow opens the **Shadows** popover, with
  the kinds to choose from and their quality.
  - **Sun and Moon Shadows**: by day the sun's shadows, and at night the
    moon's.
    - They fall away from the sun, to the south-west. The game's sun
      stands the same way for every area.
    - The tiles and the **static** placeables cast them. The meshes that
      cast are the meshes of a model that are flagged `shadow`. This
      includes shadow-only meshes, which are not drawn.
    - They fall on the tiles and on the static placeables, as in the
      game. This includes the grass, the see-through leaves, and the
      road decals.
    - Water takes none of its own, as in the game. In the game, the
      floor of a shallow pool shows them through the water. Moonglow
      shows them the same way with the Shaders switch on. With the
      Shaders switch off, Moonglow's own water hides its floor.
  - **Creature Shadows**: creatures, dynamic placeables, and doors cast
    the sun's and the moon's shadows too, posed as they stand. The
    game's Creature Shadow Detail at Best has them, and Best is its
    default. At Fast or Off, none of them casts.
  - **Light Shadows**: these apply where the area has no sun's or
    moon's shadows at the time, as in an interior, or at night without
    Moon Shadows. Then the lights that cast shadows cast the creatures'
    shadows, as in the game.
    - A light casts if it has `shadow 1` and a radius of 10 m or more:
      for example, a placeable's light or a lamp post. The tiles'
      torches, at 7 m, cast none.
    - The shadow is cast from a little above the light, by its
      `verticaldisplacement`. For a placeable's light, this is 3 m.
    - As in the game, by night the three such lights nearest the player
      cast. By day only the nearest one casts. The camera's focus stands
      in for the player. The header's **Day and Night** toggle says whether it is
      day or night.
    - With Fast, each light casts the shadow of every creature, door,
      and dynamic placeable in its reach.
    - With High, each light casts the shadow of every creature in its
      reach, and of the six doors and dynamic placeables nearest it that
      have a shadow to cast. Thus a crowd of them by a lamp stays quick.
    - By night, a creature between two lamps casts two shadows. Where
      the two shadows lie over each other, the darker one shows.
    - Static placeables cast none. A lamp post casts none from its own
      light. Both are as in the game.
    - These shadows are the creatures' shadows, so they need **Creature
      shadows** too. In the same way, the game's Creature Shadow Detail
      Off removes them. If Creature shadows is unchecked, Light shadows
      is grayed out and no light casts, but its check is kept. If you
      check Creature shadows again, the light shadows come back as you
      left them.
  - **Quality**: **Fast** or **High**, as in Tools › Options › Area, and
    kept there.
    - Fast: a shadow map stands in for the game's shadows.
    - High: the game's own stencil shadow volumes. Their edges are sharp
      up close. They cost more in the largest areas (see
      [Options](10-options.md#area)).

  All three kinds are on at first.
  - Every shadow darkens the tiles and the static placeables. It does
    not darken dynamic placeables or creatures, as in the game.
  - Opacity 100 is as dark as the game makes shadows.
  - Like the game, Moonglow fades the shadows toward the top of the
    picture. From a camera that looks straight down, it does not fade
    them at all. Thus they look as dark as in the game from the same
    angle.
  - A light's shadow fades with the floor's distance from the light, as
    the game's does. It is dark near a lamp and fainter farther off. It
    is gone where the light's `shadowradius` ends. For a lamp post, this
    is 15 m, from 3 m above its light. The shadow is as dark in a bright
    area as in a dim one, whatever the light's color.
  - Grass stays bright in a shadow, as in the game.
  - With **Fade Geometry** on, the roofs that it leaves out still cast
    their shadows, as in the game.
  - If the switch is off, or **Lighting** is off, there are no shadows.
  - Areas that you open later open as you left them.
  - Changes to the shadow fields in Area Properties show immediately.
- **Fog**: the area's fog.
  - Moonglow draws it as the game's camera would see it from where the
    view looks. That camera stands where it stands when a player
    enters: 20 m from the player. A script can set it farther, up to the
    25 m given above. Thus a view from farther off is not lost in the
    fog.
  - If you zoom in nearer than 20 m, the fog starts nearer, as the game's
    fog does for a camera that is zoomed in.
  - The tile grid fades into the fog with the ground, but never fully.
    Its far lines stay faintly visible, so that you can count tiles.
  - Areas that you open later open with **Fog** as you left it.
- **Player's Light**: in a dim area, the light that the game's player
  carries. Moonglow gives it to the module's start location. Thus the
  area looks about the start as it looks to a player who arrives there.
  - In the wide row, it is not on the row. Click the arrow at the right
    side of **Lighting** to find it.
  - In the game, every player carries a vision light. In a dim area, it
    is much of the light there is. In a dark area, it is nearly all of
    it.
  - Moonglow gives the light that was read from the game's test
    character, an elf with low-light vision. It is a pale blue light
    (0.3, 0.3, 0.4). It lights every surface, whatever way the surface
    faces. Its reach is 22 m. It comes from 0.64 m ahead of the player
    and 2.65 m up, and it turns with the player.
  - The light of another race (a dwarf's darkvision, a human's light)
    has not been read, and it can be different.
  - It is on only while the area's ambient and diffuse colors add up to
    less than 128 of 255, as in the game. These are the colors of Area
    Properties: the sun's by day and the moon's at night, as the view
    shows them. Thus a night view can have the light where the day view
    does not.
  - For colored light, Moonglow takes the mean of the three channels.
    How the game treats colored light has not been read.
  - Moonglow draws it only in the area that holds the start location,
    whether or not **Show Start Location** shows its marker.
  - It follows the start location when you move or turn it, and when
    Adjust Location tries a location out.
  - It casts no shadows. In the game, the player's light casts the
    shadows of the creatures about the player.
  - With **Lighting** off, there is no player's light.
  - It is off by default. It applies in every area view, and it stays as
    you leave it.
- **Fade Geometry**: draws the tiles without the parts that fade in the
  game to show a character behind them: roofs, upper walls, and trees'
  crowns. The black caps and strips under and beside these parts stay,
  as in Aurora. Use it to see and place what is under them. It is
  Aurora's Environment › Fade Geometry. In the wide row, it is not on
  the row: click the arrow at the right side of **Lighting** to find it.
  The choices are:
  - **Never**;
  - **Object Mode Only**: while you work on objects. This is not while
    Select Tiles is on or a terrain brush is chosen;
  - **Always**.

  Moonglow keeps the choice for the areas that you open after.

  This list and the lists of **Snap to Grid** and **Snap to Angle** take the arrow keys
  after you click them or reach them with Tab, as every list of choices does. Up and
  Down choose. Meanwhile the camera stays where it is. Escape gives the
  keys back to the view. The lists of Resize Area, Find Instance, and
  Edit Areas Together do the same.
- **Animations**: creatures and other placed objects play their
  animations. Those with particles show them:
  - a campfire's flames, magic sparks, a portal. Placeables that are
    only an effect show nothing if this is off;
  - a creature's wings or tail that is an effect, as CEP's `@VFX` rows
    are, and a torch that the creature holds, as in the game;
  - the models that a chunk emitter throws, such as rubble.

  The tiles animate too:
  - A chimney smokes if its animation loop is on in Tile Properties.
  - A torch on a wall burns where its source light has a color (Tile
    Properties).

  Particles show as they do after they have run for a time, from the
  moment the area is shown. This applies to a forge's fire as much as to
  a campfire's.

  If you switch it off, the animations hold still, in every area view.
  The tiles' water and flames continue. The switch stays as you leave
  it.

  While Moonglow's window is behind the window of another program (it
  does not have the focus), the views hold still and draw nothing. They
  continue when you come back to Moonglow. Thus an area left open costs
  the GPU nothing in the background. The exception is when **Keep
  animating behind other windows** is checked in [Tools › Options ›
  Area](10-options.md).

  If the GPU takes longer over the area's picture than one frame at 144
  frames a second gives it, the animations move on less often, down to
  five times a second. Thus the rest of the window stays quick. What
  the animations show at a given moment is the same.

  If an area's tab is closed or is behind another tab, the area releases
  the GPU memory that its picture took, after a couple of seconds. If the tab
  is closed, the area also releases its models. Moonglow reads it again
  when you open it again, with the camera where it was.
- **Grass**: the grass that the area grows, as the game grows it on the
  walkmesh faces of the tiles. This is the tileset's grass and the
  area's own grass (Area Properties › Grass).
  - Moonglow draws it wherever the view shows grass ground, out to the
    far edge of the view.
  - Near the camera it is as dense as the game's. Farther off it is
    thinner. It thins a little at a time, not at a line. Dense grass
    (more than 10 tufts a square meter) thins from 45 m to about 56 m,
    and again farther off. The tilesets' own grass thins from 180 m to
    225 m.
  - The game draws grass within 30 m of its camera by default. This is
    its `Grass Render Distance` setting, which goes up to about 170 m.
  - From high above a field, a tuft is a pixel or two, and the grass
    shows little.
  - It sways in the area's wind (Area Properties › Wind Power), as the
    game's grass does. The tops of all its tufts move together, north
    and south. They move some 8 cm either way in a strong wind, and half
    that in a weak wind. In no wind, the grass stands still.
  - If you switch it off, it is off in every area view. The switch stays
    as you leave it.
- **Tile Border**: past the area's edge, what the game draws there. This
  is the game's Enable Tile Border option, which is on by default in the
  game. A module turns it off for an area with
  `SetAreaTileBorderDisabled`.
  - Moonglow draws the tileset's edge tiles (`<tileset>_edge.2da`),
    darkened. It draws them five deep beyond each edge tile, and five by
    five beyond each corner.
  - If the tileset has no edge table, there is nothing to draw past the
    edge, in Moonglow and in the game. The Status Bar then shows, for
    example, *tkc02 has no edge table (tkc02_edge.2da)*. This is a fault
    of the tileset, not of the view. To correct it, add the table to the
    tileset's hak.
  - Each edge tile continues the side of the area's edge tile: its two
    corners' terrains, and the road, stream, or wall that crosses it.
    Thus grass continues as grass and water as water, and a road runs
    out to the horizon. A city's houses or a dungeon's floor continue
    past the edge. An interior's walls have a black cap there, as in the
    game.
  - They are lit as the area is lit, with half its sun's (or moon's)
    light, as the game lights them.
  - Beyond them is the area's skybox, if it has one. The tile border
    shows the sky also when **Sky** is off. If the area has no skybox,
    beyond them is the area's fog color, as in the game. This is so
    whatever the fog's amount is, and whether or not **Fog** is on.
  - If it is off, Moonglow draws no tiles past the edge. The sky shows
    past the edge while **Sky** is on. If **Sky** is off too, the edge is
    black, as in Aurora.
  - You cannot select or paint the border tiles.
  - It is off by default, because Aurora shows the edge that way. It
    applies in every area view, and it stays as you leave it.
- **Sky**: draws the area's skybox around the view, as the game draws
  it. It is the skybox of Area Properties (`skyboxes.2da`), its day or
  night model as **Day** and **Night** show.
  - With the tile border off, the area ends at its edge and the sky
    shows beyond it, as the game shows it when its Enable Tile Border
    option is off. Below the horizon, the sky's fade and the area's fog
    color fill the space, as in the game. This is so whether or not
    **Fog** is on.
  - The tile border brings the sky too, so **Sky** changes nothing while
    **Tile Border** is on.
  - In an area with no skybox, it changes nothing. Its tooltip then
    says so.
  - It is on by default, as the game draws the sky, though Aurora does
    not. To see the area as Aurora shows it, with a black edge, turn off
    **Sky** and **Tile Border**. It applies in every area view, and it
    stays as you leave it.
- **Shaders**: draws with the game's own shaders, as the game draws.
  Moonglow compiles them on your machine from the game and from the
  module's haks.
  - A material's custom shaders: its MTR's `customshaderVS` and
    `customshaderFS`. Examples are grass and leaves that sway in the
    wind, water that flows, and roofs that show only to a low camera
    indoors.
  - For the rest, the game's own programs. Each mesh gets the program
    that the game chooses for it: a decal unlit, a reflecting mesh's
    program, or a normal-mapped mesh's program where its model or
    material has a render hint.
  - A hak's changes to these programs apply. A hak that replaces
    `inc_lighting` lights every surface its own way.
  - A custom shader gets what the game gives it:
    - the MTR's `parameter` lines, as its uniforms;
    - every texture coordinate set of the model (`tverts`, `tverts1`,
      `tverts2`, `tverts3`, its `vTcIn`…`vTcIn3`). A set that the model
      does not have is zeros;
    - tangents, only where the model has them or has a render hint (the
      model's or the MTR's). Without them, a normal map draws black, as
      in the game.
  - In the game, a script can set a uniform with
    `SetMaterialShaderUniformInt` and the like. Here, that uniform keeps
    the MTR's value.
  - What moves by itself moves while the view is open. The wind is the
    area's (Area Properties › Wind Power). The indoor and outdoor flags
    are the area's own.
  - If the switch is off, Moonglow draws with its own shader. It looks
    like the game's stock lighting and moves no mesh of a custom shader.
    Builders' tilesets use two custom shaders, `vertexalpha` and NWN
    Mapper's `mzlm`, and Moonglow draws these two its own way.
  - If a program does not compile, Moonglow draws it with its own shader
    and names it in the log, once. The game draws it magenta. Verify
    names its file and line.
  - If a material names only one custom program, Moonglow draws it with
    the game's lit shaders, as the game draws it.
  - The sky, the area's grass, additive meshes, and particles are drawn
    with the game's programs too. The grass is a little darker and
    yellower, lit at its corners as the game lights it.
  - Shiny water is drawn with the game's programs too. The game's water
    shader shows what lies under the water and mirrors what is around
    it, through a copy of the picture drawn so far, as in the game. With
    the switch off, it is Moonglow's own water.
  - Particles fade where they meet the ground or a wall, as the game's
    particles do. They do this with the switch off too.
  - The switch is on by default.
  - Moonglow compiles the programs while the view continues, the first
    time an area needs them. Each takes a fraction of a second. Moonglow
    keeps them in its cache folder for the next time. It removes a
    program that it has not read for a month; this soon happens to
    those of an older release. Until a program is ready, Moonglow draws
    what it draws with Moonglow's own shader. Thus an area can change
    its look a moment after it opens.
  - Moonglow remembers what the module's areas drew with (in the cache
    folder too). It makes these programs again when the module opens the
    next time. Thus an area that you open after that first moment draws
    with the game's shaders from the start.
  - It is one switch for every 3D view. The model viewer has it too. It
    stays as you leave it: if you switch it off, it stays off.
  - The pictures already made (the galleries', a hovered row's preview,
    a tile's variants) are made again with the shaders it switches to.

### Overlays

The **Overlays** popover holds what is drawn over the area.

- Its switch at the top (**Show Overlays**) hides all five at once. Each
  overlay keeps its check as you set it, and its row is grayed. When you
  switch it on, it shows them again as they were.
- The switch stays as you leave it, for the areas that you open after.
- While the switch is off, the Overlays button stays on the header, even
  if all its rows are hidden (with the header's right-click menu). Thus
  you can turn it on again.

The overlays are:

- **Grid**: the tile grid.
  - From above, the grid is faint.
  - As the view comes down to look along the ground from the area's
    edge, the grid turns Aurora's red. Use it to count tiles and to line
    up areas.
  - Under raised ground, Moonglow draws the grid at the area's foot as
    well.
  - Areas that you open later open with **Grid** as you left it. It is
    on at first.
- **Subdivide**: divides each tile of the grid into smaller squares.
  - The list shows the side of the squares: **10 m** (no subdivision),
    **5 m**, **2.5 m**, **2 m**, and **1 m**. The default is 10 m.
  - Subdivide is gray while **Grid** is off. It keeps its value.
  - When the header is wide, **Grid** is an icon on the header. Hold
    it, or right-click it, to choose the squares. The arrow at the right
    side of the Overlays switch also holds **Subdivide**.
  - When the grid is subdivided, the tile lines are stronger and the
    lines of the squares are fainter. Thus you can still count tiles.
  - The squares lie flat at the ground level of each tile, as the tile
    lines do. Moonglow does not draw them at the area's foot.
  - Where the squares are less than about 14 pixels apart on the screen,
    their lines fade. Below about 6 pixels, Moonglow does not draw them.
    Thus a far view does not become gray with lines.
  - As the grid turns red near the ground, the squares fade out. In fog,
    they fade as the tile lines do.
  - Areas that you open later open with **Subdivide** as you left it.
  - Aurora has no subdivisions.
- **Minimap**: the area's map, in the bottom right corner of the view,
  as the game's map draws it ([Minimaps](#minimaps)).
  - It shows where the camera looks, as a white dot with a wedge in the
    direction it faces.
  - It shows the selected objects as yellow dots.
  - Click or drag on it to look there. The camera's target goes to that
    place, and the camera keeps its turn and distance.
  - Areas that you open later open as you left it.
- **Alignment Guides**: lines that help you put placeables and doors in
  line. They show only while a placeable or a door moves. The guides are
  hints only. They do not move the object, and they do not snap it.
  - The object that moves can be one that you drag (a move, an arrow, or
    a raise with Alt + drag), a blueprint that you are about to place from the
    palette, or a placeable or door that you are about to paste. When you
    drag more than one object, the guides use the first object that you
    selected. Snap uses the same object. If that object is not a
    placeable or a door, no guides show. A turn (the ring, Q, or E) shows
    no guides.
  - Moonglow compares the box of the object that moves with the boxes of
    the placeables and doors that are near it (in 20 m) and in the view.
    The selected objects are not compared.
  - Moonglow measures the boxes along the facing of the object that
    moves, not along north and east. Thus two windows on a wall that is
    not on a world axis can line up. Two boxes line up only when they
    face the same direction, or a quarter turn from it, to within 1°.
  - When an edge or the middle of the box lines up with an edge or the
    middle of the other box, a blue line shows along that edge. The line
    goes through the two boxes. A dot shows at each end of the edge on
    the other object. The edge is in line when it is about 4 points from
    the other edge on the screen (from 5 mm to 10 cm).
  - While you raise or lower the object (Alt + drag, or the blue
    arrow), a dashed line goes from the
    base of the object to the base of each object that stands level with
    it (their bases are in 2 cm), with a dot on the other object.
  - Each direction shows two guides at most, from the nearest objects.
  - The guides are on when you first use Moonglow. The check stays as you
    leave it, for the areas that you open after.
- **Traps**: shows the doors and placeables that have a trap, as the game
  shows a trap that a player found.
  - A red box goes around each door and placeable with a trap (**Is
    trapped** on the **Trap** page of its Properties). The red is the color
    that the game uses for a trap that is not your own. A selected object
    shows the yellow box of the selection.
  - Put the pointer on a door or placeable with a trap. A red line above
    the coordinates at the foot of the view gives the trap: its name (from
    traps.2da), its detect DC, and its disarm DC. For example: "Trap: Holy
    Trap, Average · detect DC 20 · disarm DC 25". If the view is too
    narrow for this line, it shows a shorter line: "Trap: Holy Trap,
    Average · DC 20 / 25". The line also names the trap of a locked
    object, which a click does not select.
  - When you set or remove a trap, the box changes immediately.
  - Traps is off when you first use Moonglow. The check stays as you
    leave it, for the areas that you open after.
- **Sound Ranges**: two spheres of dots around each placed sound that is
  heard from where it stands, as Aurora draws them.
  - Inside the inner sphere (its minimum distance), the sound is at full
    volume.
  - Outside the outer sphere (its maximum distance), it is not heard at
    all.
  - Where the outer sphere meets the sound's height, it has a circle.
  - The ground and what stands in front of the spheres hide them, as
    they hide the tile grid.
  - A sphere far off has fewer dots.
  - The spheres of the selection are brighter.
  - A sound that is heard everywhere in the area has no spheres.
  - A sound that plays from a random place has a rectangle too, where it
    can play. The rectangle is its random ranges wide and deep, about
    where it stands, as Aurora draws it.
  - Areas that you open later open as you left it.

### Walkmesh

**Walkmesh** is a button of its own after the Overlays popover. It
shows where creatures can walk. The Overlays switch does not hide it.

- **Show Walkmesh** (the switch): a click hides the walkmeshes that are
  shown. If none is shown, a click shows the walkmeshes that you chose
  last (the ground's at first). Each time you leave at least one
  walkmesh on, that is your choice.
- Its popover (the button, or in the wide row the arrow at the right
  side of the switch) has the switch and two check boxes:
  - **Ground Walkmesh** shows the ground's walkmesh over the area
    (Aurora's Render AABB Nodes). Walkable faces are green, and the
    others are red.
  - **Object Walkmeshes** shows where placeables and doors keep
    creatures out: placeables by their `.pwk`, in orange, and doors by
    their `.dwk`, in blue. A door's walkmesh is for the state that the
    door is placed in, closed or open. They show whatever the material
    of their faces is. The game goes round a placeable's walkmesh of
    Dirt as it goes round one of Nonwalk.
- The walkmeshes of the selection are brighter.
- **Bake Walkmesh to Transform** turns on **Object Walkmeshes**, to show
  the walkmeshes before and after. It does not change the Overlays
  switch.
- Moonglow remembers which walkmeshes are on and your choice, for the
  areas that you open after.
- An object's walkmesh stands where the object stands, turned by its
  Bearing. It is not turned by its visual transform. The game does not
  scale, turn, tilt, or move a walkmesh with its model (see Adjust
  Location below).

### Audio

- **Play Placed Sounds**, **Play Ambient Sound**, **Play Ambient
  Music**: play the placed sound objects, the area's ambient sound, and
  its music. You hear them from where the camera looks. These are in the
  Audio popover, as the rows **Placed Sounds**, **Ambient Sound**, and
  **Ambient Music**.

### Area Properties, More and the warning

- **Area Properties**: the area's properties ([Area
  Properties](#area-properties)).
- **…** (More): **To Scratch**, and **Save N as Prefab…** when several
  objects are selected (see [Prefabs](#placing-objects)). More also
  holds what the row has no room for, in the row's order.
- A **warning** sign with a count shows at the end of the right group
  when something could not be read for the view. Its tip lists what it
  is: the area's own problems, and the models that were not found.
- **To Scratch**: copies the area as it is now (its `.are`, `.git`, and
  `.gic`) into the scratch folder. You choose the scratch folder the
  first time. Tools › Options › Folders changes it. With the area, it
  copies the module's own blueprints, scripts, and conversations that
  the area uses, as Export's **Include the resources they use** takes
  them. It compiles the scripts first where they changed.

## The tool shelf and the compass

The strip at the left of the view is its **tool shelf**.

- One tool is in hand at a time, and its button is lit. This is so
  however you took it: with its button, with its key, or with a brush
  chosen in the palette.
- When you take a tool, the others go down.
- If you click a tool's button again, that tool goes down too, and
  Select Objects is in hand again.
- You can reach the buttons with Tab. Their tips name their keys.
- If the view is too short for all of them, those that do not fit go
  into **More Tools** (three dots) at the foot of the shelf.

The tools are:

- **Select Objects**: select, move, and place objects. It is in hand
  when no other tool is. It has no key at first. You can give it one in
  **Tools › Options › Keyboard**.
- **Select Tiles** (F10, with the pointer anywhere over the area's
  editor: its view, its shelf, or its header): select tiles instead of
  objects (Aurora's Select Terrain). The Tiles palette has it too, at
  the top of its tools.
  - A double-click on the ground selects its tile, and Select Tiles
    comes on.
  - While tiles are selected, a click on an object selects the object,
    and Select Tiles goes off.
  - When you take Select Tiles, the terrain brush and Paint go down.
  - When you choose a brush, Select Tiles goes down. The exceptions are
    Next and Previous Tile Appearance and Rotate Tile with tiles
    selected. These step those tiles and leave Select Tiles on (see
    [Painting terrain](#painting-terrain)).
  - **Escape**, with the pointer over the view, does one thing at a
    time. During a box drag, it drops only the box: the selected tiles
    and Select Tiles stay. Next, it selects no tiles. Then, with no
    tiles selected, it turns Select Tiles off.
- **Paint** (B): paint the placeables chosen in the palette onto the
  ground (see [Painting placeables](#painting-placeables)).
- **Ruler** (M): measure the distance, the height, and the angle between
  two points (see [The Ruler](#the-ruler)).
- **Terrain** (no key at first; Aurora's Paint Terrain): paint terrain
  with the brushes of the tiles palette.
  - It is lit while one of these brushes is in hand. When you choose one
    in the palette, it becomes lit.
  - A click shows the Palette on its Tiles type, so that you can choose
    a brush.
  - While it is lit, a click puts the brush down.

In a read-only area (another builder's area):

- Select Tiles, Paint, and Terrain are grayed. The Ruler works, because
  it changes nothing.
- F10 does nothing, because there is no tile mode there.
- If you took Paint in another area, it shows neither its settings, its
  hints, nor the palette's Brush section there.

F10, B, and M work with the pointer anywhere over the area's editor:
its view, its shelf, or its header.

Right-click a tool or a camera button to open its menu, with **Hide**
and **Customize Header…** (see [The header's
menus](#the-headers-menus)). You can hide Select Tiles, Paint, and
Ruler from the shelf, and the four camera buttons from under the
compass. Their keys, Quick Open, and View › Go to Start Location still
work.

The **compass** at the top right of the view shows where north is. Its
red needle turns with the camera. Under it are:

- **Reorient Camera** (Ctrl+Alt+R): turns the camera to face north
  again, as when the area first opened. It is a command, and it is in
  Quick Open too (Ctrl+P, then `>`). It acts on the area shown last,
  wherever the pointer is.
- **Go to Start Location**: looks at the module's start location. If the
  start location is in another area, it opens that area at it. View ›
  Go to Start Location does the same.
- **Focus Selection** (F or `.`): centers the camera on the selected
  objects. It is grayed when nothing is selected.
- **View the Whole Area** (Numpad 5): looks straight down at the whole
  area, from wherever the camera was.

The [minimap](#overlays) stands at the bottom right of the view. It is
132 points at most. If the view is too short for it under the compass,
Moonglow leaves it out. If the view is too narrow for the minimap and
the coordinates' line at the bottom left side by side, Moonglow cuts the
line short before the minimap.

### The Ruler

The Ruler measures between two points in the area. It changes nothing in
the area, and it is not a step of Undo.

1. Take the Ruler: click **Ruler** on the tool shelf, or press **M**
   with the pointer over the area's editor.
2. Click the first point.
3. Move the pointer. A line goes from the first point to the pointer.
4. Click the second point.

You can also measure with one drag:

1. Push and hold the mouse button on the first point.
2. Move the pointer. A line goes from the first point to the pointer.
3. Release the button on the second point.

If the pointer moves only a small distance between the push and the
release, it is a click.

Each point is on the surface under the pointer. This is the top of a
placeable or a door (its model) when the pointer is on one. If not, it
is the ground. Snapping does not move the points.

Chips beside the middle of the line show the measure:

- **Distance**: the straight distance between the points, in meters.
- **Level**: the distance along the ground's plane (X and Y only).
- **Height**: the height of the second point above the first. A minus
  sign shows that the second point is lower.
- **Slope**: the angle of the line up or down from level, in degrees. A
  minus sign shows that the line goes down.
- **Bearing**: the compass direction from the first point to the second,
  in degrees clockwise from north, with the nearest compass point (for
  example, 45° (NE)). If the second point is straight above or below the
  first, there is no bearing.

The measure stays until one of these occurs:

- You click again. That click is the first point of a new measure.
- You press **Escape** with the pointer over the view. A second Escape
  puts the Ruler down.
- You take another tool, or press M again.
- You take something else to place: a paste, a prefab, the start
  location, a light, or an appearance. The Ruler goes down, and the
  next click places the item.

To copy the measure, press **Ctrl+C** with the pointer over the view,
or click **Copy Measure** on the header. The text has the two points and
the lines of the chips. **Clear** on the header forgets the measure, as
Escape does. The Status Bar shows the keys of each step.

While the Ruler is in hand, the header shows no snapping controls,
because the Ruler does not snap.

## Minimaps

**Export › Export Minimap…** (in an area's right-click menu in the
module tree) saves the area's map as a PNG, as the game's map draws it.

- Each tile's picture (the tileset's `ImageMap2D`) is turned as the tile
  is turned, with north up.
- Unsaved tiles are included.
- A tile without a picture is black, as in the game.
- `mg minimap` does the same from the command line.
- Each picture keeps its own size, unless `--size` sets one. Most of the
  game's pictures are 16 pixels.

**Export Minimap with Map Notes…** also marks the area's map notes, as
the game's map marks them.

- Each waypoint whose map note is enabled gets the game's own pin. The
  pin is the picture of the `ctl_map_pin` GUI model, or a hak's picture
  if a hak has one.
- The pin is centered on the waypoint. It is sized as on the game's map:
  12 pixels where a tile is 16.
- A waypoint whose note is disabled, or that has no note, is left out,
  as the game leaves it out.
- The note's text is not drawn, because the game's map draws none of it.
  `mg minimap --map-notes --json` lists the text of each note and where
  its pin is in the picture.
- Unsaved waypoints are included.
- The game places a pin at a whole pixel. It spreads the area over its
  map, less two pixels. Thus the game's pins can sit a pixel or two
  away from where Moonglow marks the waypoint itself.

If you choose several areas together in the module tree, they have
**Export › Export Minimaps…** and **Export Minimaps with Map Notes…**.

- These ask for a folder. They write each area's map into it as
  `NAME.png`, where NAME is the area's ResRef.
- Before they write over any files of those names in the folder, they
  ask once and name the files.
- The log says how many maps were written.
- `mg minimap MODULE AREA… --to FOLDER` (or `--all`) does the same from
  the command line.

The same map shows in the corner of the area view with the Overlays
popover's **Minimap**. It also shows in **Setup Area Transition**,
where you pick a door's or trigger's destination on it
([Blueprints](05-blueprints.md#placeables-and-doors)).

## The camera

The camera has Aurora's bindings, and a few of Moonglow's. To change the
keys, use Tools › Options › Keyboard.

| Do | To |
| --- | --- |
| Ctrl + drag | Move the camera over the area. The ground follows the pointer. A closed hand shows that the ground is held. A tileset brush paints nothing with this drag. |
| Right drag, or middle drag | Turn the camera. Meanwhile, W A S D move it. |
| Alt + middle drag, or Alt + drag with nothing selected | Move the camera. With a selection, Alt + drag raises or lowers the selection, wherever the drag begins, as in Aurora. With Paint on and placeables chosen, in Select Tiles, and with a tile brush in hand, Alt + drag always moves the camera, and it paints or selects nothing. Paint with no placeables chosen acts as Select Objects: Alt + drag raises the selection. |
| Middle drag, Alt + middle drag, with Tools › Options › Area › **Middle drag moves the view** | Move the camera, turn it. The two middle drags are swapped ([Options](10-options.md#view)). |
| Alt + middle click | Look at the ground that you clicked. The camera's focus goes there immediately, at the ground's height: on its walkmesh, or if there is none, on the tile's floor. The camera keeps its distance, turn, and tilt, as Alt + middle click does in Blender. A click on the sky or off the area does nothing. |
| Wheel, or a pinch on a touchpad | Zoom. Hold Shift to zoom slowly. Ctrl also zooms slowly, unless the pointer is on a selected object that takes a scale. When you paint tiles, Shift belongs to the brush. |
| Sideways scroll (a tilted wheel, a second wheel, two fingers sideways on a touchpad) | Move the camera left and right, as the screen shows them. |
| Arrow keys, W A S D, or numpad 4, 6, 8, 2 | Move the camera. After you click a picture in a palette's Gallery, the arrow keys choose pictures, and W A S D move the camera. |
| Numpad 7, 9 | Turn. |
| Numpad 1, 3 | Tilt. |
| Z, C | Move the camera up, down. |
| Ctrl + Shift + wheel, or Ctrl + Shift + middle drag | Move the camera up and down, in fine steps. |
| Numpad 5 | Look straight down at the whole area, and press again to go back to the ground. |
| F, . | Focus Selection: center the camera on the middle of what is drawn of the selected objects. This is their models' boxes (the yellow box that a selected object shows), not the point at their feet. For an encounter or a trigger, it is the outline. For a sound or anything without a model of its own, it is where it stands. It can also be the start location. The camera draws back far enough to see a tall object whole. `.` also works immediately after you click a row in the Outliner or the module tree, where letters go to the rows. |
| F10 | Select tiles or objects (Aurora's key). The pointer must be over the area's view, shelf, or header. |
| B | Paint on or off. |
| M | The Ruler on or off. With the Ruler: Escape clears the measure, and Ctrl+C copies it ([The Ruler](#the-ruler)). |
| Ctrl+Alt+R | Reorient Camera: face north again. This works wherever the pointer is, on the area shown last. |
| X, T, N, Shift+N, R, Shift+R | The tile tools: the Eraser, Refine Tile, Next Tile Appearance, Previous Tile Appearance, Rotate Tile, and Rotate Tile clockwise ([Painting terrain](#painting-terrain)). |
| Double-click an object in Find Instance's hits (Search Results), or Enter on it | Go to the object. |

The keys drive the area view that the pointer was in last. They also do
this while the pointer is over the palette or the module tree, but not
while you type in a field. The letters and digits among these keys do
not drive the view while a tree uses them to go to its lines. This is
the module tree under the pointer, and a conversation's tree while it
has the keys ([Conversations](06-conversations.md)).

## Selecting and arranging objects

| Do | To |
| --- | --- |
| Click | Select an object. This is the object whose model is under the pointer: a click through an arch reaches what is behind the arch. An object that stands inside the outline of a trigger or an encounter is clicked, dragged, and right-clicked as itself, whether the outline is selected or not. Where only outlines are under the pointer, repeated plain clicks cycle through the overlapping triggers and encounters. A right-click there keeps the one that is selected (for Add Spawn Point). |
| Shift + click | Add the object to the current selection. Shift + click on empty ground keeps the current selection. |
| Ctrl + click | Add the object to the selection, or take it out. |
| Drag on the ground | Select the objects in the box. **Shift + drag** adds the boxed objects to the current selection. |
| Drag the selection | Move the selection over the ground. To move placeables past the edge, see [Dragging outside the area](#dragging-outside-the-area). |
| Alt + right drag | Turn the selected objects. |
| Drag the ring around them | Turn them as the pointer goes round. |
| Shift + drag a tilt ring | Tilt their models about X (red) or Y (green). |
| Shift + drag the square handle | Scale their models. Away from the object makes them larger, and toward it makes them smaller. |
| Ctrl + wheel, the pointer on one of them | Scale their models, as in Aurora. Up makes them larger, and down makes them smaller. |
| Shift + drag an arrow | Move them along only one axis: east (red), north (green), or up (blue). |
| Q, E | Turn them left or right by the angle in the **Snap to Angle** list (15° at first), also when **Snap to Angle** is off. With Shift, turn them 90°. The turn shows immediately. It becomes one step of Undo when the keys rest, however many times you press them. Escape drops the turn before then. If you press them while you drag the selection, the turn goes with the drag: it becomes one step when you let go, and Escape drops both. |
| G | Drop them to the ground. To keep dragged objects on the floor as you move them, turn on **Stick to Ground** in the header (see [Stick to Ground](#stick-to-ground)). |
| Shift+G | Drop them onto the placeable below. |
| Page Up, Page Down | Move them up or down to the next flat surface: a placeable's top, a floor, the ground. This also applies to a blueprint that is about to be placed. For a door on a door hook with other hooks above or below it, choose the next hook up or down (see Doors, below). |
| Alt + drag | Raise or lower them. This does not apply to creatures, which stand on the ground. An object that is 0.25 m or less above the ground stands on the ground: when you drag, copy, or paste it, it goes on the ground under it. This does not apply to a height that you set by hand (Alt + drag, Page Up and Page Down, Drop onto Object, the Z of Adjust Location, or a placement onto an object). Moonglow keeps that height, and marks the object with a field of its own (`MG_Lifted`, which the game does not read). Drop to Ground removes the mark. |
| Space, held during a drag | Flip **Stick to Ground** for that drag: the selection goes on the floor under it, or keeps its height when the switch is on (see [Stick to Ground](#stick-to-ground)). |
| V, held during a drag | Flip the snapping for that drag. When **Snap to Grid** or **Snap to Angle** is off, the drag snaps to the value in its list. When it is on, the drag moves or turns freely. V also flips the snapping when you hold Shift for the handles. Ctrl during a drag moves the camera. |
| Delete | Delete them. With the pointer on a corner of a selected trigger or encounter, Delete removes that corner (see [Reshaping a trigger or an encounter](#reshaping-a-trigger-or-an-encounter)). |
| Drag a corner of a selected trigger or encounter | Move that corner over the ground. |
| Double-click an edge of a selected trigger or encounter | Add a corner there. |
| Escape | Select nothing. First, it drops a drag, a brush, or a paste. |
| Ctrl+C, Ctrl+X, Ctrl+V | Copy, cut, paste, in this area or in another. The copies follow the pointer, and each copy is outlined by the box of its model. Q and E turn them together before the click puts them down. |
| Double-click | Open the object's Properties in the Properties panel of the Right Dock, with the object selected ([Blueprints](05-blueprints.md#instances)). On overlapping triggers and encounters, with one of them already selected, it opens the Properties of that one, and Moonglow takes back the cycling of the first click. A double-click on a row in the module tree or the Outliner focuses the camera on the object instead. A triple-click there opens its Properties in a tab or window. |
| A row of the Outliner or module tree (the Left Dock) | A single-click selects the row's object without moving the camera. Ctrl and Shift act as in the view. A double-click goes to (focuses) the object. A third click opens its Properties, as the Properties item of its menu does. While the Outliner is shown, it follows the view's selection, and the module tree stays where you left it: see [The Outliner](02-main-window.md#the-outliner). |

Every move, turn, and deletion is one undoable step.

The corner of the view shows the pointer's position in the area, to the
centimeter. It also shows the tile there: the name of its model
(`ttr01_a01_01`), its column and row, and its height and turn when it
has them. If one tile is selected (Select Tiles), it names that tile
too.

**How the handles look**:

- Every handle is drawn as a fine line over a thin dark edge. Thus it
  is easy to see over grass, snow, or a bright floor, and over the
  object too. The handles are drawn over everything, whatever stands in
  front of them.
- A white dot marks the object's place. This is the point that the
  handles are about.
- The selected object's box is a thin amber line under the handles. It
  is drawn with the picture: over every model, but under what is drawn
  over the view (the handles, the trigger and encounter outlines, a
  light's sun, the door arrows).
- The handle under the pointer is lit, brighter and thicker. The other
  handles of that object fade to half. If several objects are selected,
  the handles of the other objects stay as they are.
- A small chip beside the pointer names what a drag on the handle does:
  **Turn**, **Move East or West**, **Move North or South**, **Raise or
  Lower**, **Tilt (Y Rotation)**, **Tilt (Z Rotation)**, **Scale**.
  - On an encounter's spawn point, the chip says **Turn Spawn Point**
    and **Move Spawn Point**.
  - On a corner of a selected trigger or encounter, the chip says **Move
    Corner**.
  - On the start location's marker, the chip says **Turn Start
    Location** and **Move Start Location**, and the marker's ring and
    arrow are lit and thicker.
- The pointer becomes an open hand over any handle. It becomes a closed
  hand while you hold the handle.
- A handle is lit, named, and given the hand only where a press would
  take it. A press does not take it:
  - with Ctrl held, because Ctrl belongs to the camera;
  - with Alt held, because Alt raises or turns the selection by the
    drag;
  - with Shift held over a spawn point, because Shift takes the other
    handles;
  - while you place a blueprint, an appearance, a light, the start
    location, or a paste;
  - while you draw an outline anew;
  - while Select Tiles, Paint's brush, or a terrain brush is in hand. A tile brush or a group brush does not block the handles. With one in hand, a press on a handle still takes the handle.

While you drag a handle, a chip beside it says the value that it sets.
The chip has a strip in the handle's color at its left.

- By the triangle of the turning ring, the chip shows the facing in
  degrees (`182°`).
- By the grip of a tilt ring, it shows the angle: `Y Rotation 12°` for
  the red ring, and `Z Rotation 12°` for the green ring. These are the
  game's own field names, Adjust Location's **Y rotation** and **Z
  rotation**, although the red ring turns the model about its X axis.
  The angle stays within half a turn either way, as the field holds it.
  Thus from 170, a turn of 30 reads `-160°`.
- By the tip of an arrow, it shows the coordinate (`X 28.00 m`).
- Beside the pointer, it shows the size (`Scale 1.25`).

What the drag has done shows too:

- A turn fills a faint wedge from where the object faced to where it
  faces now, with a hollow triangle where the turn began. When the turn
  snaps (**Snap to Angle** on, or **Snap to Angle** off and V held), small ticks show on
  the ring of each object, at the facings that a snapped turn brings it
  to. The first selected object snaps to the
  angle, and the others turn by the same amount.
- A tilt fills the same wedge in its ring. The other ring is hidden
  while you lead the tilt. A hollow dot shows where you took the ring.
- An arrow shows a faint line along its axis, across the view, and a
  hollow dot where the object stood.
- The scale handle shows a hollow square where it began.

The Status Bar says the snap where the drag snaps:

- the Turn snap, for a turn, a tilt, and the start location's turn;
- the grid, for a move and for a scale. A scale goes in steps of 0.05.

It also tells you what V does during the drag: "Snap", or "Move
freely", "Turn freely", or "Scale freely". While you hold V, it says
"Snapping" or "Free".

The chips follow the light or dark theme. The handles look the same in
both themes, over the same picture.

**The turning ring**: an amber ring lies around the selected object. A
small triangle on it points the way the object faces.

- Take the ring anywhere along it (near it is enough) and lead it
  round. The object turns with the pointer, and its facing shows in
  degrees.
- If several objects are selected, each has its ring. With Shift, each
  also has its tilt rings and arrows. Any of these leads all of the
  objects: each object turns about itself by the same angle.
- If **Together** is on (beside Turn on the header), the objects turn
  about their middle as one instead. They keep their places among
  themselves, like a prefab turned whole. Q and E turn them this way
  too.
- A trigger or an encounter turns by its outline. Alone, it turns about
  the middle of the outline, and an encounter's spawn points go round
  with it. With the others, it turns with them when they turn together.
- When **Snap to Angle** on the header is on, it snaps the ring.
- **Tools › Options › Area** switches the ring off.
- The ring, and the tilt rings, arrows, and scale handle below, keep
  their size on the screen however near or far the camera is. Their
  size is about a tenth of the view's height, or of its width where the
  width is smaller. Thus, when you look closely at something small, such
  as a piece of fruit on a table, they are as small as it is and stay in
  the view.

**The tilt rings**: hold **Shift**, and two upright rings, red and
green, take the place of the turning ring.

- The half of each ring that is behind the object (seen from the
  camera) is fainter. Thus you can see which way the object leans.
- Lead the red ring round to tip the model about its X axis. Lead the
  green ring round to lean the model about its Y axis.
- The angle shows in degrees. When **Snap to Angle** is on, it snaps the angle.
- This is the rotation of EE's visual transform, which **Adjust
  Location…** has as numbers. The red ring sets its **Y rotation**, and
  the green ring sets its **Z rotation**. This is how the game reads
  them (see Adjust Location below).
- The model tilts, not the object. What the object blocks (its walkmesh)
  stays as it was.
- Creatures, items, doors, and placeables that are not **Static** have
  the rings. The game draws a static placeable without its visual
  transform.
  - A static placeable's right-click menu has **Make Dynamic**, which
    clears Static.
  - A dynamic placeable's menu has **Make Static**. It also removes the
    visual transform, as Aurora does.
  - The game draws static placeables, and finds paths around them, at
    less cost. Thus keep scenery that does not need to tilt static.
- A ring seen edge-on is led along its line. From straight above, both
  rings are lines over the object.

**The scale handle**: with **Shift** held, a white square stands on a
stalk, up and to the right of the selected object.

- Pull the square away from the object to make the model larger. Push
  it toward the object to make the model smaller. At twice the distance
  from the object's feet, the model is twice the size.
- The square follows the pointer as you drag. The handles of the other
  selected objects move out or in along their stalks by the same
  amount.
- The size shows beside the square. With **Snap to Grid** on, the size goes in
  steps of 0.05.
- The model grows from its feet, so it stays on the ground. It grows the
  same in every direction, as the game draws it. The game scales a
  model by one number (`ScaleX`), the same in every direction, whatever
  its file's `ScaleY` and `ScaleZ` say. The handle writes the three
  numbers alike, as Adjust Location's Scale does. A placed creature's
  Properties have the scale too, on their Appearance page, where each of
  the three numbers can be set alone ([An object's
  scale](05-blueprints.md#an-objects-scale)).
- As with the tilt, the model changes, and what the object blocks does
  not. This applies to the objects that a tilt works on.
- If several objects are selected, each scales about its own feet.
- Escape drops the drag.

**Ctrl + wheel** scales the selected objects too, as Aurora's does.

- With the pointer on one of them, turn the wheel up to make their
  models larger, and down to make them smaller. Each notch is about a
  twentieth.
- With the pointer anywhere else, Ctrl + wheel zooms the view slowly.
  Thus, if you turn the wheel while Ctrl still moves the view (Ctrl +
  drag), the size of the selection does not change.
- With nothing selected, it does nothing, as in Aurora.
- The size shows beside the pointer and in the Status Bar.
- It becomes one step to undo when you release Ctrl or when the wheel
  rests. Escape, or Undo, before then drops it.
- It works on what a scale works on: creatures, items, doors, and
  placeables that are not static.
- A static placeable takes no scale, because the game ignores one. Clear
  **Static** in its properties first. The Status Bar says so, and the
  wheel zooms the view slowly, as it does when nothing that takes a
  scale is selected.

**The arrows**: with **Shift** held, three arrows stand out from the
selected object: red to the east, green to the north, and blue upward.
Each has a solid head.

- Take the head of an arrow and lead it along. The object moves along
  only that axis, however the pointer strays. Its place on the axis
  shows in meters.
- East and north keep the object's height as it is. A raised placeable
  stays where it was raised, whatever the ground below. The corners of a
  trigger go onto the ground under their new places.
- When **Snap to Grid** is on, it snaps the move along the axis.
- Up raises or lowers the object, as Alt + drag does.
- A click or a drag on a handle (an arrow, a ring, the scale handle)
  belongs to the handle, even where another object lies behind it or
  stands on it. There is one exception: the ring of a selected trigger
  or encounter gives way to an object that stands on it (not to another
  outline). That object is clicked and dragged as itself.
- A click on a handle leaves the selection as it is.
- The arrows move the object itself, so they work for static placeables too.
- Creatures stand on the ground and have no blue arrow.
- An arrow that points at the camera (the blue one, from straight above)
  is led up and down the screen.

**Lights**: to add a light, do one of these:

- Right-click the ground and choose **Add Light Here**, then a color.
- Choose a color in the palette's **Lights**, and click where the light
  goes. Shift + click places more. A right-click or Escape over the view
  stops.

Moonglow puts one of the game's invisible light placeables there, a
little above the ground. These are "Light, White" and the six others of
placeables.2da.

- In the game, it lights what is around it. It needs no custom content.
- It shows as a small sun in its color. You select, move, and raise it
  as any placeable.
- **Light Color** on its right-click menu gives it another of the
  colors.
- When it is selected, a ring in its color shows how far it reaches.
  This is where the game's light ends, 20 m out. The light fades all
  the way there.
- These are the game's fixed lights: seven colors, one reach.
- A hak that adds rows of the same kind (a `LightColor` on the model
  `dag_invisible`) adds to the list.

### Lights of any color and reach

**Tools › Options › Area › Lights of any color and reach, written into a
hak** is off by default. The reason is that nobody must write into the
haks of a persistent world without meaning to. A project's
`moonglow.toml` can set it for the team: `[lights] generated`.

When the option is on, **Add Light Here** and the palette's **Lights**
have **Custom Light…** too. It opens a **Custom Light** section in the
Right Dock. This is not a window. If the dock was hidden or folded, it
shows the dock, with the section in front. The section takes these
settings for the light:

- **Color**.
- **Radius**. The light ends at twice the radius.
- **Multiplier**, which makes the reach longer. The game makes a model
  light's reach longer by it, not its brightness.
- **Priority**, 1 to 5. Where more lights shine at one place than the
  game draws, the game keeps those of priority 1.
- **Flicker**.
- Whether creatures' shadows are cast from it.
- Whether it lights creatures and placeables as well as the ground.

**Flicker** is **None** (a steady light, as the game's own lights are)
or one of four:

- **Candle**: slight and quick.
- **Torch**: deeper.
- **Fire**: deep and quick, as flames leap.
- **Pulse**: a slow, even swelling and fading.

A flickering light's model keys its light's color in its `default`
animation. This is a short cycle that the game plays again and again.

- The game plays a placeable's `default` animation only where the
  placeable is dynamic. It holds a static placeable's animation still.
  Thus Moonglow places a flickering light as a dynamic placeable: its
  placed instance's **Static** is unticked, and its placeables.2da row's
  `Static` is 0. The section says so under the settings.
- Moonglow places it as **Plot** too. A static placeable cannot be
  destroyed, but a dynamic one can (a fireball takes placeables), and a
  light must not be destroyed.
- A dynamic placeable costs the game more than a static one. The game
  merges static placeables into the area's tiles when it loads the area
  ([Static placeables, many at
  once](#static-placeables-many-at-once)). Thus use flicker only for the
  lights that need it.
- If you tick **Static** on a flickering light, its flicker stops, in
  the area view as in the game.
- **Make Placeables Static** leaves flickering lights dynamic, and says
  so.
- A blueprint made of a flickering light's row must have **Static**
  unticked too.
- A steady light writes exactly what it wrote before lights could
  flicker.

Two actions are at the top of the section: the main action and
**Cancel**.

- The main action is **Write and Place**. Where a light of the same
  settings is in the hak already, it is **Place**, and Moonglow uses
  that row again.
- On **Change Light…**, the main action is **Write and Change** or
  **Change**.
- Beside the actions, the section says where the light goes: at the
  point clicked, placed with a click, or how many lights it changes.
- If the main action is grayed out, the reason shows immediately under
  the two actions (for example, that you must choose the hak).
- While the section holds the keys (it is outlined in the accent
  color), **Enter** does the main action. This also applies in the name
  field of a new hak. **Escape** is Cancel.
- **Escape** in the name of a new hak gives up only that field. A second
  Escape cancels.
- A click anywhere else, Properties included, takes the keys from the
  section.
- The section closes with the tab of its area, when generated lights are
  turned off, and when another module is opened.

**Written Into** chooses the hak:

- It can be one of the module's own haks (not the game's).
- It can be a new hak, with the name that you type. Moonglow makes it
  in the `hak` folder of your user folder and puts it at the top of the
  module's hak list.
- At first, nothing is chosen. The exception is the project's `[lights]
  hak`, where that hak is one of the module's.
- Nothing is written until a hak is chosen.

Before Moonglow writes anything, the section says what it will write:

- the model (`mgl_` and twelve letters and digits, named by the
  settings);
- placeables.2da, with its row;
- into which hak;
- from which copy of the table;
- that the module's players must have that hak. A persistent world
  sends it to them, by NWSync or by hand.

**Write and Place** writes them. If the hak is there already, Moonglow
first keeps a copy beside it as `.bak`. Then Moonglow has the game data
read them again, and puts the light where the menu was opened. From the
palette, it puts the light where you click next.

The placeables.2da that Moonglow writes is the copy that the game reads
now: another hak's copy, or the game's. It is never a copy in the module
file itself, because the game does not read that. Moonglow adds the
light's row at the end of the table, or at the project's `[lights]
first_row` (a range that the team keeps for lights).

- Thus the hak must be the hak whose copy the game reads, or above it.
  Moonglow refuses a hak below another hak that has placeables.2da, and
  the section says which hak to choose.
- A light with the same settings as a light written before is the same
  model and row. Nothing is written again.
- Moonglow also refuses a hak that is open in the hak editor. Close it
  there first.
- Moonglow also refuses a light whose row would be past 65535, the last
  row that the game can carry. This happens with a table that long, or
  with a `first_row` past it. The game would draw the model of another
  row.

A light made this way shows as the game's lights do: a small sun in its
color, a ring where its light ends when it is selected, and the view lit
by it.

- Lights made this way are listed in the palette's Lights, under the
  game's lights, and on Add Light Here.
- **Change Light…** on a selected light gives it other settings. This
  is another row (and model), written as Custom Light writes them.
  Moonglow makes the light dynamic if it now flickers, and static again
  if it no longer flickers.
- Undo gives the light its row back. What was written stays in the hak.
- The area view plays a dynamic light's flicker while **Animations** is
  on.

**An encounter's spawn points**: each spawn point is drawn as a 3D
wireframe prism, oriented the way that what spawns there faces. Its
facing arrow is on the ground.

- With the encounter selected, the tip of each spawn point's arrow is a
  handle. Lead it round the point to turn the point. When **Snap to Angle** is
  on, it snaps the turn.
- The square at the foot of the prism is another handle. Lead it over
  the ground to move the point. The encounter stays where it is.
- A right-click where only overlapping encounters or triggers are under
  the pointer keeps the one that is already selected. Thus **Add Spawn
  Point** adds to the selected encounter.

**An encounter's outline color**: encounters are outlined in orange,
and so are their spawn points.

- To tell overlapping encounters apart, give one a color of its own:
  **Outline color** on a placed encounter's Properties › Basic. Use a
  swatch, or any color from the picker.
- Each pick is stored immediately, as one Undo step. A drag on the
  picker is stored when you let go. If you close the picker, also with
  Escape, the color is kept.
- When an encounter with its own color is selected, it keeps its color,
  drawn wider over a dark edge. An encounter without its own color
  turns the selection's color, as before.
- **Default** removes the color.
- Moonglow keeps the color in a field of its own on the placed encounter
  (`MG_OutlineColor`). The game ignores this field.
- Aurora drops the field when it saves, and the outline is orange again.
- Unlike a lock, a nasher project's files keep it. Thus a team shares
  the colors.
- Copy and paste, Update Instances, and Replace Selected keep it.
- Add to Palette and Export as Blueprint… leave it out of the new
  blueprint.

What you drag stays in hand while another button turns the camera, until
you let go of the button that holds it. For example, hold the middle
button too and swing the view, or move the view with **Middle drag
moves the view**. **Escape** drops the drag, and nothing moves.

**Snapping** (the header's **Snap to Grid** and **Snap to Angle**):
- Click the magnet (**Snap to Grid**) or the turning arrow (**Snap to Angle**) to set
  its snapping on or off. Both are off at first. The list beside each
  button keeps its value when the snapping is off.
- **Snap to Grid** moves objects to a grid when you drag, place, or paste them.
  Its list has 0.25, 0.5, 1, 2, 2.5, and 5 m. The default is 1 m.
- The Snap grid starts at the area's corner, as the drawn grid does.
  A Snap value reaches every line of the drawn squares when it divides
  the side of the squares into equal steps. The tooltip of the list
  tells you these values for the current **Subdivide**:

  | Subdivide | Snap values that reach every line |
  | --- | --- |
  | 10 m | all |
  | 5 m | 0.25, 0.5, 1, 2.5, and 5 m |
  | 2.5 m | 0.25, 0.5, and 2.5 m |
  | 2 m | 0.25, 0.5, 1, and 2 m |
  | 1 m | 0.25, 0.5, and 1 m |

  A larger Snap value that is a multiple of the side (for example, 5 m
  on 2.5 m squares) puts objects on lines too, but it skips lines.
- **Snap to Angle** turns them in steps. Its list has 5°, 15°, 45°, and 90°, and
  **Other**, where you type a different number of degrees. The default
  is 15°. **Q** and **E** turn by this angle, also when **Snap to Angle** is off.
- To flip the snapping for one drag, hold V during the drag.
  When the snapping is off, the drag snaps to the values in the lists.
  When the snapping is on, the drag moves and turns freely. This applies
  to a move, a turn with the ring, a tilt, a scale, a move along an
  arrow, a blueprint that you drag onto the area, an encounter's spawn
  point, and the start location. V also works when you hold Shift for
  the handles. Release V to go back. Ctrl, before or during the drag,
  moves the camera.

If several objects are selected, the first selected object snaps. The
others keep their places and turns around it.

**Right-click** the selection for its menu.

- A right-click on an object that is not selected selects it first.
- Where only the outlines of triggers or encounters are under the
  pointer, one that is already selected stays selected.
- The items are in groups, with separators between them. From the top:
  - the items that open or look (**Preview**, **Open in Moonglow Viewer**,
    **Conversation**, **Inventory**, **Find in Palette**, **Go to
    Destination**, **Go to What Leads Here**, and **Focus Selection**);
  - **Adjust Location…**, **Position**, **Arrange**, **Lock**, and
    **Unlock All**;
  - the commands of the kind of object;
  - **Cut**, **Copy**, and **Paste**;
  - the items that make something or act where you clicked
    (**Add Light Here**, **Add Spawn Point**, **Create Waypoint**,
    **Set Start Location Here**, and **Test**);
  - **Reuse**;
  - the commands of the plugins, and **The Area**;
  - **Delete** (the Delete key);
  - **Variables…** and **Properties**, last, as in Aurora.
- The menu leaves out an item that cannot apply to the selection. For
  example, **Arrange** shows only with two or more objects selected.
- With several objects selected, the menu has no **Preview**, **Find in
  Palette**, or **Variables…**. It has **Properties** when all the
  objects are of one kind.

Some of the items are these:

- **Find in Palette**: for one object at a time. Moonglow leaves it out
  when several objects are selected. It is also in a read-only area.
  - It shows the Palette (unfolded, in front of the Preview), on the
    object's type, with the blueprint that the object was made from (its
    `TemplateResRef`) selected.
  - The blueprint is selected in the Custom palette if the module's
    custom palette has it. If not, it is selected in the Standard
    palette.
  - Its categories open down to it, and its row is brought to the middle
    of the list.
  - A search that would hide it is cleared. A search that finds it is
    kept.
  - The blueprint is then in hand, as a click on its row puts it. A click in the view places another object of that blueprint. Escape or a right-click releases
    it.
  - Sometimes neither palette has that blueprint (it was taken out of
    the module, or it is from a hak that the module no longer lists), or
    the object names none. Then the Log says so, and the palette stays
    as it was.
  - The menus of a placed object in the Outliner and in the module tree
    have it too.
  - Aurora has no such command.
- **Go to Destination**: on one placed door or trigger that has a
  destination tag (`LinkedTo`). It goes to the object that the
  transition leads to. Moonglow finds that object as the game finds it:
  - If **Destination is a** is **Door** (`LinkedToFlags` 1), it is the
    door with that tag.
  - If not, it is the waypoint with that tag. Setup Area Transition
    gives a trigger the waypoint `WP_` and the trigger's tag, so a
    transition to a trigger goes to that waypoint.
  - Tags are compared as the game compares them: letter for letter, and
    `WP_GATE` is not `wp_gate`.
  - The object itself is never its own destination. Thus, two doors with
    the same tag that both name that tag lead to each other, as Setup
    Area Transition sets them up.
  - The area of the object opens in its view, or comes to the front if
    its view is open. The object is selected, and the camera frames it,
    as Find Instance does. If the object is in the same area, the view
    selects and frames it there.
  - If more than one object has the tag, the item opens a list. A note
    above the list says how many objects have the tag. Each line gives
    the object's kind and area, and where it stands if two are in the
    same area. The first line is the object that the game takes,
    marked **(the game's)**. The game takes the object that it loads
    last: the one placed later, or the one in the area that comes later
    in the module's list of areas (see [Duplicate tags](#duplicate-tags)).
    An area that the list does not name is not loaded by the game, so its
    object is never the game's.
  - If no object has the tag, the item is gray. Its tooltip says what is
    missing, for example "No waypoint has the tag WP_GATE".
- **Go to What Leads Here**: on one placed door, trigger, or waypoint.
  It goes to the door or trigger whose transition leads to this object,
  by the same rule.
  - For a trigger, it finds what leads to the trigger's waypoint
    (`WP_` and the trigger's tag).
  - If two objects have the same tag, only the one that the game takes
    is led to. For the other one, nothing leads here.
  - If more than one door or trigger leads here, the item opens a list,
    with a note that counts them.
  - If nothing leads here, the item is gray.
- Both items only look, so a read-only area has them too. The menus of
  a placed object in the Outliner and in the module tree have them, after
  Find in Palette. The Area Transition page of a placed door or trigger
  has a **Go To** button beside its destination tag
  ([Blueprints](05-blueprints.md#placeables-and-doors)). Aurora has no
  such commands. (The owner's request.)
- **Adjust Location…**: an exact position and bearing. For creatures,
  doors, items, and placeables that are not Static, it also has the
  visual transform that EE added (the model's scale, rotation, and
  offset).
  - While it is open, Adjust Location stays live:
    - If you select another object (or nothing), Adjust Location saves
      what you changed and did not apply yet. Each save is one step to
      undo. The window continues with the new selection, or it says to
      select an object.
    - A click anywhere outside the window saves it too. The window stays
      open.
    - In an area that another builder holds, in a project that keeps
      those areas read-only, nothing is saved. The window keeps what you
      changed, on the same object, and says why. OK and Apply are off.
    - If you drag the object in the view while the window is clean, the
      window updates its numbers live.
    - The area view previews what you change before you apply it.
  - The fields are in a grid of four columns (X, Y; Z, Bearing (°)).
    The visual transform has its own grid under **Visual Transforms**:
    Scale, Animation speed; X rotation, X translation; Y rotation, Y
    translation; Z rotation, Z translation.
  - The footer has these buttons:
    - **OK** is the main button, and Enter presses it. It sets what you
      changed and closes the window.
    - **Apply** sets what you changed and keeps the window open.
    - OK and Apply each make one step to undo.
    - **Cancel**. **Cancel** and **Escape** take back what you changed
      since the last save. They do not take back what was saved when the
      selection changed or when you clicked away. Undo takes that back.
  - The rotations are named as Aurora names them and as the game reads
    them. This is not by the axis that each turns about:
    - **X rotation** turns the model about its upright axis, as Bearing
      does.
    - **Y rotation** tips it forward or back about its own X axis (east
      at Bearing 0).
    - **Z rotation** leans it to one side about its own Y axis.
    - The game makes them in that order, with X outermost.
  - **Scale** scales the model the same in every direction. The game
    draws `ScaleX` on all three axes. It ignores `ScaleY` and `ScaleZ`.
    This field writes the three numbers the same, as Aurora does. To set
    each number alone, use the Scale row of Properties ([An object's
    scale](05-blueprints.md#an-objects-scale)). A file whose `ScaleY` or `ScaleZ` is different
    (set by hand or by another tool) keeps them until Scale is changed,
    and the window says so.
  - The offsets move the model along the object's own axes. The axes are
    turned by the object's Bearing, but not by the rotations.
  - If several objects are selected, Moonglow sets on each only the
    fields of the visual transform that you changed. A new Scale leaves
    each object's own rotations and offsets as they were. A new X
    rotation leaves each object's Scale as it was.
  - The area view draws all of this as the game client does.
  - The game client turns a door, a placeable, or an item only to a
    tenth of a degree, and it often turns it a tenth less than its
    Bearing. For example, it draws a Bearing of 90° at 89.9°. The area
    view draws the same turn. Thus two wide panels placed end to end
    at a Bearing of 90° show a small step and a thin crack at the
    seam, in the area view and in the game. The rotations of the
    visual transform are not cut. To turn a model exactly, give it a
    Bearing of 0 and turn it with **X rotation**. But the walkmesh does
    not turn with X rotation: it stays at the Bearing.
  - None of it changes what the object blocks. The game keeps a
    placeable's or a door's walkmesh where the object's position and
    Bearing put it, at its own size, whatever the visual transform is.
    This applies to a static placeable's transform and to one that a
    script sets alike. **Object Walkmeshes** draws the walkmesh there.
  - A placeable scaled up blocks no more than it did. For one that
    blocks more, its model needs a larger walkmesh. **Position › Bake
    Walkmesh to Transform…** makes it (below).
  - A static placeable is offered no visual transform, as in Aurora. The
    game draws a static placeable without its visual transform, whatever
    its file has. The server keeps it, but players do not see it. The
    window says so. To transform the placeable, uncheck **Static** in
    its Properties.
  - Checking Static (in Properties, or with Make Static) removes the
    transform, as Aurora does. Thus a static placeable with a transform
    in its file was made elsewhere. The window says so, and Verify warns
    of it (`static-transform`), with a **Take the transform off** button.
  - **Animation speed**, beside Scale, is how fast the model's
    animations play: 1 as made, 2 twice as fast. This is the script's
    `OBJECT_VISUAL_TRANSFORM_ANIMATION_SPEED`.
  - A script can give an object more than this. The window shows these
    under the fields and keeps them as they are:
    - A creature's head, tail, wings, or cloak transformed alone
      (`SetObjectVisualTransform`'s scopes, kept in a saved game or in a
      module made from one). The area view draws the transform on that
      part, about the node that the part hangs from, with the rest of the
      creature as it is, as the game draws them.
    - An item's transforms (a weapon of three parts that lies in the
      area: the whole item, its middle, its top). The area view draws
      them on those parts.
    - A lerp in progress (a value on its way from one value to another
      over some seconds). The area view draws it at its end. If you set
      that value here, the lerp ends. If you leave the value as it is,
      the lerp is kept.
- **Focus Selection** (F or `.`): centers and zooms the camera onto the
  selected objects or the start location. It centers on the middle of
  their models' boxes (a tree's crown and trunk, not its foot), on the
  outline of a trigger or an encounter, or on where an object without a
  model stands. A double-click on an object's row in the module tree or
  the Outliner frames it the same way.
- **Position**: the quick ways to set where the selection stands and
  how it faces.
  - **Position › Drop to Ground** (G): puts raised objects back on the
    ground under them. A trigger or an encounter comes down (or up) as a
    whole, until its lowest corner is on the ground.
  - **Position › Drop onto Object** (Shift+G): sets each selected object
    on the placeable or door below its center (a skull on an altar, a
    book on a table).
    - It uses the model of the object below, up to 2 m above it.
    - If nothing is there, it sets the object on the ground.
    - It does not apply to creatures, which the game stands on the
      ground.
    - **Onto Objects** on the header places objects this way from the
      start. With **Stick to Ground** on too, a drag also sets them this
      way.
  - **Position › Up to the Next Surface** (Page Up) and **Down to the
    Next Surface** (Page Down): move the selection up or down to the
    next flat surface straight above or below the first selected object.
    - A surface is the top of a placeable or door (by its model: a market
      stall's counter, the shelf behind it, its awning), a bridge, an
      upper floor, or the ground.
    - For example, drag a fruit to a food stand and press Page Up. The
      fruit sits on the counter. Press it again, and the fruit sits on
      the shelf.
    - Only faces that face up and slope less than about 45° count. A
      counter's underside, a sloped roof, or a cliff does not count. The
      selected objects themselves do not count.
    - The other selected objects move with the first, by the same amount.
    - Creatures, triggers, and encounters stay, as the game stands
      creatures on the ground. If one of them is selected first, the log
      says so.
    - If nothing is higher or lower there, the log says that too.
    - They also move a blueprint that is about to be placed, before it
      is laid. This is a blueprint chosen in the palette, or dragged from
      the palette or from the Placeable Gallery. Its ghost goes up or
      down a surface from where the pointer puts it. It keeps to that as
      the pointer moves (two up stays two up). It is placed where it
      shows.
    - A blueprint that you choose anew starts where the pointer puts it.
  - **Position › Random Facing**: turns each selected object to face a
    direction of its own, at random. If **Snap to Angle** is on, each facing is
    a step of the angle in its list. Use it for trees and rocks placed in numbers.
  - **Position › Bake Walkmesh to Transform…** (placeables): makes a
    placeable block as it is drawn. The game never moves a walkmesh by a
    visual transform. Thus a large stone scaled down to sit on a desk
    still blocks the floor around the desk.
    - A bake gives the object a copy of its model under a new name
      (`mgbk_0001`). It has the same model, animations, and textures.
      Only its own name is changed, and it is compiled again.
    - Its walkmesh (`.pwk`) is the original's walkmesh, moved as the
      game draws the model: scaled, turned, tilted, and moved by the
      visual transform.
    - The bake also makes a `placeables.2da` row that copies the
      object's row with that model.
    - The object's **Appearance** becomes that row. Its visual transform
      stays, so it looks as before.
    - The models go into the project's hak, which the module lists. The
      first bake adds the hak to the module.
    - The rows go into the project's rows file. The project's own build
      adds them to the `placeables.2da` that it writes.
    - The project file's `[bake]` says which hak, which rows, and which
      file (see [The project
      file](03-modules.md#the-project-file-moonglowtoml)).
    - Without `[bake]`, on a static placeable, or on a placeable with no
      visual transform, the item is grayed out, and its tip says why.
    - It opens a **Bake Walkmesh to Transform** section in the Right
      Dock (not a window). Before anything is written, the section says
      what it will make: the name, the row, the hak, the rows file, or
      an earlier bake that it takes again.
    - It turns on **Object Walkmeshes**. These draw the selection's
      walkmesh as it is (orange) and as baked (green).
    - **Bake** makes it. This is one step to undo, and the undo also
      takes back the hak and the rows file.
    - Two placeables with one model and one transform (within a
      millimeter and a tenth of a degree) share one bake. Thus if you
      bake five stones the same way, Moonglow makes one model.
    - If several placeables are selected, Moonglow bakes them together.
    - **Bake** and **Cancel** are at the top of the section. Under them
      are the section's plan lines, the two color chips (the walkmesh as
      it is, and as baked), and its note.
    - If Moonglow cannot bake, **Bake** is grayed out, and the reason
      shows immediately under the two buttons.
    - While the section holds the keys (it is outlined in the accent
      color), **Enter** bakes and **Escape** cancels. A click anywhere
      else, Properties included, takes the keys from the section.
    - The section closes with the tab of its area, and when another
      module is opened.
    - A model with no walkmesh has nothing to bake, and the section says
      so.
    - Until the project's build adds a row, the game has no such row, and
      Verify says so (`bake-row-pending`). Meanwhile Moonglow draws the
      object as the build will make it.
    - Moonglow never uses rows that the game's table (the haks' tables,
      the game's table) holds already. It never uses rows past 65535,
      the last row that the game can carry.
    - A module cannot carry its own `placeables.2da`: the engine reads
      none of a module's (this was measured). Thus the rows reach the
      game only through a hak.
  - **Position › Unbake Walkmesh** (on baked placeables): sets each
    placeable back to the row that its bake copies. The walkmesh is the
    model's own walkmesh again, and the visual transform stays as it is.
    The baked model stays in the hak until a save tidies it up (below).

  When you save, Moonglow looks for baked models and rows that no
  placeable of the module (placed, or a blueprint) uses any longer. Then
  it asks:
  - **Tidy Up** takes them out of the rows file and out of the hak.
    Moonglow keeps a copy of the hak beside it as `.bak`.
  - **Keep Them** leaves them. Moonglow does not ask about the same ones
    again.

  Moonglow checked only this module. Another module, or a blueprint in a
  hak, can still use one of them, so nothing is taken out without a
  question. `mg bake-walkmesh` does the same from the command line.
- **Arrange** (when several objects are selected; the first selected
  object leads):
  - **Line Up West–East** or **South–North**: on a line through the
    first object.
  - **Space Evenly**: evenly spaced between the two objects that are
    farthest apart.
  - **Face Alike**: facing as the first object does.
  - **Mirror West–East** or **South–North**: mirrored about the middle
    of the selection, facings too.

  Objects keep their height above the ground.
- **Lock**: you cannot select locked objects with a click or a box. Thus
  you can work around them: a click on a locked object picks what is
  behind it.
  - **Unlock All** frees them. It shows the number of locked objects. It
    is in the menu on any part of the area while some objects are locked.
  - Moonglow marks a locked object with a field of its own
    (`MG_Locked`). The game ignores this field.
  - Aurora drops the field when it saves, which unlocks the object.
  - A nasher project's files do not carry it. Moonglow keeps the
    project's locks in its own folder (see [nasher
    projects](03-modules.md#nasher-projects-version-control)). Thus
    locking never shows in a diff.
  - A blueprint made of a locked object (**Add to Palette**, **Export as
    Blueprint…**) is not locked.
- Doors: **Reverse Door**, **Initial State** (open or closed, locked).
  Placeables: **Initial State** (open, active…). Sounds: **Mute** or
  **Turn On**. Triggers and encounters: **Redraw Polygon**, and **Remove
  Corner** when you right-click a corner of a selected one. Encounters:
  **Add Spawn Point** (at the point that you right-clicked).
- **Cut** (Ctrl+X), **Copy** (Ctrl+C), and **Paste** (Ctrl+V): they do
  what the keys do, with one difference. The menu's **Paste** puts the
  copies down at once, at the point that you right-clicked. Ctrl+V shows
  them first and waits for a click. At the same point, the two put the
  copies in the same place: on a lake, a placeable goes on the drawn
  water. **Paste** is gray when nothing is copied, and its tooltip says
  "Nothing copied to paste".
- **Conversation**, **Inventory** (creatures, placeables with an
  inventory, stores).
- **Open in Moonglow Viewer** (creatures, items, placeables, doors):
  shows the object in Moonglow Viewer as it is placed, with its own
  colors and parts. See [Open in Moonglow
  Viewer](02-main-window.md#open-in-moonglow-viewer).
- **Reuse**: keep what is selected, to place it again.
  - **Reuse › Add to Palette**: makes the instance a new custom
    blueprint. Its ResRef comes after [your builder
    code](03-modules.md#your-builder-code), where you have one. It is
    named as Aurora names it:
    - For a creature or an item: its blueprint's name, numbered past
      those in use. `w2guard` gives `w2guard002`, and `nw_wswls001`
      gives `wswls003`.
    - For a placeable, door, trigger, sound, or waypoint: its
      blueprint's name without a reserved prefix (`nw_`, `plc_`,
      `x0_`…), where that name is free. `nw_waypoint001` gives
      `waypoint001`. If the name is not free, it is numbered
      (`mgp_utd001`).
    - The new blueprint opens in its window. OK keeps it. Its Cancel
      takes it back, and the instance names its blueprint as before, as
      in Aurora. Escape does the same. With Options' **Closing a window
      cancels its changes**, the close button of its tab does the same
      too.
  - **Reuse › Export as Blueprint…**: writes the instance into an
    archive (`.erf`) as a blueprint of its own.
    - Moonglow makes and names it as Add to Palette makes one, with the
      items that it holds, each as an item blueprint.
    - It is not added to the module.
    - The archive also holds the module's resources that the instance
      uses (its scripts, its conversation), for **File › Import…** in
      another module.
    - The module tree's menu of a placed object has it too, at its top
      level.
  - **Reuse › Save as Prefab…**: keeps the selected objects under a
    name, to place them again (see below). For example, a group of
    placeables to copy around, in this area or in another.

  Add to Palette and Export as Blueprint… are for one object at a time.
- **Test › Test From Here**: starts the game at the point that you
  right-clicked, facing the way the camera looks, with the module as it
  is now (see [Build, verify and test](09-build-and-test.md)). **Test ›
  Test From Here, Choose Character** does the same through the game's
  character selection.
- **Create Waypoint**: makes a waypoint where the object stands.
  **Create Set…** (waypoints): names the selected waypoints `<name>_01`,
  `<name>_02`…
- **Levelup Wizard…** (creatures).
- **Setup Store…**: sets up a creature or a placeable as a shopkeeper,
  with its conversation, a store, and the script that opens the store
  (see [Setup Store](#setup-store)).
- **Add Popup Text…**: gives a placeable a line that it speaks when it
  is clicked.
- **Variables…**: the object's local variables. The project's
  [described variables](03-modules.md#described-variables) are offered.
- **Properties**, the last item: the object's properties as placed in
  the area. An instance can be different from its blueprint.
  - They open in a tab or a window of their own, with OK and Cancel, as
    the Properties panel's **Open in Tab** opens them. The panel, in the
    lower section of the Right Dock, shows them for what is selected,
    without either ([Blueprints](05-blueprints.md#instances)).
  - If several objects of one kind are selected, one window edits them
    together. A field that you change there changes in all of them.
  - The window shows the first object's values. It puts **≠** before a
    field where the others have a different value. Blueprints edited
    together from the palette do the same.
  - Every field that is set on each object has the mark: names in every
    language, descriptions, sliders, colors, appearances, the
    conversation, the variables, and each of an area's flags.
  - If you rest the pointer on the mark, it says what the mark means.
  - The note over the fields says so ("≠: they differ there").
  - If more than 65 objects are selected, Moonglow does not compare the
    others with the first. No field is marked, and the note says "more
    than 65 selected: mixed markers omitted".
  - A list that the Visuals page sets whole (texture and animation
    replacements, shader parameters) says so under its heading where
    the lists are different.
  - The pages of lists (inventories, classes, skills, feats, spells, and
    the rest) are edited on each object, as for blueprints edited
    together ([Blueprints](05-blueprints.md), "Lists edited together").
    An entry that some objects have is marked ≠, with how many have it.
    An entry that you add goes to each object that does not have it. An
    entry that you remove is taken from each object.

### Setup Store

**Setup Store…** asks what Aurora's Store Setup Wizard asks: the
shopkeeper's lines, the store blueprint, and a friendlier faction for a
hostile shopkeeper.

- It asks these on three steps (Conversation, Choose Store, Finish),
  which are listed at the left of the window.
- Each page has a page bar over it.
- The footer has **< Back**, **Next >**, **Finish**, and **Cancel**.
- You can resize the window.

**Finish** makes these, as one step to undo:

- the conversation (`store001`);
- the script that opens the store (`openstore001`). It calls the game's
  `OpenStore`, or `gplotAppraiseOpenStore` with appraise checks;
- the store, placed where the shopkeeper stands, with its blueprint's
  tag;
- the shopkeeper's conversation.

If the module already has a conversation or a script of the name that
you typed, Moonglow replaces it, and the first page says so under the
name.

A server can have its own way to open stores (its prices, its
reputation, its logs). It says so in the `[store]` section of the
[project file](03-modules.md#the-project-file-moonglowtoml):

- `open_script`: the reply that opens the store runs this script, and
  Moonglow writes no `openstoreNNN`. The wizard's page says so. The log
  warns when neither the module nor the game has the script.
- `tag`: the store's tag. In it, `{area}` is the area's tag, and `{n}`
  is the first number that no other object of the module has
  (`{area}_STORE_{n}`). For a tag that `[tags] unique_in_area` names,
  `{n}` is the first number that no other object of the area has.
  Without a pattern, the tag is the blueprint's tag, with a number where
  another object has that tag. Either way, no two stores share a tag,
  and the last page shows the tag.
- `blueprint`: the store blueprint that is chosen at first.
- `keeper_variable`: a String variable that Moonglow sets on the
  shopkeeper to the store's tag, where the project's script reads it.

### Dragging outside the area

By default, a drag stops at the edge of the area. To move scenery
beyond the last tile, turn on **Tools › Options › Area › Allow dragging
outside area**. Select one or more existing placeables and drag them
across the edge. If the selection includes any other kind of object,
the drag still stops at the edge.

With **Snap to Grid** on, the first placeable snaps and the others keep
their spacing. Each placeable beyond the tiles keeps the height it had
when you started the drag, even with **Stick to Ground** on. Drag it back
over the tiles to use the floor again.

You can move the pointer up to five tiles (50 m) past each edge, even
when the tile border is hidden. Farther out, the selection stays at its
last position so a small movement near the horizon cannot send it far
away. For an exact position, use **Adjust Location**. To move along one
axis, hold **Shift** and drag the red or green arrow.

## Placing objects

To place an object, choose a blueprint in the palette and click in the
area. You can also drag the blueprint onto the area from the palette or
from the module tree. Until the object is placed, a see-through copy in a
blue box follows the pointer and shows where the object would go. The
copy is on the snapping grid when **Snap to Grid** is on. If you drag the
blueprint, hold V during the drag to flip the snapping. A door is on
the hook in reach (see below).
Moonglow places and pastes nothing beyond the area. No copy shows
there. To put a placeable there, place it inside the area first, then
[drag it across the edge](#dragging-outside-the-area).

**Q** and **E** turn the copy as they turn a selection. Shift + Q and
Shift + E turn it by 90°. The object is placed facing that way. A door on
a hook faces as the hook does.

The **Onto Objects** switch is in the header, beside Together. When
**Onto Objects** is on, the object goes onto the top of the placeable or
door that the pointer is on. Moonglow finds that top from the model of
that object (a book on a table, a skull on an altar). This is the same
position that Drop onto Object sets later. If that top is more than 2 m
above the ground (a tree's canopy), the object goes on the ground, as it
does when the switch is off.

### Stick to Ground

When you drag an object, it keeps its height above the floor under it.
An object that you raised into the air stays in the air while you move
it. To set what you drag on the floor instead, turn on **Stick to
Ground** in the header, beside Onto Objects. Its button is lit while it
is on, and during a drag the status bar says "Stick to Ground".

To flip **Stick to Ground** for one drag, hold **Space** during the
drag, as V flips the snapping. When the switch is off, the objects that
you drag go on the floor while you hold Space. When the switch is on,
they keep their heights while you hold Space. The status bar tells you
what Space does now. Space does not flip it while a button or a field
has the keyboard (Space presses that button). Then click the view
first. The key is fixed, as V is.

While **Stick to Ground** is on, a drag works like this:

- Each placeable, door, item, and store that you drag goes on the floor
  under it, as Drop to Ground (G) puts it there. On a lake, a placeable
  goes on the water.
- An object that is sunk into the floor (a rock half buried) keeps its
  depth.
- Waypoints and sounds keep their height. Creatures always stand on the
  ground. Triggers and encounters move as they do when it is off.
- With **Onto Objects** on too, each object goes onto the top of the
  placeable or door under its center, up to 2 m above the floor, as Drop
  onto Object (Shift+G) sets it. The objects that you drag are not
  surfaces. Where no placeable or door is under it, the object goes on
  the floor.
- When you let go, the drag is one step of Undo. A small height that you
  set by hand (`MG_Lifted`) is removed, as Drop to Ground removes it.
- A drag along one arrow (Shift + drag an arrow) keeps the height, as
  it does when **Stick to Ground** is off. Alt + drag still raises and
  lowers.
- Moonglow keeps the switch as you leave it. Like every toggle of the
  header, it is a command: give it a key in **Tools › Options ›
  Keyboard**.

Shift + click places the object and keeps the blueprint chosen for
another one. A right-click or Escape over the view lets the blueprint go.
If a window is in front of the view, that window takes Escape. The copy
and the coordinates in the corner of the view then wait for the pointer
to come back to the view.

**Doors** go on a tile's door hook when you click or drop them within
4 m of one. While a door is chosen, the hooks show as short green lines
across the doorways. The hook that the door would go on is bright. The
door faces as that hook does. Where a doorway between two tiles has a
hook in each tile, Moonglow uses the hook of the tile under the pointer.
If no hook is in reach, Moonglow places the door where you click or drop
it, on the ground, as it places a placeable. **Q** and **E** then turn it.

To place a door freely near a hook too, hold **Alt** (Option on a Mac).
No hook is lit then. On Linux, the window manager takes Alt + click to
move windows. There, press Alt after the mouse button, before you let go
of the button. The Status Bar says which placement it will be: *On a
door hook* or *Free*.

Some tiles have two floors, with a doorway directly above another
doorway. Each doorway has its own hook. Moonglow uses the hook that is
nearest to the floor under the pointer. For example, put the pointer on
a balcony to use the hook of the upper doorway. To use a different hook
of the same stack, press **Page Up** for the next hook up or **Page Down**
for the next hook down. The bright hook shows your choice, and the click
or the drop uses it. Your choice stays while the pointer stays near the
stack. When the door is at a stack of hooks, the Status Bar shows
*Page Up / Page Down: Other door hooks here*. When you move the pointer
to other hooks, Moonglow uses the nearest hook again. If there is no hook above (or below), Page Up (or
Page Down) does what it usually does. This also applies to a placed door
that you drag onto a stack of hooks.

When you drag a placed door, it moves freely. When it comes within reach
of a hook, it snaps onto that hook and faces as the hook does. To keep
the door off the hook, hold Alt. Press Alt after the drag begins, because
Alt + drag raises the selection. A door that is placed freely turns as
any object does: with Q and E, with its ring, and with Adjust Location.

A door that you paste (Ctrl+V, or a prefab) goes on the hook within 4 m
of the place where it lands, as a door from the palette does. It faces as
that hook does, and the hook is bright. The other objects of the paste
keep their places around the first object. Each hook takes one door. Hold
Alt when you click to place the pasted doors freely. If no hook is in
reach, the door goes where it lands, turned as the original was. At a
stack of hooks, Page Up and Page Down choose the hook of the first pasted
door, as they do for a door from the palette.

Aurora places doors on hooks only. In Aurora, builders moved a door off
its hook with Adjust Location. Moonglow places doors anywhere. When a
tile is changed (painted, replaced, Change Tileset, Resize Area),
Moonglow removes only the doors that stand on the tile's own door hooks.
A door that is placed freely stays where it is.

### Water and tiles with no walkmesh

**Water.** On a tile with water, a placeable goes on the surface of the
water that you see. This applies when you place it from the palette,
paste it, drag it, paint it, and when you use Drop to Ground (G). Aurora
also places it there. The walkmesh of the water can be far below the
surface. In a lake of Rural, the walkmesh is 3.4 m down and the water is
1 m down. Without this rule, the placeable would stand on the bed of the
lake, where you cannot see it.

- Moonglow finds the water from the tile's model: a mesh whose texture
  is shiny water (its TXI has `bumpmaptexture shinywater`). The 3D view
  draws the same meshes as water. Moonglow uses the height of that
  mesh. It does not use a fixed height.
- This applies only to placeables. Creatures stand on the walkmesh,
  because the game moves a creature onto ground that it can walk on.
  Aurora does not save an area with a creature in an incorrect location.
  Other objects (waypoints, items, sounds, and stores) also stay on the
  walkmesh. The game keeps them where you put them.
- If you drag a placeable from the water onto the grass, it stands on
  the grass. If you drag it back, it floats on the water again.
- The position line at the bottom left of the view shows the position
  of the pointer (for example, `15.00, 15.00, -1.00`):
  - When a placeable is ready to be placed (a copy from the palette, a
    paste, or Paint with placeables chosen), the line shows the height
    that Moonglow places the placeable at. On a lake, this is the height
    of the water (-1.00 in Rural).
  - When nothing is ready to be placed, the line shows the height of the
    walkmesh under the pointer (-3.40, the bed of the lake in Rural). The
    line then tells you about the ground itself, and nothing goes to
    that height.

**A tile with no walkmesh.** Some tiles have no model, or a model with
no walkmesh (for example, a tile that a hak removes). There, Moonglow
does this:

- When you place, paste, or paint a placeable, it goes on the floor of
  the tile, at the height of the tile.
- When you drag an object there, it goes where you release it. It keeps
  its height.
- Aurora places and pastes nothing there. When you drag an object there,
  or drag an object that stands off the area, Aurora moves it to the
  corner of the area (0, 0). Moonglow does not move an object to the
  corner.
- Moonglow does this because the game keeps a placeable at its position
  on such a tile. The game reads the ground there as grass.

You draw triggers and encounters point by point. Click each corner, and
double-click to close the outline. To draw a rectangle, follow these
steps:

1. Click one corner.
2. Press Alt. The rectangle to the pointer shows.
3. Click the opposite corner.

The sides of the rectangle run east and north. Moonglow places the
rectangle at once. **Redraw Polygon** works the same way. You can hold
Alt during the click, or let it go before the click. On Linux, many
window managers keep a click with Alt held for themselves, to move the
window. On those systems, let go of Alt first. Escape drops the outline,
so that you can begin again point by point. If the rectangle is to lie
another way, turn it after you place it, by its ring.

However you click the corners, Moonglow saves a trigger or an encounter
as Aurora saves it:

- Its corners run counterclockwise, seen from above, from the
  westernmost corner. If two corners are equally far west, the corner
  that you clicked first is the first.
- The trigger or the encounter itself stands at the first corner that
  you clicked.
- Each corner is 0.025 m above the ground under it.

This is important for area transitions. The game shows an area
transition under the pointer, and lets a player click it, only when its
corners run that way and lie on the ground. A trigger that you draw, draw
as a rectangle in any way, or redraw is always saved so.

**Redraw Polygon** also puts the trigger or the encounter itself at
height 0, with every corner on the ground, as the Redraw Polygon of
Aurora does. This is the
cure for a transition that was raised or left off the ground. Verify's
`transition-hidden` check finds the transitions saved clockwise. It also
finds those left at another level, a meter or more off the ground (see
[Build and Test](09-build-and-test.md#verify-module)).

Moonglow puts each corner of a trigger back on the ground under its new
place when you move the trigger across the ground or paste it, in its
own area or in another. Moving across the ground includes these actions:
a drag, the east or north arrow, a new X or Y in **Adjust Location**, and
a turn with Q and E. Moonglow does this in the same step, so one undo
takes back both. If you raise or lower a trigger on purpose (Alt + drag,
the blue arrow, the Z of Adjust Location), it stays where you put it.
When the ground changes under a trigger that does not move (the terrain
brush, a tile's height, Change Tileset), Moonglow leaves the trigger as
it was, as Aurora does. For an area transition, run Verify then. Verify
says which transitions are left at another level, where the game can
hide them.

### Reshaping a trigger or an encounter

Select a trigger or an encounter to change its shape. A small square
handle shows at each corner of its outline. The handles do not show on a
locked object or in a read-only area.

- **Move a corner:** drag its handle. The corner moves over the ground
  and stays 0.025 m above the ground under it. The drag snaps to the grid
  of **Snap to Grid**, as other drags do. Hold V to flip the snapping for the
  drag.
- **Add a corner:** double-click an edge. The new corner goes on the
  edge, at the point nearest the pointer. When the pointer is on an
  edge, a small hollow ring shows where the corner goes. Where an object
  stands on the edge, such as a door or a waypoint, a click or a
  double-click goes to that object.
- **Remove a corner:** right-click its handle and choose **Remove
  Corner**. Or put the pointer on the handle and press Delete. A trigger
  or an encounter keeps at least three corners. At three corners, **Remove
  Corner** is off, and Delete does nothing. The Status Bar tells you why.

The Status Bar tells you what you can do where the pointer is: on a
corner, **Drag: Move corner** and **Delete or Right Click: Remove
corner**; on an edge, **Double Click: Add corner**.

Each change is one step of Undo. Moonglow saves a trigger or an
encounter after each change as **Redraw Polygon** saves it:

- Its corners run counterclockwise, seen from above, from the
  westernmost corner. If a moved corner becomes the westernmost, it
  becomes the first. If two corners are equally far west, the corner
  that was first before the change stays first.
- The trigger or the encounter itself moves to its first corner. Its
  corners are relative to that position, as Aurora writes them.
- Every corner is put on the ground under it, and the trigger or the
  encounter itself is put at height 0.

Thus an area transition stays visible and clickable in the game, and
Verify's `transition-hidden` check stays clean.

Moonglow does not accept a change that makes the outline cross itself.
The game cannot tell the inside of such an outline, and it does not show
or click an area transition correctly. While you drag a corner to such
a place, a red chip beside it says **Crosses itself**. When you release
the corner, it goes back, and the Status Bar says why. The same applies
when the removal of a corner would make the outline cross itself, and
when a corner would be less than 5 cm from the next corner. An outline
that already crosses itself accepts every change, so that you can
untangle it.

**Edit › Find Instance…** opens the Bottom Dock on **Search Results**.
The search form is the header of the panel. It has these fields:
**Search For** (the kinds), **In Area**, **From Blueprint**, and **With
Tag**. It has two buttons: **Search** (the main button) and **Clear**.
The hits show under the form as a table, with the columns Type, Tag,
Area, and Blueprint. The line of the form says how many objects were
found ("No objects found", "1 object found", "12 objects found").

- Enter in a field starts the search.
- Escape in a field closes the Bottom Dock.
- Tab goes through the form to the heads of the table. There, the arrow
  keys choose a hit.
- Shift+Tab goes back into the form. After Enter in a field, Shift+Tab
  goes back to that field.

In the smallest window, the form scrolls by whole lines. When Tab
reaches a field, Moonglow scrolls that field into sight.

The search is a job, with progress and **Cancel**. Click a column head to
sort by that column. Click it again to sort the other way. Click a hit to
choose it. The arrow keys, Page Up, Page Down, Home, and End move the
choice. Enter or a double-click goes to the object. Ctrl+C copies the
row. If you opened the table by its command over an area, the table
keeps the keys until you click elsewhere. This is true even when the
pointer is over the area. The Status Bar shows the keys of the table.

If objects were added to or removed from the area of a hit since the
search, going to that hit searches again instead. The log says so. The
list then shows the area as it is now. When you close the module,
Moonglow clears the search.

**Prefabs** are groups of placed objects saved under a name, for example
a camp, a market stall, or a furnished room. A prefab is the way to copy
a group of placeables around.
- **Saving one:** Select the objects. Use a click, Ctrl+click for more
  objects, or a box that you drag around them. Then use one of these
  commands:
  - **Save N as Prefab…** in the More menu of the area header. It shows
    when several objects are selected.
  - **Reuse › Save as Prefab…** on the right-click menu of the
    selection.
  - **Save Selection as Prefab…** in the **Prefabs** of the palette.
- **Placing one:** Choose the prefab in the **Prefabs** of the palette
  (beside the blueprint types), or under **Edit › Prefabs**. It follows
  the pointer as a paste does. A click places it. The objects keep their
  places around each other and their heights above the ground.
- **What one holds** shows while the pointer rests on the prefab in the
  Prefabs of the palette: how many objects of each kind it holds, and
  their tags.
- **By the keyboard:** After a click in the list (or F6), the list is
  outlined. Up, Down, Page Up, Page Down, Home, and End move a cursor
  through the prefabs. Enter places the prefab at the cursor, as a click
  does.
- **Renaming one:** Right-click the prefab there and choose **Rename…**.
- **Deleting one:** Right-click the prefab and choose **Delete**. A prefab
  is not part of the module, so Edit › Undo does not bring it back.
  **Undo Delete**, above the list, brings it back. It works for the prefab
  deleted last, until you close Moonglow.
- **Copy and paste** do the same without a name. Press Ctrl+C on a
  selection, and Ctrl+V in this area or in another. **Q** and **E** turn
  what you paste (a prefab too) about the place where it goes, before you
  put it down. Each copy keeps its height above the floor that the
  original stands on. An original 0.25 m or less above that floor
  stands on it, so its copy goes on the ground under it, also up and
  down steps. A height that you set by hand is kept (see Alt + drag in
  the table of keys). Some tiles have a higher face above the center of
  the original, for example the block of a building behind a planter at
  the foot of its wall. Then the copy goes on the ground where you put it
  down. Copying leaves a line of text on the clipboard of the
  system, "Moonglow Toolset: 3 objects". The reason: with an empty
  clipboard, Windows gives Ctrl+V nothing to do. If a paste puts a tag on
  a second object, Moonglow says so: see [Duplicate tags](#duplicate-tags).
  A pasted trigger lands with its corners on the ground where you put it
  down. The paste of Aurora leaves the trigger as high in the air as the
  ground is at that place.
- **Any area, any module:** Moonglow keeps prefabs in its data folder, in
  `prefabs` (see [Troubleshooting](13-troubleshooting.md)). To share
  prefabs, copy the `.prefab.json` files.
- **Blueprints:** An object keeps everything that it had when you saved
  the prefab. It works without the blueprint that it came from.

## Duplicate tags

A copy keeps the tag of its original. A script that looks up an object by
its tag (`GetObjectByTag`) finds only one of them. In the game, it finds
the one loaded last. That is the copy placed later, or the one in the
area that comes later in the module's list of areas. Thus a copied start
waypoint, rental door, or store takes the place of its original, or the
original takes the place of its copy, with no error.

The option **Tools › Options › General › Show duplicate tags warning
after a paste or a copy** controls a warning. When it is on, Moonglow
reports a change that puts a tag on more than one object of the module.
The module here means its areas and the objects placed in them. Moonglow
reports the change in the log and in the **Duplicate Tags** window:
"KREZK_RENTAL_DOOR is now on two objects". Moonglow checks the change in
the same way, whatever gives the tag:

- a paste (Ctrl+V, a prefab placed);
- an object placed from the palette;
- a tag typed in Properties (once you leave the field);
- **Create Set…**, which numbers its waypoints apart from the other
  waypoints, not from the other objects of the area;
- the Tags of Find and Replace;
- **Set a field** in Advanced Search;
- Edit Together;
- a change by a plugin.

The window names the change ("“Paste” put tags on more than one object
of the module"). An Undo or a Redo does not ask anything. A tag set back
to what it was does not ask anything either. The log and the window
report these tags only:

- The tags that a builder set. That is a tag that is not the object's
  blueprint's own tag, as the module, its haks, or the game have the
  blueprint. If Moonglow does not find the blueprint, the tag counts as
  set.
- The tags that the project wants unique.

Moonglow checks every kind of object in this way. A creature, a
waypoint, a trigger, or a store pasted with its blueprint's tag does not
ask anything. Any of them with a tag typed in asks. The waypoints of a
spawn system have tags typed in, so they ask. The creatures placed from
their blueprints do not ask. A static placeable (scenery) never asks.

The option is **off by default**. Aurora has no such warning. Also,
builders put one tag on many objects on purpose (the waypoints of a
spawn system, generic triggers). **Don't warn again** in the window turns
the option off. Tools › Options › General turns it back on.

A project that wants the warning says so in its project file (below).
The project file wins over the option. Moonglow follows its
`paste_warning`, whatever the option says. The window then does not
offer Don't warn again. If the project file does not set
`paste_warning`, the option controls the warning:

- If the option is on, Moonglow warns as above.
- If the option is off, Moonglow warns only of the tags that the project
  wants unique (`unique`, `unique_in_area`). That is the team's own rule.
  If the project names no such tags, Moonglow warns of nothing.

The window has these buttons:

- **Retag** is the main button. Enter presses it. It gives each new
  object with such a tag a tag of its own: the tag with a number that no
  object has. For example, `LAMP_2`. `STORE_7` becomes `STORE_8`.
  `Patrol_01` becomes `Patrol_02`: the number keeps the width that it
  had. Retag is one step to undo. A door or trigger made with these
  objects can have a **Linked To** that names one of those tags (a door
  pasted with its waypoint, an area copied with its transitions). Retag
  changes that **Linked To** to the new tag. Thus the transitions of the
  copy lead within the copy, and those of the original lead within the
  original. This applies where only one object made in that area had the
  tag.
- **Retag All** is for an area copied where the project warns of any tag
  (below). It also retags the tags that the window only counted.
- **Keep Tags** leaves the tags as they are (for objects that no script
  looks up). It is the last button of the window. It closes the window,
  because the window has no Cancel.

The window does not stop the editor. If the module was changed behind it
(another object deleted, an Undo), Retag retags nothing, and the log
says so. The reason: the objects can be no longer where the window found
them.

Some scripts spell one of the tags, as a string such as `"KZ_INN_EXIT"`.
Find References finds such strings. The window names those scripts
("Spelled in scripts (1: kz_exit.nss line 1)"). The log names them after
a Retag. A script belongs to the original and the copy alike, so Retag
leaves the script as it is. The script finds whichever object the game
finds first.

An area copied with **Edit Copy…** in the module tree has every tag of the
objects of its original. It has its ResRef as its own tag. The Tag field
of the Copy window follows the ResRef as you type it, until you change
the Tag. When the option is on, the window lists these tags:

- the area's own tag, where another object has it (an area has no
  blueprint);
- the tags that a builder set;
- the tags that the project wants unique.

You can copy a blueprint with **Edit Copy…** in the palette or in the
module tree. If the copy has a tag that another blueprint of the
module has, Moonglow says so in the Copy window and in the log. It does
not stop the copy: "KZ_GATE is kz_gate.utw's tag too: what is placed
from either has it". When the option is on, Moonglow checks a tag typed
there. If you keep the tag of the original, Moonglow does not ask
anything, as the Edit Copy of Aurora keeps it. If the project wants the
tag unique, or warns of any tag, Moonglow reports a kept original tag
too.

`mg set`, `mg apply`, and `mg areas --set Tag=…` say the same in their
warnings ("warning: WP_DOOR is now on two objects: a script finds one of
them by it (GetObjectByTag)"). They follow the project's
`paste_warning`. If it is not set, they warn of each tag that the command
sets and of the tags that the project wants unique. If `mg apply` places
an object whose blueprint is not the module's, Moonglow takes the object
to have its blueprint's tag.

The [project file](03-modules.md#the-project-file-moonglowtoml) says
which tags to warn of, in `[tags] paste_warning`:

- `"custom"`: as above.
- `"any"`: every tag except the tag of a static placeable. For an area
  copy, the window then lists only the area's own tag and the unique
  tags. It counts the rest, and **Retag All** retags them.
- `"unique"`: only the tags that the project names in `unique` and
  `unique_in_area`.
- `"off"`.

Verify Module warns of a tag that the project wants unique when that tag
is on two objects.

Some scripts look for a tag in their own area only. An example is the
tag of a store, which the script of a vendor finds as the nearest object
with that tag. Such a tag can be on one object in each area. The project
names those tags in `[tags] unique_in_area`. A paste then counts such a
tag in the area that it was pasted into ("KZ_SQUARE_STORE_1 is now on two
objects in kz_square (the project wants \*_STORE_\* unique in each
area)"). If the tag is on objects in other areas only, that is as
intended. Moonglow reports it only where `paste_warning` is `"any"`, as
it reports any other tag on two objects ("KZ_SQUARE_STORE_1 is now on two
objects"). A copy of a whole area does not report these tags. Verify
Module warns of such a tag when it is twice in one area.

## Painting placeables

Use the placeable brush for trees, rocks, bushes, and rubble. **Paint**
on the [tool shelf](#the-tool-shelf-and-the-compass) turns the brush on.
**B** with the pointer over the area also turns it on. With the brush,
Moonglow paints the placeables chosen in the palette onto the ground,
instead of placing one with each click.

Choose the placeables in the **Placeables** palette, the game's or the
module's. Click one, or **Ctrl + click** more. Ctrl + click a chosen one
again to take it out. The brush picks among them at random. While Paint
is on, the **Brush** section of the palette, under its list, names them
("2 chosen"). Each one has a row with **×**, which takes it out of the
brush.

Paint paints placeables only. If Paint is on and no placeable is chosen,
the Status Bar tells you to choose some: "Paint: choose placeables in
the palette". If a door, a waypoint, or another kind is chosen, it says
"Paint works with placeables: choose some in the palette". The view then
works as with Select Objects:

- Clicks and boxes select.
- A drag moves.
- Delete, copy, and paste act on the selection.
- A double-click on the ground goes to Select Tiles and turns Paint off.

What is in hand to place is not placed. That can be a door or waypoint
from the palette, an appearance or a light from the gallery, or the
start location. A click places nothing and selects nothing. No
see-through copy follows the pointer. Boxes, drags, and keys work as
before. So do the click of a paste, an outline drawn anew, and the
clicks of Select Tiles.

Escape or a right-click turns Paint off. There is one exception: while a
paste or an outline drawn anew is in hand, Escape or a right-click drops
that first, and Paint stays on.

While Paint is on, its settings take the left group of the header. The
Show toggles, Snap, Turn, Together, Onto Objects, and Stick to Ground
come back with Select Objects. Meanwhile, the Show popover, with Start, All, and None,
is in More. The eyes of the Outliner also show and hide the kinds. The
settings of Paint are these:

- **Scatter**, **Row**, **Fill**, and **Erase**, side by side.
- **Radius** and **Density**, where the mode takes them. Scatter takes
  both. Erase takes the radius only.
- The **Brush** popover, with the rest:
  - **Count all**, **Spacing** and **By size**, **Flow**, **Turn**, and
    **Scale**, in Scatter;
  - **Gap**, in Row and Fill;
  - **Height** and **Lock**, in all modes except Erase;
  - the **Snap to Grid** and **Snap to Angle** of the header, under "Placing, as with the
    Select tool".

The title of the popover says the mode. If the header has no room, the
settings go into More with the rest. Moonglow keeps the settings for the
next time.

- **Scatter** paints in a green circle on the ground. Press to lay a dab.
  Drag to continue to lay dabs. If you hold the button still, the brush
  continues to lay until the circle is full. **Shift + wheel** sets the
  size of the circle (the **Radius**).
- **Density** is how many placeables the ground of one tile (10 by 10 m)
  holds after you paint it. The brush adds placeables until the circle
  has its share. It counts the placeables of the chosen blueprints that
  are already there. With **Count all**, it counts every placeable there:
  if you paint trees among rocks, it counts the rocks. Thus, if you go
  over a painted place again, the brush fills its gaps and adds no more.
- **Spacing** is the smallest distance between two placeables. This
  applies to the placeables that the brush puts down, and to any
  placeable already in the area. The distance is between their middles.
  With **By size**, it is between their sides, each side found from the
  box of its model (as scaled). Thus a large tree keeps further from the
  next one than a shrub does.
- **Flow** is how much of the missing part of the circle each dab adds.
  At 100%, a click fills the circle at once. At lower values, the circle
  fills as you go over it.
- **Turn**: Each placeable faces the way that **Q** and **E** turned the
  brush, plus or minus half this value. 360°, the default, gives any
  direction at all. 0° makes all face alike. When **Snap to Angle** is on,
  facings snap to the angle in its list.
- **Scale**: Moonglow picks the scale of each placeable between the two
  values, and multiplies it by the blueprint's own scale. The rest of the
  blueprint's transform (a tilt or an offset) stays. Static placeables
  take no scale, because the game draws them at their own size.
- **Height** raises the placeables above the ground. Below 0, it sinks
  them: roots into a slope, rocks half buried.
- A dab uses the ground of the same kind as the ground under the
  center of the brush. **Ground Walkmesh** shows the two kinds: walkable
  faces are green, and the other faces are red.
  - If the center is on walkable ground, the placeables go only on
    walkable ground. At the foot of a wall, they stay on the street. They
    do not go onto the roof or into the wall.
  - If the center is on ground that is not walkable (rock, deep water),
    the placeables go only on ground that is not walkable. On a shore,
    a dab on the water stays on the water, and a dab on the grass stays
    on the grass.
  - If there is no walkmesh under the center (a tile with no model),
    the placeables go on a flat plane at the height of the center.
  - The placeables go at the level nearest to the level of the pointer.
    The circle follows the same ground.
- On water, the placeables go on the surface of the water that you
  see, not on the walkmesh under it. For example, a lake of Rural has
  its walkmesh 3.4 m down and its water 1 m down: the placeables float at
  1 m down. The pointer and the circle are on the water too. See
  [Water and tiles with no walkmesh](#water-and-tiles-with-no-walkmesh).
- **Row** lays pieces end to end instead (floor tiles, a fence, a line of
  benches). Drag from where the row begins to where it ends. Each piece
  faces along the row. **Q** and **E** turn the pieces on the row.
  Shift + Q turns them by 90°, for a piece that is long the other way. A
  piece takes up the length of its model along the row. **Gap** adds room
  between pieces. Below 0, it overlaps them. The box of a model includes
  everything that sticks out of the model, so a small overlap can be what
  makes floors meet. When **Snap to Grid** is on, the row begins on the snapping
  grid. When **Snap to Angle** is on, its direction snaps to the snapping angle.
  The row uses the ground of the same kind as the ground where you
  pressed, as a dab does. If you press on the street, the row stays on
  the street. A piece whose spot is on a building's block (or on other
  ground of the other kind) is not put down, and the next pieces stay in
  their places. To lay a walkway across water, press on the water. On
  water, the row is on the surface of the water. **Height** raises it.
  If several
  placeables are chosen, each piece is a random pick. The end of a row is
  ringed in green. A drag that begins at it (within a meter) continues
  from there. The first piece of the next leg is against the last piece
  of the previous leg. Thus a fence goes round corners in legs.
- **Fill** covers a rectangle instead, in rows (a floor). Drag from one
  corner to the opposite one, in any direction. **Q** and **E** turn the
  grid, and the sides of the rectangle with it. They turn by the angle in
  the **Snap to Angle** list. Shift + Q turns by 90°. Each piece faces along the
  grid. A row lays its pieces end to end, each by its own length and
  **Gap**. Their middles are on a line across the row. Thus a shallow
  piece is centered on the row of a deep piece, not against its near
  side. The next row begins past the deepest piece of the row before,
  plus Gap. Thus pieces of different sizes pack as they are. The corner
  of the first piece is where you pressed (on the snapping grid, when
  **Snap to Grid** is on). Pieces
  continue until they cover the rectangle, so the last row and piece can
  reach a little past it. A fill lays at most 2,500 pieces. If small
  pieces (dice, coins, candles) or a Gap that overlaps them need more
  than that, the pieces go farther apart, so that they still cover the
  full rectangle. A drag over a smaller rectangle keeps them closer.
  A flat piece (a painting, a sign, ivy) is less than a quarter as deep
  as it is wide. Its rows are as far apart as the piece is wide, so the
  rows are as far apart as the columns. They do not touch as a solid
  slab. The same rule applies to Row when you turn its pieces by 90°.
  Fill uses the ground of the same kind as the ground where you pressed,
  as Row does. A piece whose spot is on the other kind of ground is not
  put down. **Height** raises it.
- **Erase** removes placeables instead. Its circle is red, and you set
  its size as for Scatter. It removes the placeables of the chosen
  blueprints that you drag it over. It marks each one with a red cross
  until you let go. Then they go as one step, **Erase Placeables**.
  Locked placeables stay. Placeables of other blueprints stay too.
- **Lock** locks what the brush puts down, as the **Lock** of the
  selection does. Later clicks and boxes pass through it to what is
  beneath. The eraser leaves it. **Unlock All** frees it.

Before a press, the dab that a click would lay shows see-through under
the pointer. With Row or Fill, it is the first piece. A click lays
exactly that. What a stroke lays shows see-through until you let go.
Then it goes into the area as one step, **Paint Placeables**. One Undo
removes it. Escape or a right-click during a stroke drops the stroke. At
other times, Escape or a right-click turns Paint off, and the placeables
stay chosen. For a very large dab or stroke, the first four hundred
placeables show see-through. The Status Bar says how many more are laid
than are drawn.

## Painting terrain

To paint the area with its tileset, choose **Tiles** in the palette (the
Right Dock). This works as the Terrain tab of Aurora does:

- **Terrain brushes** (grass, water, cliffs… whatever the tileset has)
  and **Raise/Lower** act on the tile corner nearest to the pointer. The
  right button of Raise/Lower lowers. The right-click of a terrain opens
  the [tile menu](#tiles) for the tile under the pointer, and the brush
  stays chosen. In Aurora, the right-click puts the brush down. Here,
  Escape puts it down, or **Put Down**, the first item of the menu. Drag
  to mark every corner that the pointer passes. The marks are yellow. If
  you run the drag back, it unmarks the corners. Shift + drag marks the
  whole rectangle from where the drag began. When you let go, Moonglow
  paints all the marked corners, and one undo takes back the whole drag.
  This fills a rectangle with the terrain. To fill tiles of other
  shapes, or the whole area, see [Filling tiles](#filling-tiles).
  The cursor shows the four tiles that a stroke changes.
  Raise/Lower moves no object. What stands on the ground stays at its
  height (the ruling of the owner, 2026-10-29). Flatten Tiles and Shift
  Height with Keep connections move objects with the ground (see [Tile
  Properties](#tile-properties)).
- **Crossers** (roads, streams, walls, doorways) go on the edges of a
  tile. Click near a side of a tile to put a crosser on that edge, as in
  Aurora. A doorway in a wall is one click on the wall where the doorway
  goes. The cursor is the quarter of the tile by that side. It is red
  where no tile fits the crosser there. Drag to lay a crosser along a
  way. It follows the pointer through the tiles that the pointer passes.
  Where the tileset has no tile for it (a road into a wall, a corridor
  through a room), Moonglow passes over that place and lays the crosser
  on either side, as Aurora lays it. Those quarters are red while you
  drag. Moonglow lays a stream across a road as a bridge. A drag straight
  across a tile can wander up to 2.5 m off the middle of the tile. To
  turn within a tile, move toward the side that the crosser should leave
  by. If you run the drag back over its path, it lets go of what it
  passed. Shift + drag lays the crosser round the outline of the
  rectangle, from the tile where the drag began. On a rectangle one tile
  wide, it lays it straight. To take a crosser off a tile, right-click a
  quarter that the crosser already crosses. The cursor is blue there.
  This works as the Eraser would. It leaves other crossers: a road goes,
  and the stream that it crosses stays. The brush stays chosen.
- **Groups** (buildings, big features) are placed whole. Right-click to
  turn a group before you place it. It stays chosen, so that you can
  place another. Over part of another group or feature, Moonglow refuses
  it, as Aurora refuses it. The cursor is red there. A click flashes the
  tiles of the other group red, and the Status Bar says so. Erase that
  group first. With **Allow editing tiles of groups and features** on
  (Tools › Options › Area), the new group removes the other one whole
  instead.
- **A group or a feature is one thing.** Its tiles are the tiles of the
  tileset's group, as the area holds them. The file of the area does not
  say which tiles a group placed. Moonglow knows them as the tileset's
  group standing whole, each tile at its place, all turned and raised
  alike. These tools leave its tiles as they are: Next Tile Appearance
  and Previous Tile Appearance, Rotate Tile, Refine Tile, Shift + click
  of the Eraser, and Shift + click and Shift + right-click of a terrain.
  If a terrain painted at a place would change one of its tiles,
  Moonglow refuses it. The Status Bar says why and what to do: the
  Eraser removes all of the group. From the area's own menu, the log says
  it. The tiles of the group flash red. Painting beside it, where its
  tiles still meet the terrain, works as usual. With **Allow editing
  tiles of groups and features** on, you can change each of its tiles
  alone. The Status Bar warns when a change leaves a group partly
  changed. Undo puts it back.
- The **Eraser** takes the crossers off a tile. On a tile of a group or
  a feature, it removes the whole group or feature. Its tiles become
  ground that fits there. Shift + click steps the tile through the other
  tiles that fit there. When you drag the Eraser, it marks the tiles that
  it passes, as a terrain brush marks corners. Run back to unmark, and
  hold Shift for a rectangle. It erases the tiles when you let go.
- **Refine Tile** (Moonglow's own tool) steps the tile that you click
  through the other tiles that fit there, whatever the tile holds. It
  never paints. It goes in the order of Aurora, as Shift + right-click
  does: each turn of a tile, then the turns of the next tile. Thus the
  look of the tile and its rotation change together. The order is not
  random: click on to come round again. When you drag Refine Tile, it
  does that to the first tile. Every tile that it passes of the same kind
  becomes that tile too, turned to fit. The same kind means the same
  terrain at its corners and the same crossers, so that the tile fits
  there. Thus one stroke makes a whole run of wall alike. Tiles of
  another kind stay as they were, and the area's line says how many.
- The Tiles palette has the tools of the blueprint palettes:
  - A **search**. It finds a brush's name, or the model of a tile. It
    also finds a group or feature by the models of its tiles, and shows
    the group or feature as itself, one picture in the Gallery. As you
    type, what it finds shows opened out. You can close each heading
    again after. When you clear the search, each heading is open or
    closed again as it was before.
  - **Expand All** and **Collapse All**.
  - How many there are.
  - **List** or **Gallery**, the same switch as in the blueprint
    palettes, with **Exact Tile** after them.

  In the List, the arrows and the count come first. In the Gallery,
  these come first: the switch, Exact Tile, and the size slider of the
  pictures. The slider is in the room left, or on a row of its own where
  too little room is left. The arrows and the count are at the end of
  the row. Above them, the name row of the palette says the tileset of
  the area (**City Exterior (tcn01)**). Each folder (Features, Groups,
  Terrain) has its count at the end of its row. In the Gallery, each
  terrain and crosser has the count of its tiles. A tool with a key
  shows the key after its name (**Eraser X**).
- **By the keyboard:** Click a row, press Down from the search, or press
  F6. The list is then outlined and has a cursor ringed on a row.
  - Up and Down go through the rows as they are drawn. The rows of a
    closed folder are not among them.
  - Page Up and Page Down move by the height of the list. Home and End
    go to its first and last row.
  - Right opens a closed folder, or goes into an open one.
  - Left closes a folder, or goes out to the folder that a row is in.
  - Enter does what a click does: it chooses the brush, or opens or
    closes the folder.

  In the Gallery, the rows are the folders and the heading of each
  terrain and crosser. Its pictures keep arrow keys of their own while
  one of them has the focus. W, A, S, and D still move the camera then,
  and the area's letter keys still work.
- In the **Gallery**, each terrain and crosser is a heading that opens
  and closes. Under it are pictures of every tile that it can make: each
  variant, and each transition to another terrain (none of a group's
  tiles). A tile is seen from the south-west, as an area opens. Or it is
  seen from the corner that shows much more of it (a chasm's wall, which
  faces into the chasm). The name of its model is under it on one line.
  Where the picture is narrower than the name, the name is cut short
  with an ellipsis. The name of the heading still chooses the brush. With
  the keys (click a picture), the arrows choose the next picture, as they
  do in the blueprint Gallery. Click a picture to paint with that tile
  itself:
  - A click places it.
  - A drag places it in every tile that the pointer passes.
  - Shift + drag places it in every tile of the rectangle from the tile
    where the drag began. To fill other shapes, see [Filling
    tiles](#filling-tiles).
  - A right-click turns it a quarter, as for a group.

  Drag a picture into the area to place the tile where you drop it. The
  tiles around fit themselves to it: a tile with a bit of road brings the
  road into its neighbors. A press on an object stays the object's
  (**A press on an object**, below).

  Double-click a picture for the view of the tile. The view shows its
  model, which you can turn and zoom. It shows what the tileset says of
  the tile: the terrain and height of each corner, the crosser of each
  edge, its lights, loops, doors, and sounds. It has **Paint with It**,
  and the textures of the tile ([A tile's textures](#a-tiles-textures)).
  If you choose a tile from its picture and then choose **Refine Tile**,
  the tool reads **Refine Tile ->** and the model of the tile. It then
  makes the tiles that you click or drag over into that tile, wherever
  that tile fits as they stand. It leaves the rest. To let the tile go,
  click the picture again, or another brush.
- **Exact Tile** is beside List and Gallery. It is always there. It is
  grayed, except with the Gallery or with a tile or group chosen from
  it. It puts a tile chosen from the pictures in **alone**. A click puts
  exactly that tile there. So does a drag, in every tile that it passes,
  and a picture dropped. The tile is turned as the right-click turns it,
  at the height of the tile that it replaces. Nothing else changes:
  Moonglow adjusts no neighbor, corner terrain, height, or crosser around
  it. Thus the tile may not meet them (a wall's end in open ground, the
  lip of a castle by itself). Builders otherwise did this by hand in the
  `Tile_List` of the area. [Verify](09-build-and-test.md#verify-module)
  names a tile that does not fit a neighbor, `tile-seam`. The preview and
  the cursor show that one tile.

  A press on an object stays the object's, as with any tile or group in
  hand (**A press on an object**, below).

  Moonglow chooses the tile's lights afresh, as for a painted tile. The
  doors that its hooks call for come and go as they do for a painted
  tile. This is how the `set_tile` of the plugin API puts a tile. Over a
  group of one tile (a staircase of Fort Interior), the tile goes in, and
  replaces the group. Over a tile of a larger group or a feature,
  Moonglow refuses it, as it refuses any stroke (the group flashes red).
  The exception: if **Allow editing tiles of groups and features** is on,
  the tile goes in, and the Status Bar warns that the group is left
  partly changed. Each click, or drag, is one step to undo.

  A **Groups** or **Features** picture chosen with the switch on goes in
  the same way, as it is:
  - its tiles are in their cells;
  - it is turned as the right-click turns it;
  - it is at the height of the tile under its first tile;
  - nothing around it is fitted to it (a staircase among walls);
  - Moonglow refuses it where it would leave part of another larger
    group.

  The switch is off at first, and Moonglow remembers it. With the switch
  off, painting works as above. After you place a tile this way, it is a
  tile like any other. A terrain painted beside it chooses it again where
  its corners change. To raise or lower it, use the **Height** of Tile
  Properties. To put in a tile that the Gallery does not show (a piece of
  a group), use the **All Tiles (Ignore Fit)** of Tile Properties
  ([Tiles](#tiles)).
- In the Gallery, **Features** and **Groups** are pictures too. Each one
  shows as it stands once placed in open ground. Its tiles show together
  with the tiles around it that its placement changes. Examples: a
  castle's gate, a single tile, in the castle that its corners call for;
  a boat in its water. Click one to place it (a right-click in the area
  turns it), or drag it into the area. A press on an object stays the
  object's (below).
- **A press on an object**, with a tile or a group in hand (from the
  Gallery, with Exact Tile on or off), is the object's, as with no brush:
  - A click selects the object. Ctrl + click adds it to the selection or
    takes it out.
  - A drag moves it, and the selection with it.
  - Its rings and arrows turn and slide it.
  - The brush stays chosen.

  Over an object, nothing is previewed. The Status Bar says that a click
  or drag there goes to the object. A press on bare ground places as
  usual. A drag that begins there paints every tile that it passes,
  those under objects too. To put a tile or a group under an object,
  start on the ground beside the object (for a tile: drag over the
  object). Or first hide the kind of the object (the Show toggles of the
  header), or lock the object. An object that is hidden, locked, or seen
  behind a raised tile does not take the press: Moonglow places on what
  is seen there. A right-click still turns the tile or group. A picture
  dropped on an object still places it. Ctrl + drag and Alt + drag move
  the camera. The painting brushes take every press, also a press on an
  object. The painting brushes are the terrains and crossers,
  Raise/Lower, the Eraser, Refine Tile, and the tile tools below.
- **Next Tile Appearance** and **Previous Tile Appearance** (Moonglow's
  own tools) give the tile that you click another tile of the same kind.
  The same kind means the same terrain at its corners and the same
  crossers, so the tile still fits. The new tile is turned as the old one
  was, where it fits that way. Moonglow chooses its lights afresh, as
  for a painted tile.
- **Rotate Tile** (Moonglow's own tool) turns the tile that you click a
  quarter counterclockwise. Shift + click turns it clockwise. It stays
  the same tile and keeps its lights and loops. A tile turns only where
  it still fits its neighbors:
  - Open ground turns every way.
  - A tile with a corner of another terrain, or a crosser at one side,
    fits only as it lies. If you turned it, it would no longer meet the
    terrain of its neighbors. Thus the area's line says so, and the tile
    flashes red.
  - A tile whose opposite sides match turns a half.

  To turn the terrain itself, paint it. A tile of a group or a feature
  turns only with that option on (above), where it still meets its
  neighbors.
- **With tiles selected** (Select Tiles on), a click on **Next Tile
  Appearance**, **Previous Tile Appearance**, or **Rotate Tile** in the
  palette steps the selected tiles at once. It steps each tile on its
  own, as the items of the tile menu do ([Tiles](#tiles)). All of them
  are one step to undo. The tool is not chosen: Select Tiles stays on,
  and the tiles stay selected. Thus another click steps them again. If
  you click Next Tile Appearance three times, the tiles go three
  appearances on. A click in the area still selects. Shift + click on
  Rotate Tile turns the tiles clockwise. A tile that cannot step stays
  as it is: a tile with no other appearance, a tile that does not turn,
  a tile of a group. When none of them can step, the status line says
  why, at the start of the line, where a narrow view does not cut it off.
  The tiles flash red. For a tile of a group, the whole group flashes.

  **Refine Tile** clicked there refines the selected tiles as its drag
  over them would. The first tile becomes the next tile that fits. The
  others of its kind become that tile too. With a tile chosen in the
  Gallery, they become that tile wherever it fits. The **Eraser**
  clicked there deletes the selected tiles, as Delete does. Each is one
  step to undo, and the selection stays. With no tile selected, the tools
  are chosen as above, and you click the tiles.
- **Keys** (Tools › Options › Keyboard changes them), with the pointer
  over the area view:
  - **X**: the Eraser.
  - **T**: Refine Tile.
  - **N**: Next Tile Appearance.
  - **Shift+N**: Previous Tile Appearance.
  - **R**: Rotate Tile.
  - **Shift+R**: Rotate Tile clockwise.

  With tiles selected, the keys work on them, as the clicks in the
  palette do. With no tiles selected, the key chooses the tool, and the
  key pressed again puts the tool down. The tooltips of the tools in the
  palette name the keys.
- Select Tiles, the Eraser, Refine Tile, the three tools above, and
  Raise/Lower are at the top of the Terrain list, whatever the order of
  the tileset. Raise/Lower is there wherever the palette of the tileset
  (`<tileset>palstd.itp`) lists it, as in Aurora. This is so whatever the
  HasHeightTransition of the `.set` says. A name that the talk tables do
  not have (a custom string, without the module's talk table) shows as
  its ResRef. A right-click with the Eraser, Refine Tile, or the three
  tools opens the tile menu.

Under the pointer, the area shows the tiles that a click would make,
slightly see-through. Their nearer surfaces show over their farther
ones, for example a bridge over its water. They show in place of the
tiles that they replace. This applies to a feature or group, the tiles of
a terrain or a raised corner, and the choice of the Eraser or of Refine
Tile. While you drag a terrain, a crosser, or the Eraser, the area shows
what letting go now would paint. The click or drag puts down exactly the
tiles shown. Where several tiles fit, it puts down the one shown.

The cursor is green where a click paints. It is red where the tileset
refuses the click. If you click there all the same, the tiles in the way
flash red for a moment, as in Aurora. Those are the tiles that have no
tile fitting what the stroke would make of them, or that belong to a
group that the stroke would break. The cursor is blue where a click only
chooses tiles again:

- a crosser over a quarter that it already crosses;
- the Eraser with Shift;
- Refine Tile;
- the appearance and rotate tools (red where the tile has no other
  appearance, or does not turn);
- a corner of the brush's own terrain (with Shift, the next tiles that
  fit).

Each stroke is one step that you can undo. Moonglow paints as Aurora
does: the same strokes give the same tiles, heights, and crossers.
## Tiles

With **Select Tiles** on, these actions select tiles:

- A click selects a tile. A click past the edge of the area selects no
  tile, as a click on bare ground selects no object.
- **Shift + click** adds a tile to those selected.
- Ctrl + click adds a tile, or takes it out.
- A drag selects a box of tiles. If the drag begins or ends past the
  edge, it selects the tiles that the box covers.
- **Shift + drag** adds the tiles of the box to those selected.

With Shift or Ctrl, a click on an object stays with the tiles. Without
them, a click on an object selects the object and goes back to objects.

**Delete** removes the crossers of the selected tiles. If a tile of a
group or a feature is among them, Delete removes the whole group or
feature, as the Eraser does. The Delete of Aurora removes the tile
alone, and leaves the rest of the group. Moonglow does this when **Allow
editing tiles of groups and features** is on.

**Shift + right-click** steps the tile under the pointer through every
tile that fits: each turn of the tile, and then the turns of the next
tile. This is the order of Aurora, and Refine Tile steps in the same
order. Shift + right-click also works in object mode. It also works with
a tile brush in hand, on the ground where no object is, as in Aurora.
No menu opens then. Ctrl+C and Ctrl+V copy and paste tiles.

While Select Tiles is the tool in hand, the left group of the
**header** holds its commands. They take the place of the Show toggles,
Snap, Turn, Together, Onto Objects, and Stick to Ground of the Select
tool. The Show
toggles wait in **More**. The commands are these:

- **Refine Tile** (the sparkles; T).
- **‹ Appearance ›** (Previous Tile Appearance and Next Tile Appearance;
  Shift+N and N).
- **Rotate** (Rotate Tile; R; Shift + click or Shift+R turns
  clockwise).
- Three icons joined: **Cut Tiles**, **Copy Tiles**, and **Paste Tiles**
  (Ctrl+X, Ctrl+C, Ctrl+V). Paste waits until tiles of this tileset are
  copied. Then a click places them.
- **Delete Tiles** (the bin icon; Delete, and the X of the Eraser).
- The **Tile Properties** toggle.

These commands act on the selected tiles, as the items of the tile menu
and the keys do. Each is one step to undo. They are grayed when no tile
is selected. As the header gets narrower, they lose their words first.
Then they move into More, as the other controls of the header do. The
tools of the Tiles palette stay there too, as brushes to click tiles
without selecting them.

A right-click on a tile opens the **tile menu** while Select Tiles is on
or a tile brush is in hand. It has these items, in this order:

- **Put Down** and the name of the brush (with a brush in hand).
- **Next Tile Appearance**, **Previous Tile Appearance**, and **Rotate
  Tile**. They do what the tools of the Tiles palette with those names
  do. Each is one step to undo. While Select Tiles is on, their keys (N,
  Shift+N, and R) show at the right.
- **Shift Height…** and **Flatten Tiles…** (see [Tile
  Properties](#tile-properties)).
- In Select Tiles: **Fill Selected Tiles with** the terrain, tile, or
  group chosen last in the palette, **Fill Selected Tiles with Copied
  Tiles**, and **Select All Tiles** (Ctrl+A). See [Filling
  tiles](#filling-tiles).
- **Show Another Tile…**
  ([below](#another-tile-shown-as-settile-shows-it)), and **Stop
  Showing** where the tile that you clicked has another tile.
- The commands of the plugins for tiles.
- **Delete** (in Select Tiles).
- **Tile Properties**, last.

While the view shows other tiles in the area, the tile steps and **Shift
Height…** give way to a note. The menu then has no commands of the
plugins, no **Delete**, and no **Tile Properties**. The menu of the
ground has the note too, and no **Tile Properties**.

In Select Tiles, these items act on the selected tiles, each tile on its
own. This is as the three tools of the Tiles palette do when you click
them with tiles selected. With a terrain brush or a tile tool chosen,
they act on the tile that you clicked.

Without either, a right-click on the ground where no object is opens the
menu of the ground. This is as the menu of Aurora has Tile Properties for
a tile.

- With nothing selected, the heading **Tile (x, y)** is first. Then come
  **Next Tile Appearance**, **Previous Tile Appearance**, **Rotate
  Tile**, and **Shift Height…**. Farther down are **Paste**, **Add Light
  Here**, **Set Start Location Here**, **Test**, **Show Another Tile…**,
  **Stop Showing**, and the commands of the plugins for the area. **Tile
  Properties** is last.
- With objects or the start location selected, it is the menu of the
  selection. The commands of the tile are in a submenu named **Tile (x,
  y)**, in the group of **Add Light Here**. For the start location, the
  items of the selection are **Focus Selection** and **Adjust
  Location…**.

A right-click on an object opens the menu of the object.

**Tile Properties** takes Select Tiles, and puts a brush down. The tiles
that it was opened on are then selected. It shows the Tile Properties
panel of the Right Dock, and turns the header toggle of that panel on.

The Status Bar says why a step was refused. It does so in Select Tiles,
as it does with a brush: a note at the start of its hints.

### Filling tiles

You can fill the selected tiles with a terrain, a tile, a group, or the
tiles that you copied. This was requested by a builder. The selected
tiles can have any shape. To fill the whole area, select all of its
tiles first.

1. In the palette, choose the terrain, the tile (a picture in the
   Gallery), or the group to fill with. Turn a tile or a group with a
   right-click, as you do to place it. Moonglow keeps this choice after
   you put the brush down.
2. Choose **Select Tiles**, and select the tiles. **Select All Tiles**
   (Ctrl+A, or the tile menu) selects every tile of the area.
3. Choose **Fill Selected Tiles with** and the name of your choice in
   the tile menu, or **Edit › Fill Selected Tiles**. To fill with the
   tiles that you copied (Ctrl+C in Select Tiles), choose **Fill Selected
   Tiles with Copied Tiles**.

When the pointer is on the item in the tile menu, the view shows what
changes. The tiles that change have an outline. The tiles in the way
are red. One undo takes back the whole fill.

- **A terrain** fills as the terrain brush paints. Moonglow paints every
  corner of the selected tiles. The tileset chooses each tile, and the
  rules of the tileset apply. The tiles around the selection become the
  transitions, as when you paint with Shift + drag. The heights do not
  change, unless a rule of the tileset changes them. The corners at the edge of the area are painted too. Where no
  tile fits there, the corner keeps its terrain.
- **A tile, a group, or the copied tiles** is a block. Moonglow repeats
  the block over the selected tiles from their south-west corner. Where
  the selection ends, the last copies are cut. A group in a copy that is
  cut is left out, and the ground goes in its place. All the copies
  stand at one height: the median of the heights of the selected tiles,
  as Flatten Tiles finds it. The tiles around fit themselves to the
  block. The copied tiles keep their lights.
- A block repeats only if its opposite sides match. A tile with a road
  on its north side alone does not repeat north and south. Moonglow does
  not fill with it, and the Status Bar and the log say which sides do
  not match.
- Moonglow does not change the tiles of a group, unless **Allow editing
  tiles of groups and features** is on (Tools › Options › Area). It
  fills the other tiles, and the log says how many were kept and why.
  The tiles in the way flash red.
- The objects, the start location, and the lights that you placed stay
  where they are, as for every brush. To move the ground with what
  stands on it, use **Flatten Tiles…**.

### Tile Properties

While Select Tiles is on, **Tile Properties** is the lower section of
the Right Dock, under the Palette and the Preview. It takes the place of
the **Properties** of the objects, which every other tool shows there.
In a window less than 1400 points wide, it is a tab beside them. In an
area that you drag out into a window of its own, it is the right pane of
that window. Its header says what it shows: **Tile (4, 4)** or **6
tiles**. It follows the selection as you click and drag tiles. When no
tile is selected, it says how to choose some.

The **Tile Properties** toggle of the header hides the section and shows
it again. Moonglow remembers the setting. The Tile Properties item of
the tile menu always shows the section. There is no OK or Cancel: what
you change is written at once (below). **F6** stops at the section, after
the Palette. In the window of an area that you dragged out, F6 stops at
it after the view. F6 gives the keyboard to the first control of the
section. Tab continues through its controls.

Tile Properties shows the **variants**: every tile that fits the chosen
tile, as pictures. A frame marks the tile that is there now. The
variants do not show for a tile of a group or a feature, because such a
tile changes only with its group, unless the option above is on. If you
click another picture, Moonglow puts that tile there at once, as one
step to undo. The panel then shows the new tile.

With several tiles chosen, the panel shows the tiles that fit every one
of them ("Variant (48 fit every tile chosen)"). It frames the tile that
is there only where all chosen tiles have it, turned alike. A click puts
that tile in each chosen tile, at the height of each one, in one step.

If you make the Right Dock wider, the pictures fill it. The **Size**
slider beside the variants makes the pictures larger, so that you can
tell apart tiles that look much alike. It goes from 64 to 224 points,
and is 84 at first. Moonglow remembers it. Each picture has the name of
its model under it, on one line. Under the pointer, a picture that shows
smaller shows at its largest size beside the panel, never over the
pictures. The same model turned another way is listed again. Its picture
is turned in that way (seen from the south-west), and the turn is
written under its name. After you click one picture, the arrow keys move
among the pictures. Enter puts the tile that they reach there.

Above the pictures, under **Lights and Loops**, are the tiles' colors
**Main light 1** and **2** and **Source light 1** and **2**. Their
checkboxes **Animation loop 1** to **Animation loop 3** are there too.
Aurora shows them in the same way. A control is there for what the
model of the tile has:

- a light node named `<model>ml1` or `ml2`;
- a node `<model>sl1` or `sl2`, where the flame of a source light burns;
- an animation `animloop01` to `03`.

For what the model does not have, the control is grayed out, and a loop
is unchecked. The flags `MainLight1`…`AnimLoop3` of the tileset do not
tell this, because the tilesets of the game have them for every tile. If
Moonglow cannot find or read a model, it falls back on those flags:
every light and loop. Moonglow looks for the loops of a model in the
model itself, not in its supermodel, as the tile models of the game have
them.

With several tiles chosen, a control is there for what any of them has.
It shows the value of the first tile. A control that you change goes to
every tile that has it, even if you choose the color already shown. The
controls that you do not touch keep the value of each tile. Each tile
gets only what its own model has. A value already in the area for a
light that the model does not have stays as it is. **Defaults** puts
back the colors of the lighting scheme and the loops.

**Replacement texture** is under the Height. It is the Enhanced Edition
field `Tile_ReplaceTex`, which the window of Aurora does not have. A
mesh of the tile's model can be drawn with a texture named
`replace_tex`. The field names what that mesh is drawn with instead: a
row of `replacetexture.2da`. The field is there for a tile whose model has such
a mesh, and is grayed out for the other tiles. Of the game's own tiles,
only `tms01_c08_01` has one, and no tileset uses it. The field is for
your own tiles. It shows the row that the tile is drawn with. A tile
without the field draws row 0. The game reads the field as the row plus
one, and Moonglow writes it in that way. If the value of a tile is 0, or
is past the table, the field shows it in red, because the game crashes
when it loads the area. Verify finds such a tile: `tile-replace`.
**Defaults** leaves the field as it is.

Moonglow writes every change in Tile Properties into the tiles **as you
make it**, and the change shows in the area at once. This applies to a
light, a loop, the Height (each click of - or +, a number typed),
Defaults, and a replacement texture. Each change is **one step to
undo**, on every chosen tile. Edit › Undo names it Tile Properties. To
take a change back, use **Ctrl+Z**, because there is no OK or Cancel. A
height that you **drag** on its number is one step for the whole drag,
however many heights it passed through. Moonglow writes only the control
that you change. A control that you do not touch writes nothing. A value
that every chosen tile already has writes no step at all.

A tile put in from the pictures of the panel is a step of its own too.
That is a variant, a tile of All tiles, or the tiles turned by its Turn
(below). After any change to its tiles, the panel reads them again and
shows them as they are now. The change can be yours, an Undo or a Redo,
a brush, a paste, or a plugin.

**Height** (Moonglow's own) is the `Tile_Height` of the tiles, in the
height steps of the tileset. The meters are written beside it. **-** and
**+** (Lower Height and Raise Height) lower and raise the tiles by a
step. You can type or drag any number of steps, also below 0. Moonglow
sets the height on the tiles alone. No neighbor, corner, or terrain
around them changes. Thus a tile raised alone stands above the tiles
around it, with gaps between (to build up a single tile). The area view
draws the tile, its walkmesh, and what stands on it at that height.
What stands on a tile (an object whose position is over its square)
rises or falls with it, by the same distance.

The game stands a tile where its `Tile_Height` says, whatever the
heights of its neighbors. This was tested from 3 steps below 0 to 1000
above (5 km on the 5 m steps of Rural), with the walkmesh. Moonglow
takes values from -1024 to 1024.

With several tiles chosen at different heights, the field shows
**Mixed** until you set a value. Then all of them take that value. **-**
and **+** step from the height of the first tile. The height changes at
once, as a step of its own, as above. A tile of a group or a feature
changes height only when the whole group is chosen (in Select Tiles, all
of its tiles), so that the group stays whole. Otherwise the control is
grayed out, and says why under it: "(a group's tile, without the rest of
its group)". This does not apply when **Allow editing tiles of groups
and features** is on. The minimap shows the picture of a tile whatever
its height, as the minimap of the game does.

The height of a step comes from the tileset: the `Transition` in its
`.set`, which the game reads too. A custom tileset can use another value
than the tilesets of the game. If you change it, these things happen:

- Every raised tile of every area that uses the tileset moves.
- Players need the same `.set`.
- Tiles modeled for one step do not meet at another.

**Shift Height…** (Moonglow's own, made after a request from a builder)
raises or lowers tiles by a number of height steps, each tile from its
own height. It is in the tile menu (a right-click on a tile in Select
Tiles, or with a tile brush) and in the menu of the ground. It is also
in **Edit › Tile Heights › Shift Height…**, for the area shown last. Its window takes these values:

- **By**: steps up, or steps down below 0.
- **Tiles**: **Selected** (the tiles selected in Select Tiles, or the
  tile clicked) or **All** tiles of the area. With no tile selected, All
  is the only choice.

OK is **one step to undo**. What stands on the tiles goes with them, by
the same distance: creatures, doors, placeables, items, sounds, stores,
waypoints, encounters (their spawn points too), triggers (area
transitions too), and the start location of the module. An object
stands on the tile under it. If the object is past the edge of the
area, it stands on the edge tile nearest to it (an area transition drawn
along the edge). Each point of the outline of a trigger or an encounter
goes with the tile under it. Thus an outline across shifted and
unshifted tiles keeps to the ground.

As with Height, a shift of selected tiles fits nothing around them.
Steps (gaps) stay at the border of the selection, and the log and the
status line say so. If a shift would take a tile past the -1024 to 1024
steps that Moonglow reads, Moonglow refuses it and writes nothing. The
window says which tile and why. The game stands a tile at any height
tested, from 3 steps below 0 to 1000 above. A tile of a group shifts
only with the rest of its group, as for Height. The client of the game
draws a shifted area as before. Its lights and shadows are the same
(Rural and an interior, seen 3 steps up). Its tile border goes up or
down with it, as the **Tile Border** of the area view does.

**Keep connections** (made after a request from a builder) is a check
box under Tiles. Use it to keep the ground in one piece when you shift
selected tiles. It is off until you check it, and Moonglow remembers it
for the next time. You can check it only with **Selected**, and only
where the palette has Raise/Lower for the tileset. When it is on, these
things happen:

- Each corner of the selected tiles goes up or down by the steps. The
  slopes in the selection stay as they are.
- The corners around follow, as they follow Raise/Lower. No two
  neighboring corners are more than one step apart. Thus one step up
  makes the ring of tiles around into slopes, and three steps up change
  three rings of tiles. There is no limit, and the change stops at the
  edge of the area. The rules of the tileset apply too.
- A selected tile that still fits keeps its tile, its lights, and its
  look. The other tiles that change get tiles that fit, as a brush gives
  them.
- Each object on a tile that changes moves by the change of the ground
  under it. Moonglow reads the ground from the walkmeshes of the old tile
  and the new tile. Where a tile has no walkmesh, the object moves by the
  change of the lowest corner of the tile. Objects on the other tiles do
  not move. The start location of the module moves in the same way.
- Before OK, the view outlines the tiles that change, and the window
  gives their number. If a tile cannot change, Moonglow refuses all of
  the shift. The view shows the tiles in the way in the error color,
  and the window says why: for example, a corner below height 0, which
  Raise/Lower does not allow, or a tile of a group. OK is then not
  available.

OK is one step to undo, with the tiles and the objects. The log says how
many tiles around changed.

**Flatten Tiles…** (made after a request from a builder) brings the
selected tiles to one height and keeps them joined to the tiles around.
It is in the tile menu, under Shift Height…, and in **Edit › Tile
Heights › Flatten Tiles…**. It is available when tiles are selected in Select Tiles, and
only where the palette has Raise/Lower for the tileset. It has no key at
first. You can give it one (Tools › Options › Keyboard).

- **Height** has the median height of the selected tiles at first. The
  height of a tile is its lowest corner. With an even number of tiles,
  Moonglow uses the middle height that moves fewer corners. If the two
  move the same number of corners, it uses the lower one. You can type
  another height.
- **Tiles** gives the number of selected tiles, how many Moonglow can
  flatten, how many it keeps, and how many tiles change in all.

Every corner of the selected tiles goes to the height. No corner outside
the selection moves. The tiles around can get other tiles (a slope, for
example), but their outer corners stay. Thus they keep their other
connections. A tile cannot be flattened if one of these is true:

- A corner of the tiles around is more than one step from the height.
- A rule of the tileset would change a corner of the tiles around.
- No tile fits, or a tile of a group would change.

Moonglow then flattens the tiles that it can and keeps the others. Before
OK, the view outlines the tiles that change and shows the tiles in the
way in the error color. After OK, the tiles in the way flash red, and
the log and the Status Bar say how many tiles Moonglow kept and why. For
example: "Flatten Tiles: 14 of 18 selected tiles at height 2, with what
stands on them; 4 kept (a corner of the tiles around is 2 steps lower)".
A group selected whole keeps its tiles. If Moonglow can flatten no tile,
OK is not available.

What stands on the tiles moves as with Keep connections: each object by
the change of the ground under it. OK is one step to undo, with the
tiles and the objects.

**All Tiles (Ignore Fit)** is Moonglow's own. It is off until you check
it, and it stays on while the same tiles stay selected. It shows every
tile of the tileset in place of the variants, in the order of the
tileset, with the pieces of groups too. It has **Turn** (0°, ↺90°,
↺180°, ↺270°) and the same **Size** slider. Moonglow draws only the rows
in sight, however many tiles the tileset has. Thus a hak tileset of
1,872 tiles shows as readily as a tileset of the game.

Its **search** narrows the pictures to the tiles whose model name, or
number in the tileset, has what you type (`a04`, `117`). The count says
how many of all tiles match. Escape in the search clears it. When you
scroll the panel to its end (with the wheel over the rows above the
pictures), the panel shows only the switch, these rows, and the
pictures. **Expand**, beside the switch, shows only these from then on,
and hides the lights, the height, and the textures. **Collapse** shows
the whole panel again. With the switch off, or with a tile of a group
selected, the panel is whole. Moonglow remembers the choice until **View
› Reset Layout**.

If you choose a Turn, the chosen tiles turn at once. Each keeps its own
tile and its lights and loops. Each lies as the Turn says, and goes in
as it is, whether it fits its neighbors or not. None of the neighbors
changes. Each Turn that you choose is one step to undo. The pictures
show the tiles turned in that way.

If you click a picture, Moonglow puts that tile in the chosen tiles as it
is, turned in that way, at the height that they have. This happens
whether it fits its neighbors or not. None of the neighbors changes,
as when **Exact Tile** puts a tile in. It is one step to undo, and the
panel shows the new tile. Moonglow chooses its lights afresh. Its doors
come and go. What stands on it moves with a new height, as above.

With the switch off, the variants are only the tiles that fit, as
usual. Next Tile Appearance, Previous Tile Appearance, and Rotate Tile
only ever give a tile that fits. The switch does not apply to a tile of
a larger group or a feature, unless the option above is on. A group of
one tile (a staircase of Fort Interior) changes or turns as any tile
does. After you put in a piece of a group alone, Moonglow takes it for
what is left of a group. As said above, only the Eraser or the option
changes it.

### Another tile shown, as SetTile shows it

You can see what the `SetTile` of a script would make of a tile (a
building that goes up, a wall that falls). Right-click the tile, and
choose **Show Another Tile…**. It lists every tile of the tileset of the
area, as All tiles in Tile Properties shows them. Click one, and the
view shows it there at once, with its lights, its grass, and the edge of
the area. **Turn** and **Height** lay it as you set them.

The area does not change. None of this is in the files of the area, in
Undo, or in what Test Module runs. The shown tile is gone in these
cases:

- when Moonglow closes;
- when the area is closed;
- when the area is read again (Reload Resources);
- when the area is resized, rotated, or given another tileset.

When the area is read again, resized, rotated, or given another
tileset, the Log says so.

A read-only area can show other tiles too. They are all of the area's
own tileset.

While an area has shown tiles, a bar over the view says how many.
**Show them** hides them and shows them again. **Clear** forgets them
all. **Stop Showing** in the tile menu forgets one. While they show,
nothing is painted. The tile brushes, paste, the tile steps, Shift
Height, and Tile Properties wait until you hide them. You can place and
move objects as usual. Objects stand on the area's own ground. Objects
under another tile stay where they are, so some can be inside it or in
the air. The grid, the marker of the start location, and what the
Status Bar says of the tile under the pointer are the area's own too.

**Copy as SetTile** puts on the clipboard the script lines that set the
tiles. With several tiles, the command is **Copy as SetTileJson**. The
lines include the lighting, worked out again, and the grass and the
border where the tiles have them. The lines change
`GetArea(OBJECT_SELF)`, the area of the object that runs the script. If
that is not the area to change, put another area there. The lines leave
the animation loops and lights as each tile has them. The copied lines
set none of them, so you add `SetTileAnimationLoops` and the others
yourself.

### A tile's textures

Three places list the textures that the model of a tile draws, as the
game finds them:

- Tile Properties. The list is folded under **Textures of** the model
  until you open it.
- The view of a tile.
- The **Textures** panel of the tileset editor (Tools › Tilesets), for
  the chosen tile.

The heading says how many textures there are and how many are missing.
With several tiles chosen in Tile Properties, the list is that of the
first tile. A variant that you put in shows its own list at once. Each
texture has a small picture. For a PLT, the picture is in its first
colors. For a cube map, it is the first face. Each texture also has
these:

- Its **name**, with **Copy** beside it. A right-click on the name also
  offers to read as text the material (`.mtr`) that the texture is drawn
  through, and its `.txi`. **Open in Moonglow Viewer** on that menu
  shows the texture in Moonglow Viewer. **Copy All Names** on that menu
  copies the names of all the textures in the list, one on each line.
  For a name longer than 16 characters, the
  list says the name that the game reads (its first 16 characters).
- What the file is:
  - **DDS**, **TGA**, or **PLT**;
  - its size in pixels;
  - how it is kept (**DXT1**, **DXT5**, **BC5**, **uncompressed**,
    **24-bit**…);
  - its size on disk;
  - **where it comes from** in the load order: **Game data**, **Hak:**
    and its name, **Override folder**, **Development folder**, or
    **Module**. On hover, the label of the layer shows as `mg which`
    prints it.

  **TXI** says that the texture has one. A DDS beats a TGA of the same
  name within the folders, within the haks, and within the archives of
  the game, in turn, as in the game. A texture whose TXI has the
  rippling procedure (`proceduretype arturo`) and is not shiny water is
  the exception: the game reads its TGA wherever the TGA is, over any
  DDS. The game's lava, `tde01_lava01`, is one of these.
- What draws it, one line for each way:
  - As which slot of which mesh nodes: **diffuse**, **normal**,
    **specular**, **roughness**, **height**, **illumination**, or
    **texture6** and on for a custom shader. The line also says through
    which material. That is the material that its `materialname` names.
    If there is none, it is a material named like its bitmap, whose
    textures stand in, slot by slot, for the mesh's own textures. A
    bitmap replaced in this way is listed as **not drawn**.
  - The **environment map** that the TXI of a texture names. `default`
    is the `EnvMap` of the tileset, or else `chrome1`. The
    `bumpyshinytexture` of water is listed too.
  - The **particles** of an emitter, and the models that it throws.
  - The **lens flare** of a light.

  On hover, the list shows every node and where the materials come
  from. The tileset's own `EnvMap` is listed too: it is what the meshes
  reflect where their textures name no environment map.
- **Missing**, in red, with a mark in place of its picture: ...: the model draws the
  texture, and no DDS, TGA, or PLT of the name is anywhere in the load
  order.

The list leaves out meshes that the model does not draw (`render 0`). It
also leaves out the walkmesh, because a `.wok` is not drawn. It leaves
out the doors on the door hooks of the tile, because they are door
objects of their own. Their textures are on the Visuals page of the
door. The tileset editor reads the model from the game data, as its
Preview does (the module's haks, override, development). It does not
read a model that is only beside the `.set`.

**Edit › Resize Area…** grows or shrinks the area at its north and east
edges, as Aurora does. It can also do this at the two edges that you
choose there: east and south, south and west, or west and north. What
is in the area keeps its place against the two edges that stay. The
objects stay on the tiles they stood on, those on the area's edges too
(a door in an outer wall). The area's coordinates start at its
south-west corner, so rows that come at the south move everything
north in them, 10 m a row, and columns at the west move it east. The
view moves with them, so the tiles you were looking at stay where they
were on the screen, on **Undo** and **Redo** too. When the area shrinks, the objects on the tiles
that go are deleted with them, as in Aurora, doors on their door hooks
too. An object on the line between two tiles counts as on the tile
north or east of it. So an object on a new north or east edge is
deleted, and one on a new south or west edge stays. The log says how
many objects were deleted, and **Undo** brings them back. The module's
start location, if it is in the area, moves with its tile too. If its
tile goes, it stays where it was, and the log asks you to place it
again. **Edit › Rotate
Area…** turns the area by 90° steps, with its objects.

**Edit › Change Tileset…** lays the area anew in another tileset. It
keeps all the rest of the area: its objects, sounds, lighting,
variables, scripts, and size. Choose the tileset. Below it, the window
lists each terrain and crosser of the area, with the terrain or crosser
of the new tileset that it becomes. That is the one with the same name,
where the new tileset has it (Grass, Water, Road). Otherwise it is the
Default terrain of the new tileset, and no crosser. You can choose
another one for each.

Moonglow then paints the layout in the new tileset as you would paint
it. The placement rules of the tileset fit the tiles around. Moonglow
paints the terrain, the heights, and the crossers, as far as the tiles
of the tileset fit them. It paints heights where the tileset has height
transitions. Where it has none, the area is flat. The log says these
things:

- what Moonglow could not lay;
- the groups of the old tileset (buildings and other set pieces), which
  Moonglow lays as plain terrain;
- the doors that it changed. The doors on the door hooks of the old
  tiles go, and the new tiles bring their own doors, as painting does.

The change is one step, which **Undo** takes back. To try a tileset and
keep the area as it is, copy the area first (**Edit Copy…** in the
module tree), and change the copy.

**Build › Area Statistics** counts the tiles and objects of the area,
and the memory that its models take. It shows them in the **Resources
Used** tab of the Bottom Dock
([Build and test](09-build-and-test.md#area-statistics)).

## Claimed and protected areas

Some projects keep a [claims table](03-modules.md#claimed-areas). In such
a project, an area that another builder claimed says so above its view,
and above its Properties. It says who claimed it, and since when. Its
changes are either refused, or asked about before a save writes them.
They are refused when the project keeps the areas of others read-only.

A read-only area is there to look at. You can move about it, select its
objects, and open their Properties. But its tools are off:

- A drag selects or moves the camera. It moves no object.
- There are no rings, arrows, or scale handle.
- Delete, Q, E, and G do nothing.
- Paint and Select Tiles are grayed.
- Moonglow does not place the blueprints, tiles, and pastes of the
  palette. If you drop one on the area, the log says so.
- Its menu starts with a note that says why it is read-only. Then it has
  **Preview**, **Open in Moonglow Viewer**, **Find in Palette**, **Go to
  Destination**, **Go to What Leads Here**, and **Focus Selection**,
  where they apply. A right-click on the ground adds **Show Another
  Tile…** and **Stop Showing**. **Properties** is last.
- The menus of its objects in the module tree and the Outliner have no
  **Adjust Location…**.

Its Properties and those of its objects are gray, with **Close** in
place of OK and Cancel. Moonglow drops what you type in them. Their
Variables… button is off. You can still move the start location of the
module there, because it is the module's, not the area's.

An unclaimed area says so too, where the project warns of unclaimed
areas, with **Claim This Area** beside the message. The tab menu of the
area and its menu in the module tree have **Claim This Area** or
**Release Claim**. These commands write the table.

A merged (or protected) area says that its Tag and ResRef are kept. If
you change either one, or delete the area, Moonglow
[asks about it first](03-modules.md#protected-areas), and offers a copy
instead.

## Area Properties

To open Area Properties, right-click the area in the module tree and
choose **Properties**. You can also click **Area Properties** on the
header of the viewer. Its pages are a rail of icons at its left. The
tooltip of each icon names its page. The pages stand one after another
on one scroll, as the pages of a blueprint do
([the editors](05-blueprints.md#the-editors)). A page that you click on
the rail comes to the top. **OK** and **Cancel** are at the right end of
its header. The header shows the name and ResRef of the area.

- **Basic**: the name, the tileset (fixed once the area is made), and
  the size.
- **Visual**: the lighting scheme, day and night (or always one), the
  colors of the sun and moon, the fog colors and amounts, and shadows.
  Shadows are those of the sun and of the moon, and how dark they are.
  The view draws them (see **Shadows** above). The page also has the
  skybox, and the chances of lightning, rain, and snow. These are what
  the Customize Environment of Aurora sets. The page lists the schemes in
  as many columns as the page is wide. Once you click a scheme (or reach
  it with Tab), the arrow keys choose another one:
  - Up and Down go down the columns.
  - Left and Right go to the column beside.
  - Home and End go to the first and the last scheme.

  Under the schemes are these:
  - **Copy From Area** gives this area what the Visual page of another
    area holds: its lighting, fog, shadows, sky, and weather. It is one
    step that you can undo. The tiles' own lights stay as they are.
  - **Saved Lighting** keeps the settings of this page under a name
    (**Save This Lighting…**), with the colors of the lights of the
    area's tiles. It also gives lighting kept in this way to this area:
    its settings. The lights of the tiles stay as they are, unless
    **Tiles' Lights Too** is checked in the menu. That item starts
    unchecked each time Moonglow starts. If it is checked, Moonglow picks
    the main and source lights of every tile at random from the kept
    colors. The colors used most are picked most often, as a lighting
    scheme picks them from its own colors. The saved lighting is yours,
    from any module. Moonglow keeps it as small files in its data folder
    (`lighting`), which are easy to share. `mg areas --lighting` gives
    them from a terminal. Lighting kept by Moonglow 2.13 or older has no
    colors of tiles. The same menu has these items:
    - **Rename**.
    - **Delete**. **Undo Delete** there puts back the last one deleted.
    - **Make a Lighting Scheme**. It makes the lighting into a scheme of
      the module's own: a row of `environment.2da` added where you
      choose. You can choose the module's own table, a copy of the
      game's table in the module, the table of one of its haks, a hak
      open in the hak editor, or a file. The row opens in the 2DA editor,
      where you can look at it and save it. After you save it there (the
      hak's own Save then writes the hak) and use **Tools › Reload
      Resources**, the scheme is listed with the schemes by its label. It
      has no talk-table name. The game's `SetAreaLightingScheme` takes
      its row. A scheme has no sky box or fog distance. When you choose
      it, Moonglow sets those back to none and 45 meters.

  With several areas edited together, both Copy From Area and Saved
  Lighting give each of the areas the lighting.
  - **Sky Box** shows each sky as a picture beside the row of the list
    that the pointer rests on. Its **Gallery…** opens **Select Sky Box**.
    This window shows every row of `skyboxes.2da` as its day sky, seen
    from the ground toward the horizon, as the area view draws it.
    **(None)** is an empty tile, and a row that names no sky (a hak's
    reserved row) shows "No picture". Beside them, the window shows the
    chosen one at dawn, day, dusk, and night. Click one and then **OK**, or
    double-click it, or press Enter. This gives the sky to the area, and
    to each area edited with it, as one step that you can undo. **Cancel**
    or Escape leaves the sky as it was. The Sky Box of Aurora is a plain
    list.

    The list and the window show the rows that Aurora lists, sorted by
    name as Aurora sorts them ((None) among them): each row with a name
    or a label, with a sky or not. They do not show a row
    whose label is `****` or empty and that has no name, as the padding
    rows of a hak's `skyboxes.2da`. If the sky box of the area is such a
    row, the list shows its number, for example **(7)**, and the area
    keeps it until you choose another.
- **Grass**: the grass that the area grows, by surface material (see
  [Grass](#grass)).
- **Audio**: day and night ambient sounds and their volumes, music,
  battle music, the sound effects of the environment, and the playing
  delay of the music in seconds, as Aurora shows it. The file keeps
  milliseconds, so 90 is stored as 90000. A delay that is not whole
  seconds shows its whole seconds (47500 as 47) until you change it.
- **Events**.
- **Advanced**: the tag, the loading screen, and Variables. It also has
  flags such as interior, underground, natural, no rest, and PvP. It
  has **Shader Flags**: the area flags past those three, which custom
  shaders read from their `areaFlags` uniform. They do nothing with the
  stock shaders. Each bit means what the shader of a hak makes of it.
- **Variables**: the local variables of the area, edited in place. The
  Variables button of the Advanced page opens the same variables.
- **Comments**.
- The **Variables** of an area are kept in its GIT, where the game reads
  them (the `GetLocalInt` of a script on the area). The game does not
  read variables written into the ARE of an area, so a script reads them
  as 0. When you open the Variables of the area, Moonglow moves them to
  the GIT. This is one step to undo. If a variable of the same name is
  already there, it keeps its value. **Verify Module** lists the areas
  that still hold variables in their ARE.

  The `tdod_wallpaper` of an area (`"#rrggbb"`, with a color swatch in
  the Variables window) is the color that the scripts of The Domains of
  Dread give its wallpaper when a player enters. They use
  `SHADER_UNIFORM_1` of `SetShaderUniformVec`, which the shader of the
  wallpaper materials reads as `scriptableVec1`. With **Shaders** on, the
  view draws the wallpaper of the area in that color. The other script
  uniforms (`SetShaderUniformFloat`, `SetShaderUniformInt`,
  `SetShaderUniformVec`, which the custom shaders of a module read as
  `scriptableFloat1` to `scriptableVec16`) are zero in the view, because
  no script runs in the editor.

### Grass

The game grows grass on the walkmesh faces of the tiles of an area, by
their surface material (a row of `surfacemat.2da`). The grass of the
tileset (its `[GRASS]` section: a texture, density, height, and colors)
grows on **Grass** faces (material 3). An area can turn it off. An area
can also grow grass of its own on any material: on Grass in place of the
grass of the tileset, or on dirt, sand, snow, even the wood floor of an
inn. These are the values that the game's `SetAreaGrassOverride` and
`SetAreaDefaultGrassDisabled` set while the game runs. The Grass page
sets them from the start. The area view grows them as you change them.
While you drag a value or pick a color, the view grows them as you go.
Each change is one step to undo.

- **Grow the tileset's grass on Grass faces**: When this is off, the
  grass of the tileset is gone (`SetAreaDefaultGrassDisabled(oArea,
  TRUE)`). Under it, the page shows what the tileset grows, with the
  picture of its texture beside it. For a tileset without grass (an
  interior), the page says so.
- **The Area's Own Grass**: a box for each material with grass of the
  area's own, and **Add Grass to…** for another material. The new grass
  starts as the grass of the tileset. The list of **Add Grass to…** has
  the materials of the area's tiles first, with the most of the ground
  first. Rest the pointer on one to see how many square meters of the
  walkmesh faces of the tiles are of it. Then come the other materials,
  dimmed. Grass on a material that no tile has grows nothing, and its box
  says so. Each box has these:
  - The **Surface Material**. A material that already grows the area's
    grass is not offered twice.
  - The **Texture**: a ResRef, with its picture beside it. The textures
    of the game are four tufts, two by two: `grass`, `ttz_grass`.
  - The **Density**: tufts to a square meter of the faces.
  - The **Height**: in meters.
  - The **Ambient Color** and **Diffuse Color**: the light that the
    grass takes, as for the tileset's colors.
  - **Remove**.

**Where it is kept.** The grass is kept in the GIT of the area
(`area.git`), in its `AreaProperties` struct. The game reads it there
when the module loads. The game does not read the same fields in the
ARE. Moonglow's engine test `engine_grass` saves a game on the server
and reads them back:

| Field | Type | |
|---|---|---|
| `GrassDefDisabled` | BYTE | 1: the tileset's grass is off |
| `GrassOverrides` | struct (id 101) | holds `GrassOvrList` |
| `GrassOvrList` | list of structs (id 0) | one for each material |
| `GrassMaterialId` | BYTE | the surfacemat.2da row |
| `GrassTexture` | CExoString | the texture's ResRef |
| `GrassDensity`, `GrassHeight` | FLOAT | as on the page |
| `GrassAmbientX`, `Y`, `Z` | FLOAT | the ambient color's red, green, and blue, 0 to 1 |
| `GrassDiffuseX`, `Y`, `Z` | FLOAT | the diffuse color's |

**Aurora loses them.** When you save an area in Aurora (any change to
it, then File › Save), Aurora writes it without `GrassDefDisabled` and
`GrassOverrides`. The area then grows the grass of the tileset again,
and none of its own. After a module has been through Aurora, set the
grass again in Moonglow, or keep it in a script (below).

They are not local variables, so a script cannot read them. A script
that changes grass while the game runs calls `SetAreaGrassOverride`,
`RemoveAreaGrassOverride`, or `SetAreaDefaultGrassDisabled`. What it
sets lasts in a saved game, which keeps it in the same fields. The
module starts again with what the GIT holds. A server can keep grass
settings of its own (in its database, for example). It then applies them
in the OnEnter of the area or the OnModuleLoad of the module, over what
the GIT holds.

From the command line, `mg areas` sets them on many areas at once:

- `--grass Dirt:grass:3:0.5:0.5,0.6,0.3`. The parts are the material (by
  number or by surfacemat.2da label), the texture, the density, the
  height, and then the ambient and the diffuse colors. You can leave out
  the colors.
- `--remove-grass Dirt`.
- `--tileset-grass no`.

Moonglow draws the grass closely enough that you can judge an override
by it. The size of a tuft, the density, and the colors match the game
near its camera. Its tufts gather in clumps with bare ground between
them, as the tufts of the game do. On average, they are as dense as the
Density says. There is a clump to every 5 square meters or so, and its
tufts are within 1.4 m of its middle. Sparse grass has a tuft or two in
a clump.

### Several areas together

**Edit › Edit Areas Together…** opens **Edit Areas Together** in a tab
of its own, which can go to a new window. The right-click menu of an
area in the module tree also has the command. The command puts the tool
in front and gives it the keys. At the top of the tool are **Open in
Tab**, **Cancel All**, and **Close**. Beside them, the tool says how many
areas are checked ("3 areas checked"). At the right end of that row,
**Move to Right Dock** moves the tool into a section of the Right Dock,
and there **Move to Tab** moves it back. The command opens the tool
where you put it last ([The docks](02-main-window.md#the-docks)). A rail of pages at its left has **Areas**, which lists
the areas of the module for you to check. The rail also has the pages
that edit them (below). You can narrow the list in these ways:

- by a name or ResRef;
- by tileset;
- by kind: interior or exterior, above or under ground, natural or
  artificial;
- by what the areas hold (**Holding**):
  - **Music**: the areas that play it by day, by night, or in battle.
    The music is a row of `ambientmusic.2da`, named as the game names
    it.
  - **A variable**: by name, and with a value if you type one
    (`tdod_rental`, `kz_* = 1`). `*` works as in tags, and case is
    ignored.
  - **A field's value**: a field of the area, or of its sounds and
    music, by label and value (`MusicDay = 57`, `Fog* = 0`,
    `OnEnter = kz_*`).

Moonglow reads what the areas hold as it is now, with unsaved changes
too. **Check Shown** checks the areas that the filters leave. **Uncheck
Shown** unchecks them. **Uncheck All** unchecks every area. **Choose N
Areas…** in Advanced Search opens the section with the areas of what it
found checked (an area with a creature of a class, an item property…).

**Save Set** keeps the checked areas under a name, which you type beside
it. Moonglow keeps the set for this module, in `area-sets` in its data
folder. The set is a small JSON file, which you can share or write by
hand: `{ "module": "krezk", "areas": ["kz_square", "kz_inn"] }`. **Check
a Set…** checks the areas of a set again. **Delete Set** deletes the set
whose name is typed.

The section can have the keys. It is then outlined in the accent color.
A click in it gives it the keys. A click anywhere else, Properties too,
takes them. While the section has the keys:

- **Up**, **Down**, **Page Up**, **Page Down**, **Home**, and **End**
  move the chosen row in the checklist.
- **Space** checks the row.
- The Status Bar shows these keys only while the list has rows and the
  keys.
- **Enter** is Open in Tab, on the Areas page only.
- **Escape** is Close. It is never Cancel All: Escape leaves, and what
  was set stays.

In a field, **Enter** commits it. On a shared page, Moonglow sets the
change on each area, and the section stays. **Escape** in a field gives
up the field only. Press **Escape** again to close. When you open
another module, Moonglow closes the section and forgets its checks.

**Open in Tab** is enabled when two or more areas are checked. It opens
one Area Properties for the checked areas, as a tab or a window with OK
and Cancel. It shows the first of the areas. With several areas chosen
in the module tree, **Edit N Together** there opens the same tab
directly.

The pages **Visual**, **Grass**, **Audio**, **Events**, **Advanced**,
and **Variables** of the section edit the same checked areas at once,
as you change them, without that tab. Each change is one undo step.
**≠** after the label of a field, or before a group of choices, marks
what the areas differ in. A screen reader says it as "mixed". Where the
dock is too narrow for the labels and fields of a page side by side,
each field goes under its label. If the Area Properties of any of the
checked areas is open, a shared page says so and offers **Show It**.

These rules apply in the tab and on the pages of the section:

- A change is set on each area, as one step that you can undo. This
  applies to the lighting scheme (the tiles of each area get its
  lights), and to the environment, fog, weather, day and night, the
  ambient sounds and music, the event scripts, the check modifiers,
  player vs. player, the loading screen, and No Rest.
- **Copy This Page to Every Area** is at the top of each page. It sets
  what the page shows (the values of the first area) on all the other
  areas, whether you changed them here or not. Use it to make the areas
  alike in what they already have. On the Visual page, an area whose
  lighting scheme was another one also gets the lights of its tiles from
  the scheme of the first area, as choosing the scheme gives them. The
  lights come from the game's data, which the colors of the scheme come
  from. An area with the same scheme keeps the own lights of its tiles.
- **Loading Screen** (on the Advanced page, and on the Area Transition
  page of a door or trigger) shows the picture of the chosen screen
  under the list. It shows the picture of each screen when the pointer
  rests on its name in the list. Moonglow puts the picture together as
  the loading screen panel of the game (`pnl_loadscreen`) lays out the
  texture. If a hak has its own panel, laid out in another way (a wide
  texture in three parts, for example), Moonglow follows it. If the
  texture of a screen is not found, the screen shows the small preview
  that Aurora shows (`NAMEs`), where there is one.
- Interior, natural, underground, and the shader flags change alone.
  Each area keeps its other flags.
- **Variables**: the variables that you add or change are set on each
  area. Those that you delete are deleted from each area. Each area
  keeps its other variables.
- **Grass**: if you turn the grass of the tileset off or on, Moonglow
  sets that on each area. The grass of a material, added, changed, or
  removed, becomes the grass of that material in each area. Grass that
  an area already has for that material changes in place. Copy This
  Page to Every Area gives the areas the grass of the first area as it
  is.
- Names, tags, and comments belong to each area, and the pages do not
  offer them.

**Cancel All** takes back every change that the pages of the section
made since the areas were last checked, as one step. **Edit › Redo**
brings them all back, and Undo takes them again. Cancel All never takes
back a change that the section did not make. It goes back only as far as
the last change made elsewhere: in a tab, a window, or the view of the
area. A change of the section that you took back yourself with Undo
stays taken back. Thus Cancel All takes the run of the section's own
changes on top of the history.

Cancel All is disabled, and its tooltip says why, in these cases:

- nothing was changed here since the areas were checked;
- an Undo or another change came after the changes of the section.

A field that you are typing in counts. Cancel All sets its text and takes
it back with the rest. Checking or unchecking an area starts again.

To give every underground area the same music: choose Underground in the
Areas page, click Check Shown, then go to Audio. From the command line,
`mg areas` does the same (see [Command-line tools](11-command-line.md)).

## Static placeables, many at once

The game merges the **static** placeables of an area into its tiles when
the area loads. Thus they cost less to load and draw than dynamic ones.
The right-click menu of an area in the module tree has **Placeables ›
Make Placeables Static**. With several areas chosen there, it does the
same on all of them. The menu of the **Areas** group has **Make
Placeables Static in Every Area**. Each command sets Static on the
placeables that lose nothing by it, as one step that you can undo. The
log says how many placeables the command made static, how many it left,
and why. The command leaves placeables dynamic when they:

- are **Useable**;
- are tilted, scaled, or moved by a visual transform (a static
  placeable has none);
- have a script, a conversation, a trap, or an inventory, or an
  animation switched on (a lit torch). A static placeable plays no
  animations and cannot be destroyed;
- have saved shader parameters (Properties › Visuals), which a static
  placeable does not show;
- are lights that Custom Light made, and that flicker (its **Flicker**).
  A static placeable does not flicker;
- have local variables. Scripts set and read them (a lore stone, a lamp,
  a workbench), and a static placeable does not show what they do to the
  placeable. The server keeps a static placeable as an object, which a
  script finds by its tag, with its variables. But the server makes it
  Plot, and players see it as part of the tiles. If it is lit or put
  out, opened, or destroyed, it stays as it loaded. The log names each
  placeable kept for its variables;
- or the [project file](03-modules.md#the-project-file-moonglowtoml)
  says so (`[make_static]`). The project file names their tags or
  blueprints, and which variables count. All variables count, unless it
  names them. The variables of a tint, `tdod_tint…`, always count
  ([Tint](05-blueprints.md#the-editors));
- have a tag that one of the module's scripts names. That is the tag
  written in a script as text (`GetObjectByTag("GATE_LEVER")`, a
  constant `"LAMP_01"`). The script can destroy, animate, or make usable
  such a placeable. The log names the script and the line. Tags compare
  exactly, as the lookups of the game do.

Moonglow cannot see some tags: a tag that a script makes up as it runs
(`"LAMP_" + IntToString(n)`), or a tag named only in a compiled script
with no source (a hak's script). Name such tags in `keep_tags` in the
project file, or make the placeable dynamic again from its menu in the
area view. **Placeables › Make Placeables Dynamic**, on the same menus,
clears Static on every placeable of the area or the module. From the
command line, `mg areas --static-placeables` and `--dynamic-placeables`
do the same.

## Area sounds

With **Play Placed Sounds** on, the placed sound objects play as you move around.
A sound plays at full volume within its minimum distance. It fades to
nothing at its maximum distance. Each sound repeats, loops, or plays
once, as set. **Play Ambient Sound** and **Play Ambient Music** play the ambient sound and the
music of the area, by day or night, as the view shows. Tools › Options ›
Sounds sets which ones play when an area opens, and the volume of the
music.

The game is stricter than Moonglow about what a sound can be:

- The music of an area is a `.bmu` holding MP3, with the `BMU V1.0`
  header or without it. It can also be the MP3 inside a WAVE that some
  tools write. A WAVE of PCM renamed to `.bmu` stays silent in the game.
- An ambient sound is a `.wav` holding a PCM or ADPCM WAVE.

Moonglow plays some files that the game does not play, and says so in
the log, once for each file:

- a WAVE as music;
- a music track that exists only as `.wav`;
- MP3 under `.wav` as an ambient sound, or a WAVE under `.bmu`;
- a sound that exists only as `.bmu`.

A placed sound, and the sound of a Play button, is a `.wav` holding a
WAVE, or MP3 behind the `BMU V1.0` header. MP3 without the header is
silent, and Moonglow says so too. A positional sound in the game plays
no stereo WAVE. Make it mono, or make the sound area-wide.

[Verify Module](09-build-and-test.md#verify-module) says the same of the
music and ambient sounds of every area, and of every placed sound
(`sound-silent`).

## Making tilesets

**Tools › Tilesets** edits the `.set` file of a tileset. **New
Tileset…** starts one. **Open Tileset…** opens one: a copy of a game
tileset, or one that you are making beside its models. A tileset of the
game or of a hak that you open from the Resources panel is only for
looking at, as its text. An edit changes only the lines that it is
about, so comments, order, and spacing stay.

The **header** of the editor holds these:

- the five pages as a switch: General, Terrains and Crossers, Painting
  Rules, Tiles, and Groups;
- **Save** (the file of the tileset);
- **Make Palette**, **Check**, and **Render Minimap Pictures**;
- at its end, **OK** (save and close) and **Cancel** (close as last
  saved). Cancel asks first about unsaved changes.

Where the editor is narrow, the buttons show only their icons. Then they
go into **…** (More). The switch and Save go last. **Undo** and **Redo**
are those of the Top Bar. They take the steps of the tileset while the
pointer is over the editor or its panels, or when you worked in the
editor last. Ctrl+Z and Ctrl+Y do the same. When you save the module
(Ctrl+S), Moonglow saves the open tilesets too. If you close a tileset
with unsaved changes, Moonglow asks first.

Beside the editor, the **Right Dock** holds **Preview** over
**Textures**.

- Preview draws the chosen tile as a diagram:
  - the terrain and height of each corner, at its corners;
  - the crosser of each edge, at its sides;
  - in the middle, the name of the model, its orientation, and its
    doors. The name is red where the game data does not have the model;
  - each door, in a sentence under the diagram ("Door 1:
    doortypes.2da row 0, at (-0.58, 3.00, 0.20), turned 270°");
  - where the panel is tall enough, the model in 3D under the diagram.
    It is paused at first. Its own Play animates its water and emitters,
    and Pause stops them.

  The icon at the end of its header opens the model in a tab of its own.
- Textures lists what the model draws, one row for each texture. A row
  is red where the texture is missing. A click chooses a texture and
  shows its Copy. Its tooltip shows its picture, its file, where in the
  load order it comes from, what draws it, and through which materials.
  A right-click views its material or TXI, or copies its name
  ([A tile's textures](#a-tiles-textures)).

The **Outliner** lists the parts of the tileset: General, Terrains,
Crossers, Primary rules, Secondary rules, Tiles, and Groups, each with
its count. The arrow of a group opens it. A click on a row goes to its
page and row, and chooses the tile or the group. Its keys are those of
the other Outliners. F6 reaches it.

The Status Bar counts the tiles, groups, terrains, and crossers. Their
tooltip shows the path of the file. The Status Bar also says the keys.
On Tiles, it says: Click Choose a tile, and Ctrl + F Find, with the
pointer over the page. Ctrl+S is the Save of the module. With no module
open, it saves nothing. The Save of the header saves the tileset only.
A floating tileset brings its panels into its window.

The pages:

- **General:** the name, the name that players see, the height step,
  the border, default, and floor terrains, interior, height transitions,
  and grass.
- **Terrains and Crossers:** the lists, and **Add Terrain** and **Add
  Crosser** by name. **Rename…** beside a terrain or crosser renames it.
  Every place where the file names it follows: the corners of the tiles
  (for a crosser, their edges), the general border, default, and floor
  terrains, and the painting rules. This is one step to undo. Moonglow
  refuses these names, and says why: a name that another terrain or
  crosser has, a name with a space, or a name longer than 16 characters
  (a palette names it as a ResRef). Areas name tiles by number, so they
  need no change. When you save the file, the palette beside it
  (`<tileset>palstd.itp`) follows the names changed since the last save.
  The rest of the palette stays as it was.
- **Painting Rules:** the primary and secondary rules. A primary rule is
  what the terrain brush changes beside the corners that it paints. If
  you paint a corner *Placed* (at its height) beside a corner *Adjacent*
  (at its height), that corner becomes *Changed* (at its height).
  Moonglow keeps and edits the secondary rules as the file has them. The
  brush of Moonglow follows the primary rules. You choose each terrain
  from those of the tileset, and type each height. **Add Rule** adds a
  rule at the end, with every terrain the first terrain, at height 0.
  **Remove Last Rule** removes the last rule. The count of the list
  follows.
- **Tiles:** the tiles as a table, with the columns #, Model, Corners,
  and Edges. Moonglow draws only the rows in sight. The bar over the
  table holds these:
  - **Find**, by model or terrain. Ctrl+F with the pointer over the page
    goes to it.
  - **Duplicate Tile**.
  - **Add Tile**.
  - **Remove Last Tile** (the minus).

  A click chooses a tile, and gives the table the arrow keys: Up, Down,
  Page Up, Page Down, Home, and End. Down from **Find** chooses its first
  tile. The table is outlined while it has the keys. Enter does nothing
  more, because choosing a tile shows it. The form of the chosen tile is
  at the right of the table. In a narrow editor, it is under the table.

  For each tile, the form has: model, walkmesh, minimap picture, path
  node, orientation, corner terrains and heights, edge crossers, lights,
  animation loops, and its **Doors**. The doors are the hooks that a door
  placed on the tile stands at (`[TILEnDOORm]`). Each door has these:
  - its `doortypes.2da` row, with its label beside it, from the game
    data;
  - where it stands on the tile (X, Y, Z, in meters);
  - how it is turned (degrees).

  **Add Door** adds a door at the middle of the tile. **Remove Last Door**
  removes the last door. The `Doors` count of the tile follows. Some
  custom tilesets have a count that is no count. Moonglow makes such a
  count the number of doors there are.

  **Add Tile** and **Duplicate Tile** add a tile at the end. **Remove
  Last Tile** removes the last tile. Areas store tiles by number, so
  tiles in the middle stay where they are. The end is the last `[TILEn]`
  section of the file (holes among the sections counted), not its
  `Count=`. A count that is no count (`Count=1869573190`), or a count
  smaller than the number of sections there are, numbers nothing.
  Moonglow writes the new tile after the sections that the file has, and
  sets `Count=` to match. Groups, terrains, and crossers are numbered in
  the same way. A painting rule goes by its count. What you type in a
  field is set on its own tile when you leave the field. This is true
  also when you leave it by pressing a button.

  A **hole** is a tile that the file has no `[TILEn]` section for, or a
  tile without `Model=`. An old tileset merged by hand can have one. The
  table lists a hole as one, in orange, and says so over its fields. The
  game draws a hole as nothing, with no walkmesh, and painting never
  chooses it. A model typed into it fills it in. A tile chosen from
  elsewhere (Add Tile) is scrolled into sight in the list. The Terrains
  and Crossers page and the Painting Rules page name the sections that
  their lists do not have. The game leaves those sections out.
- **Groups:** the name, size, and tiles of each group, with the bottom
  row first. **Add Group** adds a group of one tile: the tile chosen on
  the Tiles page. Make the group larger with its rows and columns.
  **Remove Last Group** removes the last group.

The header also has these:
- **Make Palette** writes `<tileset>palstd.itp` beside the `.set`. That
  is the palette that the painter offers:
  - groups of one tile as Features, and the other groups as Groups;
  - the terrains and crossers;
  - the eraser;
  - raise and lower, if the tileset has height transitions, or any tile
    with a raised corner.

  Features and Groups are in a folder for each terrain, as hand-made
  palettes keep them (Grass, Water, Castle…). The folder is the terrain
  that most of the tile corners of a group have, named as the terrain
  is. A group whose corners name no terrain of the set goes in Special.
  A category in which all groups are of one terrain stays flat. For the
  game's own tilesets, the palette holds every group that their palettes
  place. Their palettes are arranged by hand, some in folders of their
  own (City, Cliff). `mg tileset-palette` does the same.

  If the palette file is in the folder already, Make Palette asks first,
  as Options › General › Questions › **Files there already** says. The
  choices are **Replace 1**, **Skip Those**, or Cancel, with **Always do
  this**. If the file is skipped, the log says so ("Wrote no palette into
  … (1 existing skipped: …palstd.itp)").
- **Check** runs the tileset checks of Verify. It finds counts that
  disagree with the sections, tiles whose models are missing, and groups
  that will not paint. What it finds goes to **Problems** in the Bottom
  Dock, under the file name of the tileset with its counts, errors
  first. It replaces what the last Check of that file found. The Bottom
  Dock opens on it when Check finds anything. If Check finds nothing,
  the log and Problems say so, and nothing opens.

  A click on the place of a finding ("Tile 17, Model", "Group 0, Tile0")
  brings the tileset forward, on that page and row. If the tileset was
  closed, Moonglow opens it again. The field that the finding names
  takes the keyboard. The checked text can change: the open text, or
  the file on disk once the tileset is closed. While the text is not
  what was checked, its findings stay listed, but say "Changed since the
  check". They can also say "Closed without saving", or "File not found"
  for a file that is no longer there. Such findings are not counted. An
  Undo back to the checked text makes them count again. The Problems
  switch in the Status Bar counts the current findings. It is red where
  one finding is an error. A right-click on the heading of a file in
  Problems offers **Remove from Problems**. Delete with the heading
  focused offers it too. When you close the module, the findings of a
  tileset stay.
- **Render Minimap Pictures** draws each tile from above with the
  renderer of Moonglow. It saves each drawing as the minimap picture of
  the tile, beside the `.set`. The picture is 32 pixels, a TGA named by
  the `ImageMap2D` of the tile. Tiles without one get the name
  `mi_<model>`. Moonglow uses the models and textures beside the `.set`
  before those of the game.

  If some of those pictures are in the folder already, the command asks
  first, as Make Palette does:
  - **Replace N** draws them all.
  - **Skip Those** draws the others.
  - Cancel changes nothing.

  The tiles get their `mi_<model>` names only when drawing goes ahead,
  as one step of Undo. While other work holds the game data, Moonglow
  renders nothing, and the tiles keep their names. The log says "No
  minimap pictures rendered: the tileset folder can't be loaded while
  the game data is in use. Try again once it is done." Moonglow draws
  the pictures one tile at a time, in a progress window. Its **Cancel**
  stops where it is ("Render Minimap Pictures canceled (3 of 40
  written)"). The log says how many pictures were written and how many
  were skipped.

**Changed by another program**: another program can save the file of a
tileset that is open here. Moonglow then reads the tileset again a
moment after the last write. It does this while **Reload haks, override
and development when they change** is on, in Tools › Options › Folders
› Game Content. It keeps the chosen tile and the scroll where they still
are, and the log says so. Problems marks the findings of the tileset as
older than the file until Check runs again.

If the tileset has unsaved changes here, Moonglow keeps its own changes,
and **Changed Outside Moonglow** asks which to keep. The choices are
**Keep Moonglow's**, **Take the Files'**, or **Later**. **Later** puts
the choice off. Until you choose Keep Moonglow's or Take the Files',
the Save of the header writes nothing and asks again. If a file
is half written, cut short, or gone, the editor keeps what it has, and
the log says so once.

The areas and the Tiles palette draw a tileset from the game data. Thus
a tileset in the override, a development folder, or a hak is drawn again
when that is read again. A tileset kept inside the module is drawn again
when its `.set` there changes. That happens when it is imported, changed
on disk in a module folder or project, written by a plugin (once the
command of the plugin is done), or put back or put in again by Undo and
Redo.

To use the tileset, put the `.set`, palette, models, walkmeshes,
textures, and minimap pictures in a hak (Tools › Haks › Build Hak from
Folder…).
