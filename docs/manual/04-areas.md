---
type: Manual Page
title: Areas
description: The area viewer's header, tools, camera, objects, painting, tiles, Area Properties, sounds, and tileset editor.
tags: [manual, areas, terrain, tiles]
generated: { by: codex/gpt-6.3-astra, at: 2027-01-02T10:40:45Z }
status: stable
stale_after: 2027-03-13T00:00:00Z
sources:
  - id: object-identities
    resource: crates/mg-ui/src/area_props.rs, crates/mg-ui/src/blueprint/uuid.rs
    title: How to assign an area UUID
  - id: markers
    resource: crates/mg-ui/src/area_view.rs, crates/mg-ui/tests/app/area_view.rs, crates/mg-ui/tests/app/traps.rs
    title: Invisible Object outlines and the trap brush
  - id: tileset-reload
    resource: crates/mg-ui/src/tileset_view.rs
    title: Reloading a tileset while editing another
  - id: material-previews
    resource: crates/mg-ui/src/preview_values/views.rs
  - id: shader-tip
    resource: crates/mg-ui/src/area_view/header.rs
  - id: waypoint-route
    resource: crates/mg-ui/tests/app/waypoint_routes.rs
    title: Selected creature and numbered waypoints in the area view
  - id: audio-preview
    resource: crates/mg-ui/src/area_props.rs
    title: Area Properties audio choices and previews
  - id: area-row
    resource: crates/mg-ui/src/area_view/header.rs
    title: Area header layout and controls
  - id: brush
    resource: crates/mg-ui/src/paint_mode.rs
    title: Paint mode and Brush controls
  - id: dragging
    resource: crates/mg-ui/src/area_view.rs, Drag::Move and AreaView::moved_by
  - id: edge-tests
    resource: crates/mg-ui/tests/app/drag_outside.rs
verified:
  - { by: codex/gpt-6.3-astra, at: 2027-01-01T22:09:25Z }
---

# Areas

To open an area in the **area viewer**, double-click it in the module
tree, or right-click it and choose **View**. The viewer draws the area's
tiles and objects with its lighting, fog, and sky, by day or by night.

An area opens with the camera looking straight down at the middle of the
area, north up, as in Aurora. The camera aims at the ground there, also
where the ground is built above the base of its tiles. Thus zooming in
goes toward the ground, not under it. Numpad 5 aims there again.

The sky is around the camera, as the game draws it. The game's camera
stays within 25 m of what it looks at, the farthest distance that a
script can set. A player enters with the camera at 20 m, and the fog is
drawn for that distance. The view's camera can be farther off, for
example to see a whole area. Moonglow then raises the sky with the
camera, so that the camera stands as high over the sky as the game's
camera would at the same angle. The horizon, and the fade in the fog's
color under it, then look as in the game.

## The header

The row over the view is the area's **header**. Each place around the
view holds one kind of control:

