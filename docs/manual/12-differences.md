---
type: Manual Page
title: Differences from Aurora
description: Compare editing, saving, area tools, and game previews in Moonglow and Aurora.
tags: [manual, aurora, differences]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-22T05:37:17Z }
sources:
  - { id: editors, resource: crates/mg-ui/src/options.rs }
  - { id: properties, resource: crates/mg-ui/src/tabs.rs }
  - { id: transitions, resource: crates/mg-ui/src/destination.rs }
  - { id: grass, resource: crates/mg-area/src/grass.rs }
  - { id: checks, resource: docs/parity/checklists.md }
---

# Differences from Aurora

Moonglow reads and writes Aurora modules. These differences matter when
you switch tools or use both on the same project.

## Opening and saving modules

When a `.mod` file and its folder sit side by side, both tools ask which
to open. In **Options › General › A .mod with its folder beside it**,
you can also choose to always open the folder or always open the file.
Aurora only offers the folder preference. **File › Open Folder…** works
even without a `.mod` file. Aurora lists only `.mod` files.

- **Recovery**. After a crash, Moonglow offers copies of your unsaved work.
  Aurora has no recovery copies.
- **Export**. After the archive description, Moonglow records the module
  name, Git commit, and Moonglow version. Import warns you if the module
  is at a different commit.
- **Object locks and encounter colors**. The game ignores `MG_Locked`
  and `MG_OutlineColor`. **Aurora removes both when it saves.**
  In a nasher project, Moonglow keeps locks in its data folder and
  encounter colors in the project files.
- **Grass**. Aurora discards an area's own grass settings when it saves.

## Editing and undoing changes

Moonglow applies each edit immediately. **Edit › Undo** has no fixed
limit. Aurora limits the number of area edits you can undo.

| Editor | How to keep or undo changes |
| --- | --- |
| **Properties** in the Right Dock and **Tile Properties** | Each change is a separate Undo step. These panels have no OK or Cancel button. |
| Blueprint or placed object properties in a tab, Module Properties, Area Properties, conversations, journal, and factions | Use **OK** or **Cancel** at the right of the header. **Cancel** reverses your edits since you opened the tab in one step. For a placed object, choose **Open in Tab** first. |
| 2DA, hak, tileset, talk table, or script | **OK** saves and closes. **Cancel** asks before discarding unsaved changes. |

## Finding tools and results

Moonglow starts on the **Welcome** tab. New installations open editors
as tabs. For separate windows, choose **Options › General › Open editors
› As Floating Windows**. Areas always open as tabs. After you move an
editor, others of that kind open where you put it until you choose
**View › Reset Layout**.

| Tool | Where to look |
| --- | --- |
| Find Instance | **Search Results** in the Bottom Dock |
| Build Module | **Problems** in the Bottom Dock |
| Hak Pak Conflict Analysis | A report tab in the Bottom Dock |
| Find and Replace Text and Verify Module | Results in the Bottom Dock |
| Custom Light and Bake Walkmesh to Transform | Sections of the Right Dock |
| Edit Areas Together | A tab that you can move to the Right Dock |

**Stores** have the same name in area filters, the module tree, palettes,
Verify, Find Instance, wizards, and options. Aurora also calls them
Merchants, as in Paint Merchants and Start a Merchant. Moonglow keeps
the game's Merchant faction and Merchants palette category.

## Scripts, conversations, and sounds

