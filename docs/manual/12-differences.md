---
type: Manual Page
title: Differences from Aurora
description: Where Moonglow deliberately departs from Aurora.
tags: [manual, aurora, differences]
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-09T01:40:39Z }
---

# Differences from Aurora

Moonglow aims to do what Aurora does and to write what Aurora writes. Where
Moonglow is different, it is different on purpose:

- **Edits apply as you make them.** Each edit is one step that you can
  undo, and **undo is unlimited**. Aurora's area undo has a set number of
  levels.
  - The **Properties** of a placed object in the Right Dock have no OK and
    no Cancel. The **Tile Properties** of a tile have none either. Each
    change is a step of its own, which Edit › Undo takes back.
  - The editors that open as tabs have **OK** and **Cancel** at the right
    end of their header. These editors are: the Properties of a
    blueprint, the Properties of a placed object that you opened with
    **Open in Tab**, Module Properties, Area Properties, a conversation,
    the journal, and the factions. OK and Cancel mean what they mean in
    Aurora. Cancel sets back what you changed in the tab since you opened
    it, as one step.
  - Moonglow saves a 2DA, a hak, a tileset, the talk table, and a script
    when you tell it to. Thus their OK saves and closes. Their Cancel
    first asks you, and then closes as last saved.
- **Tabs and docks, not dialogs.** Every editor is a document tab that
  stays open beside the other tabs. If you set **Open editors** in
  Options › General to As Floating Windows, every editor is a window of
  its own instead. Areas are always tabs. Some of Aurora's dialogs are
  panels here, in the Bottom Dock:
  - The hits of Find Instance are in **Search Results**.
  - The results of Build Module are in **Problems**.
  - The Hak Pak Conflict Analysis is a report tab.
  - Moonglow's own Find and Replace Text and Verify Module list their
    results in the Bottom Dock too.

  Custom Light and Bake Walkmesh to Transform are sections of the Right
  Dock. Edit Areas Together is a tab, or a section of the Right Dock if
  you move it there.