- The [tool shelf](#the-tool-shelf-and-the-compass), at the left, holds
  the tools. A tool sets what a click in the view does.
- The left group holds the current tool's settings, with the tool's name
  first when there is room:
  - **Select Objects**: **Snap to Grid**, **Snap to Angle**, and the
    **Placing** group (**Together**, **Onto Objects**, and **Stick to
    Ground**).
  - **Select Tiles**: the tile commands ([Tiles](#tiles)).
  - **Paint**: the brush's settings ([Painting placeables](#painting-placeables)).
  - **Ruler**: **Copy Measure** and **Clear** ([The Ruler](#the-ruler)).
  - **Terrain**: the brush in hand and **Eraser** ([Painting terrain](#painting-terrain)).
- The right group stays in place when you change tools: **Show**, **Day
  and Night**, **Lighting**, **Shadows**, **Scene**, **Overlays**,
  **Grid**, **Walkmesh**, **Audio**, **Area Properties**, and **…**
  (More).
- The compass at the top right of the view holds the camera buttons.

The header stays on one row, and the room in the area pane determines
what fits. **More** holds the controls that have moved off the row, **To
Scratch**, **Save as Prefab…** when several objects are selected, and
**Customize Header…**. A warning badge gives details when you pause over
it.

With Select Objects, click the magnet or the turning arrow to switch
snapping on or off, and the value beside it to change the step. Both
values stay visible in a narrow pane. In a very small split, look in
**More**. **Placing** groups the three placement switches until there is
room to show them side by side.

**Lighting**, **Shadows**, **Overlays**, and **Walkmesh** each have two
targets. The main button switches the effect on or off, and the arrow
opens its settings. An underline marks an active switch. **Show**,
**Scene**, and **Audio** open menus. A wide pane adds shortcuts beside
the menus, which still work.

**Tab** reaches each button and arrow separately. **Enter** or **Space**
uses the target with focus. **Escape** closes the innermost list or menu
first. A click outside a menu also closes it.

Every control has one name: on the row, in a popover, in its tip, in
Quick Open, and in Options. A tip starts with the name. If you give the
control a key in **Tools › Options › Keyboard**, the tip shows the key in
brackets.

### The header's menus

**Right-click** a control on the header, on the tool shelf, or under the
compass to open its menu. The menu has the same groups as Moonglow's
other menus:

- The control's settings, if it has some. For example, **Grid** has its
  squares, and **Snap to Grid** has its steps.
- **Hide** and the control's name (for example, **Hide Grid**). The
  button leaves the row. You can still change hidden snap steps, grid
  subdivisions, shadow settings, and walkmesh choices in **More**.
- **Customize Header…**: opens the **Header** section of **Tools ›
  Options › Area**.

A right-click on the header where it has no control gets **Show Every
Control** (when a control is hidden) and **Customize Header…**.

**Tools › Options › Area › Header** lists every control under headings in
the order of the row: Tools, Placing, Show, View, Lighting, Scene,
Overlays, Audio, Area, and Camera. Uncheck a control to hide it. **Show
Every Control** puts all of them back. A hidden control is still a
command: its key and Quick Open still work.

### The header's commands

You can assign keys to the Show commands, Day and Night, the Lighting,
Scene, Overlays, and Audio switches, the two walkmesh choices, Snap to
Grid, Snap to Angle, Together, Onto Objects, Stick to Ground, and Tile
Properties.

- These commands have no key at first. To give one a key, use **Tools ›
  Options › Keyboard**.
- **Quick Open** (Ctrl+P, then `>`) finds each command by its name or by
  Aurora's name for it, for example "Display Grid", "Display Shadows",
  "Render AABB Nodes", or "Show Merchants". The row then shows the Aurora
  name beside the menu.
- Quick Open also finds the tools (**Select Objects**, **Select Tiles**,
  **Paint**, **Ruler**, and **Terrain**) and the camera's commands. As in
  Aurora, it finds Select Tiles as "Select Terrain" and Terrain as
  "Paint Terrain".
- A command acts on the area view that you used last.

### The first-run card

The first time that you open an area, a card shows over the view. Its
four notes point at the tool shelf, the left group of the header, the
right group, and the Status Bar.

- **Got It** closes the card. It does not show again by itself.
- **Coming from Aurora?** opens [Where Aurora's Toolbars Went](14-coming-from-aurora.md#where-auroras-toolbars-went).
- **Help › Area View Tour** shows the card again.

### The Status Bar

The **Status Bar** at the foot of the window shows what you hold and what
the keys and the mouse do in the view, as key caps with one word each
(see [The Status Bar](02-main-window.md#the-status-bar)). The hints
change when you select, hold Shift, drag, or take a tool (a blueprint,
Paint, Select Tiles, a tile brush). A tool's hints come after a note of
what is in hand.

The right end shows what is selected ("1 selected"), then the area's size
and number of objects ("11 by 11 tiles", "192 objects"). Rest the pointer
on the selection text to see the object's tag, blueprint, place, and
facing. While you drag or turn one object, the hints start with where the
object is now, and this changes as it moves.

The view's keys (Q and E, G, Page Up and Page Down, B) act while the
pointer is over the view. The hints say what these keys do there,
wherever the pointer is. The hints show nothing while a dialog, a menu,
or a job's window is in front, because that window takes the keys.

### Show

- **Show Creatures, Show Doors, … Show Waypoints, Show Start Location**
  in **Show** control which objects and start marker you see. A narrow
  pane shows an eye icon. As the pane widens, the button shows how many
  of the ten are visible, then adds the word **Show**. A wide row has a
  shortcut for each kind beside the menu.
  - **All** and **None** are the last rows of **Show**.
  - What you hide is hidden in every area view, including those you open
    later, as in Aurora.
  - It stays hidden until you close Moonglow. At the next start, every
    kind shows again, as in Aurora.
  - The Outliner's eyes, beside each kind in the Left Dock, are these
    same toggles (see [The Outliner](02-main-window.md#the-outliner)).
- **The start location** is where a player's character enters the
  module. As in Aurora, it is a blue ring on the ground, with a red arrow
  pointing the way the character faces.
  - To set it, right-click the ground and choose **Set Start Location
    Here**.
  - You can also choose **Start Location** among the palette's types
    (Aurora's Paint Start Location) and click the place. The marker
    follows the pointer until you click. Shift + click keeps the marker
    in hand for another try. A right-click or Escape puts it down.
  - It then faces the way the view looks, in the area that you clicked.
    This is how you move it to another area. A drag keeps it in its own
    area.
  - The pointer is a hand over the marker.
  - Click the marker to select it. A yellow box shows the selection.
  - To move the marker, drag its ring or arrow. To turn it, drag the
    round handle that the selected marker has at the arrow's tip. A move
    snaps when **Snap to Grid** is on, and a turn when **Snap to Angle**
    is on. Escape lets go. If an object stands on the marker, Moonglow
    takes the object first.
  - **Q** and **E** turn the selected marker as they turn an object.
    Hiding the marker clears its selection and takes it out of **Adjust
    Location…**. Select **Start Location** in the Outliner or module tree
    to show it again.
  - **Adjust Location…** on its right-click menu sets its exact X, Y, Z,
    and bearing. A bearing of 0 faces north, as for an object.
  - **Go to Start Location** brings the view to it, and opens its area if
    it is in another one.
  - **View › Go to Start Location** does the same with no area open. Move
    the start location to where you work to use it as a bookmark.
  - The Outliner lists it as its first row (**Start Location**, in the
    area where the module starts). A click selects it, and a double-click
    goes to it. The row's menu has **Go To** and **Adjust Location…** (see
    [The Outliner](02-main-window.md#the-outliner)).
  - In an area that another builder holds, you can select it but not move
    it.

### Placing

These controls show while Select Objects is in hand.

- **Snap to Grid** (magnet) and **Snap to Angle** (turning arrow): each
  is a switch with a list of values beside it, off at first. See
  [Snapping](#selecting-and-arranging-objects). While Paint is in hand,
  the Brush popover has them.
- **Together**, **Onto Objects**, and **Stick to Ground** (the
  **Placing** group): **Together** turns several selected objects about
  their middle as one. **Onto Objects** places onto the placeable or door
  under the pointer. **Stick to Ground** sets what you drag on the floor
  (see [Stick to Ground](#stick-to-ground)). All three are off at first,
  and Moonglow keeps them as you leave them.

### Day and Night

- **Day** and **Night** preview the area at either time. In less room, one
  button shows the current time as a sun or moon. Click it to switch.

### Lighting

The **Lighting** arrow has **Fog** and **Player's Light**.

- **Use Area Lighting** lights the area as the game does, with:
  - The sun or moon colors of Area Properties.
  - The tiles' main and source lights (Tile Properties).
  - The light of each placeable whose appearance has one
    (placeables.2da's `LightColor`), unless the placeable's
    **Illuminated** is off.
  - The light nodes of the models of every object (a builder's lamps and
    braziers).
  - A creature's light from the Light property of its items (a torch,
    which the creature holds up, a cloak, a ring). Moonglow takes the
    brightest one and puts it ahead of the creature's head, as the game
    does.

  Each light has its color and reach. The `multiplier` of a light node
  makes its reach longer. As in the game client by default, each surface
  is lit by the 32 most important lights that reach it: by priority first,
  then by nearness.

  An interior looks darker, with deeper colors, than in Aurora. Aurora's
  lighting is not the game's, and Moonglow's is checked against the game's
  own pictures.

  With the switch off, everything is lit evenly, whatever the area's
  colors and lights are. Use this to work in a dark area. Areas that you
  open later keep the switch as you left it.
- **Shadows** has its own switch, which suspends all chosen kinds and
  restores them. Its arrow has the kinds and quality. A subdued mark
  means that the settings are saved but the effect cannot show. Check
  **Lighting**, the area's sun and moon settings for the time shown, and
  **Shadow Opacity** in Area Properties.
  - **Sun and Moon Shadows**: the sun's shadows by day, the moon's at
    night.
    - They fall away from the sun, to the south-west. The game's sun
      stands the same way for every area.
    - The tiles and the **static** placeables cast them, with the model
      meshes flagged `shadow`. These include shadow-only meshes, which
      are not drawn.
    - They fall on the tiles and static placeables, including the grass,
      the see-through leaves, and the road decals, as in the game.
    - Water takes none of its own, as in the game. There, the floor of a
      shallow pool shows them through the water. Moonglow shows them the
      same way with the Shaders switch on. With it off, Moonglow's own
      water hides its floor.
  - **Creature Shadows**: creatures, dynamic placeables, and doors cast
    the sun's and moon's shadows too, posed as they stand. In the game,
    this is Creature Shadow Detail at Best, its default. At Fast or Off,
    none of them casts.
  - **Light Shadows**: where the area has no sun's or moon's shadows at
    the time (an interior, or night without Moon Shadows), the lights that
    cast shadows cast the creatures' shadows, as in the game.
    - A light casts if it has `shadow 1` and a radius of 10 m or more,
      for example a placeable's light or a lamp post. The tiles' torches,
      at 7 m, cast none.
    - The shadow is cast from a little above the light, by its
      `verticaldisplacement`: 3 m for a placeable's light.
    - As in the game, the three such lights nearest the player cast by
      night, and only the nearest one by day. The camera's focus stands in
      for the player. The header's **Day and Night** toggle sets day or
      night.
    - With Fast, each light casts the shadow of every creature, door, and
      dynamic placeable in its reach.
    - With High, each light casts the shadow of every creature in its
      reach, and of the six nearest doors and dynamic placeables that have
      a shadow to cast. Thus a crowd of them by a lamp stays quick.
    - By night, a creature between two lamps casts two shadows. Where they
      overlap, the darker one shows.
    - Static placeables cast none, and a lamp post casts none from its own
      light, as in the game.
    - These are creature shadows, so they need **Creature Shadows** too,
      as the game's Creature Shadow Detail Off removes them. With Creature
      Shadows unchecked, Light Shadows is grayed out and no light casts,
      but its check is kept and comes back with Creature Shadows.
  - **Quality**: **Fast** or **High**, as in Tools › Options › Area, and
    kept there.
    - Fast: a shadow map stands in for the game's shadows.
    - High: the game's own stencil shadow volumes, with sharp edges up
      close. They cost more in the largest areas (see
      [Options](10-options.md#area)).

  All three kinds are on at first.
  - Every shadow darkens the tiles and static placeables, not dynamic
    placeables or creatures, as in the game.
  - Opacity 100 is as dark as the game makes shadows.
  - As in the game, shadows fade toward the top of the picture. A camera
    looking straight down has no fade, so they look as dark as in the game
    from the same angle.
  - A light's shadow fades with the floor's distance from the light, as in
    the game. It is dark near a lamp, fainter farther off, and gone where
    the light's `shadowradius` ends (15 m for a lamp post, from 3 m above
    its light). It is as dark in a bright area as in a dim one, whatever
    the light's color.
  - Grass stays bright in a shadow, as in the game.
  - With **Fade Geometry** on, the roofs that it leaves out still cast
    their shadows, as in the game.
  - With the switch or **Lighting** off, there are no shadows.
  - Areas that you open later open as you left them.
  - Changes to the shadow fields in Area Properties show immediately.
- **Fog**: the area's fog.
  - Moonglow draws it as the game's camera would see it from where the
    view looks. That camera stands where it does when a player enters,
    20 m from the player (a script can set up to 25 m). Thus a view from
    farther off is not lost in the fog.
  - If you zoom in nearer than 20 m, the fog starts nearer, as the game's
    does for a zoomed-in camera.
  - The tile grid fades into the fog with the ground, but never fully, so
    that you can still count tiles.
  - Areas that you open later keep **Fog** as you left it.
- **Player's Light**: the light that the game's player carries. In a dim
  area, this vision light is much of the light there is, and in a dark
  area nearly all of it. Moonglow gives it to the module's start location,
  so that the area looks about the start as it does to a player who
  arrives there.
  - It is in the **Lighting** arrow.
  - Moonglow gives the light that was read from the game's test character,
    an elf with low-light vision: a pale blue light (0.3, 0.3, 0.4). It
    lights every surface, whatever way the surface faces. Its reach is
    22 m. It comes from 0.64 m ahead of the player and 2.65 m up, and it
    turns with the player.
  - The light of another race (a dwarf's darkvision, a human's light) has
    not been read, and it can be different.
  - It is on only while the area's ambient and diffuse colors add up to
    less than 128 of 255, as in the game. These are the Area Properties
    colors that the view shows: the sun's by day, the moon's at night.
    Thus a night view can have the light where the day view does not.
  - For colored light, Moonglow takes the mean of the three channels. How
    the game treats colored light has not been read.
  - Moonglow draws it only in the area that holds the start location,
    whether or not **Show Start Location** shows its marker.
  - It follows the start location when you move or turn it, and when
    Adjust Location tries a location out.
  - It casts no shadows. In the game, the player's light casts the shadows
    of the creatures about the player.
  - With **Lighting** off, there is no player's light.
  - It is off by default. It applies in every area view and stays as you
    leave it.

### Scene

**Scene** has these settings.

- **Fade Geometry** (Aurora's Environment › Fade Geometry) draws the tiles
  without the parts that fade in the game to show a character behind them:
  roofs, upper walls, and trees' crowns. The black caps and strips under
  and beside these parts stay, as in Aurora. Use it to see and place what
  is under them. The choices are:
  - **Never**.
  - **Object Mode Only**: while you work on objects, not while Select
    Tiles is on or a terrain brush is chosen.
  - **Always**.

  Moonglow keeps the choice for the areas that you open later.

  This list and the lists of **Snap to Grid** and **Snap to Angle** take
  the arrow keys after you click them or reach them with Tab, as every
  list of choices does. Up and Down choose, and the camera stays still.
  Escape gives the keys back to the view. The lists of Resize Area, Find
  Instance, and Edit Areas Together do the same.
- **Animations**: creatures and other placed objects play their
  animations. Those with particles show them:
  - A campfire's flames, magic sparks, a portal. Placeables that are only
    an effect show nothing with this off.
  - A creature's wings or tail that is an effect, as CEP's `@VFX` rows
    are, and a torch that the creature holds, as in the game.
  - The models that a chunk emitter throws, such as rubble.

  The tiles animate too:
  - A chimney smokes if its animation loop is on in Tile Properties.
  - A wall torch burns where its source light has a color (Tile
    Properties).

  Particles show as they do after running for a time, from the moment the
  area is shown, for a forge's fire as much as a campfire's.

  With the switch off, the animations hold still in every area view, but
  the tiles' water and flames continue. The switch stays as you leave it.

  While Moonglow's window does not have the focus, the views hold still
  and draw nothing, so an area left open costs the GPU nothing in the
  background. They continue when you come back. The exception is **Keep
  animating behind other windows** in [Tools › Options › Area](10-options.md).

  If the GPU takes longer over the area's picture than one frame at 144
  frames a second allows, the animations advance less often, down to five
  times a second, so that the rest of the window stays quick. What they
  show at a given moment is the same.

  When an area's tab is closed or behind another tab, the area releases
  the GPU memory of its picture after a couple of seconds. A closed tab
  also releases the area's models. When you open the area again, Moonglow
  reads it again, with the camera where it was.
- **Grass**: the tileset's grass and the area's own grass (Area Properties
  › Grass), grown on the walkmesh faces of the tiles as the game grows it.
  - It shows wherever the view shows grass ground, out to the far edge of
    the view.
  - Near the camera it is as dense as the game's. Farther off it thins a
    little at a time, not at a line. Dense grass (more than 10 tufts a
    square meter) thins from 45 m to about 56 m, and again farther off.
    The tilesets' own grass thins from 180 m to 225 m.
  - By default, the game draws grass within 30 m of its camera. This is
    its `Grass Render Distance` setting, which goes up to about 170 m.
  - From high above a field, a tuft is a pixel or two, and the grass shows
    little.
  - It sways in the area's wind (Area Properties › Wind Power), as in the
    game. The tops of all tufts move together, north and south: some 8 cm
    either way in a strong wind, half that in a weak wind, and not at all
    in no wind.
  - With the switch off, it is off in every area view. The switch stays as
    you leave it.
- **Tile Border**: what the game draws past the area's edge. This is the
  game's Enable Tile Border option, on by default in the game. A module
  turns it off for an area with `SetAreaTileBorderDisabled`.
  - Moonglow draws the tileset's edge tiles (`<tileset>_edge.2da`),
    darkened, five deep beyond each edge tile and five by five beyond each
    corner.
  - A tileset with no edge table has nothing to draw past the edge, in
    Moonglow and in the game. The Status Bar then shows, for example,
    *tkc02 has no edge table (tkc02_edge.2da)*. This is a fault of the
    tileset, not of the view. To correct it, add the table to the
    tileset's hak.
  - Each edge tile continues the side of the area's edge tile: its two
    corners' terrains, and the road, stream, or wall that crosses it. Thus
    grass continues as grass, water as water, and a road runs out to the
    horizon. A city's houses or a dungeon's floor continue past the edge.
    An interior's walls have a black cap there, as in the game.
  - The border is lit as the area is, with half its sun's (or moon's)
    light, as in the game.
  - Beyond it is the area's skybox, if it has one, even when **Sky** is
    off. With no skybox, the area's fog color is there, as in the game,
    whatever the fog's amount and whether or not **Fog** is on.
  - With it off, no tiles show past the edge. The sky shows there while
    **Sky** is on. With both off, the edge is black, as in Aurora.
  - You cannot select or paint the border tiles.
  - It is off by default, as Aurora shows the edge. It applies in every
    area view and stays as you leave it.
- **Sky**: draws the area's skybox around the view, as the game does. It
  is the Area Properties skybox (`skyboxes.2da`), with its day or night
  model as **Day** and **Night** show.
  - With the tile border off, the sky shows beyond the area's edge, as in
    the game with Enable Tile Border off. Below the horizon, the sky's
    fade and the area's fog color fill the space, whether or not **Fog**
    is on.
  - The tile border brings the sky too, so **Sky** changes nothing while
    **Tile Border** is on.
  - In an area with no skybox, it changes nothing, and its tooltip says
    so.
  - It is on by default, as in the game, though not in Aurora. To see the
    area as Aurora shows it, with a black edge, turn off **Sky** and
    **Tile Border**. It applies in every area view and stays as you leave
    it.
- **Shaders**: draws with the game's own shaders, as the game does.
  Moonglow compiles them on your machine from the game and the module's
  haks.
  - A material's custom shaders are its MTR's `customshaderVS` and
    `customshaderFS`. Examples are grass and leaves that sway in the wind,
    water that flows, and roofs that show only to a low camera indoors.
  - For the rest, each mesh gets the game program that the game chooses
    for it: a decal unlit, a reflecting mesh's program, or a normal-mapped
    mesh's program where its model or material has a render hint.
  - A hak's changes to these programs apply. A hak that replaces
    `inc_lighting` lights every surface its own way.
  - A custom shader gets what the game gives it:
    - The MTR's `parameter` lines, as its uniforms.
    - Every texture coordinate set of the model (`tverts`, `tverts1`,
      `tverts2`, `tverts3`, its `vTcIn`…`vTcIn3`). A set that the model
      does not have is zeros.
    - Tangents, only where the model has them or has a render hint (the
      model's or the MTR's). Without them, a normal map draws black, as in
      the game.
  - Moonglow reads each object's [Shader Parameters](05-blueprints.md#the-editors) over the MTR's defaults. The
    view runs no module scripts. If a script sets a value in the game, a
    [plugin](15-plugins.md#shader-values-in-previews) can calculate it for
    the view. Select an object and point to **Shaders** to see which
    plugins supplied values, in the order Moonglow applied them.
  - What moves by itself moves while the view is open. The wind (Area
    Properties › Wind Power) and the indoor and outdoor flags are the
    area's own.
  - With the switch off, Moonglow draws with its own shader. It looks like
    the game's stock lighting and moves no mesh of a custom shader.
    Builders' tilesets use two custom shaders, `vertexalpha` and NWN
    Mapper's `mzlm`, and Moonglow draws these two its own way.
  - If a program does not compile, Moonglow draws it with its own shader
    and names it in the log, once. The game draws it magenta. Verify names
    its file and line.
  - A material that names only one custom program is drawn with the game's
    lit shaders, as the game draws it.
  - The sky, the area's grass, additive meshes, particles, and shiny water
    are drawn with the game's programs too. The grass is a little darker
    and yellower, lit at its corners as in the game. The game's water
    shader shows what lies under the water and mirrors what is around it,
    through a copy of the picture drawn so far. With the switch off, the
    water is Moonglow's own.
  - Particles fade where they meet the ground or a wall, as in the game,
    with the switch on or off.
  - The switch is on by default.
  - Moonglow compiles the programs while the view continues, the first
    time an area needs them. Each takes a fraction of a second. It keeps
    them in its cache folder and removes a program that it has not read
    for a month (this soon happens to those of an older release). Until a
    program is ready, Moonglow draws with its own shader. Thus an area can
    change its look a moment after it opens.
  - Moonglow also remembers in the cache folder what the module's areas
    drew with. It makes these programs again when the module opens next,
    so an area that you open after that first moment draws with the game's
    shaders from the start.
  - It is one switch for every 3D view, including the model viewer, and it
    stays as you leave it.
  - Pictures already made (the galleries', a hovered row's preview, a
    tile's variants) are made again with the shaders you switch to.

### Overlays

The **Overlays** popover holds what is drawn over the area.

- Turn off **Show Overlays** to hide all overlays. Turn it back on to
  restore the ones you checked.
- The switch stays as you leave it for the areas that you open later.
- While it is off, you can still reach Overlays on the row or in More,
  even if all its rows are hidden (with the header's right-click menu).

The overlays are:

- **Grid**: the tile grid.
  - From above, it is faint.
  - As the view comes down to look along the ground from the area's edge,
    it turns Aurora's red. Use it to count tiles and line up areas.
  - Under raised ground, Moonglow draws the grid at the area's foot as
    well.
  - It is on at first. Areas that you open later keep it as you left it.
- **Subdivide**: divides each tile of the grid into smaller squares.
  Aurora has no subdivisions.
  - The list shows the side of the squares: **10 m** (no subdivision),
    **5 m**, **2.5 m**, **2 m**, and **1 m**. The default is 10 m.
  - It is gray while **Grid** is off, and keeps its value.
  - In a wide header, **Grid** is an icon. Hold it, or right-click it, to
    choose the squares. The arrow at the right side of the Overlays switch
    also holds **Subdivide**.
  - In a subdivided grid, the tile lines are stronger and the square lines
    fainter, so that you can still count tiles.
  - The squares lie flat at each tile's ground level, as the tile lines
    do. Moonglow does not draw them at the area's foot.
  - Their lines fade where the squares are less than about 14 pixels apart
    on the screen. Below about 6 pixels, they are not drawn.
  - As the grid turns red near the ground, the squares fade out. In fog,
    they fade as the tile lines do.
  - Areas that you open later keep it as you left it.
- **Minimap**: the area's map, in the bottom right corner of the view, as
  the game's map draws it ([Minimaps](#minimaps)).
  - A white dot with a wedge shows where the camera looks and which way it
    faces. Yellow dots show the selected objects.
  - Click or drag on it to look there. The camera keeps its turn and
    distance.
  - Areas that you open later keep it as you left it.
- **Alignment Guides**: lines that help you put placeables and doors in
  line. They show only while a placeable or door moves. They are hints:
  they do not move or snap the object.
  - The moving object can be one that you drag (a move, an arrow, or a
    raise with Alt + drag), a blueprint about to be placed from the
    palette, or a placeable or door about to be pasted. When you drag
    several objects, the guides (and snapping) use the first object that
    you selected. If it is not a placeable or door, no guides show. A turn
    (the ring, Q, or E) shows none.
  - Moonglow compares its box with the boxes of the unselected placeables
    and doors near it (within 20 m) and in the view.
  - It measures the boxes along the moving object's facing, not north and
    east. Thus two windows on a wall that is not on a world axis can line
    up. Two boxes line up only when they face the same direction, or a
    quarter turn from it, to within 1°.
  - When an edge or the middle of the box lines up with an edge or middle
    of the other box, a blue line shows along that edge, through both
    boxes, with a dot at each end of the edge on the other object. The
    edge is in line within about 4 points on the screen (from 5 mm to
    10 cm).
  - While you raise or lower the object (Alt + drag, or the blue arrow), a
    dashed line goes from its base to the base of each object level with
    it (bases within 2 cm), with a dot on the other object.
  - Each direction shows at most two guides, from the nearest objects.
  - The guides are on when you first use Moonglow. The check stays as you
    leave it.
- **Invisible Objects** draws a light blue box around each Invisible
  Object, including hidden door markers. The box fits the model, so you
  can tell the small and large objects apart. This overlay starts on.
  Turn it off to hide the boxes in this view and in areas you open later.
  A selected object still has a yellow box.
- **Traps** shows the doors and placeables that have a trap.
  - A red box goes around each door and placeable with a trap (**Is
    trapped** on the **Trap** page of its Properties), in the game's color
    for a trap that is not your own. A selected object shows the yellow
    selection box.
  - With the pointer on a trapped door or placeable, a red line above the
    coordinates at the foot of the view gives the trap's name (from
    traps.2da), detect DC, and disarm DC: "Trap: Holy Trap, Average ·
    detect DC 20 · disarm DC 25". A narrow view shows "Trap: Holy Trap,
    Average · DC 20 / 25". The line also names the trap of a locked
    object, which a click does not select.
  - The box changes as soon as you set or remove a trap.
  - Traps is off when you first use Moonglow. The check stays as you leave
    it.
- **Sound Ranges**: two spheres of dots around each placed sound that is
  heard from where it stands, as in Aurora.
  - Inside the inner sphere (minimum distance), the sound is at full
    volume. Outside the outer sphere (maximum distance), it is not heard.
  - Where the outer sphere meets the sound's height, it has a circle.
  - The ground and what stands in front of the spheres hide them, as they
    hide the tile grid.
  - A far sphere has fewer dots. The selection's spheres are brighter.
  - A sound heard everywhere in the area has no spheres.
  - A sound that plays from a random place also has a rectangle where it
    can play, its random ranges wide and deep about where it stands, as in
    Aurora.
  - Areas that you open later keep it as you left it.

### Walkmesh

**Walkmesh**, a button after the Overlays popover, shows where creatures
can walk. The Overlays switch does not hide it.

- **Show Walkmesh** (the switch): a click hides the shown walkmeshes. If
  none is shown, it shows those that you chose last (the ground's at
  first). Each time you leave at least one on, that is your choice.
- The arrow beside **Walkmesh** has two check boxes:
  - **Ground Walkmesh** shows the ground's walkmesh over the area
    (Aurora's Render AABB Nodes). Walkable faces are green, the others
    red.
  - **Object Walkmeshes** shows where placeables and doors keep creatures
    out: placeables by their `.pwk`, in orange, and doors by their `.dwk`,
    in blue. A door's walkmesh is for its placed state, closed or open.
    They show whatever the material of their faces is: the game goes round
    a placeable's walkmesh of Dirt as it goes round one of Nonwalk.
- The selection's walkmeshes are brighter.
- **Bake Walkmesh to Transform** turns on **Object Walkmeshes**, to show
  the walkmeshes before and after. It does not change the Overlays switch.
- Moonglow remembers which walkmeshes are on, and your choice, for the
  areas that you open later.
- An object's walkmesh stands where the object stands, turned by its
  Bearing. The game does not scale, turn, tilt, or move it with the
  model's visual transform (see Adjust Location below).

### Audio

- **Play Placed Sounds**, **Play Ambient Sound**, and **Play Ambient
  Music** play the placed sound objects and the area's ambient sound and
  music, heard from where the camera looks. In the Audio popover, they are
  the rows **Placed Sounds**, **Ambient Sound**, and **Ambient Music**.

### Area Properties, More and the warning

- **Area Properties**: the area's properties ([Area Properties](#area-properties)).
- **…** (More): **To Scratch**, **Save N as Prefab…** when several objects
  are selected (see [Prefabs](#placing-objects)), and what the row has no
  room for, in the row's order.
- A **warning** sign with a count shows at the end of the right group when
  something could not be read for the view. Its tip lists what: the area's
  own problems, and the models that were not found.
- **To Scratch**: copies the area as it is now (its `.are`, `.git`, and
  `.gic`) into the scratch folder, which you choose the first time (change
  it in Tools › Options › Folders). It also copies the module's own
  blueprints, scripts, and conversations that the area uses, as Export's
  **Include the resources they use** does. It first compiles changed
  scripts.

## The tool shelf and the compass

The strip at the left of the view is its **tool shelf**.

- One tool is in hand at a time, and its button is lit, whether you took it
  with its button, its key, or a brush chosen in the palette.
- Taking a tool puts the others down.
- Clicking the lit tool's button puts it down, and Select Objects is in
  hand again.
- Tab reaches the buttons. Their tips name their keys.
- In a view too short for all of them, the rest go into **More Tools**
  (three dots) at the foot of the shelf.

The tools are:

- **Select Objects**: select, move, and place objects. It is in hand when
  no other tool is. It has no key at first. Give it one in **Tools ›
  Options › Keyboard**.
- **Select Tiles** (F10): select tiles instead of objects (Aurora's Select
  Terrain). The Tiles palette also has it, at the top of its tools.
  - A double-click on the ground selects its tile and turns Select Tiles
    on.
  - While tiles are selected, a click on an object selects the object and
    turns Select Tiles off.
  - Taking Select Tiles puts down the terrain brush and Paint.
  - Choosing a brush puts Select Tiles down. The exceptions are Next and
    Previous Tile Appearance and Rotate Tile with tiles selected, which
    step those tiles and leave Select Tiles on (see [Painting terrain](#painting-terrain)).
  - **Escape**, with the pointer over the view, does one thing at a time.
    During a box drag, it drops only the box. Next, it selects no tiles.
    Then, it turns Select Tiles off.
- **Paint** (B): paint the placeables chosen in the palette onto the
  ground (see [Painting placeables](#painting-placeables)).
- **Ruler** (M): measure the distance, height, and angle between two
  points (see [The Ruler](#the-ruler)).
- **Terrain** (no key at first, Aurora's Paint Terrain): paint terrain with
  the brushes of the tiles palette.
  - It is lit while one of these brushes is in hand, also one chosen in the
    palette.
  - A click shows the Palette on its Tiles type, so that you can choose a
    brush.
  - While it is lit, a click puts the brush down.

F10, B, and M work with the pointer anywhere over the area's editor: its
view, shelf, or header.

In a read-only area (another builder's area):

- Select Tiles, Paint, and Terrain are grayed. The Ruler works, because it
  changes nothing.
- F10 does nothing, because there is no tile mode.
- If you took Paint in another area, its settings, hints, and palette Brush
  section do not show here.

Right-click a tool or camera button for its menu, with **Hide** and
**Customize Header…** (see [The header's menus](#the-headers-menus)). You
can hide Select Tiles, Paint, and Ruler from the shelf, and the four camera
buttons from under the compass. Their keys, Quick Open, and View › Go to
Start Location still work.

The **compass** at the top right of the view shows north with a red needle
that turns with the camera. Under it are:

- **Reorient Camera** (Ctrl+Alt+R): turns the camera to face north again,
  as when the area opened. It is also in Quick Open (Ctrl+P, then `>`). It
  acts on the area shown last, wherever the pointer is.
- **Go to Start Location**: looks at the module's start location, opening
  its area if needed. View › Go to Start Location does the same.
- **Focus Selection** (F or `.`): centers the camera on the selected
  objects. It is grayed when nothing is selected.
- **View the Whole Area** (Numpad 5): looks straight down at the whole
  area.

The [minimap](#overlays) stands at the bottom right of the view, at most
132 points. It is left out if the view is too short for it under the
compass. If the view is too narrow for the minimap and the coordinates'
line at the bottom left side by side, the line is cut short before the
minimap.

### The Ruler

The Ruler measures between two points in the area. It changes nothing and
is not a step of Undo.

1. Click **Ruler** on the tool shelf, or press **M** with the pointer over
   the area's editor.
2. Click the first point. A line then goes from it to the pointer.
3. Click the second point.

Or drag: push the mouse button on the first point, move, and release on the
second. If the pointer moves only a little between push and release, it is
a click.

Each point is on the surface under the pointer: the top of a placeable or
door model when the pointer is on one, else the ground. Snapping does not
move the points, so the header shows no snapping controls.

Chips beside the middle of the line show the measure:

- **Distance**: the straight distance between the points, in meters.
- **Level**: the distance along the ground's plane (X and Y only).
- **Height**: the height of the second point above the first. A minus sign
  means that the second point is lower.
- **Slope**: the line's angle up or down from level, in degrees. A minus
  sign means that it goes down.
- **Bearing**: the direction from the first point to the second, in degrees
  clockwise from north, with the nearest compass point (for example, 45°
  (NE)). There is none if the second point is straight above or below.

The measure stays until you do one of these:

- Click again, which starts a new measure.
- Press **Escape** with the pointer over the view (a second Escape puts the Ruler down).
- Take another tool, or press M again.
- Take something else to place (a paste, a prefab, the start location, a
  light, or an appearance). The Ruler goes down, and the next click places
  the item.

To copy the measure, press **Ctrl+C** with the pointer over the view, or
click **Copy Measure** on the header. The text has the two points and the
chips' lines. **Clear** on the header forgets the measure, as Escape does.
The Status Bar shows the keys of each step.

## Minimaps

**Export › Export Minimap…** (an area's right-click menu in the module
tree) saves the area's map as a PNG, as the game's map draws it.

- Each tile's picture (the tileset's `ImageMap2D`) is turned as the tile is
  turned, with north up.
- Unsaved tiles are included.
- A tile without a picture is black, as in the game.
- Each picture keeps its own size, unless `--size` sets one. Most of the
  game's pictures are 16 pixels.
- `mg minimap` does the same from the command line.

**Export Minimap with Map Notes…** also marks the area's map notes, as the
game's map does.

- Each waypoint with an enabled map note gets the game's own pin, the
  picture of the `ctl_map_pin` GUI model (or a hak's picture).
- The pin is centered on the waypoint and sized as on the game's map: 12
  pixels where a tile is 16.
- Waypoints with a disabled note or no note are left out, as in the game.
- The note's text is not drawn, because the game's map draws none of it.
  `mg minimap --map-notes --json` lists each note's text and pin position.
- Unsaved waypoints are included.
- The game places a pin at a whole pixel and spreads the area over its map,
  less two pixels. Thus its pins can sit a pixel or two from where
  Moonglow marks the waypoint.

With several areas chosen in the module tree, you have **Export › Export
Minimaps…** and **Export Minimaps with Map Notes…**.

- They write each area's map into a folder that you choose, as `NAME.png`,
  where NAME is the area's ResRef.
- Before writing over files of those names, they ask once and name the
  files.
- The log says how many maps were written.
- `mg minimap MODULE AREA… --to FOLDER` (or `--all`) does the same from the
  command line.

The same map shows in the corner of the area view (Overlays ›
**Minimap**) and in **Setup Area Transition**, where you pick a door's or
trigger's destination on it
([Blueprints](05-blueprints.md#placeables-and-doors)).

## The camera

The camera has Aurora's bindings and a few of Moonglow's. To change the
keys, use Tools › Options › Keyboard.

| Do | To |
| --- | --- |
| Ctrl + drag | Move the camera over the area. The ground follows the pointer, and a closed hand shows that it is held. A tileset brush paints nothing with this drag. |
| Right drag, or middle drag | Turn the camera. Meanwhile, W A S D move it. |
| Alt + middle drag, or Alt + drag with nothing selected | Move the camera. With a selection, Alt + drag raises or lowers it, wherever the drag begins, as in Aurora. With Paint on and placeables chosen, in Select Tiles, and with a tile brush in hand, Alt + drag always moves the camera and paints or selects nothing. Paint with no placeables chosen acts as Select Objects: Alt + drag raises the selection. |
| Middle drag, Alt + middle drag, with Tools › Options › Area › **Middle drag moves the view** | Move the camera, turn it. The two middle drags are swapped ([Options](10-options.md#view)). |
| Alt + middle click | Look at the clicked ground, as in Blender. The focus goes there at once, at the height of the walkmesh, or else the tile's floor. The camera keeps its distance, turn, and tilt. A click on the sky or off the area does nothing. |
| Wheel, or a pinch on a touchpad | Zoom. Shift zooms slowly, and so does Ctrl unless the pointer is on a selected object that takes a scale. When you paint tiles, Shift belongs to the brush. |
| Sideways scroll (a tilted wheel, a second wheel, two fingers sideways on a touchpad) | Move the camera left and right, as on the screen. |
| Arrow keys, W A S D, or numpad 4, 6, 8, 2 | Move the camera. After you click a picture in a palette's Gallery, the arrow keys choose pictures, and W A S D move the camera. |
| Numpad 7, 9 | Turn. |
| Numpad 1, 3 | Tilt. |
| Z, C | Move the camera up, down. |
| Ctrl + Shift + wheel, or Ctrl + Shift + middle drag | Move the camera up and down, in fine steps. |
| Numpad 5 | Look straight down at the whole area. Press again to go back to the ground. |
| F, . | Focus Selection: center the camera on the middle of what is drawn of the selected objects (their models' boxes, not the point at their feet). For an encounter or trigger, this is the outline. For a sound or anything without a model, where it stands. It can also be the start location. The camera draws back far enough to see a tall object whole. `.` also works right after you click a row in the Outliner or module tree, where letters go to the rows. |
| F10 | Select tiles or objects (Aurora's key). The pointer must be over the area's view, shelf, or header. |
| B | Paint on or off. |
| M | The Ruler on or off. With it, Escape clears the measure, and Ctrl+C copies it ([The Ruler](#the-ruler)). |
| Ctrl+Alt+R | Reorient Camera: face north again, wherever the pointer is, on the area shown last. |
| X, T, N, Shift+N, R, Shift+R | The tile tools: Eraser, Refine Tile, Next Tile Appearance, Previous Tile Appearance, Rotate Tile, and Rotate Tile clockwise ([Painting terrain](#painting-terrain)). |
| Double-click a Find Instance hit (Search Results), or Enter on it | Go to the object. |

The keys drive the area view that the pointer was in last, also while the
pointer is over the palette or module tree, but not while you type in a
field. Letters and digits do not drive the view while a tree uses them to go
to its lines: the module tree under the pointer, and a conversation's tree
while it has the keys ([Conversations](06-conversations.md)).

## Selecting and arranging objects

| Do | To |
| --- | --- |
| Click | Select the object whose model is under the pointer. A click through an arch reaches what is behind it. An object inside the outline of a trigger or encounter is clicked, dragged, and right-clicked as itself, whether the outline is selected or not. Where only outlines are under the pointer, repeated plain clicks cycle through the overlapping ones, and a right-click keeps the selected one (for Add Spawn Point). |
| Shift + click | Add the object to the selection. On empty ground, keep the selection. |
| Ctrl + click | Add the object to the selection, or take it out. |
| Drag on the ground | Select the objects in the box. **Shift + drag** adds them to the selection. |
| Drag the selection | Move it over the ground. To move placeables past the edge, see [Dragging outside the area](#dragging-outside-the-area). |
| Alt + right drag | Turn the selected objects. |
| Drag the ring around them | Turn them as the pointer goes round. |
| Shift + drag a tilt ring | Tilt their models about X (red) or Y (green). |
| Shift + drag the square handle | Scale their models. Away from the object is larger, toward it smaller. |
| Ctrl + wheel, the pointer on one of them | Scale their models, as in Aurora. Up is larger, down smaller. |
| Shift + drag an arrow | Move them along one axis: east (red), north (green), or up (blue). |
| Q, E | Turn them left or right by the **Snap to Angle** angle (15° at first), also when that is off. With Shift, turn them 90°. The turn shows at once and becomes one step of Undo when the keys rest. Escape drops it before then. Pressed during a drag, the turn goes with the drag: one step when you let go, and Escape drops both. |
| G | Drop them to the ground. To keep dragged objects on the floor, turn on [Stick to Ground](#stick-to-ground). |
| Shift+G | Drop them onto the placeable below. |
| Page Up, Page Down | Move them up or down to the next flat surface (a placeable's top, a floor, the ground), also a blueprint about to be placed. For a door on a hook with hooks above or below, choose the next hook up or down (see Doors below). |
| Alt + drag | Raise or lower them, except creatures, which stand on the ground. An object 0.25 m or less above the ground stands on it: dragged, copied, or pasted, it goes on the ground under it. A height that you set by hand (Alt + drag, Page Up and Page Down, Drop onto Object, the Z of Adjust Location, or a placement onto an object) is kept, and marked with the field `MG_Lifted`, which the game does not read. Drop to Ground removes the mark. |
| Space, held during a drag | Flip **Stick to Ground** for that drag (see [Stick to Ground](#stick-to-ground)). |
| V, held during a drag | Flip the snapping for that drag (see **Snapping** below). |
| Delete | Delete them. With the pointer on a corner of a selected trigger or encounter, remove that corner (see [Reshaping a trigger or an encounter](#reshaping-a-trigger-or-an-encounter)). |
| Drag a corner of a selected trigger or encounter | Move that corner over the ground. |
| Double-click an edge of a selected trigger or encounter | Add a corner there. |
| Escape | Select nothing. A drag, brush, or paste drops first. |
| Ctrl+C, Ctrl+X, Ctrl+V | Copy, cut, and paste, in this area or another. The copies follow the pointer, each outlined by its model's box. Q and E turn them together before the click puts them down. |
| Double-click | Open the object's Properties in the Properties panel of the Right Dock, with the object selected ([Blueprints](05-blueprints.md#instances)). On overlapping triggers and encounters with one selected, open its Properties, and take back the first click's cycling. A double-click on a row in the module tree or Outliner focuses the camera instead, and a triple-click there opens its Properties in a tab or window. |
| A row of the Outliner or module tree (the Left Dock) | A single click selects the object without moving the camera, with Ctrl and Shift as in the view. A double-click focuses it. A third click opens its Properties, as the Properties menu item does. A shown Outliner follows the view's selection, and the module tree stays where you left it: see [The Outliner](02-main-window.md#the-outliner). |

Every move, turn, and deletion is one undoable step.

The corner of the view shows the pointer's position in the area to the
centimeter, and the tile there: its model (`ttr01_a01_01`), column and row,
and height and turn when it has them. If one tile is selected (Select
Tiles), it names that tile too.

**How the handles look**:

- Every handle is a fine line over a thin dark edge, drawn over everything,
  so that it is easy to see over any ground and over the object.
- A white dot marks the object's place, the point that the handles are
  about.
- The selected object's box is a thin amber line under the handles, over
  every model but under what is drawn over the view (handles, trigger and
  encounter outlines, a light's sun, door arrows).
- The handle under the pointer is brighter and thicker, and that object's
  other handles fade to half. Other selected objects' handles do not change.
- A small chip beside the pointer names what a drag on the handle does:
  **Turn**, **Move East or West**, **Move North or South**, **Raise or
  Lower**, **Tilt (Y Rotation)**, **Tilt (Z Rotation)**, **Scale**.
  - On an encounter's spawn point: **Turn Spawn Point** and **Move Spawn
    Point**.
  - On a corner of a selected trigger or encounter: **Move Corner**.
  - On the start location's marker: **Turn Start Location** and **Move
    Start Location**, and the ring and arrow are lit and thicker.
- The pointer is an open hand over a handle, a closed hand while you hold
  it.
- A handle is lit, named, and given the hand only where a press would take
  it. A press does not take it:
  - With Ctrl held, which belongs to the camera.
  - With Alt held, which raises or turns the selection by the drag.
  - With Shift held over a spawn point, because Shift takes the other
    handles.
  - While you place a blueprint, appearance, light, the start location, or
    a paste.
  - While you draw an outline anew.
  - While Select Tiles, Paint's brush, or a terrain brush is in hand. A tile
    or group brush does not block the handles.

While you drag a handle, a chip beside it shows the value that it sets, with
a strip in the handle's color at its left:

- By the turning ring's triangle, the facing in degrees (`182°`).
- By a tilt ring's grip, the angle: `Y Rotation 12°` for the red ring and
  `Z Rotation 12°` for the green. These are the game's field names, Adjust
  Location's **Y rotation** and **Z rotation**, although the red ring turns
  the model about its X axis. The angle stays within half a turn either way,
  as the field holds it, so a turn of 30 from 170 reads `-160°`.
- By an arrow's tip, the coordinate (`X 28.00 m`).
- Beside the pointer, the size (`Scale 1.25`).

What the drag has done shows too:

- A turn fills a faint wedge from the old facing to the new, with a hollow
  triangle where it began. When the turn snaps (**Snap to Angle** on, or off
  with V held), small ticks on each object's ring show the facings that a
  snapped turn brings it to. The first selected object snaps to the angle,
  and the others turn by the same amount.
- A tilt fills the same wedge in its ring, hides the other ring, and shows a
  hollow dot where you took the ring.
- An arrow shows a faint line along its axis across the view, and a hollow
  dot where the object stood.
- The scale handle shows a hollow square where it began.

Where the drag snaps, the Status Bar says the snap: the angle for a turn, a
tilt, and the start location's turn, and the grid for a move and a scale (a
scale goes in steps of 0.05). It also says what V does during the drag:
"Snap", or "Move freely", "Turn freely", or "Scale freely". While you hold
V, it says "Snapping" or "Free".

The chips follow the light or dark theme. The handles look the same in both.

**The turning ring**: an amber ring lies around the selected object, with a
small triangle pointing the way the object faces.

- Lead the ring round from anywhere near it. The object turns with the
  pointer, and its facing shows in degrees.
- With several objects selected, each has its ring (with Shift, also its
  tilt rings and arrows). Any of these leads all of them, each about itself
  by the same angle.
- With **Together** on (in the **Placing** group), they turn about their
  middle as one, keeping their places, like a prefab turned whole. Q and E
  turn them this way too.
- A trigger or encounter turns by its outline. Alone, it turns about the
  middle of the outline, with an encounter's spawn points. With others, it
  turns with them when they turn together.
- **Snap to Angle** snaps the ring.
- **Tools › Options › Area** switches the ring off.
- The ring, tilt rings, arrows, and scale handle keep their screen size at
  any camera distance, about a tenth of the view's height (or width, if
  smaller). Thus on a small object, such as a piece of fruit on a table,
  they are as small as it is and stay in view.

**The tilt rings**: with **Shift** held, two upright rings, red and green,
take the place of the turning ring.

- The half behind the object is fainter, so that you can see which way it
  leans.
- Lead the red ring to tip the model about its X axis, and the green ring to
  lean it about its Y axis.
- The angle shows in degrees. **Snap to Angle** snaps it.
- This is the rotation of EE's visual transform, which **Adjust Location…**
  has as numbers: the red ring sets **Y rotation**, the green **Z
  rotation**, as the game reads them (see Adjust Location below).
- The model tilts, not the object. What the object blocks (its walkmesh)
  stays as it was.
- Creatures, items, doors, and placeables that are not **Static** have the
  rings. The game draws a static placeable without its visual transform.
  - A static placeable's right-click menu has **Make Dynamic**, which clears
    Static.
  - A dynamic placeable's menu has **Make Static**, which also removes the
    visual transform, as Aurora does.
  - The game draws static placeables, and finds paths around them, at less
    cost. Thus keep scenery that does not need to tilt static.
- A ring seen edge-on is led along its line. From straight above, both rings
  are lines over the object.

**The scale handle**: with **Shift** held, a white square stands on a stalk,
up and to the right of the selected object.

- Pull it away from the object to make the model larger, and push it toward
  the object to make it smaller. At twice the distance from the object's
  feet, the model is twice the size.
- The square follows the pointer. The handles of other selected objects move
  along their stalks by the same amount, and each scales about its own feet.
- The size shows beside the square. With **Snap to Grid** on, it goes in
  steps of 0.05.
- The model grows from its feet, so it stays on the ground, and the same in
  every direction. The game scales a model by one number (`ScaleX`),
  whatever its file's `ScaleY` and `ScaleZ` say. The handle writes all three
  alike, as Adjust Location's Scale does. A placed creature's Properties
  also have the scale, on their Appearance page, where each number can be
  set alone ([An object's scale](05-blueprints.md#an-objects-scale)).
- As with a tilt, the model changes but what the object blocks does not. The
  same objects take a scale.
- Escape drops the drag.

**Ctrl + wheel** scales the selected objects too, as in Aurora.

- With the pointer on one of them, up makes their models larger and down
  smaller, about a twentieth per notch.
- With something selected and the pointer elsewhere, Ctrl + wheel zooms
  slowly. Thus turning the wheel during a Ctrl + drag of the view does not
  change the selection's size.
- With nothing selected, it does nothing, as in Aurora: the view does not
  zoom.
- The size shows beside the pointer and in the Status Bar.
- It becomes one step of Undo when you release Ctrl or the wheel rests.
  Escape or Undo before then drops it.
- It works on creatures, items, doors, and non-static placeables. A static
  placeable takes no scale: clear **Static** in its Properties first. The
  Status Bar says so, and the wheel zooms slowly.

**The arrows**: with **Shift** held, three solid-headed arrows stand out
from the selected object: red east, green north, and blue up.

- Lead an arrow's head to move the object along that axis only. Its place on
  the axis shows in meters.
- East and north keep the object's height. A raised placeable stays raised,
  whatever the ground below. A trigger's corners go onto the ground under
  their new places.
- **Snap to Grid** snaps the move along the axis.
- Up raises or lowers the object, as Alt + drag does. Creatures stand on the
  ground and have no blue arrow.
- A click or drag on a handle (arrow, ring, scale handle) belongs to the
  handle, even where another object lies behind or on it. The exception: the
  ring of a selected trigger or encounter gives way to an object (not another
  outline) that stands on it.
- A click on a handle leaves the selection as it is.
- The arrows move the object itself, so they work for static placeables too.
- An arrow that points at the camera (the blue one, from above) is led up and
  down the screen.

**Lights**: to add a light, do one of these:

- Right-click the ground and choose **Add Light Here**, then a color.
- Choose a color in the palette's **Lights**, and click where the light goes.
  Shift + click places more. A right-click or Escape over the view stops.

Moonglow places the light 1.5 m above the ground, or the water's surface
over a lake, for custom lights too. The game's invisible light placeables
are "Light, White" and the six others in placeables.2da.

- In the game, such a light lights what is around it, with no custom
  content.
- It shows as a small sun in its color. You select, move, and raise it as
  any placeable.
- **Light Color** on its right-click menu gives it another of the colors.
- A selected light shows a ring in its color where the game's light ends,
  20 m out. The light fades all the way there.
- These are the game's fixed lights: seven colors, one reach.
- A hak that adds rows of the same kind (a `LightColor` on the model
  `dag_invisible`) adds to the list.

### Lights of any color and reach

**Tools › Options › Area › Lights of any color and reach, written into a
hak** is off by default, so that nobody writes into the haks of a persistent
world without meaning to. A project's `moonglow.toml` can set it for the
team: `[lights] generated`.

With it on, **Add Light Here** and the palette's **Lights** also have
**Custom Light…**. It opens a **Custom Light** section in the Right Dock,
showing a hidden or folded dock with the section in front. Its settings are:

- **Color**.
- **Radius**. The light ends at twice the radius.
- **Multiplier**, which makes the reach (not the brightness) longer, as the
  game does for a model light.
- **Priority**, 1 to 5. Where more lights shine at one place than the game
  draws, it keeps those of priority 1.
- **Flicker**: **None** (steady, as the game's lights), **Candle** (slight
  and quick), **Torch** (deeper), **Fire** (deep and quick, as flames leap),
  or **Pulse** (a slow, even swelling and fading).
- Whether creatures' shadows are cast from it.
- Whether it lights creatures and placeables as well as the ground.

A flickering light's model keys its color in its `default` animation, a
short cycle that the game repeats.

- Only dynamic placeables play their `default` animation. For a flickering
  light, Moonglow unchecks **Static** on the instance and sets `Static` to 0
  in placeables.2da. A note below the settings explains this.
- Moonglow also checks **Plot** to protect the light from damage.
- Use flicker only where you need it. Dynamic placeables take more work to draw.
  When an area loads, the game merges static placeables into the tiles.
  See [Static placeables, many at once](#static-placeables-many-at-once).
- If you check **Static**, the light stops flickering in the viewer and the
  game. Leave **Static** unchecked on blueprints that use the same row.
- **Make Placeables Static** leaves flickering lights dynamic and reports it.
- Moonglow writes steady lights as before.

The main action and **Cancel** are at the top of the section.

- The main action is **Write and Place**, or **Place** where the hak already
  has a light of the same settings, whose row is used again.
- On **Change Light…**, it is **Write and Change** or **Change**.
- Beside the actions, the section says where the light goes: at the point
  clicked, placed with a click, or how many lights it changes.
- If the main action is grayed out, the reason shows under the actions (for
  example, that you must choose the hak).
- While the section holds the keys (outlined in the accent color), **Enter**
  does the main action, also in a new hak's name field, and **Escape** is
  Cancel.
- **Escape** in the new hak's name gives up only that field. A second Escape
  cancels.
- A click anywhere else, Properties included, takes the keys from the
  section.
- The section closes with its area's tab, when generated lights are turned
  off, and when another module opens.

**Written Into** chooses one of the module's own haks (not the game's), or a new
hak with the name that you type. A new hak goes in the `hak` folder of your user
folder, at the top of the module's hak list. Nothing is chosen at first, except
the project's `[lights] hak` when it is one of the module's. Nothing is written
until a hak is chosen.

Before writing, the section says what it will write: the model (`mgl_` and
twelve letters and digits, named by the settings), placeables.2da with its
row, into which hak, from which copy of the table, and that the module's
players must have that hak. A persistent world sends it to them by NWSync or
by hand.

**Write and Place** writes them, first keeping a copy of an existing hak as
`.bak`. Moonglow then has the game data read them again, and puts the light
where the menu was opened or, from the palette, where you click next.

The placeables.2da that Moonglow writes is the copy that the game reads now
(another hak's or the game's), never a copy in the module file, which the
game does not read. The light's row goes at the end of the table, or at the
project's `[lights] first_row` (a range that the team keeps for lights).

- The hak must be the one whose copy the game reads, or above it. Moonglow
  refuses a hak below another hak that has placeables.2da, and the section
  says which to choose.
- A light with the same settings as one written before is the same model and
  row. Nothing is written again.
- Moonglow refuses a hak that is open in the hak editor. Close it there
  first.
- It refuses a light whose row would be past 65535, the last row that the
  game can carry (a very long table, or a `first_row` past it). The game
  would draw another row's model.

A light made this way shows as the game's lights do: a small sun in its
color, a ring where its light ends when selected, and the view lit by it.

- Such lights are listed under the game's lights in the palette's Lights and
  on Add Light Here.
- **Change Light…** on a selected light gives it other settings, as another
  row and model. Moonglow makes it dynamic if it now flickers, and static if
  it no longer does.
- Undo gives the light its row back. What was written stays in the hak.
- The area view plays a dynamic light's flicker while **Animations** is on.

**An encounter's spawn points** are each drawn as a 3D wireframe prism facing
the way that what spawns there faces, with its facing arrow on the ground.

- With the encounter selected, lead the tip of a point's arrow to turn it.
  **Snap to Angle** snaps the turn.
- Lead the square at the foot of the prism over the ground to move the point.
  The encounter stays.
- **Add Spawn Point** adds to the selected encounter, which a right-click on
  overlapping outlines keeps selected.

**An encounter's outline color**: encounters and their spawn points are
outlined in orange.

- To tell overlapping encounters apart, give one its own color: **Outline
  color** on a placed encounter's Properties › Basic (a swatch or the
  picker).
- Each pick is stored at once as one Undo step, a drag on the picker when you
  let go. Closing the picker, also with Escape, keeps the color.
- A selected encounter with its own color keeps it, drawn wider over a dark
  edge. Others turn the selection's color.
- **Default** removes the color.
- The color is a field of its own on the placed encounter
  (`MG_OutlineColor`), which the game ignores.
- Aurora drops the field when it saves, and the outline is orange again.
- Unlike a lock, a nasher project's files keep it, so a team shares the
  colors.
- Copy and paste, Update Instances, and Replace Selected keep it.
- Add to Palette and Export as Blueprint… leave it out of the new blueprint.

What you drag stays in hand while another button turns the camera, until you
release the button that holds it. For example, hold the middle button too and
swing the view, or move the view with **Middle drag moves the view**.
**Escape** drops the drag, and nothing moves.

**Snapping** (the header's **Snap to Grid** and **Snap to Angle**):

- The magnet (**Snap to Grid**) and turning arrow (**Snap to Angle**) switch
  snapping on or off. Both are off at first, and each list keeps its value
  while off.
- **Snap to Grid** moves objects to a grid when you drag, place, or paste
  them: 0.25, 0.5, 1, 2, 2.5, or 5 m, 1 m by default.
- The Snap grid starts at the area's corner, as the drawn grid does. A Snap
  value reaches every line of the drawn squares when it divides the side of
  the squares into equal steps. The list's tooltip tells you these values for
  the current **Subdivide**:

  | Subdivide | Snap values that reach every line |
  | --- | --- |
  | 10 m | all |
  | 5 m | 0.25, 0.5, 1, 2.5, and 5 m |
  | 2.5 m | 0.25, 0.5, and 2.5 m |
  | 2 m | 0.25, 0.5, 1, and 2 m |
  | 1 m | 0.25, 0.5, and 1 m |

  A larger Snap value that is a multiple of the side (for example, 5 m on
  2.5 m squares) also puts objects on lines, but skips some.
- **Snap to Angle** turns them in steps of 5°, 15° (default), 45°, or 90°, or
  **Other**, where you type the degrees. **Q** and **E** turn by this angle
  even when it is off.
- To flip the snapping for one drag, hold V: when off, the drag snaps to the
  values in the lists. When on, it moves and turns freely. This applies to a
  move, a turn with the ring, a tilt, a scale, an arrow move, a blueprint
  dragged onto the area, an encounter's spawn point, and the start location.
  V also works with Shift held for the handles. Release V to go back. Ctrl,
  before or during the drag, moves the camera.

With several objects selected, the first one snaps, and the others keep their
places and turns around it.

**Right-click** the selection for its menu.

- A right-click on an unselected object selects it first. Where only trigger
  or encounter outlines are under the pointer, a selected one stays selected.
- The items are in groups, with separators. From the top:
  - Open or look (**Preview**, **Open in Moonglow Viewer**,
    **Conversation**, **Inventory**, **Find in Palette**, **Go to
    Destination**, **Go to What Leads Here**, and **Focus Selection**).
  - **Adjust Location…**, **Position**, **Arrange**, **Lock**, and **Unlock
    All**.
  - The commands of the kind of object.
  - **Cut**, **Copy**, and **Paste**.
  - Make something or act where you clicked (**Add Light Here**, **Add Spawn
    Point**, **Create Waypoint**, **Set Start Location Here**, and **Test**).
  - **Reuse**.
  - The plugins' commands, and **The Area**.
  - **Delete** (the Delete key).
  - **Variables…** and **Properties**, last, as in Aurora.
- Items that cannot apply are left out. For example, **Arrange** needs two or
  more objects.
- With several objects selected, there is no **Preview**, **Find in
  Palette**, or **Variables…**. **Properties** shows when all are of one
  kind.

Some of the items are:

- **Find in Palette** (one object only, also in a read-only area, and not in Aurora):
  - It shows the Palette (unfolded, in front of the Preview) on the object's
    type, with the blueprint that the object was made from (its
    `TemplateResRef`) selected: in the Custom palette if the module's custom
    palette has it, else in the Standard palette.
  - Its categories open, and its row scrolls to the middle of the list.
  - A search that would hide it is cleared. One that finds it is kept.
  - The blueprint is then in hand, as if you clicked its row. A click in the
    view places another object. Escape or a right-click releases it.
  - If neither palette has the blueprint (removed from the module, or from a
    hak that it no longer lists), or the object names none, the Log says so,
    and the palette does not change.
  - The menus of a placed object in the Outliner and module tree have it too.
- **Go to Destination**: on one placed door or trigger with a destination tag
  (`LinkedTo`). It goes to where the transition leads, found as the game
  finds it:
  - If **Destination is a** is **Door** (`LinkedToFlags` 1), the door with
    that tag.
  - Else, the waypoint with that tag. Setup Area Transition gives a trigger
    the waypoint `WP_` and the trigger's tag, so a transition to a trigger
    goes to that waypoint.
  - Tags compare letter for letter: `WP_GATE` is not `wp_gate`.
  - The object is never its own destination. Thus two doors with the same
    tag that both name it lead to each other, as Setup Area Transition sets
    them up.
  - The destination's area opens or comes to the front, and the object is
    selected and framed, as Find Instance does.
  - If more than one object has the tag, the item opens a list, with a note
    that counts them. Each line gives the kind and area, and the position if
    two share an area. The first is marked **(the game's)**: the game takes
    the object that it loads last, the one placed later, or in the area later
    in the module's list of areas (see [Duplicate tags](#duplicate-tags)). An
    area not in the list is not loaded, so its object is never the game's.
  - If no object has the tag, the item is gray, and its tooltip says why, for
    example "No waypoint has the tag WP_GATE".
- **Go to What Leads Here**: on one placed door, trigger, or waypoint. It
  goes to the door or trigger whose transition leads here, by the same rule.
  - For a trigger, it finds what leads to the trigger's waypoint (`WP_` and
    the trigger's tag).
  - Of two objects with the same tag, only the one that the game takes is led
    to.
  - Several leading doors or triggers open a list with a note that counts
    them. If none leads here, the item is gray.
- Both items only look, so a read-only area has them. The menus of a placed
  object in the Outliner and module tree have them after Find in Palette. The
  Area Transition page of a placed door or trigger has a **Go To** button
  beside its destination tag
  ([Blueprints](05-blueprints.md#placeables-and-doors)). Aurora has no such
  commands.
- **Adjust Location…**: an exact position and bearing. For creatures, doors,
  items, and non-static placeables, it also has EE's visual transform (the
  model's scale, rotation, and offset).
  - It stays live while open:
    - Selecting another object (or nothing) saves unapplied changes, one undo
      step per save. The window continues with the new selection, or says to
      select an object.
    - A click outside the window also saves, and the window stays open.
    - In another builder's area that the project keeps read-only, nothing is
      saved. The window keeps your changes on the same object and says why,
      with OK and Apply off.
    - Dragging the object while the window is clean updates its numbers.
    - The view previews changes before you apply them.
  - The fields are in a four-column grid: X and Y, then Z and Bearing (°). Under
    **Visual Transforms**: **Scale** and **Animation speed**, then **X
    rotation**, **X translation**, **Y rotation**, **Y translation**, **Z
    rotation**, and **Z translation**.
  - The footer buttons:
    - **OK** (main button, Enter) applies and closes.
    - **Apply** applies and keeps the window open. OK and Apply are each one
      undo step.
    - **Cancel** and **Escape** take back changes since the last save, not
      those saved on a selection change or outside click. Undo takes those
      back.
  - The rotations are named as Aurora names them and the game reads them, not
    by their axes, and are made in this order, X outermost:
    - **X rotation** turns the model about its upright axis, as Bearing does.
    - **Y rotation** tips it forward or back about its own X axis (east at
      Bearing 0).
    - **Z rotation** leans it sideways about its own Y axis.
  - **Scale** scales all directions alike. The game draws `ScaleX` on all
    three axes and ignores `ScaleY` and `ScaleZ`. This field writes all three
    alike, as Aurora does. To set them alone, use the Scale row of Properties
    ([An object's scale](05-blueprints.md#an-objects-scale)). A file with a
    different `ScaleY` or `ScaleZ` keeps them until Scale changes, and the
    window says so.
  - The offsets move the model along the object's axes, turned by its Bearing
    but not by the rotations.
  - With several objects, only the visual transform fields that you change
    are set on each. A new Scale leaves each rotation and offset, and a new X
    rotation leaves each Scale.
  - The area view draws all of this as the game client does.
  - The client turns a door, placeable, or item only to a tenth of a degree,
    often a tenth less than its Bearing (90° draws as 89.9°), and the view
    does the same. Thus two wide panels end to end at 90° show a small step
    and a thin crack, in both. Visual transform rotations are not cut. To turn
    a model exactly, give it Bearing 0 and use **X rotation**, but the
    walkmesh stays at the Bearing.
  - None of this changes what the object blocks. The game keeps a placeable's
    or door's walkmesh at its position and Bearing and at its own size,
    whatever the transform, static or set by a script. **Object Walkmeshes**
    draws it there. To block more than before, a scaled-up placeable needs a
    larger walkmesh: use **Position › Bake Walkmesh to Transform…** (below).
  - A static placeable is offered no visual transform, as in Aurora. The game
    draws it without one: the server keeps it, but players do not see it. The
    window says to uncheck **Static** in its Properties.
  - Checking Static (in Properties, or Make Static) removes the transform, as
    Aurora does. A static placeable with a transform was thus made elsewhere.
    The window says so, and Verify warns (`static-transform`), with a **Take
    the transform off** button.
  - **Animation speed** is how fast the model's animations play: 1 as made, 2
    twice as fast (the script's `OBJECT_VISUAL_TRANSFORM_ANIMATION_SPEED`).
  - A script can give an object more than this. The window shows these under
    the fields and keeps them:
    - A creature's head, tail, wings, or cloak transformed alone
      (`SetObjectVisualTransform`'s scopes, kept in a saved game or a module
      made from one). The view draws it on that part, about its attachment
      node, as the game does.
    - An item's transforms (a three-part weapon lying in the area: whole,
      middle, top), drawn on those parts.
    - A lerp in progress (a value moving to another over some seconds), drawn
      at its end. Setting that value here ends the lerp. Leaving it keeps the
      lerp.
- **Focus Selection** (F or `.`): centers and zooms on the selected objects or
  start location, as described in [The camera](#the-camera). A double-click on
  an object's row in the module tree or Outliner frames it the same way.
- **Position**: quick ways to set where the selection stands and faces.
  - **Drop to Ground** (G) puts raised objects back on the ground. A trigger
    or encounter comes down (or up) whole until its lowest corner is on the
    ground.
  - **Drop onto Object** (Shift+G) sets each object on the placeable or door
    below its center (a skull on an altar, a book on a table).
    - It uses the model below, up to 2 m above it, or else the ground.
    - It does not apply to creatures.
    - **Onto Objects** places this way from the start, and with **Stick to
      Ground** also on, drags do too.
  - **Up to the Next Surface** (Page Up) and **Down to the Next Surface**
    (Page Down) move the selection to the next flat surface straight above or
    below the first selected object.
    - A surface is the top of a placeable or door model (a stall's counter,
      the shelf behind it, its awning), a bridge, an upper floor, or the
      ground. For example, drag a fruit to a food stand and press Page Up for
      the counter, then again for the shelf.
    - Only upward faces sloping less than about 45° count, not a counter's
      underside, a sloped roof, or a cliff. The selected objects do not
      count.
    - Other selected objects move by the same amount.
    - Creatures, triggers, and encounters stay. If one is selected first, the
      log says so. If nothing is higher or lower, the log says that too.
    - They also move a blueprint about to be placed (from the palette or the
      Placeable Gallery). Its ghost goes up or down a surface and keeps that
      offset as the pointer moves (two up stays two up), and is placed where
      it shows. A newly chosen blueprint starts where the pointer puts it.
  - **Random Facing** turns each object to its own random direction, in steps
    of the **Snap to Angle** angle when that is on. Use it for trees and
    rocks placed in numbers.
  - **Bake Walkmesh to Transform…** (placeables) makes a placeable block as
    it is drawn, which the game never does by itself. For example, a large
    stone scaled down to sit on a desk still blocks the floor around the
    desk.
    - A bake gives the object a copy of its model under a new name
      (`mgbk_0001`), with the same model, animations, and textures, only its
      own name changed, compiled again.
    - Its walkmesh (`.pwk`) is the original's, scaled, turned, tilted, and
      moved by the visual transform, as the game draws the model.
    - It also makes a `placeables.2da` row copying the object's row with that
      model. The object's **Appearance** becomes that row, and its visual
      transform stays, so it looks as before.
    - The models go into the project's hak, which the module lists (the first
      bake adds it). The rows go into the project's rows file, which the
      project's build adds to its `placeables.2da`. The project file's
      `[bake]` names the hak, rows, and file (see [The project file](03-modules.md#the-project-file-moonglowtoml)).
    - Without `[bake]`, on a static placeable, or without a visual transform,
      the item is grayed out, and its tip says why.
    - It opens a **Bake Walkmesh to Transform** section in the Right Dock,
      which first says what it will make: the name, row, hak, rows file, or an
      earlier bake that it uses again.
    - It turns on **Object Walkmeshes**: the selection's walkmesh as it is
      (orange) and as baked (green).
    - **Bake** makes it, as one undo step that also takes back the hak and
      rows file.
    - Placeables with one model and one transform (within a millimeter and a
      tenth of a degree) share one bake: five stones baked alike make one
      model. Several selected placeables bake together.
    - **Bake** and **Cancel** are at the top of the section, then its plan
      lines, the two color chips, and its note. If Moonglow cannot bake,
      **Bake** is grayed out, with the reason under the buttons.
    - While the section holds the keys (outlined in the accent color),
      **Enter** bakes and **Escape** cancels. A click elsewhere, Properties
      included, takes the keys.
    - The section closes with its area's tab and when another module opens.
    - A model with no walkmesh has nothing to bake, and the section says so.
    - Until the project's build adds a row, the game has no such row, and
      Verify says so (`bake-row-pending`). Moonglow draws the object as the
      build will make it.
    - Moonglow never uses rows that the haks' or game's table already hold,
      or rows past 65535, the game's last.
    - The engine reads no `placeables.2da` from a module (this was measured),
      so the rows reach the game only through a hak.
  - **Unbake Walkmesh** (baked placeables) sets each back to the row that its
    bake copies: the model's own walkmesh, with the visual transform kept.
    The baked model stays in the hak until a save tidies it up.

  When you save, if any baked model or row is no longer used by a placed
  placeable or blueprint of the module, Moonglow asks:
  - **Tidy Up** takes them out of the rows file and hak, keeping a `.bak` copy
    of the hak.
  - **Keep Them** leaves them and does not ask about them again.

  Only this module is checked, and another module or a hak's blueprint can
  still use one, so nothing goes without a question. `mg bake-walkmesh` does
  the same from the command line.
- **Arrange** works on several objects. The first selected one leads, and
  objects keep their height above the ground.
  - **Line Up West–East** or **South–North**: on a line through the first.
  - **Space Evenly**: between the two farthest apart.
  - **Face Alike**: as the first faces.
  - **Mirror West–East** or **South–North**: about the middle of the
    selection, facings too.
- **Lock**: clicks and boxes do not select locked objects, so a click on one
  picks what is behind it.
  - **Unlock All** (in the menu anywhere in the area while objects are locked)
    frees them and shows their number.
  - The lock is a field of its own (`MG_Locked`), which the game ignores.
  - Aurora drops it when it saves, which unlocks the object.
  - Nasher project files do not carry it. Moonglow keeps a project's locks in
    its own folder (see [nasher projects](03-modules.md#nasher-projects-version-control)), so locking
    never shows in a diff.
  - A blueprint made of a locked object is not locked.
- Kind commands: doors have **Reverse Door** and **Initial State** (open or
  closed, locked). Placeables have **Initial State** (open, active…). Sounds
  have **Mute** or **Turn On**. Triggers and encounters have **Redraw
  Polygon**, and **Remove Corner** on a right-clicked corner of a selected
  one. Encounters also have **Add Spawn Point** (at the right-clicked point).
- **Cut** (Ctrl+X), **Copy** (Ctrl+C), and **Paste** (Ctrl+V) work as the
  keys, except that the menu's **Paste** places at once at the right-clicked
  point, while Ctrl+V waits for a click. At the same point, both put copies in
  the same place (on a lake, a placeable on the drawn water). With nothing
  copied, **Paste** is gray: "Nothing copied to paste".
- **Conversation**, **Inventory** (creatures, placeables with an inventory,
  stores).
- **Open in Moonglow Viewer** (creatures, items, placeables, doors) shows the
  object as placed, with its own colors and parts. See [Open in Moonglow Viewer](02-main-window.md#open-in-moonglow-viewer).
- **Reuse** keeps the selection to place again. Add to Palette and Export as
  Blueprint… take one object at a time.
  - **Add to Palette** makes the instance a new custom blueprint. Its ResRef
    starts with [your builder code](03-modules.md#your-builder-code), if you
    have one, and is named as Aurora names it:
    - Creature or item: the blueprint's name, numbered past those in use
      (`w2guard` gives `w2guard002`, `nw_wswls001` gives `wswls003`).
    - Placeable, door, trigger, sound, or waypoint: the blueprint's name
      without a reserved prefix (`nw_`, `plc_`, `x0_`…) where free
      (`nw_waypoint001` gives `waypoint001`), else numbered (`mgp_utd001`).
    - The new blueprint opens in its window. OK keeps it. Cancel or Escape
      takes it back, and the instance names its old blueprint again, as in
      Aurora. With Options' **Closing a window cancels its changes**, the
      tab's close button does so too.
  - **Export as Blueprint…** writes the instance, made and named the same way,
    with the items that it holds as item blueprints, into an archive (`.erf`).
    It is not added to the module. The archive also holds the module's
    resources that the instance uses (scripts, conversation), for **File ›
    Import…** elsewhere. The module tree's menu of a placed object has it too,
    at its top level.
  - **Save as Prefab…** keeps the selected objects under a name, for example
    a group of placeables to copy (see Prefabs below).
- **Test › Test From Here** starts the game at the right-clicked point,
  facing as the camera looks, with the module as it is now (see [Build, verify and test](09-build-and-test.md)). **Test From Here, Choose Character** does
  so through the game's character selection.
- **Create Waypoint**: select one creature, right-click where you want the
  waypoint, and choose it. For a creature tagged `Guard`, waypoints are named
  `WP_Guard_01`, `WP_Guard_02`, and so on, with the first free number in the
  module.
  - Select the creature alone to see a line through its numbered waypoints in
    this area, with **Show Creatures** and **Show Waypoints** on. The line uses
    the placed creature's tag, including capitalization.
  - It stops at the first missing number. Of two waypoints with one tag, the
    first in the area's waypoint list wins.
  - Use it to check the order. It draws straight segments without checking
    obstacles. The creature's scripts decide how it walks.
- **Create Set…** (waypoints) names the selected waypoints `<name>_01`,
  `<name>_02`…
- **Levelup Wizard…** (creatures).
- **Setup Store…** sets up a creature or placeable as a shopkeeper (see [Setup Store](#setup-store)).
- **Add Popup Text…** gives a placeable a line that it speaks when clicked.
- **Variables…**: the object's local variables, offering the project's
  [described variables](03-modules.md#described-variables).
- **Properties** (last): the object's properties as placed, which can differ
  from its blueprint.
  - They open in a tab or window with OK and Cancel, as the Properties panel's
    **Open in Tab** does. The panel (lower Right Dock) shows the selection's
    without either ([Blueprints](05-blueprints.md#instances)).
  - With several objects of one kind, one window edits them together: a
    changed field changes in all.
  - It shows the first object's values, with **≠** before a field where others
    differ, as for blueprints edited together. Every set field has the mark:
    names in every language, descriptions, sliders, colors, appearances,
    conversation, variables, and each of an area's flags. Rest on the mark to
    see what it means. The note over the fields says "≠: they differ there".
  - With more than 65 objects, the others are not compared: no field is marked,
    and the note says "more than 65 selected: mixed markers omitted".
  - A list that the Visuals page sets whole (texture and animation
    replacements, shader parameters) says so under its heading where lists
    differ.
  - List pages (inventories, classes, skills, feats, spells, and the rest) are
    edited on each object, as for blueprints edited together
    ([Blueprints](05-blueprints.md), "Lists edited together"). An entry that
    some have is marked ≠ with how many. Adding gives it to each object that
    lacks it, and removing takes it from each.

### Setup Store

**Setup Store…** asks what Aurora's Store Setup Wizard asks: the shopkeeper's
lines, the store blueprint, and a friendlier faction for a hostile shopkeeper,
on three steps (Conversation, Choose Store, Finish) listed at the left. Each
page has a page bar over it, and the footer has **< Back**, **Next >**,
**Finish**, and **Cancel**. You can resize the window.

**Finish** makes these as one undo step:

- The conversation (`store001`).
- The script that opens the store (`openstore001`), calling the game's
  `OpenStore`, or `gplotAppraiseOpenStore` with appraise checks.
- The store, placed where the shopkeeper stands, with its blueprint's tag.
- The shopkeeper's conversation.

If the module already has a conversation or script of the name that you
typed, it is replaced, and the first page says so under the name.

A server with its own way to open stores (prices, reputation, logs) says so
in the `[store]` section of the [project file](03-modules.md#the-project-file-moonglowtoml):

- `open_script`: the reply that opens the store runs this script, and no
  `openstoreNNN` is written. The wizard's page says so. The log warns when
  neither module nor game has the script.
- `tag`: the store's tag. `{area}` is the area's tag, and `{n}` is the first
  number that no other object of the module has (`{area}_STORE_{n}`), or of
  the area for a tag that `[tags] unique_in_area` names. Without a pattern, it
  is the blueprint's tag, with a number if taken. No two stores share a tag,
  and the last page shows it.
- `blueprint`: the store blueprint chosen at first.
- `keeper_variable`: a String variable set on the shopkeeper to the store's
  tag, for the project's script.

### Dragging outside the area

By default, a drag stops at the edge of the area. To move scenery beyond the
last tile, turn on **Tools › Options › Area › Allow dragging outside area**,
select existing placeables, and drag them across the edge. If the selection
has any other kind of object, the drag stops at the edge.

With **Snap to Grid** on, the first placeable snaps and the others keep their
spacing. Each placeable beyond the tiles keeps the height it had when the
drag started, even with **Stick to Ground** on. Drag it back over the tiles to
use the floor again.

You can move the pointer up to five tiles (50 m) past each edge, even with the
tile border hidden. Farther out, the selection stays at its last position, so
that a small movement near the horizon cannot send it far away. For an exact
position, use **Adjust Location**. To move along one axis, hold **Shift** and
drag the red or green arrow.

## Placing objects

Choose a blueprint in the palette and click in the area, or drag it onto the
area from the palette or module tree. Until it is placed, a see-through copy
in a blue box follows the pointer to show where it will go, on the snapping
grid when **Snap to Grid** is on (hold V during a drag to flip that). A door
goes on the hook in reach (see below). Moonglow places and pastes nothing
beyond the area, and no copy shows there. To put a placeable there, place it
inside first, then [drag it across the edge](#dragging-outside-the-area).

**Q** and **E** turn the copy as they turn a selection (with Shift, by 90°).
The object is placed facing that way. A door on a hook faces as the hook does.

With **Onto Objects** (header, beside Together) on, the object goes onto the
top of the placeable or door under the pointer, found from its model (a book
on a table), the same position that Drop onto Object sets. If that top is more
than 2 m above the ground (a tree's canopy), the object goes on the ground.

Shift + click places the object and keeps the blueprint chosen. A right-click
or Escape over the view lets it go. If a window is in front, it takes Escape,
and the copy and corner coordinates wait for the pointer to return.

### Stick to Ground

A dragged object keeps its height above the floor, so one raised into the air
stays there. To set it on the floor instead, turn on **Stick to Ground** in
the header, beside Onto Objects. The button is lit while on, and during a drag
the status bar says "Stick to Ground".

Hold **Space** during a drag to flip it for that drag, as V flips the
snapping. The status bar says what Space does now. Space does not flip it
while a button or field has the keyboard (Space presses that button), so
click the view first. The key is fixed, as V is.

While it is on:

- Each dragged placeable, door, item, and store goes on the floor under it, as
  Drop to Ground (G) does (on a lake, a placeable goes on the water).
- An object sunk into the floor (a half-buried rock) keeps its depth.
- Waypoints and sounds keep their height. Creatures always stand on the
  ground. Triggers and encounters move as when it is off.
- With **Onto Objects** too, each goes onto the top of the placeable or door
  under its center, up to 2 m above the floor, as Drop onto Object (Shift+G).
  The dragged objects are not surfaces. With none under it, it goes on the
  floor.
- The drag is one Undo step. A small hand-set height (`MG_Lifted`) is removed,
  as Drop to Ground removes it.
- A drag along one arrow keeps the height, as when off. Alt + drag still
  raises and lowers.
- The switch stays as you leave it. Like every header toggle, it is a command:
  give it a key in **Tools › Options › Keyboard**.

**Doors** go on a tile's door hook when you click or drop them within 4 m of
one. While a door is chosen, the hooks show as short green lines across the
doorways, the target one bright, and the door faces as it does. Where a
doorway between two tiles has a hook in each, the hook of the tile under the
pointer is used. With no hook in reach, the door goes where you click or drop
it, on the ground, as a placeable, and **Q** and **E** turn it.

Hold **Alt** (Option on a Mac) to place a door freely near a hook. No hook is
lit then. On Linux, the window manager takes Alt + click to move windows, so
press Alt after the mouse button, before you release it. The Status Bar says
which placement it will be: *On a door hook* or *Free*.

Some tiles have two floors, with stacked doorways, each with its hook. The
hook nearest to the floor under the pointer is used (point at a balcony for
the upper one). **Page Up** and **Page Down** choose the next hook up or down,
shown bright, and the choice stays while the pointer stays near the stack. At
a stack, the Status Bar shows *Page Up / Page Down: Other door hooks here*.
Moving to other hooks goes back to the nearest one. With no hook above (or
below), Page Up (or Down) does its usual job. This also applies to a placed
door dragged onto a stack.

A dragged placed door moves freely and snaps onto a hook within reach, facing
as it does. To keep it off, hold Alt, pressed after the drag begins (Alt +
drag otherwise raises the selection). A freely placed door turns as any object:
Q and E, its ring, and Adjust Location.

A pasted door (Ctrl+V, or a prefab) goes on a hook within 4 m of where it
lands, facing as it does, with the hook bright. The other pasted objects keep
their places around the first object. Each hook takes one door. Alt + click
places pasted doors freely. With no hook in reach, the door goes where it
lands, turned as the original was. At a stack, Page Up and Page Down choose the
hook of the first pasted door.

Aurora places doors on hooks only. Builders moved them off with Adjust
Location. Moonglow places doors anywhere. When a tile changes (painted,
replaced, Change Tileset, Resize Area), Moonglow removes only the doors that
stand on the tile's own door hooks, and freely placed doors stay.

### Water and tiles with no walkmesh

**Water.** On a tile with water, a placeable goes on the visible water surface,
when you place it from the palette, paste, drag, or paint it, or use Drop to
Ground (G), as in Aurora. The walkmesh under water can be far lower: in a lake
of Rural, it is 3.4 m down and the water 1 m down, so a placeable on the
walkmesh would be hidden on the lake bed.

- Moonglow finds water from the tile's model: a mesh whose texture is shiny
  water (its TXI has `bumpmaptexture shinywater`), which the 3D view also draws
  as water. It uses that mesh's height, not a fixed one.
- This applies only to placeables. Creatures stand on the walkmesh, because the
  game moves them onto walkable ground, and Aurora does not save an area with a
  creature in an incorrect location. Waypoints, items, sounds, and stores also
  stay on the walkmesh, where the game keeps them.
- A placeable dragged from water to grass stands on the grass, and floats again
  when dragged back.
- The position line at the bottom left of the view shows the pointer's position
  (for example, `15.00, 15.00, -1.00`). When a placeable is ready to be placed
  (a palette copy, a paste, or Paint with placeables), it shows the placement
  height, the water's on a lake (-1.00 in Rural). Otherwise it shows the
  walkmesh height (-3.40, the lake bed), about the ground itself, and nothing
  goes to it.

**A tile with no walkmesh.** Some tiles have no model, or a model with no
walkmesh (for example, a tile that a hak removes). There:

- A placed, pasted, or painted placeable goes on the tile's floor, at the
  tile's height.
- A dragged object goes where you release it and keeps its height.
- Aurora places and pastes nothing there, and moves an object dragged there, or
  one off the area, to the area's corner (0, 0). Moonglow does not, because the
  game keeps a placeable at its position on such a tile, reading the ground as
  grass.

### Drawing triggers and encounters

Click each corner, then double-click to close the outline. When you draw
or redraw a trap, the pointer becomes a crosshair. The trap's name shows
beside it, and the outline is red. This works with **Overlays › Traps** off.

To draw a rectangle, follow these steps.

1. Click one corner.
2. Press Alt. The rectangle to the pointer shows.
3. Click the opposite corner.

Its sides run east and north, and it is placed at once. **Redraw Polygon** works
the same way. You can hold Alt during the click or release it before. On Linux,
many window managers keep an Alt + click to move the window, so release Alt
first. Escape drops the outline so that you can start point by point. To lie
another way, turn it afterward by its ring.

However you click, Moonglow saves a trigger or encounter as Aurora does:

- Its corners run counterclockwise, seen from above, from the westernmost
  corner. Of two equally far west, the first one you clicked comes first.
- The object itself stands at the first corner that you clicked.
- Each corner is 0.025 m above the ground under it.

This matters for area transitions: the game shows one under the pointer, and
lets a player click it, only when its corners run that way and lie on the
ground. A trigger drawn or redrawn in any way is always saved so.

**Redraw Polygon** also puts the object itself at height 0 with every corner on
the ground, as Aurora's does. This cures a transition raised or left off the
ground. Verify's `transition-hidden` check finds transitions saved clockwise, or
left a meter or more off the ground at another level (see [Build and Test](09-build-and-test.md#verify-module)).

When you move a trigger across the ground or paste it, in any area (a drag, the
east or north arrow, a new X or Y in **Adjust Location**, a turn with Q and E),
each corner goes back on the ground under it, in the same undo step. A trigger
raised or lowered on purpose (Alt + drag, the blue arrow, Adjust Location's Z)
stays. When the ground changes under an unmoved trigger (terrain brush, tile
height, Change Tileset), it is left as it was, as in Aurora. Then run Verify for
an area transition: it says which are left at another level, where the game can
hide them.

### Reshaping a trigger or an encounter

A selected trigger or encounter shows a small square handle at each corner,
except on a locked object or in a read-only area.

- **Move a corner:** drag its handle. It moves over the ground, 0.025 m above
  it, snapping to the **Snap to Grid** grid (V flips it).
- **Add a corner:** double-click an edge. The corner goes at the point nearest
  the pointer, shown by a small hollow ring. Where an object stands on the edge
  (a door, a waypoint), a click or double-click goes to the object.
- **Remove a corner:** right-click its handle and choose **Remove Corner**, or
  point at it and press Delete. At least three corners stay. At three, **Remove
  Corner** is off, Delete does nothing, and the Status Bar says why.

On a corner, the Status Bar shows **Drag: Move corner** and **Delete or Right
Click: Remove corner**. On an edge, **Double Click: Add corner**.

Each change is one Undo step, and saves the outline as **Redraw Polygon** does:

- The corners run counterclockwise, seen from above, from the westernmost
  corner. A moved corner that becomes westernmost becomes the first. Of two
  equally far west, the one that was first before the change stays first.
- The object moves to its first corner, and its corners are relative to it, as
  Aurora writes them.
- Every corner goes on the ground under it, and the object goes at height 0.

Thus an area transition stays visible and clickable, and `transition-hidden`
stays clean.

Moonglow refuses a change that makes the outline cross itself, because the game
cannot tell its inside and does not show or click the transition correctly.
While you drag a corner to such a place, a red chip beside it says **Crosses
itself**. On release, the corner goes back, and the Status Bar says why. The
same applies to a corner removal that would cross, and to a corner less than
5 cm from the next. An outline that already crosses accepts every change, so
that you can untangle it.

### Find Instance

**Edit › Find Instance…** opens the Bottom Dock on **Search Results**. The
panel's header is the search form: **Search For** (the kinds), **In Area**,
**From Blueprint**, and **With Tag**, with **Search** (main button) and
**Clear**. The hits show under it in a table (Type, Tag, Area, Blueprint), and
the form's line counts them ("No objects found", "1 object found", "12 objects
found").

- Enter in a field starts the search. Escape in a field closes the Bottom Dock.
- Tab goes through the form to the table heads, where the arrow keys choose a
  hit.
- Shift+Tab goes back into the form, and after Enter in a field, back to that
  field.

In the smallest window, the form scrolls by whole lines, and Tab scrolls a field
into sight.

The search is a job, with progress and **Cancel**. Click a column head to sort
by it, and again to reverse. Click a hit to choose it. The arrow keys, Page Up,
Page Down, Home, and End move the choice. Enter or a double-click goes to the
object. Ctrl+C copies the row. If you opened the table by its command over an
area, it keeps the keys until you click elsewhere, even with the pointer over
the area. The Status Bar shows its keys.

If objects were added to or removed from a hit's area since the search, going to
it searches again instead, the log says so, and the list shows the area as it is
now. Closing the module clears the search.

### Prefabs

**Prefabs** are groups of placed objects saved under a name, such as a camp, a
market stall, or a furnished room, and are the way to copy a group of
placeables around.

- **Saving:** select the objects (click, Ctrl+click, or a box), then use **Save
  N as Prefab…** in the header's More menu (with several selected), **Reuse ›
  Save as Prefab…** on the right-click menu, or **Save Selection as Prefab…** in
  the palette's **Prefabs**.
- **Placing:** choose it in the palette's **Prefabs** (beside the blueprint
  types) or under **Edit › Prefabs**. It follows the pointer as a paste does,
  and a click places it, with the objects' places and heights above the ground.
- **Contents:** rest the pointer on a prefab in Prefabs to see the number of
  objects of each kind and their tags.
- **By keyboard:** after a click in the list (or F6), it is outlined. Up, Down,
  Page Up, Page Down, Home, and End move a cursor, and Enter places the prefab.
- **Renaming:** right-click the prefab and choose **Rename…**.
- **Deleting:** right-click and choose **Delete**. A prefab is not part of the
  module, so Edit › Undo does not restore it. **Undo Delete** above the list
  restores the last one deleted, until you close Moonglow.
- **Copy and paste** do the same without a name: Ctrl+C on a selection, then
  Ctrl+V in this area or another. **Q** and **E** turn what you paste (also a
  prefab) about its place before you put it down. Each copy keeps its height
  above the floor under its original. One 0.25 m or less above it goes on the
  ground under the copy, also up and down steps. A hand-set height is kept (see
  Alt + drag in the table above). Where a tile has a higher face above the
  original's center (a building block behind a planter at its wall), the copy
  goes on the ground where you put it. Copying puts "Moonglow Toolset: 3
  objects" on the system clipboard, because with an empty clipboard, Windows
  gives Ctrl+V nothing to do. If a paste puts a tag on a second object,
  Moonglow says so (see [Duplicate tags](#duplicate-tags)). A pasted trigger
  lands with its corners on the ground, while Aurora leaves it as high as the
  ground at the source.
- **Any area, any module:** prefabs are kept in `prefabs` in Moonglow's data
  folder (see [Troubleshooting](13-troubleshooting.md)). To share them, copy the
  `.prefab.json` files.
- **Blueprints:** an object keeps everything that it had when saved, and works
  without its source blueprint.

## Duplicate tags

A copy keeps its original's tag. A script that looks up a tag
(`GetObjectByTag`) finds only one object, the one loaded last: the copy placed
later, or the one in the area later in the module's list of areas. Thus a copied
start waypoint, rental door, or store takes its original's place, or the other
way round, with no error.

**Tools › Options › General › Show duplicate tags warning after a paste or a
copy** controls a warning. When on, a change that puts a tag on more than one
object of the module (its areas and their placed objects) is reported in the log
and the **Duplicate Tags** window: "KREZK_RENTAL_DOOR is now on two objects".
This covers any way of giving the tag:

- A paste (Ctrl+V, a placed prefab).
- An object placed from the palette.
- A tag typed in Properties (when you leave the field).
- **Create Set…**, which numbers its waypoints apart from other waypoints, not
  from other objects of the area.
- The Tags of Find and Replace.
- **Set a field** in Advanced Search.
- Edit Together.
- A plugin's change.

The window names the change ("“Paste” put tags on more than one object of the
module"). An Undo, a Redo, or a tag set back to what it was asks nothing. Only
these tags are reported:

- Tags that a builder set (not the blueprint's own tag, as the module, its haks,
  or the game have the blueprint. An unfound blueprint counts as set).
- Tags that the project wants unique.

Every kind of object is checked. A creature, waypoint, trigger, or store pasted
with its blueprint's tag asks nothing, and one with a typed tag asks. Thus the
typed waypoints of a spawn system ask, but creatures placed from blueprints do
not. A static placeable never asks.

The option is **off by default**, because Aurora has no such warning and builders
put one tag on many objects on purpose (spawn waypoints, generic triggers).
**Don't warn again** in the window turns it off. Tools › Options › General turns
it on.

The project file can set `paste_warning`, which wins over the option, and then
the window does not offer Don't warn again. Without it, an option that is on warns
as above. An option that is off warns only of the tags that the project wants
unique (`unique`, `unique_in_area`), the team's own rule, and of nothing if it
names none.

The window's buttons:

- **Retag** (main button, Enter) gives each new object with such a tag a unique
  tag with a number that no object has: `LAMP_2`. `STORE_7` becomes `STORE_8`.
  `Patrol_01` becomes `Patrol_02`, keeping the number's width. It is one undo
  step. Where only one object made in that area had the tag, a door or trigger
  made with these objects whose **Linked To** names it (a door pasted with its
  waypoint, an area copied with its transitions) is changed to the new tag. Thus
  the copy's transitions lead within the copy, and the original's within the
  original.
- **Retag All** (an area copied where the project warns of any tag, below) also
  retags the tags that the window only counted.
- **Keep Tags** (last) leaves the tags, for objects that no script looks up, and
  closes the window, which has no Cancel.

The window does not stop the editor. If the module changed behind it (an object
deleted, an Undo), Retag retags nothing, and the log says so, because the objects
can be no longer where the window found them.

Find References finds tags spelled in scripts, such as `"KZ_INN_EXIT"`. The
window names those scripts ("Spelled in scripts (1: kz_exit.nss line 1)"), and
the log names them after a Retag. A script belongs to both original and copy, so
Retag leaves it, and it finds whichever object the game finds first.

An area copied with **Edit Copy…** in the module tree has every tag of its
original's objects, with its own tag set to its ResRef (the Copy window's Tag
field follows the ResRef until you change the Tag). With the option on, the
window lists the area's own tag where another object has it (an area has no
blueprint), the builder-set tags, and the project's unique tags.

With **Edit Copy…** of a blueprint (palette or module tree), a tag that another
module blueprint has is reported in the Copy window and log, without stopping the
copy: "KZ_GATE is kz_gate.utw's tag too: what is placed from either has it". With
the option on, a typed tag is checked. Keeping the original's tag asks nothing,
as in Aurora, unless the project wants it unique or warns of any tag.

`mg set`, `mg apply`, and `mg areas --set Tag=…` warn the same way ("warning:
WP_DOOR is now on two objects: a script finds one of them by it
(GetObjectByTag)"), following the project's `paste_warning`, or, if unset,
warning of each tag that the command sets and of the project's unique tags. An
object placed by `mg apply` whose blueprint is not the module's is taken to have
its blueprint's tag.

`[tags] paste_warning` in the [project file](03-modules.md#the-project-file-moonglowtoml) is one of:

- `"custom"`: as above.
- `"any"`: every tag except a static placeable's. For an area copy, the window
  lists only the area's own tag and the unique tags, counts the rest, and
  **Retag All** retags them.
- `"unique"`: only the tags in `unique` and `unique_in_area`.
- `"off"`.

Verify Module warns of a tag that the project wants unique when two objects have
it.

Some scripts look for a tag in their own area only, such as a store's, which a
vendor's script finds as the nearest object with it. `[tags] unique_in_area`
names tags that can be on one object per area. A paste counts them in the target
area ("KZ_SQUARE_STORE_1 is now on two objects in kz_square (the project wants
\*_STORE_\* unique in each area)"). Objects in different areas are intended, and
reported only with `paste_warning` `"any"` ("KZ_SQUARE_STORE_1 is now on two
objects"). A whole-area copy does not report them. Verify Module warns of such a
tag twice in one area.

## Painting placeables

The placeable brush is for trees, rocks, bushes, and rubble. **Paint** on the
[tool shelf](#the-tool-shelf-and-the-compass), or **B** with the pointer over the
area, turns it on. It paints the placeables chosen in the palette onto the
ground, instead of placing one per click.

Choose them in the **Placeables** palette (game's or module's). Click one, or
**Ctrl + click** more, and Ctrl + click a chosen one to take it out. The brush
picks among them at random. While Paint is on, the **Brush** section under the
palette list names them ("2 chosen"), each with **×** to take it out.

Paint paints placeables only. With none chosen, the Status Bar says "Paint: choose
placeables in the palette". With a door, waypoint, or other kind chosen, it says
"Paint works with placeables: choose some in the palette". The view then works as
with Select Objects:

- Clicks and boxes select, a drag moves, and Delete, copy, and paste act on the
  selection.
- A double-click on the ground goes to Select Tiles and turns Paint off.

What is in hand (a door or waypoint from the palette, a gallery appearance or
light, the start location) is not placed: a click places and selects nothing, and
no copy follows the pointer. Boxes, drags, and keys work as before, as do the
clicks of a paste, a redrawn outline, and Select Tiles.

Escape or a right-click turns Paint off, but first drops a paste or redrawn
outline in hand, with Paint staying on.

While Paint is on, its settings take the header's left group. **Show** stays on
the right, and the Outliner eyes also show and hide each kind.

- Choose **Scatter**, **Row**, **Fill**, or **Erase**. In a narrow pane, the
  current mode's button opens the list.
- Scatter takes **Radius** and **Density**. Erase takes **Radius**. Fields that do
  not fit beside the mode are at the top of **Brush**.
- The **Brush** popover, titled with the mode, has the rest:
  - **Count all**, **Spacing** and **By size**, **Flow**, **Turn spread**, and
    **Scale**, in Scatter.
  - **Gap**, in Row and Fill.
  - **Height** and **Lock**, in all modes but Erase.
  - The header's **Snap to Grid** and **Snap to Angle** under **Placement
    Snapping**, separate from the random facing of **Turn spread**.

In a very small split, look in **More** for **Brush**. The settings are kept.

- **Scatter** paints in a green circle on the ground. Press to lay a dab, drag to
  continue, or hold still until the circle is full. **Shift + wheel** sets the
  **Radius**.
- **Density** is how many placeables one tile of ground (10 by 10 m) holds after
  painting. The brush adds until the circle has its share, counting the chosen
  blueprints already there, or every placeable with **Count all** (painting trees
  among rocks then counts the rocks). Thus painting a place again fills gaps and
  adds no more.
- **Spacing** is the smallest distance between the brush's placeables and any
  other, between middles, or with **By size** between sides (from each model's
  scaled box), so a large tree keeps further from the next than a shrub does.
- **Flow** is how much of the circle's missing part each dab adds. At 100%, a click
  fills it at once. Lower values fill it as you go over it.
- **Turn spread**: each placeable faces as **Q** and **E** turned the brush, plus or
  minus half this value. 360° (default) gives any direction, 0° all alike. **Snap
  to Angle** snaps facings.
- **Scale**: each scale is picked between the two values and multiplies the
  blueprint's own. The rest of the blueprint's transform (tilt, offset) stays.
  Static placeables take no scale.
- **Height** raises placeables above the ground. Below 0, it sinks them (roots in
  a slope, half-buried rocks).
- A dab uses ground of the same kind as under the brush's center (**Ground
  Walkmesh** shows walkable faces green, others red):
  - From walkable ground, placeables go only on walkable ground, staying on the
    street at a wall's foot, not on the roof or into the wall.
  - From unwalkable ground (rock, deep water), only on unwalkable ground: on a
    shore, a water dab stays on water and a grass dab on grass.
  - With no walkmesh under the center (a tile with no model), they go on a flat
    plane at the center's height.
  - They go at the level nearest the pointer's, and the circle follows that
    ground.
- On water, placeables float on the visible surface (see [Water and tiles with no walkmesh](#water-and-tiles-with-no-walkmesh)), and so do the pointer and circle.
- **Row** lays pieces end to end (floor tiles, a fence, benches). Drag from start
  to end.
  - Each piece faces along the row. **Q** and **E** turn the pieces on it, and
    Shift + Q by 90°, for a piece long the other way. A piece takes up its model's
    length along the row.
  - **Gap** adds room between pieces. Below 0, they overlap. A model's box
    includes everything that sticks out, so a small overlap can make floors meet.
  - **Snap to Grid** snaps the start, **Snap to Angle** the direction.
  - It uses ground of the kind where you pressed (pressing on the street keeps it
    there). A piece whose spot is on other ground, such as a building block, is
    skipped, and the next keep their places. To lay a walkway across water, press
    on the water. The row is on its surface. **Height** raises it.
  - With several placeables chosen, each piece is a random pick.
  - A row's end is ringed in green. A drag begun within a meter of it continues
    from there, with its first piece against the last of the previous leg, so a
    fence goes round corners.
- **Fill** covers a rectangle in rows (a floor). Drag corner to corner, in any
  direction.
  - **Q** and **E** turn the grid and rectangle by the **Snap to Angle** angle
    (Shift + Q by 90°). Each piece faces along the grid.
  - A row lays pieces end to end, each by its own length and **Gap**, with their
    middles on a line, so a shallow piece is centered on a deep piece's row, not
    against its near side. The next row begins past the deepest piece, plus Gap,
    so different sizes pack as they are.
  - The first piece's corner is where you pressed (snapped by **Snap to Grid**).
    Pieces cover the rectangle, so the last row and piece can reach a little past
    it.
  - A fill lays at most 2,500 pieces. If small pieces (dice, coins, candles) or an
    overlapping Gap need more, the pieces go farther apart to still cover it. A
    smaller rectangle keeps them closer.
  - A flat piece (painting, sign, ivy), less than a quarter as deep as wide, has
    rows as far apart as it is wide, like its columns, not a solid slab. Row does
    the same with pieces turned by 90°.
  - As with Row, it uses ground of the pressed kind, skips pieces on other ground,
    and **Height** raises it.
- **Erase** removes the chosen blueprints' placeables that its red circle (sized as
  in Scatter) is dragged over. Each gets a red cross until you let go, then they go
  as one step, **Erase Placeables**. Locked and other placeables stay.
- **Lock** locks what the brush puts down, as the selection's **Lock** does: clicks
  and boxes pass through, the eraser leaves it, and **Unlock All** frees it.

Before a press, the dab that a click would lay (for Row or Fill, the first piece)
shows see-through under the pointer, and a click lays exactly that. A stroke's
placeables show see-through until you let go, then go in as one step, **Paint
Placeables**. Escape or a right-click during a stroke drops it. At other times it
turns Paint off, keeping the chosen placeables. For a very large dab or stroke,
only the first four hundred show see-through, and the Status Bar says how many
more are laid.

## Painting terrain

To paint with the area's tileset, choose **Tiles** in the palette (Right Dock). It
works as Aurora's Terrain tab does.

- **Terrain brushes** (grass, water, cliffs… whatever the tileset has) and
  **Raise/Lower** act on the tile corner nearest the pointer.
  - Raise/Lower's right button lowers. A terrain brush's right-click opens the
    [tile menu](#tiles) for the tile under the pointer, keeping the brush. (In
    Aurora, it puts the brush down. Here, Escape or the menu's first item, **Put
    Down**, does.)
  - Drag to mark every corner the pointer passes, in yellow. Running the drag back
    unmarks. Shift + drag marks the whole rectangle from where it began. On
    release, the marked corners are painted, and one undo takes back the drag.
  - For tiles of other shapes or the whole area, see [Filling tiles](#filling-tiles). The cursor shows the four tiles that a stroke changes.
  - Raise/Lower moves no object: what stands on the ground stays at its height.
    Flatten Tiles and Shift Height with Keep connections move objects with the
    ground (see [Tile Properties](#tile-properties)).
- **Crossers** (roads, streams, walls, doorways) go on a tile's edges. Click near
  a side to put one on that edge, as in Aurora. A doorway in a wall is one click
  on the wall.
  - The cursor is the quarter of the tile by that side, red where no tile fits.
  - Drag to lay a crosser along a way through the tiles the pointer passes. Where
    the tileset has no tile for it (a road into a wall, a corridor through a
    room), Moonglow skips the place and lays it on either side, as Aurora does.
    Those quarters are red while you drag. A stream across a road is laid as a
    bridge.
  - A drag straight across a tile can wander up to 2.5 m off its middle. To turn
    within a tile, move toward the exit side. Running back over the path lets go
    of what it passed. Shift + drag lays the crosser round the rectangle's outline
    from the starting tile (straight on a rectangle one tile wide).
  - To remove a crosser, right-click a quarter that it already crosses (blue
    cursor). This works as the Eraser would, leaving other crossers, and the brush
    stays chosen.
- **Groups** (buildings, big features) are placed whole. Right-click to turn one
  before placing. It stays chosen. Over part of another group or feature,
  Moonglow refuses it, as Aurora does: red cursor, and a click flashes that
  group's tiles red, with a Status Bar note. Erase it first. With **Allow editing
  tiles of groups and features** on (Tools › Options › Area), the new group
  removes the other whole instead.
- **A group or feature is one thing.** The area file does not record which tiles a
  group placed. Moonglow knows a tileset group standing whole, each tile in place,
  all turned and raised alike.
  - Next and Previous Tile Appearance, Rotate Tile, Refine Tile, Shift + click of
    the Eraser, and Shift + click and Shift + right-click of a terrain leave its
    tiles.
  - A terrain that would change one of its tiles is refused: the Status Bar (or,
    from the area's own menu, the log) says why and that the Eraser removes all of
    the group, and its tiles flash red. Painting beside it, where its tiles still
    meet the terrain, works.
  - With **Allow editing tiles of groups and features** on, each tile changes
    alone, and the Status Bar warns when a group is left partly changed. Undo puts
    it back.
- The **Eraser** takes crossers off a tile. On a group or feature tile, it removes
  the whole group or feature, replacing it with fitting ground. Shift + click steps
  the tile through other fitting tiles. Dragging marks tiles (run back to unmark,
  Shift for a rectangle) and erases on release.
- **Refine Tile** (Moonglow's own) steps the clicked tile through the other tiles
  that fit there, whatever it holds, and never paints. It goes in Aurora's order,
  as Shift + right-click does (each turn of a tile, then the next tile), so look
  and rotation change together, not at random: click on to come round. Dragging
  does this to the first tile, and every passed tile of the same kind (same corner
  terrains and crossers, so the tile fits) becomes that tile, turned to fit, so
  one stroke makes a run of wall alike. Other kinds stay, and the area's line says
  how many.
- The Tiles palette has the blueprint palettes' tools:
  - A **search** by brush name or tile model. It also finds a group or feature by
    its tiles' models, showing it as itself (one Gallery picture). Results show
    opened out as you type, and you can close headings again. Clearing restores
    each heading's state.
  - **Expand All** and **Collapse All**.
  - A count.
  - **List** or **Gallery**, as in the blueprint palettes, then **Exact Tile**.

  In the List, the arrows and count come first. In the Gallery, the switch, Exact
  Tile, and picture size slider come first (the slider on its own row if needed),
  with the arrows and count at the row's end. Above, the name row says the area's
  tileset (**City Exterior (tcn01)**). Each folder (Features, Groups, Terrain)
  ends with its count. In the Gallery, each terrain and crosser has its tile
  count. A tool with a key shows it after its name (**Eraser X**).
- **By keyboard:** click a row, press Down from the search, or press F6. The list
  is outlined, with a ringed cursor.
  - Up and Down go through the drawn rows (not those of closed folders). Page Up
    and Page Down move by the list's height, Home and End to the first and last.
  - Right opens a closed folder or goes into an open one. Left closes a folder or
    goes out to it. Enter does what a click does.

  In the Gallery, the rows are the folders and each terrain and crosser heading.
  Focused pictures keep arrow keys of their own. W, A, S, and D still move the
  camera, and the area's letter keys still work.
- In the **Gallery**, each terrain and crosser is a heading that opens and closes
  over pictures of every tile it can make: each variant and transition (no group
  tiles). A tile is seen from the south-west, as an area opens, or from a corner
  that shows much more (a chasm wall). Its model name is below on one line, cut
  with an ellipsis if too narrow. The heading name still chooses the brush. After
  you click a picture, the arrows choose the next, as in the blueprint Gallery.
  Click a picture to paint with that tile itself:
  - A click places it, a drag places it in every passed tile, and Shift + drag in
    every tile of the rectangle (for other shapes, see [Filling tiles](#filling-tiles)).
  - A right-click turns it a quarter.
  - Drag a picture into the area to place it where dropped. The surrounding tiles
    fit to it (a bit of road brings the road into its neighbors).
  - Double-click it for the tile view: the model to turn and zoom, the tileset's
    facts (terrain and height of each corner, each edge's crosser, lights, loops,
    doors, sounds), **Paint with It**, and its textures ([A tile's textures](#a-tiles-textures)).
  - Choosing a picture then **Refine Tile** gives **Refine Tile ->** and the
    model: it turns the tiles you click or drag over into that tile where it fits,
    leaving the rest. Click the picture again, or another brush, to let go.
- **Exact Tile** (beside List and Gallery) is grayed except with the Gallery or a
  tile or group chosen from it. It puts a picture-chosen tile in **alone**.
  - A click, a drag (every passed tile), or a dropped picture puts exactly that
    tile, turned as the right-click turns it, at the replaced tile's height.
  - No neighbor, corner terrain, height, or crosser is adjusted, so it may not
    meet them (a wall end in open ground, a castle lip alone). Builders otherwise
    did this by hand in the area's `Tile_List`.
    [Verify](09-build-and-test.md#verify-module) names a tile that does not fit a
    neighbor (`tile-seam`). The preview and cursor show the one tile.
  - Its lights and door-hook doors are chosen as for a painted tile. This is how
    the plugin API's `set_tile` puts a tile.
  - A one-tile group (a Fort Interior staircase) is replaced. A larger group or
    feature tile is refused (red flash), unless **Allow editing tiles of groups and
    features** is on, when the tile goes in and the Status Bar warns. Each click or
    drag is one undo step.
  - A **Groups** or **Features** picture with the switch on also goes in as is: its
    tiles in their cells, turned by the right-click, at the height under its first
    tile, with nothing fitted around it (a staircase among walls). It is refused
    where it would leave part of another larger group.
  - It is off at first and remembered. When off, painting works as above. A placed
    tile is an ordinary tile: terrain painted beside it rechooses it where corners
    change. Set its height with Tile Properties' **Height**. To put in a tile the
    Gallery does not show (a group piece), use **All Tiles (Ignore Fit)** of Tile
    Properties ([Tiles](#tiles)).
- In the Gallery, **Features** and **Groups** are pictures too, each as it stands
  in open ground, with the neighbors it changes (a one-tile castle gate in its
  castle, a boat in its water). Click one to place it (right-click in the area
  turns it), or drag it in.
- **A press on an object**, with a tile or group in hand (Gallery, Exact Tile on or
  off), goes to the object, as with no brush:
  - A click selects it (Ctrl + click adds or removes), a drag moves it and the
    selection, its rings and arrows turn and slide it, and the brush stays.
  - Nothing is previewed over an object, and the Status Bar says where the press
    goes. A press on bare ground places as usual, and a drag from there paints
    every passed tile, under objects too.
  - To put a tile or group under an object, start beside it (for a tile, drag over
    it), hide its kind (header Show toggles), or lock it. Hidden, locked, or
    behind-a-raised-tile objects do not take the press.
  - A right-click still turns the tile or group. A picture dropped on an object
    still places it. Ctrl + drag and Alt + drag move the camera.
  - The painting brushes (terrains, crossers, Raise/Lower, Eraser, Refine Tile, and
    the tile tools below) take every press, objects included.
- **Next Tile Appearance** and **Previous Tile Appearance** (Moonglow's own) give
  the clicked tile another of the same kind, turned as the old one where it fits,
  with lights chosen afresh.
- **Rotate Tile** (Moonglow's own) turns the clicked tile a quarter
  counterclockwise (Shift + click: clockwise), keeping the tile, lights, and loops.
  It turns only where it still fits its neighbors:
  - Open ground turns every way, and a tile with matching opposite sides turns a
    half.
  - A tile with another terrain's corner, or a crosser at one side, fits only as it
    lies: the area's line says so, and it flashes red. To turn the terrain, paint
    it.
  - A group or feature tile turns only with the groups option on, where it fits.
- **With tiles selected** (Select Tiles on), clicking **Next Tile Appearance**,
  **Previous Tile Appearance**, or **Rotate Tile** in the palette steps each
  selected tile at once, as one undo step, as the tile menu does
  ([Tiles](#tiles)).
  - The tool is not chosen: Select Tiles and the selection stay, so another click
    steps again (three Next clicks go three appearances on). A click in the area
    still selects. Shift + click on Rotate Tile turns clockwise.
  - A tile that cannot step (no other appearance, does not turn, group tile) stays.
    When none can, the status line says why at its start, where a narrow view does
    not cut it, and the tiles flash red (the whole group for a group tile).
  - **Refine Tile** clicked there refines the selected tiles as a drag would: the
    first becomes the next fitting tile and the rest of its kind become it (with a
    Gallery tile chosen, they become that tile where it fits). The **Eraser** there
    deletes the selected tiles, as Delete does. Each is one undo step, keeping the
    selection.
  - With no tile selected, the tools are chosen and you click tiles.
- **Keys** (Tools › Options › Keyboard changes them), with the pointer over the
  area view: **X** Eraser, **T** Refine Tile, **N** Next Tile Appearance,
  **Shift+N** Previous Tile Appearance, **R** Rotate Tile, **Shift+R** Rotate Tile
  clockwise. With tiles selected, they act on them. Otherwise they choose the tool,
  and pressing again puts it down. The palette tooltips name the keys.
- Select Tiles, Eraser, Refine Tile, the three tools above, and Raise/Lower are at
  the top of the Terrain list, whatever the tileset's order. Raise/Lower shows
  wherever the tileset's palette (`<tileset>palstd.itp`) lists it, as in Aurora,
  whatever the `.set`'s HasHeightTransition says. A name missing from the talk
  tables (a custom string without the module's talk table) shows as its ResRef. A
  right-click with the Eraser, Refine Tile, or the three tools opens the tile menu.

The tiles a click would make show under the pointer, slightly see-through, in
place of those they replace (nearer surfaces over farther ones, such as a bridge
over water). This covers features, groups, terrain or raised-corner tiles, and the
Eraser's or Refine Tile's choice. While you drag a terrain, crosser, or Eraser,
the view shows what release would paint. The click or drag puts down exactly the
tiles shown, also where several would fit.

The cursor is green where a click paints and red where the tileset refuses. Click
there anyway and the tiles in the way flash red, as in Aurora: those with no
fitting tile for the stroke, or in a group it would break. The cursor is blue where
a click only chooses tiles again:

- A crosser over a quarter it already crosses.
- The Eraser with Shift.
- Refine Tile.
- The appearance and rotate tools (red where the tile has no other appearance or
  does not turn).
- A corner of the brush's own terrain (with Shift, the next fitting tiles).

Each stroke is one undo step. Moonglow paints as Aurora does: the same strokes give
the same tiles, heights, and crossers.

## Tiles

With **Select Tiles** on:

- A click selects a tile (past the area's edge, none, as for bare ground with
  objects).
- **Shift + click** adds a tile. Ctrl + click adds or removes one.
- A drag selects a box, including a drag that begins or ends past the edge.
  **Shift + drag** adds the box.

With Shift or Ctrl, a click on an object stays with tiles. Without them, it selects
the object and returns to objects.

**Delete** removes the selected tiles' crossers. A group or feature tile among them
removes the whole group, as the Eraser does. Aurora removes the tile alone, and
Moonglow does so only when **Allow editing tiles of groups and features** is on.

**Shift + right-click** steps the tile under the pointer through every fitting tile
in Aurora's order (as Refine Tile). It also works in object mode and, as in Aurora,
with a tile brush on ground without an object. No menu opens. Ctrl+C and Ctrl+V
copy and paste tiles.

With Select Tiles in hand, the left group of the **header** holds these commands,
and **Show** stays. In a narrow pane, open **Tiles** for the clipboard, Delete, and
Tile Properties commands.

- **Refine Tile** (sparkles, T).
- **‹ Appearance ›** (Previous and Next Tile Appearance, Shift+N and N).
- **Rotate** (Rotate Tile, R). Shift + click or Shift+R turns clockwise.
- Three joined icons: **Cut Tiles**, **Copy Tiles**, and **Paste Tiles** (Ctrl+X,
  Ctrl+C, Ctrl+V). Paste needs copied tiles of this tileset, and a click places
  them.
- **Delete Tiles** (bin, Delete, and the Eraser's X).
- The **Tile Properties** toggle.

They act on the selected tiles as the tile menu and keys do, one undo step each,
grayed with no selection. In a very small split, look in **More**. The Tiles
palette's tools also stay, as brushes to click tiles without selecting.

A right-click on a tile opens the **tile menu** while Select Tiles is on or a tile
brush is in hand:

- **Put Down** and the brush's name (with a brush).
- **Next Tile Appearance**, **Previous Tile Appearance**, and **Rotate Tile**, as
  the palette tools, one undo step each. With Select Tiles, their keys (N, Shift+N,
  R) show.
- **Shift Height…** and **Flatten Tiles…** (see [Tile Properties](#tile-properties)).
- In Select Tiles: **Fill Selected Tiles with** the last palette terrain, tile, or
  group, **Fill Selected Tiles with Copied Tiles**, and **Select All Tiles**
  (Ctrl+A). See [Filling tiles](#filling-tiles).
- **Show Another Tile…** ([below](#another-tile-shown-as-settile-shows-it)), and
  **Stop Showing** where the clicked tile has another shown.
- The plugins' tile commands.
- **Delete** (in Select Tiles).
- **Tile Properties**, last.

While the view shows other tiles in the area, a note replaces the tile steps and
**Shift Height…**, and the menu has no plugin commands, **Delete**, or **Tile
Properties**. The ground menu has the note too, and no **Tile Properties**.

In Select Tiles, these items act on each selected tile, as the palette tools do with
tiles selected. With a terrain brush or tile tool chosen, they act on the clicked
tile.

Without either, a right-click on ground with no object opens the ground menu (as
Aurora's has Tile Properties):

- With nothing selected: the heading **Tile (x, y)**, then **Next Tile
  Appearance**, **Previous Tile Appearance**, **Rotate Tile**, and **Shift
  Height…**. Farther down are **Paste**, **Add Light Here**, **Set Start
  Location Here**, **Test**, **Show Another Tile…**, **Stop Showing**, and the
  plugins' area commands. **Tile Properties** is last.
- With objects or the start location selected: the selection's menu, with the tile
  commands in a **Tile (x, y)** submenu in the **Add Light Here** group. The start
  location's selection items are **Focus Selection** and **Adjust Location…**.

A right-click on an object opens the object's menu.

**Tile Properties** takes Select Tiles, puts a brush down, selects the tiles it was
opened on, shows the Tile Properties panel of the Right Dock, and turns that
panel's header toggle on.

The Status Bar says why a step was refused, in Select Tiles as with a brush, in a
note at the start of its hints.

### Filling tiles

You can fill the selected tiles, of any shape, with a terrain, tile, group, or
copied tiles. For the whole area, select all its tiles first.

1. In the palette, choose the terrain, tile (a Gallery picture), or group. Turn a
   tile or group by right-click, as when placing. The choice stays after you put
   the brush down.
2. Choose **Select Tiles** and select the tiles. **Select All Tiles** (Ctrl+A, or
   the tile menu) selects all.
3. Choose **Fill Selected Tiles with** and your choice in the tile menu, or **Edit ›
   Fill Selected Tiles**. For copied tiles (Ctrl+C in Select Tiles), choose **Fill
   Selected Tiles with Copied Tiles**.

With the pointer on the menu item, changing tiles are outlined and tiles in the way
are red. One undo takes back the fill.

- **A terrain** fills as the brush paints every corner of the selected tiles: the
  tileset chooses tiles by its rules, and surrounding tiles become transitions, as
  in Shift + drag. Heights do not change unless a tileset rule changes them. Edge
  corners are painted too, or keep their terrain where no tile fits.
- **A tile, group, or copied tiles** form a block, repeated from the south-west
  corner of the selection. Copies are cut where it ends. A cut group is left out,
  with ground in its place. All copies stand at the median height of the selected
  tiles, as Flatten Tiles finds it. Surrounding tiles fit to the block, and copied
  tiles keep their lights.
- A block repeats only if opposite sides match (a road on the north side alone does
  not repeat north-south). Otherwise nothing is filled, and the Status Bar and log
  say which sides.
- Group tiles are kept unless **Allow editing tiles of groups and features** is on
  (Tools › Options › Area). The other tiles are filled, the log says how many were
  kept and why, and those in the way flash red.
- Objects, the start location, and your lights stay where they are, as with every
  brush. To move the ground with what stands on it, use **Flatten Tiles…**.

### Tile Properties

While Select Tiles is on, **Tile Properties** is the lower section of the Right Dock,
under the Palette and Preview, replacing the object **Properties**. Below 1400
points window width, it is a tab beside them. In an area dragged into its own
window, it is the right pane. Its header says **Tile (4, 4)** or **6 tiles**, and it
follows the selection. With none, it says how to choose.

The header's **Tile Properties** toggle hides or shows it (remembered), and the tile
menu item always shows it. There is no OK or Cancel: changes are written at once.
**F6** stops at it after the Palette (in an area window, after the view), giving the
keyboard to its first control, and Tab continues.

It shows the **variants**: every tile that fits the chosen tile, as pictures, the
current one framed. A group or feature tile has none unless the groups option is on.
Click another picture to put that tile there at once, as one undo step.

With several tiles chosen, it shows the tiles that fit every one of them ("Variant
(48 fit every tile chosen)"), framing the current one only if all have it, turned
alike. A click puts it in each, at each one's height, in one step.

Widening the Right Dock fills it with pictures. The **Size** slider (64 to 224
points, 84 at first, remembered) makes them larger to tell alike tiles apart. Each
has its model name below. Hovering a picture smaller than the largest shows it at
that size beside the panel, never over the pictures. The same model turned
differently is listed again, turned (seen from the south-west), with the turn under
its name. After a click, the arrows move among pictures, and Enter places one.

Above the pictures, under **Lights and Loops**, are **Main light 1** and **2**,
**Source light 1** and **2**, and the check boxes **Animation loop 1** to
**Animation loop 3**, as in Aurora. A control needs what the tile model has:

- A light node named `<model>ml1` or `ml2`.
- A node `<model>sl1` or `sl2`, where a source light's flame burns.
- An animation `animloop01` to `03`.

Otherwise it is grayed out, a loop unchecked. The tileset flags
`MainLight1`…`AnimLoop3` do not tell this, because the game's tilesets have them for
every tile. If a model cannot be found or read, those flags are used (every light
and loop). Loops are looked for in the model itself, not its supermodel, as the
game's tile models have them.

With several tiles, a control shows if any has it, with the first tile's value. A
changed control goes to every tile that has it, even with the color already shown.
untouched controls keep each tile's value, each tile gets only what its model has,
and existing values for absent lights stay. **Defaults** restores the lighting
scheme's colors and the loops.

**Replacement texture**, under Height, is EE's `Tile_ReplaceTex`, which Aurora's
window lacks. A tile mesh can be drawn with the texture `replace_tex`, and the field
names what it is drawn with instead: a row of `replacetexture.2da`. It is grayed out
for tiles without such a mesh. Only the game's `tms01_c08_01` has one, and no
tileset uses it. The field is for your own tiles. It shows the row drawn (row 0
without the field). The game reads the field as row plus one, and Moonglow writes it
so. A value of 0 or past the table shows red, because the game crashes loading the
area. Verify finds it (`tile-replace`). **Defaults** leaves it.

Every change (light, loop, Height, Defaults, replacement texture) is written to the
tiles **as you make it**, shows at once, and is **one undo step** on every chosen
tile, named Tile Properties in Edit › Undo (**Ctrl+Z**). A dragged height is one step
for the whole drag. Only the control you change is written, and a value every chosen
tile already has writes no step. A tile placed from the panel's pictures (a variant,
an All tiles tile, or tiles turned by Turn) is its own step too. After any change
(yours, Undo, Redo, brush, paste, or plugin), the panel reads the tiles again.

**Height** (Moonglow's own) is the tiles' `Tile_Height` in the tileset's height
steps, with meters beside it. **-** and **+** (Lower Height, Raise Height) move a
step. You can type or drag any number, also below 0. Only the tiles change, not
neighbors, corners, or terrain, so a tile raised alone stands above the others with
gaps (to build up a single tile). The view draws the tile, walkmesh, and what stands
on it at that height, and objects over its square rise or fall with it.

The game stands a tile at its `Tile_Height`, whatever its neighbors' (tested from 3
steps below 0 to 1000 above, 5 km on Rural's 5 m steps, with the walkmesh).
Moonglow takes -1024 to 1024.

With tiles at different heights, the field shows **Mixed** until you set a value,
which all take. **-** and **+** step from the first tile's height. A group or feature
tile changes height only with the whole group chosen (all its tiles in Select
Tiles). Otherwise the control is grayed, saying "(a group's tile, without the rest
of its group)", unless the groups option is on. The minimap shows a tile's picture at
any height, as the game's does.

A step's height is the `Transition` in the tileset's `.set`, which the game reads
too, and a custom tileset can differ. Changing it moves every raised tile of every
area using the tileset, players need the same `.set`, and tiles modeled for one step
do not meet at another.

**Shift Height…** (Moonglow's own) raises or lowers tiles by height steps, each from
its own height. It is in the tile menu (Select Tiles or tile brush), the ground
menu, and **Edit › Tile Heights › Shift Height…** (the area shown last). Its values:

- **By**: steps up, or down below 0.
- **Tiles**: **Selected** (in Select Tiles, or the clicked tile) or **All** tiles. With
  none selected, only All.

OK is **one undo step**. What stands on the tiles goes with them by the same
distance: creatures, doors, placeables, items, sounds, stores, waypoints, encounters
(and spawn points), triggers (including area transitions), and the module's start
location. An object stands on the tile under it, or past the edge on the nearest edge
tile (an edge transition), and each trigger or encounter outline point follows the
tile under it, so an outline across shifted and unshifted tiles keeps to the ground.

Shifting selected tiles fits nothing around them, so gaps stay at the selection's
border, as the log and status line say. A shift past -1024 to 1024 steps is refused,
writing nothing, and the window says which tile and why. A group tile shifts only
with its whole group, as for Height. The game client draws a shifted area as before,
with the same lights and shadows (Rural and an interior, seen 3 steps up), and its
tile border moves with it, as the view's **Tile Border** does.

**Keep connections**, a check box under Tiles, keeps the ground in one piece when
you shift selected tiles. It is off until checked, then remembered, and available
only with **Selected** and a tileset whose palette has Raise/Lower. When on:

- Each selected tile corner moves by the steps, keeping slopes within the selection.
- Surrounding corners follow as with Raise/Lower: no neighbors more than one step
  apart. Thus one step up slopes the ring around, and three steps change three rings,
  without limit, up to the area's edge. Tileset rules apply.
- A selected tile that still fits keeps its tile, lights, and look. Other changed
  tiles get fitting ones, as from a brush.
- Each object on a changed tile moves with the ground under it, read from the old and
  new walkmeshes (without one, with the tile's lowest corner). Objects elsewhere stay.
  The start location moves the same way.
- Before OK, the view outlines the changing tiles, and the window counts them. If a
  tile cannot change, the whole shift is refused: tiles in the way show in the error
  color, the window says why (for example, a corner below height 0, which
  Raise/Lower forbids, or a group tile), and OK is unavailable.

OK is one undo step with tiles and objects, and the log says how many surrounding
tiles changed.

**Flatten Tiles…** brings the selected tiles to one height, joined to the tiles
around. It is in the tile menu under Shift Height… and **Edit › Tile Heights ›
Flatten Tiles…**, needs a selection in Select Tiles and a tileset whose palette has
Raise/Lower, and has no key at first (Tools › Options › Keyboard).

- **Height** starts at the median height of the selected tiles (a tile's height is its
  lowest corner). With an even count, the middle height moving fewer corners, or the
  lower if equal. You can type another.
- **Tiles** shows the number selected, how many can be flattened and kept, and how
  many change in all.

Every selected tile corner goes to the height, and none outside moves. Surrounding
tiles can change (to a slope), but their outer corners stay, keeping their other
connections. A tile cannot be flattened if:

- A surrounding corner is more than one step from the height.
- A tileset rule would change a surrounding corner.
- No tile fits, or a group tile would change.

The rest are flattened. Before OK, the view outlines changing tiles and shows those
in the way in the error color. After OK, those flash red, and the log and Status Bar
say, for example: "Flatten Tiles: 14 of 18 selected tiles at height 2, with what
stands on them; 4 kept (a corner of the tiles around is 2 steps lower)". A group
selected whole keeps its tiles. If none can be flattened, OK is unavailable. Objects
move as with Keep connections, and OK is one undo step with tiles and objects.

**All Tiles (Ignore Fit)** (Moonglow's own) is off until checked and stays on while
the same tiles stay selected. It shows every tileset tile, group pieces included, in
tileset order instead of the variants, with **Turn** (0°, ↺90°, ↺180°, ↺270°) and the
**Size** slider. Only visible rows are drawn, so a 1,872-tile hak tileset shows as
readily as a game one.

- Its **search** narrows by model name or tile number (`a04`, `117`), with a count of
  matches. Escape clears it.
- Scrolling the panel to its end (with the wheel over the rows above the pictures)
  leaves the switch, these rows, and pictures. **Expand** beside the switch keeps it so,
  hiding lights, height, and textures. **Collapse** shows the whole panel. With the
  switch off or a group tile selected, the panel is whole. The choice is remembered
  until **View › Reset Layout**.
- Choosing a Turn turns the chosen tiles at once, each keeping its tile, lights, and
  loops, fitting or not, with no neighbor changed, as one undo step. Pictures show
  that turn.
- Clicking a picture puts that tile in the chosen tiles as is, turned, at their
  height, fitting or not, with no neighbor changed (as **Exact Tile** does): one undo
  step, lights chosen afresh, doors updated, and objects moved with a new height.
- With the switch off, variants are only fitting tiles. Next and Previous Tile
  Appearance and Rotate Tile only ever give fitting tiles. The switch does not apply
  to a larger group or feature tile unless the groups option is on. A one-tile group
  changes or turns as any tile. A group piece placed alone counts as what is left of a
  group, which only the Eraser or that option changes.

### Another tile shown, as SetTile shows it

To see what a script's `SetTile` would make of a tile (a building that goes up, a
wall that falls), right-click the tile and choose **Show Another Tile…**. It lists
every tile of the tileset, as All tiles does. Click one to show it there at once, with
its lights, grass, and area edge, laid by **Turn** and **Height**.

The area does not change: nothing goes into its files, Undo, or Test Module. The
shown tile is gone when Moonglow or the area closes, or when the area is read again
(Reload Resources), resized, rotated, or given another tileset (the Log says so for
the last four). A read-only area can show other tiles, all of its own tileset.

A bar over the view says how many tiles are shown. **Show them** hides and shows them,
**Clear** forgets all, and **Stop Showing** in the tile menu forgets one. While they
show, nothing is painted: tile brushes, paste, tile steps, Shift Height, and Tile
Properties wait until you hide them. You can still place and move objects. Objects
stand on the area's own ground, those under another tile stay, possibly inside it or in
the air, and the grid, start marker, and Status Bar tile facts are the area's own.

**Copy as SetTile** (with several tiles, **Copy as SetTileJson**) copies the script
lines that set the tiles, with recalculated lighting and any grass and border. They
change `GetArea(OBJECT_SELF)`, the script's own area (put another there if needed), and
leave each tile's animation loops and lights, so add `SetTileAnimationLoops` and the
others yourself.

### A tile's textures

The textures that a tile's model draws, as the game finds them, are listed in Tile
Properties (folded under **Textures of** the model), the tile view, and the
**Textures** panel of the tileset editor (Tools › Tilesets).

The heading counts textures and missing ones. With several tiles in Tile Properties,
the first tile's list shows, and a variant you put in shows its own at once. Each
texture has a small picture (a PLT in its first colors, a cube map's first face) and:

- Its **name**, with **Copy**. A right-click also reads as text its material (`.mtr`)
  and `.txi`, offers **Open in Moonglow Viewer**, and **Copy All Names** (one per
  line). A name longer than 16 characters also shows as the game reads it (its first
  16).
- What the file is: **DDS**, **TGA**, or **PLT**, its size in pixels, its
  storage (**DXT1**, **DXT5**, **BC5**, **uncompressed**, **24-bit**…), its size
  on disk, and **where it comes from** in the load order: **Game data**,
  **Hak:** and its name, **Override folder**, **Development folder**, or
  **Module** (hover for the layer label as `mg which` prints it). **TXI** marks
  one that has it.
  - A DDS beats a same-named TGA within the folders, within the haks, and within the
    game's archives, in turn. The exception: a texture whose TXI has the rippling
    procedure (`proceduretype arturo`) and is not shiny water is read from its TGA
    wherever that is, over any DDS (for example, the game's lava `tde01_lava01`).
- What draws it, one line per way:
  - As which slot of which mesh nodes (**diffuse**, **normal**, **specular**,
    **roughness**, **height**, **illumination**, or **texture6** and on for a custom
    shader) and through which material: the one `materialname` names, else one named
    like its bitmap, whose textures replace the mesh's slot by slot (a replaced bitmap
    is listed as **not drawn**).
  - The **environment map** a texture's TXI names (`default` is the tileset's
    `EnvMap`, else `chrome1`), and water's `bumpyshinytexture`.
  - An emitter's **particles** and thrown models.
  - A light's **lens flare**.

  Hovering shows every node and where materials come from. The tileset's `EnvMap`,
  reflected where a texture names none, is listed too.
- **Missing**, in red, with a mark for its picture: the model draws the texture, and no
  DDS, TGA, or PLT of the name is in the load order.

Left out: meshes the model does not draw (`render 0`), the walkmesh (`.wok`), and the
doors on the tile's hooks (separate objects, with textures on the door's Visuals page).
The tileset editor reads the model from the game data, as its Preview does (module haks,
override, development), not a model only beside the `.set`.

### Resize Area

**Edit › Resize Area…** grows or shrinks the area at the north and east edges, as
Aurora does, or at two edges you choose there: east and south, south and west, or west
and north.

- Contents keep their place against the two unchanged edges, objects staying on their
  tiles, edge ones included (a door in an outer wall). Coordinates start at the
  southwest corner, so rows added south move everything north, 10 m a row, and columns
  added west move it east. The view moves too, keeping the same tiles on screen, on
  **Undo** and **Redo** as well.
- When shrinking, objects (and hook doors) on removed tiles are deleted, as in Aurora.
  An object on a line between two tiles counts as on the north or east one, so one on a
  new north or east edge is deleted and one on a new south or west edge stays. The log
  counts deletions, and **Undo** restores them.
- The start location moves with its tile. If its tile goes, it stays put, and the log
  asks you to place it again.

### Rotate Area

**Edit › Rotate Area…** turns the area and objects in 90° steps. A start marker in the
area turns with its tile, keeping its height and facing relative to the scenery. One
**Undo** restores both.

### Change Tileset

**Edit › Change Tileset…** lays the area in another tileset, keeping its objects,
sounds, lighting, variables, scripts, and size. Choose the tileset. The window lists
each terrain and crosser with its replacement: the same name where the new tileset has
it (Grass, Water, Road), else the new Default terrain and no crosser. You can change
each.

- Moonglow paints the layout as you would, and the tileset's placement rules fit tiles.
  Terrain, heights, and crossers are painted as far as tiles fit. Heights need height
  transitions, else the area is flat.
- The log says what could not be laid, which old groups (buildings and other set
  pieces) became plain terrain, and which doors changed: old hook doors go, and new
  tiles bring theirs, as with painting.
- It is one **Undo** step. To try a tileset and keep the area, **Edit Copy…** it first.

### Area Statistics

**Build › Area Statistics** counts tiles, objects, and model memory, in the **Resources
Used** tab of the Bottom Dock ([Build and test](09-build-and-test.md#area-statistics)).

## Claimed and protected areas

With a [claims table](03-modules.md#claimed-areas), an area another builder claimed
says so above its view and Properties, with who and since when. Changes are refused
(where the project keeps others' areas read-only) or asked about before a save.

A read-only area is for looking: you can move about, select objects, and open
Properties, but its tools are off:

- A drag selects or moves the camera, never an object.
- There are no rings, arrows, or scale handle, and Delete, Q, E, and G do nothing.
- Paint and Select Tiles are grayed.
- Palette blueprints, tiles, and pastes are not placed. A drop says so in the log.
- Its menu starts with a note saying why, then **Preview**, **Open in Moonglow
  Viewer**, **Find in Palette**, **Go to Destination**, **Go to What Leads Here**, and
  **Focus Selection** where they apply. The ground menu adds **Show Another Tile…** and
  **Stop Showing**. **Properties** is last.
- Module tree and Outliner object menus have no **Adjust Location…**.

Its Properties, and its objects', are gray, with **Close** instead of OK and Cancel.
typing is dropped, and Variables… is off. You can still move the module's start
location there, because it belongs to the module.

Where the project warns of unclaimed areas, an unclaimed one says so, with **Claim This
Area** beside the message. The area's tab menu and module tree menu have **Claim This
Area** or **Release Claim**, which write the table.

A merged (protected) area says that its Tag and ResRef are kept. Changing either, or
deleting the area, [asks first](03-modules.md#protected-areas) and offers a copy
instead.

## Area Properties

Right-click the area in the module tree and choose **Properties**, or click **Area
Properties** on the header. A rail of icons at the left names its pages by tooltip.
The pages follow one another on one scroll, as a blueprint's do
([the editors](05-blueprints.md#the-editors)). A rail click brings a page to the top.
**OK** and **Cancel** are at the right end of its header, which shows the area's name
and ResRef.

- **Basic**: name, tileset (fixed once made), and size.
- **Visual**: what Aurora's Customize Environment sets: the lighting scheme, day and
  night (or always one), sun and moon colors, fog colors and amounts, sun and moon
  shadows and their darkness (the view draws them, see **Shadows** above), skybox, and
  chances of lightning, rain, and snow. The schemes are in as many columns as fit. After
  you click one (or Tab to it), Up and Down go down the columns, Left and Right across,
  and Home and End to the first and last.

  Under the schemes:
  - **Copy From Area** copies another area's Visual page (lighting, fog, shadows, sky,
    weather), as one undo step. Tile lights stay.
  - **Saved Lighting** keeps this page's settings under a name (**Save This Lighting…**)
    with the tile light colors, and applies saved settings here. Tile lights stay unless
    **Tiles' Lights Too** (unchecked at each start) is checked, which picks every tile's
    main and source lights at random from the kept colors, commonest most often, as a
    scheme does. Saved lighting is yours, for any module, kept as small, easily shared
    files in the data folder (`lighting`). `mg areas --lighting` applies them from a
    terminal. Lighting from Moonglow 2.13 or older has no tile colors. The menu also has:
    - **Rename**.
    - **Delete**, with **Undo Delete** for the last one deleted.
    - **Make a Lighting Scheme**: adds it as an `environment.2da` row where you choose:
      the module's table, a copy of the game's table in the module, a module hak's table,
      a hak open in the hak editor, or a file. The row opens in the 2DA editor. After you
      save it there (then the hak's own Save writes the hak) and use **Tools › Reload
      Resources**, it is listed by label (no talk-table name), and the game's
      `SetAreaLightingScheme` takes its row. A scheme has no sky box or fog distance, so
      choosing it resets those to none and 45 meters.

  With several areas edited together, Copy From Area and Saved Lighting apply to each.
  - **Sky Box** previews the sky beside the hovered list row. Its **Gallery…** opens
    **Select Sky Box**: every `skyboxes.2da` row as its day sky from the ground toward the
    horizon, **(None)** an empty tile, "No picture" for a row naming no sky (a hak's
    reserved row), and the chosen one at dawn, day, dusk, and night. Click and **OK**,
    double-click, or press Enter to give it to this area and those edited with it, one
    undo step. **Cancel** or Escape keeps the old sky. Aurora's Sky Box is a plain list.

    The list and window show Aurora's rows, sorted by name as Aurora does ((None)
    included): each with a name or label, with a sky or not, but not those with label
    `****` or empty and no name (a hak's padding rows). If the area's sky box is such a
    row, its number shows, for example **(7)**, until you choose another.
- **Grass**: the area's grass by surface material (see [Grass](#grass)).
- **Audio**: day and night ambient sounds and volumes, music, battle music, environment
  sound effects, and music playing delay in seconds, as Aurora shows it. The file keeps
  milliseconds (90 is 90000). A non-whole-second delay shows whole seconds (47500 as 47)
  until you change it. **Play** beside a sound or track [plays it once](#area-sounds).
- **Events**.
- **Advanced** shows the tag, [UUID](05-blueprints.md#object-uuids), loading
  screen, Variables, No Rest, player vs. player, and the Interior, Natural,
  and Underground flags. The game reads the area's UUID from its GIT.
  **Shader Flags** are area flag bits 3 through 15, which custom shaders
  read from `areaFlags`. Stock shaders
  ignore them, and each means what a hak's shader makes of it.
- **Variables**: the area's local variables, edited in place (the Advanced page's
  Variables button opens the same).
- **Comments**.
- Area **Variables** are kept in the GIT, where the game reads them (`GetLocalInt` on the
  area). Variables written into the ARE read as 0, so opening Variables moves them to the
  GIT, one undo step. An existing same-named variable keeps its value. **Verify Module**
  lists areas that still hold them in the ARE.

  An area's `tdod_wallpaper` (`"#rrggbb"`, with a swatch in the Variables
  window) is the color The Domains of Dread's scripts give its wallpaper when a
  player enters, through `SHADER_UNIFORM_1` of `SetShaderUniformVec`, which the
  wallpaper shader reads as `scriptableVec1`. With **Shaders** on, the view
  draws it so. Other script uniforms (`SetShaderUniformFloat`,
  `SetShaderUniformInt`, `SetShaderUniformVec`, read by a module's custom
  shaders as `scriptableFloat1` to `scriptableVec16`) are zero in the view,
  because no script runs.

### Grass

The game grows grass on tile walkmesh faces by surface material (a `surfacemat.2da` row).
The tileset's grass (its `[GRASS]` section: texture, density, height, colors) grows on
**Grass** faces (material 3). An area can turn it off, and grow its own grass on any
material, on Grass instead of the tileset's, or on dirt, sand, snow, even an inn's wood
floor. These are what `SetAreaGrassOverride` and `SetAreaDefaultGrassDisabled` set at run
time. The Grass page sets them from the start. The view grows them as you change them,
including while you drag or pick a color. Each change is one undo step.

- **Grow the tileset's grass on Grass faces**: off removes it
  (`SetAreaDefaultGrassDisabled(oArea, TRUE)`). Below, the page shows the tileset's grass
  with its texture picture, or says that the tileset (an interior) has none.
- **The Area's Own Grass**: a box per material with its own grass, and **Add
  Grass to…** for another, starting as the tileset's grass. Its list has the
  area's tile materials first, most ground first (hover for square meters of
  walkmesh faces), then others dimmed. Grass on a material no tile has grows
  nothing, and its box says so. Each box has:
  - **Surface Material** (one already growing area grass is not offered twice).
  - **Texture**: a ResRef with its picture (the game's textures are four tufts,
    two by two: `grass`, `ttz_grass`).
  - **Density**: tufts per square meter of faces.
  - **Height**, in meters.
  - **Ambient Color** and **Diffuse Color**: the light the grass takes, as for
    tileset colors.
  - **Remove**.

**Where it is kept.** In the area's GIT (`area.git`), in its `AreaProperties`
struct, which the game reads when the module loads (not the same fields in the
ARE). The engine test `engine_grass` saves a game on the server and reads them
back:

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

**Aurora loses them.** Saving an area in Aurora (any change, then File › Save) drops
`GrassDefDisabled` and `GrassOverrides`, so it grows the tileset's grass and none of its
own. After Aurora, set the grass again in Moonglow, or keep it in a script.

They are not local variables, so scripts cannot read them. Run-time changes use
`SetAreaGrassOverride`, `RemoveAreaGrassOverride`, or
`SetAreaDefaultGrassDisabled`, which a saved game keeps in the same fields. The
module restarts with the GIT. A server can apply its own grass settings (from
its database, for example) in the area's OnEnter or the module's OnModuleLoad,
over the GIT.

`mg areas` sets them on many areas:

- `--grass Dirt:grass:3:0.5:0.5,0.6,0.3`: material (number or surfacemat.2da label),
  texture, density, height, then ambient and diffuse colors (optional).
- `--remove-grass Dirt`.
- `--tileset-grass no`.

The view draws grass closely enough to judge an override: near the camera, tuft
size, density, and colors match the game. Tufts gather in clumps with bare
ground between, as in the game, on average as dense as Density says: a clump per
5 square meters or so, within 1.4 m of its middle, sparse grass a tuft or two
per clump.

### Several areas together

**Edit › Edit Areas Together…** (or an area's module tree menu) opens **Edit
Areas Together** in front, with the keys, where you put it last ([The docks](02-main-window.md#the-docks)): a tab of its own that can go to a new
window, or a Right Dock section (**Move to Right Dock** and **Move to Tab** at
the right end of its top row). The top row has **Open in Tab**, **Cancel All**,
**Close**, and the count ("3 areas checked").

A rail has **Areas** (the module's areas, to check) and the editing pages.
Narrow the list by:

- Name or ResRef.
- Tileset.
- Kind: interior or exterior, above or under ground, natural or artificial.
- What areas hold (**Holding**):
  - **Music** played by day, night, or in battle (an `ambientmusic.2da` row,
    named as in the game).
  - **A variable**, by name, and value if typed (`tdod_rental`, `kz_* = 1`,
    where `*` works as in tags and case is ignored).
  - **A field's value** of the area or its sounds and music, by label and value
    (`MusicDay = 57`, `Fog* = 0`, `OnEnter = kz_*`).

Holdings include unsaved changes. **Check Shown** checks what the filters leave, **Uncheck
Shown** unchecks it, and **Uncheck All** unchecks everything. Advanced Search's **Choose N
Areas…** opens the tool with what it found checked (an area with a creature of a class, an
item property…).

**Save Set** keeps the checked areas under a name typed beside it, per module,
as a small JSON file in `area-sets` in the data folder, which you can share or
write by hand: `{ "module": "krezk", "areas": ["kz_square", "kz_inn"] }`.
**Check a Set…** checks it again, and **Delete Set** deletes the named set.

The section can have the keys (outlined in the accent color): a click in it
gives them, a click elsewhere (Properties too) takes them. With them:

- **Up**, **Down**, **Page Up**, **Page Down**, **Home**, and **End** move the
  checklist row, and **Space** checks it (the Status Bar shows these keys while
  the list has rows and the keys).
- **Enter** is Open in Tab, on the Areas page only.
- **Escape** is Close, never Cancel All: what was set stays.

In a field, **Enter** commits (on a shared page, to each area, and the section
stays), and **Escape** gives up the field only. Press it again to close. Opening
another module closes the section and forgets its checks.

**Open in Tab** (two or more areas checked) opens one Area Properties for them,
a tab or window with OK and Cancel, showing the first. With several areas chosen
in the module tree, **Edit N Together** opens the same.

The section's **Visual**, **Grass**, **Audio**, **Events**, **Advanced**, and
**Variables** pages edit the checked areas at once, one undo step per change,
without that tab. **≠** after a field label, or before a group of choices, marks
differences (a screen reader says "mixed"). In a narrow dock, fields go under
labels. If a checked area's Area Properties is open, a shared page says so and
offers **Show It**.

In the tab and section pages:

- Each change is set on each area as one undo step: lighting scheme (tiles get
  its lights), environment, fog, weather, day and night, ambient sounds and
  music, event scripts, check modifiers, player vs. player, loading screen, and
  No Rest.
- **Copy This Page to Every Area**, at the top of each page, gives the others
  what the page shows (the first area's values), changed here or not. On Visual,
  an area with a different lighting scheme also gets tile lights from the
  first's scheme, from the game data as choosing it does. one with the same
  scheme keeps its own tile lights.
- **Loading Screen** (Advanced, and a door's or trigger's Area Transition page)
  shows the chosen screen's picture under the list, and each screen's on hover,
  assembled as the game's `pnl_loadscreen` panel (or a hak's, such as a wide
  three-part texture) lays out the texture. A missing texture shows Aurora's
  small preview (`NAMEs`) where one exists.
- Interior, natural, underground, and shader flags change alone.
- **Variables** added or changed are set on each area, deleted ones deleted from
  each, and others kept.
- **Grass**: turning tileset grass off or on applies to each. Added, changed, or
  removed material grass becomes that material's grass in each, changing
  existing grass in place. Copy This Page gives the first area's grass as it is.
- Names, tags, and comments belong to each area and are not offered.

**Cancel All** takes back, as one step, every change the section's pages made
since the areas were last checked, **Edit › Redo** restores them, and Undo takes
them again. It never takes back other changes: it goes only as far as the last
change made elsewhere (a tab, window, or area view), and section changes you
undid yourself stay undone. A field you are typing in counts: its text is set
and taken back with the rest. Checking or unchecking an area starts afresh. It
is disabled, with a tooltip saying why, when nothing was changed here since
checking, or an Undo or other change came after the section's changes.

To give every underground area the same music: choose Underground on the Areas
page, click Check Shown, then go to Audio. `mg areas` does it too (see
[Command-line tools](11-command-line.md)).

## Static placeables, many at once

The game merges **static** placeables into the area's tiles on load, so they
cost less to load and draw than dynamic ones. **Placeables › Make Placeables
Static** (an area's module tree menu, also for several chosen areas) and **Make
Placeables Static in Every Area** (the **Areas** group's menu) set Static on the
placeables that lose nothing by it, as one undo step, and the log says how many
were changed, left, and why. These stay dynamic:

- **Useable** ones.
- Those tilted, scaled, or moved by a visual transform.
- Those with a script, conversation, trap, or inventory, or an animation on (a
  lit torch). A static placeable plays no animations and cannot be destroyed.
- Those with saved shader parameters (Properties › Visuals), which a static one
  does not show.
- Flickering Custom Light lights (**Flicker**), which would not flicker.
- Those with local variables, which scripts set and read (a lore stone, lamp,
  workbench). The server keeps a static placeable as an object that a script
  finds by tag, with variables, but it is Plot and seen as part of the tiles:
  lit or put out, opened, or destroyed, it stays as loaded. The log names each.
- Those the [project file](03-modules.md#the-project-file-moonglowtoml) names by
  tag or blueprint, or by variables that count (`[make_static]`). All variables
  count unless it names them, and tint variables `tdod_tint…` always count
  ([Tint](05-blueprints.md#the-editors)).
- Those with a tag that a module script spells as text
  (`GetObjectByTag("GATE_LEVER")`, a constant `"LAMP_01"`), which the script
  could destroy, animate, or make usable. The log names the script and line.
  Tags compare exactly, as in the game.

Tags that a script builds at run time (`"LAMP_" + IntToString(n)`) or names only
in a compiled script without source (a hak's) are invisible: put them in
`keep_tags` in the project file, or make the placeable dynamic again from its
area view menu. **Placeables › Make Placeables Dynamic**, on the same menus,
clears Static on all placeables of the area or module. `mg areas
--static-placeables` and `--dynamic-placeables` do the same.

## Area sounds

**Play Placed Sounds** plays placed sound objects as you move around: full
volume within the minimum distance, fading to nothing at the maximum, each
repeating, looping, or playing once as set. **Play Ambient Sound** and **Play
Ambient Music** play the area's ambient sound and music, by day or night as the
view shows. Tools › Options › Sounds sets which play when an area opens, and the
music volume.

In **Area Properties › Audio**, **Play** beside a day or night sound, day or
night music, or battle music plays it once at once, whatever the time of day,
playback switches, or music delay. Ambient sounds use the shown day or night
volume, music the **Tools › Options › Sounds** volume. With several areas, you
hear the first's settings. The preview changes no area and leaves the view's
sounds playing. **Stop**, choosing another row in that list, another preview, or
closing the editor stops it. **Play** is unavailable with no sound or a missing
file.

The game is stricter than Moonglow about sounds:

- Area music is a `.bmu` holding MP3, with or without the `BMU V1.0` header, or
  MP3 inside a WAVE as some tools write. A PCM WAVE renamed `.bmu` is silent.
- An ambient sound is a `.wav` holding a PCM or ADPCM WAVE.

Moonglow plays some files that the game does not, and says so in the log, once
per file and role:

- a WAVE as music,
- a music track that exists only as `.wav`,
- MP3 under `.wav` as an ambient sound, or a WAVE under `.bmu`,
- A sound that exists only as `.bmu`.

Area Properties previews follow these ambient and music rules. A placed sound or
a sound blueprint's sample uses a `.wav` holding a WAVE, or MP3 behind the `BMU
V1.0` header. Headerless MP3 is silent, and Moonglow says so. A positional sound
plays no stereo WAVE: make it mono or area-wide.

[Verify Module](09-build-and-test.md#verify-module) reports the same for every
area's music and ambient sounds and every placed sound (`sound-silent`).

## Making tilesets

**Tools › Tilesets** edits a tileset's `.set` file. **New Tileset…** starts one.
**Open Tileset…** opens a copy of a game tileset or one you are making beside
its models. A game or hak tileset opened from the Resources panel is view-only,
as text. An edit changes only its own lines, keeping comments, order, and
spacing.

The editor **header** has:

- A switch for five pages: General, Terrains and Crossers, Painting Rules,
  Tiles, and Groups.
- **Save** (the tileset file).
- **Make Palette**, **Check**, and **Render Minimap Pictures**.
- **OK** (save and close) and **Cancel** (close as last saved, asking about
  unsaved changes).

A narrow editor shows icons only, then moves buttons into **…** (More), the
switch and Save last. The Top Bar's **Undo** and **Redo** (Ctrl+Z, Ctrl+Y) act
on the tileset while the pointer is over the editor or its panels, or after you
last worked there. Ctrl+S saves the module and open tilesets. Closing a tileset
with unsaved changes asks first.

The **Right Dock** holds **Preview** over **Textures**.

- Preview diagrams the chosen tile: corner terrains and heights, edge crossers,
  and in the middle the model name (red if the game data lacks it), orientation,
  and doors, each also in a sentence below ("Door 1: doortypes.2da row 0, at
  (-0.58, 3.00, 0.20), turned 270°"). Where tall enough, the 3D model shows
  below, paused at first. Its Play animates water and emitters, and Pause stops.
  The header's end icon opens the model in its own tab.
- Textures has a row per drawn texture, red when missing. A click chooses it and
  shows Copy. Its tooltip has its picture, file, load-order source, what draws
  it, and materials. A right-click views its material or TXI, or copies its name
  ([A tile's textures](#a-tiles-textures)).

The **Outliner** lists General, Terrains, Crossers, Primary rules, Secondary
rules, Tiles, and Groups with counts. A group's arrow opens it, a row click goes
to its page and row (choosing the tile or group), keys are those of other
Outliners, and F6 reaches it.

The Status Bar counts tiles, groups, terrains, and crossers (tooltip: file path)
and shows keys. On Tiles, Click Choose a tile and Ctrl + F Find, with the
pointer over the page. Ctrl+S is the module's Save and saves nothing with no
module open. The header's Save saves only the tileset. A floating tileset brings
its panels into its window.

The pages:

- **General:** name, player-facing name, height step, border, default, and floor
  terrains, interior, height transitions, and grass.
- **Terrains and Crossers:** the lists, with **Add Terrain** and **Add Crosser**
  by name. **Rename…** renames one everywhere the file names it (tile corners,
  or edges for a crosser, the general border, default, and floor terrains, and
  the painting rules), as one undo step. A duplicate name, one with a space, or
  one over 16 characters (palettes use it as a ResRef) is refused with the
  reason. Areas name tiles by number and need no change. On save, the palette
  beside it (`<tileset>palstd.itp`) follows names changed since the last save,
  otherwise unchanged.
- **Painting Rules:** primary and secondary rules. A primary rule sets what the
  terrain brush changes beside painted corners: painting a corner *Placed* (at
  its height) beside *Adjacent* (at its height) makes that *Changed* (at its
  height). Secondary rules are kept and edited as the file has them. The brush
  follows the primary. Terrains are chosen from the tileset's, heights typed.
  **Add Rule** adds one at the end, all first terrain at height 0, and **Remove
  Last Rule** removes the last. The count follows.
- **Tiles:** a table with the columns #, Model, Corners, and Edges (only visible
  rows are drawn), with **Find** (by model or terrain, reached by Ctrl+F with
  the pointer over the page), **Duplicate Tile**, **Add Tile**, and **Remove
  Last Tile** (minus) above. A click chooses a tile and gives the table the keys
  (outlined): Up, Down, Page Up, Page Down, Home, End. Down from **Find**
  chooses its first result, and Enter does nothing more. The chosen tile's form
  is right of the table, or below in a narrow editor.

  The form has model, walkmesh, minimap picture, path node, orientation, corner
  terrains and heights, edge crossers, lights, animation loops, and **Doors**
  (the hooks where a placed door stands, `[TILEnDOORm]`). Each door has its
  `doortypes.2da` row (with label from the game data), position (X, Y, Z, in
  meters), and turn (degrees). **Add Door** adds one at the middle, **Remove
  Last Door** removes the last, and the tile's `Doors` count follows. A custom
  tileset's invalid count becomes the number of doors there are.

  **Add Tile** and **Duplicate Tile** add at the end, and **Remove Last Tile**
  removes the last. Areas store tiles by number, so middle tiles stay. The end
  is the last `[TILEn]` section (holes among sections counted), not `Count=`: an
  invalid count (`Count=1869573190`) or one smaller than the sections numbers
  nothing. A new tile goes after the existing sections, and `Count=` is set to
  match. Groups, terrains, and crossers are numbered likewise. A painting rule
  goes by its count. A field is set on its tile when you leave it, also by
  pressing a button.

  A **hole** is a tile without a `[TILEn]` section or `Model=` (an old
  hand-merged tileset can have one), listed in orange and noted over its fields.
  The game draws it as nothing, with no walkmesh, and painting never chooses it.
  Typing a model fills it. An added tile scrolls into view. The Terrains and
  Crossers and Painting Rules pages name sections their lists lack, which the
  game leaves out.
- **Groups:** name, size, and tiles of each group, bottom row first. **Add
  Group** adds a one-tile group of the Tiles page's chosen tile. Enlarge it by
  rows and columns. **Remove Last Group** removes the last.

The header also has:

- **Make Palette** writes `<tileset>palstd.itp` beside the `.set`, the painter's
  palette: one-tile groups as Features and others as Groups, then terrains,
  crossers, and the eraser. It also has raise and lower if the tileset has
  height transitions or any raised-corner tile.
  - Features and Groups go in a folder per terrain, as hand-made palettes do
    (Grass, Water, Castle…): the terrain most of a group's tile corners have. A
    group naming no set terrain goes in Special, and a category of one terrain
    stays flat. For the game's tilesets, the palette holds every group their
    hand-arranged palettes place, some of which have their own folders (City,
    Cliff). `mg tileset-palette` does the same.
  - If the file exists, it asks first, as Options › General › Questions ›
    **Files there already** says: **Replace 1**, **Skip Those**, or Cancel, with
    **Always do this**. A skip logs "Wrote no palette into … (1 existing
    skipped: …palstd.itp)".
- **Check** runs Verify's tileset checks: counts that disagree with sections,
  missing tile models, and unpaintable groups.
  - Findings go to the Bottom Dock's **Problems** under the file name with
    counts, errors first, replacing the last Check's, and the dock opens if
    there are any. With none, the log and Problems say so, and nothing opens.
  - Clicking a finding's place ("Tile 17, Model", "Group 0, Tile0") opens the
    tileset (again if closed) at that page and row, with the field focused.
  - When the checked text (open, or on disk once closed) changes, findings stay
    listed but say "Changed since the check", "Closed without saving", or "File
    not found", and are not counted. Undo restores the count when you return
    to the checked text.
  - The Status Bar's Problems switch counts current findings, red for any error.
    A file heading's right-click, or Delete with it focused, offers **Remove
    from Problems**. Closing the module keeps tileset findings.
- **Render Minimap Pictures** draws each tile from above and saves it as its
  minimap picture beside the `.set`: a 32-pixel TGA named by the tile's
  `ImageMap2D`, or `mi_<model>` if it has none. Models and textures beside the
  `.set` come before the game's.
  - If some exist, it asks as Make Palette does: **Replace N** draws all, **Skip
    Those** the others, Cancel nothing.
  - Tiles get `mi_<model>` names only when drawing proceeds, as one undo step.
    While other work holds the game data, nothing renders, names stay, and the
    log says "No minimap pictures rendered: the tileset folder can't be loaded
    while the game data is in use. Try again once it is done."
  - Drawing is one tile at a time with a progress window whose **Cancel** stops
    it ("Render Minimap Pictures canceled (3 of 40 written)"). The log counts
    written and skipped pictures.

**Changes from other programs**

With **Reload haks, override and development when they change** on
(Tools › Options › Folders › Game Content), Moonglow reloads an open
tileset shortly after another program saves it. You can keep typing in
another tileset. Moonglow keeps the selected tile and scroll position
when possible and records the reload in the log. Problems marks earlier
findings as out of date until you run **Check** again.

If you edited the same tileset, Moonglow keeps your changes, including
text you just typed. In **Changed Outside Moonglow**, choose
**Keep Moonglow's**, **Take the Files'**, or **Later**. If you choose **Later**,
**Save** asks again before it writes anything. If the file is incomplete
or missing, Moonglow leaves the editor as it was and logs one warning.

Areas and the Tiles palette draw tilesets from the game data, so one in the
override, development, or a hak redraws when that is reread, and one kept in the
module when its `.set` changes there: imported, changed on disk in a module
folder or project, written by a plugin (after its command), or restored by Undo
or Redo.

To use the tileset, put the `.set`, palette, models, walkmeshes, textures, and
minimap pictures in a hak (Tools › Haks › Build Hak from Folder…).