- A [script field](07-scripts.md#script-fields) lists `.nss` files
  from the module and its haks. Type to narrow the list. For game scripts,
  choose **Select Resource › All resources**. Aurora lists game scripts
  too and completes names without filtering the list.
- The Conversation Editor has no Scrap tab. The clipboard holds one
  branch at a time, copied or cut.
- The Sound Wizard opens the picker with ambient or positional sounds
  already selected. It has no category filter.
- Sounds fade with distance from the point the area view looks at.
  Moonglow has no 3D panning or controls for 2D/3D bias, listener, or
  3D provider.
- **Spell Check** is disabled in Build Module. Enhanced Edition includes
  no dictionary, so Aurora's spell check finds nothing either.

## Blueprints and objects

**Previews**. Aurora shows doors and placeables in their properties
windows. In Moonglow, click **Preview** on a blueprint tab to show its
model in the Right Dock. From a placed object's **Properties** panel,
the same button opens the model viewer.

**Custom blueprint names**. Rename a blueprint in its editor. Renaming
it directly in the palette has no effect in Aurora 1.89.

**Creatures**. The **Basic** page includes faction and sound set.
Sound set follows gender. Moonglow and Aurora 1.89 both hide the
Creature Template tab. Moonglow excludes the PC
faction from object faction lists.

**Placeables**. Use **Advanced › Illuminated** to set `LightState`.
The area view shows the change. Aurora hides this field.

**Item Wizard**. **Magical** offers only properties the base item allows
in `itemprops.2da`. Aurora can give a ranged weapon Vampiric Regeneration
or a throwing weapon Freedom of Movement. Moonglow follows Aurora's
tables, strengths, property counts, and maximum item value. Its random
choices can differ.

## Placing and moving objects

- **Tiles and groups**. With a tile or group selected, click an object to
  select it or drag to move it. Your brush stays selected. Click bare
  ground to place the tile or group. Terrain, crossers, and Raise/Lower
  always paint. Aurora uses every click for the active brush.
  See [Areas](04-areas.md).
- **Rotate Area** turns the module's start location and facing with the
  area. In Aurora, rotating a rectangular area can leave the start
  outside the new boundaries and prevent saving.
  See [Tiles](04-areas.md#tiles).
- **Doors** snap to a tile's door hook within 4 m, even when you drag a
  placed door. Hold **Alt** to place a door freely, or click or drop it
  beyond the reach of a hook. Use Q and E to turn it. In Aurora, you
  must place the door on a hook first, then use Adjust Location.
  Painting, resizing, and Change Tileset remove only doors on hooks of
  changed tiles. Doors placed off the hooks stay where they are.
  See [Placing objects](04-areas.md#placing-objects).

## Triggers and area transitions

Moonglow puts each corner of a pasted or dragged trigger on the ground,
even if the trigger's height is nonzero. Aurora can add the ground height
twice on paste. On ground 5 m high, the trigger can end up 5 m in the air.
The game hides that transition and you cannot click it. Aurora also
leaves a dragged trigger's corners above or below ground by its height.

In [Setup Area Transition](05-blueprints.md#placeables-and-doors),
check both ends before you click **OK**.

- **One step**. Moonglow writes both ends and the waypoints together.
  **Cancel** in the object's Properties leaves the link in place.
  Use **Edit › Undo** to reverse it. Aurora waits for **OK** in Properties
  to write the current end. Canceling can leave a one-way link.
- **Target To Current** saves the target end. Aurora can lose it unless
  you save the target area later.
- **Waypoints**. Moonglow reuses a `WP_<tag>` waypoint inside the
  trigger or creates one if needed. Two separate triggers with the same
  tag in one area still get a waypoint each. Aurora adds another waypoint
  every time you link the trigger.
- **Warnings**. Moonglow shows a note below the lists if the tag still
  matches the blueprint or you are replacing a link. Aurora asks for
  confirmation and prompts you to save the current area. Moonglow needs
  no separate save here.

## Game content and the area view

Under **Options › Folders › Game Content**, you can read **userpatch.ini's
haks** (including the HD Pack) and **Steam Workshop content**. Both
settings start off. Aurora cannot read this content. Verify warns when
a reference depends on either source or on your `override` folder.

### Lighting and shaders

- Open [Lighting](04-areas.md#the-header) to show **Tile Border**
  beyond the area's edges or hide **Sky**. Sky starts on and Tile Border
  starts off. Tile Border also brings in the sky. Aurora draws neither.
- **Shaders** starts on in Lighting and in the model viewer header.
  Moonglow compiles shaders from the game and the module's haks and
  chooses a program for each mesh as the game does. The sky, grass,
  particles, and shiny water use game shaders too.
- Turn **Shaders** off to use Moonglow's approximation of the game's
  standard lighting, checked against game screenshots.
- With either setting, creatures and items show environment maps.
  A texture's `bumpyshinytexture` reflects nothing. Normal and specular
  maps need a render hint. Transparent DXT1 texels appear black.

### Markers

Objects in front hide these markers. Area lighting does not change
their colors.

| Object | Marker |
| --- | --- |
| Waypoint | A blue, red, green, or yellow flag, according to its appearance |
| Sound | A musical note for a fixed position, a random position, or the whole area |
| Store | A yellow arrow showing its facing, or the game's $ sign with **Tools › Options › Area › Show stores as $ signs** |

### Grass

Moonglow draws the tileset's grass and the area's own
[grass](04-areas.md#grass) wherever the ground supports it. Aurora
shows neither. Use **Area Properties › Grass** to adjust the area.

- **Distance**. Grass thins in the distance without fading out, so you
  can see it from a high camera. The game normally draws grass within
  30 m and fades clumps from about 16 m to 32 m. Its Grass Far Render
  Distance uses square meters. A value of 3,600 gives 60 m.
- **Wind**. Grass sways north and south at the speed and distance
  measured in the game in weak and strong wind. Moonglow assumes even
  motion. The effect of wind direction and still air was not measured
  in the game. In Moonglow, grass stands still without wind or beyond
  180 m, where the game no longer draws it.
- **Density**. Near the camera, clumps and bare patches match the game's
  density. Sparse grass grows in twos and threes in Moonglow and in
  single tufts in the game.