- **The Welcome tab** is the start page. It is not a dialog at start.
- **A script field's drop list** lists only the source scripts (`.nss`)
  of the module and of its haks. The list narrows as you type a name.
  Aurora's list shows every script, the game's scripts too. Aurora
  completes the name that you type, but it does not narrow the list. In
  Moonglow, the game's scripts are in All resources in Select Resource
  (see [Scripts](07-scripts.md#script-fields)).
- **Stores are Stores everywhere**: in the filters of the area view, the
  module tree, the palettes, Verify, Find Instance, the wizards, and the
  options. Aurora says Merchants in some of these places and Stores in
  others. Aurora says Merchants in its area filters, in Paint Merchants on
  its palette's buttons, and in Start a Merchant in the Script Wizard. The
  game's Merchant faction and the palette's Merchants category are the
  game's own names. Moonglow keeps them as the game has them.
- **A `.mod` with its folder beside it**: Moonglow asks which of the two
  to open, as Aurora does. Aurora's Always open module directories is one
  of three settings of **A .mod with its folder beside it** in Options ›
  General. The three settings are: ask, the folder, or the `.mod`. Aurora has no setting that always opens the `.mod`. A module folder also opens by itself, with no `.mod`
  beside it (**File › Open Folder**). Aurora's Open lists only `.mod`
  files.
- **Recovery copies**: After a crash, Moonglow offers you back the copies
  of your unsaved work. Aurora has no recovery copies.
- **Sounds** fade with the distance from the point where the area view
  looks. There is no 3D panning. Thus Aurora's options for 2D/3D bias,
  the listener, and the 3D provider are not there.
- **Spell Checking**: Enhanced Edition ships no dictionary. Thus Aurora's
  spell check finds nothing. Moonglow has no spell check yet. Build Module
  shows the box, switched off, as "Not yet".
- **userpatch.ini's haks** (the HD Pack and similar haks) and **Steam
  Workshop content**: Moonglow can read them as the game reads them. The
  settings are in Options › Folders, under Game Content. Both are off by
  default, as in Aurora. Aurora cannot read them. Verify warns about a
  reference that only they, or your `override` folder, satisfy.
- **Environment maps** on creatures and items are always drawn, as the
  game draws them.
- **The tile border**: The game draws a tile border past the edge of an
  area. Aurora does not. The area viewer can draw it: use **Tile Border**
  in the header (in its Lighting popover). It is off by default
  ([Areas](04-areas.md#the-header)).
- **The sky**: The game draws the area's skybox. Aurora does not.
  Moonglow's area viewer draws it by default. To hide it, turn off
  **Sky** in the header's Lighting popover. The tile border brings the
  sky too ([Areas](04-areas.md#the-header)).
- **A press on an object with a tile or a group in hand** goes to the
  object. A click selects the object, and a drag moves it. The brush stays
  chosen. Aurora's brushes take every click. A press on bare ground places
  the tile or group, as before. The painting brushes (terrains, crossers,
  Raise/Lower) take every press, as Aurora's brushes do
  ([Areas](04-areas.md)).
- **Doors go anywhere.** Aurora places a door only on the door hook of a
  tile. Moonglow puts a door on the hook within 4 m, as Aurora does. If no
  hook is in reach, or if you hold **Alt**, Moonglow puts the door where
  you click or drop it. Q and E turn it. In Aurora, the way round this was
  to place the door on a hook and move it with Adjust Location. If you
  drag a placed door within reach of a hook, the door snaps to the hook. A
  change of tiles (painting, Change Tileset, a resize) takes away only the
  doors that stand on the hooks of the tiles that it changes. It leaves a
  door that you placed off the hooks where it stands
  ([Areas](04-areas.md#placing-objects)).
- **Grass** is drawn in the area viewer. Aurora does not draw grass.
  - The area viewer draws the tileset's grass and the area's own grass
    (Area Properties › Grass, which Aurora has not).
  - It draws grass wherever the view shows grass ground.
  - Far off, the grass is thinner, but it does not fade. The game draws
    grass within 30 m of its camera by default. The game fades each batch
    of tufts out by its distance from the camera, from about 16 m to
    nothing at about 32 m. The game's Grass Far Render Distance, in square
    meters, takes grass farther: 3,600 is 60 m. The camera of an editor is
    often farther off than the game's camera. The game's fade would leave
    that camera no grass.
  - The grass sways in the wind as far and as fast as the game's grass.
    This was measured in the game, in a strong wind and in a weak wind.
    Moonglow takes it that a swing runs evenly between its ends. The grass
    sways north and south, as measured. Whether the area's wind turns it
    was not read. In no wind, the grass stands still. The game's grass was
    not measured in no wind. Grass past 180 m stands still. Moonglow draws
    grass there, but the game does not.
  - The tufts gather in clumps, with bare ground between them, as the
    game's tufts do. The clumps are fitted to the game's picture of a
    field. Near the camera, the grass is as dense as the game's. The game's
    sparse grass lies one tuft at a time. Moonglow's sparse grass lies in
    twos and threes.
  - Aurora drops an area's own grass when it saves the area
    ([Areas](04-areas.md#grass)).
- **Waypoints**, **sounds**, and **stores** look as follows:
  - Waypoints are the flags of their appearance (blue, red, green, or
    yellow).
  - Sounds show the game's markers for them. Each marker is a note. There
    is a different marker for a sound that is heard from where it stands,
    from a random position, or everywhere in the area.
  - Stores are a yellow arrow along their facing, or the game's $ sign
    (Tools › Options › Area › Show stores as $ signs).

  All of them show in their own colors, whatever the light of the area.
  What stands in front of them hides them.
- **A placeable's illumination** (Advanced › Illuminated, the game's
  `LightState`): You can set it, and the area view draws it. Aurora does
  not show it. Also, the faction lists do not offer the PC faction to
  objects. Whether Aurora's lists offer it was not captured.
- **Locked objects** have a field of Moonglow's own (`MG_Locked`). The
  game ignores it. Aurora drops it when it saves. In a nasher project,
  Moonglow keeps the locks in its data folder instead.
- **An encounter's own outline color** is a field of Moonglow's own
  (`MG_OutlineColor`). The game ignores it. Aurora drops it when it saves.
  The files of a nasher project keep it.
- **An exported archive says what it was made from**, after its
  description: the module's git commit, Moonglow's version, and the
  module's name. Import warns you if the module is at a different commit.
- **Blueprint previews**: Aurora draws the model of a door or a placeable
  inside its properties window. Moonglow shows the model in the
  **Preview** panel of the Right Dock, beside the blueprint's tab. The
  **Preview** button of the tab brings the panel to the front. From the
  Properties of a placed object in the Right Dock, **Preview** opens the
  model viewer.
- **Renaming custom blueprints in the palette**: You do this in the
  blueprint's editor. In Aurora 1.89, the in-place rename of the palette
  does nothing.
- **The Creature Template page** is not shown. Aurora 1.89 also hides its
  tab.
- **A creature's sound set and faction** are on its Basic page, not on
  Advanced. The sound set comes after the gender. Builders asked to choose
  them with the rest.
- **The Item Wizard's Magical** gives only properties that the base item
  can have. Aurora's tables give ranged weapons Vampiric Regeneration, and
  throwing weapons Freedom of Movement. itemprops.2da does not allow these
  properties on them. The random choices of Magical are Moonglow's own.
  Moonglow makes them as the items that Aurora made show: the same tables,
  strengths, number of properties, and the most that an item is worth.
  They are not the same draw for draw.
- **The renderer** draws with the game's own shaders. The switch is
  **Shaders**, in the Lighting popover of the area header and in the
  header of the model viewer. It is on by default.
  - Moonglow compiles the shaders from the game and from the module's
    haks.
  - Each mesh gets the program that the game would choose for it, as read
    from the game's client.
  - The sky, grass, particles, and shiny water also use the game's shaders
    ([Areas](04-areas.md)).
  - If the switch is off, Moonglow draws everything with its own shader.
    This shader closely approximates the game's stock lighting. It was
    checked against the game's screenshots.
  - With the switch on or off, a mesh is drawn as the game draws it: a
    texture's `bumpyshinytexture` reflects nothing; normal maps and
    specular maps show only with a render hint; the transparent texels of
    a DXT1 are black.

- **Static keeps a placeable's visual transform.** Aurora takes off the
  visual transform of a placeable when you check **Static**. Moonglow's
  Properties keep the transform in the file, so that it comes back when
  you uncheck Static. Either way, the game draws a static placeable
  without the transform. Adjust Location and Verify tell you so.
  (**Make Static** in the area view takes the transform off, as Aurora
  does.)
- **A pasted trigger lands on the ground.** Aurora's paste sets the height
  of the copy to the height of the ground where you put it down. It also
  keeps the heights of the corners, which already were the ground's. Thus
  the copy stands that height again in the air: 5 m on a
  tileset whose ground is 5 m up. An area transition like this is never
  shown in the game, and you cannot click it there. Moonglow puts each
  corner on the ground under it, as Aurora's drag does. If you drag a
  trigger at a height other than 0, its corners also stay on the ground.
  Aurora's drag leaves them off the ground by that height.

- **Setup Area Transition** ([Blueprints](05-blueprints.md#placeables-and-doors))
  writes what Aurora's Setup Area Transition writes, with these
  differences:
  - **A trigger's waypoint is used again.** Aurora makes another
    `WP_<tag>` waypoint each time that you link a trigger. After three
    runs, there are three waypoints, one on another. Moonglow uses a
    waypoint of that tag that already stands inside the trigger's outline.
    It makes a waypoint only if there is none. (Two triggers with one tag
    in one area still get one waypoint each.)
  - **Target To Current writes the target.** Aurora loses the target's
    half of the link, unless the target's area is saved later for a
    different reason. Moonglow writes it.
  - **One step, on the window's OK.** Aurora writes the link of the
    current object only when you press OK in its Properties. Thus Aurora's
    Cancel leaves the target leading to an object that leads nowhere.
    Moonglow writes both ends and the waypoints when you press the OK of
    Setup Area Transition itself. This is one step to undo. A Cancel of the
    object's Properties tab leaves that step whole.
  - **Lines, not questions.** Aurora asks before it goes on in three
    cases: when a tag is still its blueprint's tag, to save the current
    area, and before it replaces a link. Moonglow needs no save. It tells
    you the rest in the window, under its lists, before you press OK.

Moonglow has no Scrap tab in the Conversation Editor. The clipboard holds
one copied or cut branch. Moonglow also has no category filter in the
Sound Wizard. The sound picker opens filtered to ambient sounds or to
positional sounds instead.
