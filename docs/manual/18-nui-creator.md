---
type: Manual Page
title: NUI Creator
description: The NUI Creator - designing an Enhanced Edition UI window (JUI) on a canvas with the game's skin and fonts, images, keys, binds, swap layout variants, event handlers (or one event script for several windows), the settings file, building its scripts, making windows without the window (render, layout, import), and what the game refuses or does on its own.
tags: [manual, nui, scripts]
generated: { by: claude-code/claude-sonnet-5-5, at: 2026-12-12T16:13:26Z }
sources:
  - id: mg-nui
    resource: crates/mg-nui
    title: The JUI document, its checks and the generated scripts
  - id: nui-view
    resource: crates/mg-ui/src/nui_view.rs
    title: The NUI Creator's editor and preview (with crates/mg-ui/src/nui_view/)
  - id: client
    resource: The game client (NWN:EE 8193.37), windows built here and looked at there
    title: Checks in the game
---

# NUI Creator

**Tools › New NUI Window** creates an Enhanced Edition UI window. **New
NUI Window…**, in the right-click menu of **NUI Windows** in the Module
tree, does the same. It asks for a name of 1–14 lowercase ASCII letters,
digits, or underscores. This limit leaves room for the suffixes of the
window's two scripts. Existing windows open from **NUI Windows** in the
Module tree. One JUI resource is one window. Each window that you open is
a tab of the editor area, as the other editors are.

A field that you type in changes the window when you leave the field or
press Enter. A number that you drag changes the window when you let go.
Each change is one step for Undo. Meanwhile, the preview shows what you
are typing. The panel of a field can go while you type in the field: for
example, you choose another tab of the Right Dock, you fold the dock, or
you go to another page. The field then sets what you typed as the panel
goes.

**OK**, at the right end of the header, closes the designer. **Cancel**
closes the designer, and sets the window and its settings back to what
they were when you opened it. Cancel is one step, which Undo takes back.
The code in the sections of the event script is yours, and it stays,
whatever you wrote in it meanwhile. Moonglow rebuilds the script around
the handlers that Cancel brings back. If a handler is gone again, its
code is kept, commented out, as Build & Compile keeps it.

If you delete a window in the Module tree, its settings and its two
scripts are deleted with it. **Rename…** in the Module tree renames the
settings and the scripts with the window:

- The code of your handlers moves to the new event script.
- Moonglow writes the opener for the new name.
- Moonglow changes your scripts that include the opener to the new
  include and function names.

If the window was built, Moonglow builds it again under its new name, in
the same step. It compiles the window's scripts and your scripts that
open it, as the other renames compile what they change. Sometimes it
cannot do this: when there is no game installation, when the opener was
changed by hand, or when code does not compile. Then the log says why,
and **Build & Compile** does it afterwards. **Rename…** on the window's
`NAME_o.nss` or `NAME_e.nss` renames the window. `mg rename MODULE NAME.jui NEW`
does the same from the command line.

## Design

The designer's header holds these items:

- Its pages, as a switch: **Design**, **Bindings**, **Events &
  Variants**, and **Images**.
- **Build & Compile**, the accented button with the hammer. It is off
  while the checks find an error. Its tooltip counts the errors.
- **Export…**.
- **More**, with **Import…** and **How to Open It…**.
- At its right: **Interact** and **Reset**, **View**, and **OK** and
  **Cancel**.

If an item has no room, it loses its words first, and then it goes into
More. Nothing stands between the header and the canvas.

**The source group.** **View › Layout › Split source** opens the window's
source as an editor group of its own, at the right of the design. The
group's tab has the name of the window (`crier.jui`). A designer can be
in a window of its own. Then the source group opens in that window, and
the window gets wider by the group's room. If the edge of the screen is
in the way, the window moves left. When the group closes, the window goes
back to where it was. If you moved or resized the window meanwhile, it
keeps your place, and it gets narrower again.

The source is bound to its design. Reopen Closed Tab brings the source
back beside the design. If the design is closed, Reopen Closed Tab opens
the design first. Wherever you dragged the source, it closes with the
design. A second NUI window opens among the designs, never in a source
group.

The group's header holds these items:

- The switch **JUI Source**, which shows the window's text as the module
  holds it, and **Binding JSON**, which shows the window's settings:
  binds, handlers, and variants.
- **Event Script…**, which writes and opens the window's `NAME_e.nss` at
  its handlers.
- **Opener Script** (`NAME_o.nss`), which is off until Build & Compile
  makes the script.

The text has line numbers, one for each line, in the font and colors of
the script editor. While the source group is in front, **View › Wrap
Lines** wraps the lines that are wider than the group, as it wraps them
in the script editor ([Scripts](07-scripts.md#the-script-editor)). A long
string, such as a label's text, then shows whole. Only the first row of
a line has a number, and the mark of the cursor's line covers all of its
rows. Moonglow keeps this setting for the source apart from the setting
for scripts. The command has no key at first. You can give it one in
Options › Keyboard, and that key works in both editors.

Moonglow sets what you type in the source when you leave the source. You
leave it when you choose another position of the switch, click elsewhere,
or close the group or the design while the keyboard is still in it.
Moonglow also sets it before the module is saved. This is one step for
Undo. If the text that you typed over was changed from elsewhere
meanwhile, Moonglow lets go of what you typed. Moonglow also sets a draft
that does not read. It keeps the draft, and the pages ask you to put it
right. Meanwhile, the canvas shows what you type wherever it reads.

The design and the source follow each other:

- If you choose a control on the canvas or in the Outliner, the text's
  cursor goes to the first line of the control, and the cursor's line is
  marked.
- A click in the text chooses the control that the click is in.
- If the text chose the control, moving the cursor with the keys goes on
  choosing controls.
- If you chose a control on the canvas or in the Outliner, it stays
  chosen while you read with the keys.
- The cursor never lets go of several chosen controls.

If you choose a swap layout variant to edit, the switch moves to Binding
JSON, where the variant is written. Moonglow keeps the switch for each
window while Moonglow runs. It also keeps the switch with the module's
open tabs when you open the module again. **Editor** or **Preview only**
in **View › Layout** closes the group. The group's own × also closes it.
Closing the design closes it too. While the source group is the editor in
front, the keys belong to the group (Delete and Tab belong to the text).
A click on the canvas gives the keys back to the design.

**Checks** is a panel of the Bottom Dock. Its switch is in the Status
Bar, with the count of what the checks found, errors and warnings
together. If one of them is an error, the count is in the error color.
Otherwise, it is in the warning color. If the checks found nothing, there
is no count. The panel has a row for each finding. Errors come first. A
window or settings that do not read come first of all. Each row has:

- its kind;
- the control that it is about. A click chooses the control on the
  canvas, in the Outliner, and in the source;
- its message, whole in its tooltip;
- its fix: **Bind It**, **Turn It Off**, or **Add Close Handler**.

The bar of the panel says the window's count
(`crier: 0 errors · 1 warning`). To open a row's menu, right-click the
row, or press Shift+F10 while the keyboard is on the name of its
control. Tab takes the keyboard there. The menu has **Copy**, which
copies the row's kind, control, and whole message as one line, and
**Copy All**. Ctrl+C copies the row that the keyboard is on. New errors
bring Checks to the front and open the Bottom Dock. Warnings open
nothing. A designer in a window of its own shows Checks in the window's
bottom pane. The Outliner marks a control that a check names with a
warning (or error) mark at the right of its row. The mark's tooltip is
the message. A click on the mark goes to Checks.

**The Status Bar** says these things while the designer is the editor in
front:

- What the last Build & Compile left, in the warning color. **Not built**
  means that the module's scripts differ from what Build & Compile makes
  of the window as it is now. **Build failed** shows the reason when you
  hover over it.
- The window's count of binds and handlers (`3 binds, 3 handlers`).

A designer in a window of its own says the first of these in its header.
The hints of the Status Bar are the canvas's, as Options › Keyboard binds
them: **Click** Select, **Drag** Resize by handle, and **Esc** Cancel
resize. With a control chosen, they also include **Ctrl+D** Duplicate,
**Alt+Up** Move up, and **Delete**. In Interact, the hint is **Click** Try
a control. The bar shows no hints while you type in a field or a popover
is open, on the other pages, or while the source group is in front.

The designer's panels are the docks' panels, on every page and in every
**Layout**. The editor keeps its width as you switch. The panels are:

- **Components** over **Properties** over **Bindings**, in the Right
  Dock. In a window narrower than 1400 points, they are one bar of three
  tabs. They are also one bar in a narrow editor. Properties is always a
  panel, never a menu, and a dropdown in it opens and chooses as
  anywhere.
- The window as a tree, in the **Outliner** under the Left Dock's tabs.

A designer in a window of its own brings the panels into its window. The
three are at its right. The Outliner is at its left, where the window has
the room. Otherwise, the Outliner is a strip at the left of the canvas,
and the strip's icon unfolds the panels over the canvas. Two designers in
two groups each bring their own panels when their group is chosen. The
source group of a designer brings the panels of its designer.

**Properties** is a form. Each label is beside its field. Only where the
panel is too narrow for both is the label over the field. The fields are
under bold section headings, which fold and unfold with a click. The
sections are **Property Binding**, **Content**, **Size & Layout**,
**Appearance**, and **Behavior**, then the control's own sections:
**List Cell**, **Row Data**, **Events**, **Draw Layers**, **Variants**,
and others. The window's **Title bar** check box is over its Content.
**Width** and **Height** share a row, with one `…` for both. If the
control does not have a size, the row says **Automatic** beside **Set
Size**. Set Size gives the control a size that fits. The description of a
property is the tooltip of its label. Buttons that add something carry a
plus: **Add Property**, **Add Handler**, **Create Bind**, **Draw
Primitive**, **Add Variant**, **Add Option**, and others. Moonglow sets a
field that you type in when you leave it, when its panel goes, or when
the designer closes. The designer's **Cancel** drops it. Moonglow also
sets the field before the module is saved. If the window changes under
the field from elsewhere, Moonglow lets go of what you typed. It never
sets it on another control.

**Adding and arranging controls.** To select a control, click it on the
canvas or in the **Outliner**. Ctrl+click in the Outliner adds controls
to the selection, so that you can delete several at once. To add a
component, click it in **Components**. **Find a control…** narrows the
components. The component goes into the selected layout, or into the
parent of the selected control. To choose where it goes, drag it into
the Outliner or onto the canvas instead:

- If you drop it on the middle of a row, column, or list, it becomes the
  last child.
- If you drop it on the upper or lower edge of a control, it goes before
  or after that control.
- A control that holds nothing also takes it after itself when you drop
  it on the middle.

A line or an outline shows where the component will land. A component
added to a list adds template cells. To put the controls that are already
in the Outliner in another order, or into another container, drag them in
the same way. A control that you move from list to list keeps its cell
width and its variable-width settings. **Element Actions** (the `…` at
the header of the Properties panel) and **Outliner Actions** (the `…` at
the Outliner's header) move, duplicate, wrap (in a row, column, or
group), delete, copy, cut, and paste. The header of the Properties panel
names the selected control. The header of the Bindings panel counts the
binds.

The **Outliner** is a tree whose branches fold. It lays out only the rows
in sight. Use its arrows, or **Expand All** and **Collapse All** at its
header. **Find a layer or ID…** lists the controls that hold what you
type, with their branches unfolded. If you select a control on the
canvas, the Outliner unfolds the control's ancestors and brings its row
into sight. A click in the Outliner gives it the keys. F6 also does,
through the panes. Then these keys work:

- Up and Down visit the visible rows.
- Home and End go to the first and the last row.
- Page Up and Page Down go by a page.
- Left and Right fold and unfold branches. Left on a folded branch, or on
  a row with no branch, goes to its parent.
- Enter folds or unfolds.
- Letters go to a control by its words.
- Delete, Duplicate, Move Up, and Move Down are the NUI keys of Options ›
  Keyboard.
- Escape hands the keys back to the canvas.

A new list starts with an empty row template and a height of 150 points.
Add the controls that you want repeated in each row. The hint that an
empty list shows is the editor's alone. The existing contents
of a list are kept.

**Resizing.** To resize the whole window, select **Window** in the
Outliner, or click the title of the preview. To resize a list or another
control, select it. Then drag its right, bottom, or corner handle to
change its width, its height, or both. When you release the handle, that
is one Undo step. Esc cancels. The handles hide in Clean view, and they
stay in Interact. Resizing the window changes its geometry. It keeps the
window's position and its `resizable` setting. That setting decides
whether players may resize the window in the game. The cells of a list
template take their width from the template. To change them, resize the
list that holds them, or change the cell's settings in JUI Source. If a
bind gives a size, the size stays a bind when you drag a handle.

A control without a width of its own is as wide as the game makes it,
and the preview follows that: see [a control with no
width](#what-the-game-refuses-and-what-it-does-on-its-own) below. Set
**Width** where you want a wider label, button, or text field.

**The canvas.** **Fit** and **100%**, at the bottom right of the canvas,
set its zoom, as **View › Zoom** does. At its top left, the canvas says
**Game preview**, with the UI scale and the state shown. The tooltip
gives the window's size. While you try the window, it says **Interact**
instead. Under that, the canvas shows the issues of the resources. With
**View › Resources**, it also shows where each picture and font came
from. At its bottom left, the canvas says what is not drawn here, and the
last event of Interact. These notes stand over the canvas. They take no
click beside them.

The preview reads `nui_skin.tml`, the textures, and the TrueType fonts
from your NWN installation and from the module's content. No game artwork
comes with Moonglow. The preview draws the game's artwork with its own
layout and font rendering. It runs neither the game's engine nor its
scripts.

- Images and image buttons show their game resource, with its image
  region, alignment, and aspect mode.
- The rows of a list show the values of their bind arrays.
- The stock frames keep their bevels when they are resized.
- Font sizes follow the vertical metrics of the installed font.

The header's **View** holds how the canvas shows the window. Moonglow
keeps these settings for the designer while Moonglow runs:

- **Layout**: **Editor** (the full editor), **Preview only** (the preview
  alone), or **Split source** (the source group, above).
- **UI scale** (100–200%) and **Zoom** (Fit, 100%).
- **State**: **Follow pointer**, where the controls look as the pointer
  over them makes them look. Or the selected control is shown
  **Normal**, **Hover**, **Pressed**, or **Disabled**. State is off in
  Interact.
- **Resources** (below), and **Clean view**, which hides the selection
  outlines and the editor's guides.
- **Preview on screen** shows the window on a screen of the size that
  **Screen** chooses: 1280 × 720, 1920 × 1080, or 2560 × 1440. If you
  choose a screen, Preview on screen turns on. To place the window there,
  drag its title. The move lands when you release it, and Esc cancels it.
  A geometry that a bind gives stays a bind.

The dropdowns of View open inside it. Escape closes only the dropdown.

**Resources** shows where the skin, the images, and the fonts came from.
It reports those that are missing or that do not read. A hak comes
before the module, and the module comes before the lower layers. Moonglow
takes a NUI image from a DDS file only where no other format that it
reads has the image. **Tools › Reload Resources** reads changed files
again. A change to the module's own resources also reaches the preview. A
missing resource never changes the JUI.

**Interact.** To try the window, turn on **Interact** (the play button in
the header). You can try these controls: check boxes, toggle buttons,
sliders, text fields, dropdowns, options, tabs, the color picker, and
the window's collapse button. A static `collapsed: false` hides that
button. A text field of several lines takes no Page Down or Page Up, as
in the game. Lists scroll with the wheel or with their scroll bar.
Disabled and hidden controls do not change their values. Event handlers
are NWScript, and they run only in the game. But Interact closes the
window for a handler that starts by closing it (the handler of the Close
button). The values that you set, also those of a list's rows, belong
only to the preview. The JUI, the initial values of the binds, the
module's unsaved state, and the Undo history stay as they were. **Reset**
sets the values back to their initial values. Any change to the window,
in its source or in its panels, also sets them back. When you leave
Interact, Moonglow drops them.

Components, the Outliner, and Properties stay editable in Interact. You
can also drag components into the layout there. You can select controls
in the Outliner while the preview takes their input. The element keys
work in the Outliner, and over the canvas outside Interact. Over the
canvas in Interact, the keys belong to the controls. Interact simulates
local input only. For the game's event timing and its own layout solver,
do a test in the game.

**Values and properties.** Select a cell of a list to edit its width and
whether it stretches. Select the list itself to edit its **Row Data**.
There you add, duplicate, or remove a row across its bind arrays.
Properties and Bindings edit structured arrays, colors, and rectangles.
Their forms show the first 200 items of an array and the first 200 rows
of Row Data. They say how many more there are. To edit a list of
thousands of rows, use **Binding JSON**, in the source group. A dropdown
shows the numbers of its entries apart from their labels. **Bind
Formatting** offers the stock number flags, the decimal places, and the
text flags.

The window keeps the fields and the control types that Moonglow does not
know. If a key is written twice in its JSON, Moonglow reports it, and it
does not drop one of its values. Properties hides a control's `label` or
`value` that is left null and is not used. **Set Value…** on a property
that Moonglow knows starts the property with a value of the right type.
It does not offer any JSON type. You write other data in **JUI Source**.
**Advanced Properties** appears only when the control has more fields to
edit. It never appears as a section that holds only the control's type
and version. **Tooltip when disabled** tells on hover why a control
cannot be used, for example too little gold. It is text that you may
leave out. It is not a switch that turns the plain tooltip off. If you
want no tooltip, remove the tooltip property.

**Charts and drawings.** A chart draws the series that you give it.
**Chart series** edits its line and column series and their data. **Draw
Layers** adds polylines, curves, ellipses, arcs, text, images, lines, and
rectangles. Their handles on the canvas move a shape or its control
points, and size a rectangle. Their fields set binds, the paint order,
and the mouse conditions on which they draw. A drawing with **Per-row
values (in a list)** takes one value for each list row from its bound
arrays. It is drawn once in each row. A number bound to text is written
as the game writes it. The value of the bind is a 32-bit float, written
to as many places as its precision asks. Ties are rounded to even (1/3 at
17 places is 0.33333334326744080, and 2.5 at none is 2). Check exact
spacing, drawing, scrolling, and events in the game.

For a swap layout, which a script fills with one of several contents, see
[Swap layout variants](#swap-layout-variants).

## Images

**Images** (the header's switch) lists the pictures that the window
shows. These are the pictures of its Images, its Image buttons, and its
draw layers, also those of its variants. The page lists where the game
finds each picture: the module, a hak, the game, or nowhere. If the game
finds it nowhere, the game shows its `gui_error` picture.

**Add Images from Disk…** puts pictures into the module, for use while
you work. It takes PNG, TGA, DDS, JPG, and BMP files. The name of the
file is the name of the picture. If the name is longer than 16
characters, or has other symbols, Moonglow shortens it to at most 16
letters, digits, `_`, or `-`.

Players get custom pictures from a hak. **Add Images to a New Hak…**
writes the pictures into a new hak. **Move Module Images into a New Hak**
moves the pictures of this window there from the module. If the module
has haks, **Into** offers them too.

- Moonglow makes a new hak in the game's hak folder. If you save it
  elsewhere, Moonglow copies it there. Moonglow adds it at the top of the
  module's haks. Undo takes the hak off the list and brings the pictures
  back into the module. The hak file keeps them.
- A listed hak that the game finds elsewhere (its data or the Workshop)
  cannot take pictures. Choose a new hak.
- A hak that is open in the hak editor takes the pictures there. Moonglow
  saves it at once, and keeps a copy of what it was as `.hak.bak`. But if
  the hak has other unsaved changes, the log asks you to save it there.
  Until then, a Move leaves the pictures in the module.
- Moonglow writes a hak as a job, and the job's window shows it under
  way. A hak that is open in the hak editor shows how far the job is, and
  **Cancel**, as its own Save does. Once the hak is on disk, the log says
  what was written, and the module's list and pictures change.

The page also lists pictures that were added to the module and that the
window does not show yet. They are ready to be the background. **Use as
Background** puts a picture under the window's controls, stretched over
the window. The picture is a draw layer of the root column, painted
before the column. You can change its rectangle and fit in Draw Layers.

**From Disk…** is beside the picture of an Image, an Image button, or a
draw layer. It puts a picture file into the module, with the name of the
file, and uses it there. If the game cannot read the name, because it is
over 16 characters or has other symbols, Moonglow shortens it. The log
says to what. If a file has a name that the module has, it takes the
place of that picture, and the log says so. Undo brings the other picture
back. Moonglow refuses a file over 64 MB.

The **Outliner** lists the draw layers of each control under the
control. Choose a draw layer to see its outline on the canvas. To move
it, drag inside it. To size it, drag its corner. You can also drag its
points: the ends of a line, the ends of a curve, or the center of an
arc. The change lands when you release, as one Undo step.

**Choose image** searches the resources in the load order. It shows up to
24 thumbnails that match. Moonglow crops a picture with the game's own
image region. You edit the pictures of a list's rows in Row Data.

## Keys

These keys work with the pointer over **Design**, when you are not in a
text field or an open menu:

| Keys | Action |
| --- | --- |
| Delete | Delete the selected element, and select its neighbor. |
| Ctrl+D | Duplicate, with new element IDs. |
| Ctrl+C / Ctrl+X / Ctrl+V | Copy / cut / paste elements between NUI windows in this Moonglow session. |
| Up / Down | Select the previous / next element in the Outliner. |
| Left / Right | Collapse / expand the selected branch, or visit its parent / child. |
| Alt+Up / Alt+Down | Move the element among its siblings. |
| Ctrl+Z / Ctrl+Y (or Ctrl+Shift+Z) | Module Undo / Redo. |

On macOS, use Cmd instead of Ctrl. **Options › Keyboard › NUI Creator**
changes the keys for delete, duplicate, navigation (Up, Down, Left, and
Right), and reorder. The action menus show the keys as they are bound. A
text field keeps its own editing keys.

You cannot delete the root of a window, or the child that a group needs.
When you paste, Moonglow keeps a list's cell settings and the initial
values of the binds. If the destination has a bind of the same name,
Moonglow renames the pasted bind, and does not replace the value. The
element clipboard is Moonglow's own. A copy puts a short marker on the
system clipboard, so that the paste keys work even if the clipboard was
empty. A paste never reads other text on the clipboard as a layout.

## Bindings

In **Design**, select a control and open **Property Binding** at the top
of its Properties. Choose the property, then the plus beside **Source**
(**New Bind for a Property**). The name and initial value that it
suggests come from the control. **Create** makes the bind and connects
it, in one Undo step. **Cancel** leaves the module as it was.

**Source** offers the existing binds of the right kind. It also offers
**Constant (no bind)**. This takes the property off its bind and keeps
its initial value (for a list, the value of the first row). Other
controls on the same bind keep the bind. The row of a bound property
shows its bind as a chip beside its label, with the link icon and the
name of the bind. A click on the chip shows that property in Property
Binding. There, **Source** changes the bind or takes it off, with its
initial value and its **Bind Formatting**.

**Make Dynamic (Bind)**, in the **…** menu of a property, binds the
property in one click. It makes a bind with the name of the property
(for example `label_1`), which holds the property's value. Moonglow
offers it where the stock NUI API takes a dynamic argument. Layout
arguments, such as a list's row height and a group's border, are
constants. To change them while the window is open, replace the layout.
A bind made for a property of a list's row template is an array, with
one value for each row that the list has. The bind of any other property
holds one value (a scalar, a rectangle, or a color), never an array of
rows.

The **Bindings** panel is a table of the window's binds, with the
columns **Name**, **Initial Value**, and **Watch**. The property chosen in
Property Binding takes its value from a bind, and the row of that bind is
filled. The bind chosen in the table has a ring. **New Bind**, the plus
on the panel's header, creates a named, typed value with an explicit
initial value. **Watch** adds or takes off the **Value changed** handler
of a bind. The window watches the bind for the handler. If you choose a
row, the form of that bind shows under the table. In the form, you can:

- rename the bind;
- edit its initial value, by its kind;
- write its handlers (**When This Value Changes**);
- see the list of where it is used;
- delete the bind.

A bind that the layout names but that has no value yet is listed under
the table (`name needs an initial value`), with **Add Value**. The build
needs the value.

Under the table are **Custom window ID** and the two choices of client
delivery. **Custom window ID** is the window's ID in the game, apart from
its resource name. If it is empty, the ID is the window's name. Moonglow
sets it when you leave the field, or when its panel goes. The tooltip of
each choice of client delivery says what it does:

- **Load JUI from the client by resource name** (see [Build and
  export](#build-and-export)).
- **Events go to the module's event script** (see [One event script for
  several windows](#one-event-script-for-several-windows)).

The **Bindings** page shows the form of every bind at once, with
**Create Bind**. The panel beside it then shows the table alone.

**Binding JSON**, in the source group, shows the settings themselves. A
bind's name cannot hold a line break, a tab, or another control
character, because the section lines of the event script cannot carry
them. You give the name in **Create Bind**, in **New Bind for a
Property**, or with its **Rename**. Every bind needs an initial value.
The opener sets each value before it watches any bind. The settings are
the window's `NAME.txt` ([the settings file](#the-settings-file)),
marked `moonglow.nui/1`. The JUI holds the game's UI data alone. Both
files are UTF-8.

## Swap layout variants

A swap layout is an area of the window whose contents a script replaces
with one of several variants. To make one, add **Swap Layout** from
**Components**. To make swappable a part of the layout that you have,
select it and choose **Convert to Swap Layout**, at the foot of its
Properties. Moonglow wraps the part in a Group with no border and an ID
of its own. Its children keep their IDs, and the part keeps its explicit
size. Check the size of the Group: in the game, a Group does not take its
size from its children.

Select the swap layout and use **Variants** in its Properties:

- **Edit Initial Contents**.
- **Edit Variant · NAME**, for each variant.
- **Add Variant**, which adds an empty variant.
- **Copy Initial Contents**, which adds a variant that starts as a copy
  of the initial contents.

The conversion is one Undo step, and each new variant is one Undo step.
Neither adds an event. The target of a variant can also be the whole
window (**Whole window**). Such a variant replaces the contents of the
root, and keeps the window's title and geometry.

The **Outliner** names a swap layout **Swap layout · ID**. It lists
**Initial Contents** and the variants (**Variant · NAME**) under it.
Choose a variant there to edit its contents in place, inside the rest of
the window. The other controls of the window are read-only meanwhile.
Components that you drag into the variant land in it. A bar over the
canvas names the variant. Its **Swap layout · ID** button goes to the
properties of that area, as **Swap Layout Properties** in Properties
does. **Back to Main Window**, or **Initial Contents** in the Outliner,
ends the editing. Moonglow finds a target nested inside another variant
through its declared parent target. When you choose a variant to edit,
nothing changes in what the window shows first in the game, and no event
is sent.

A variant shows when a script sets it. Add a handler, for example the
**Clicked** handler of a button. In its **Insert…**, choose **Show
variant** with the variant. To switch back, choose it with **Initial
Contents · ID**. That adds a `NuiSetGroupLayout` call to the handler's
code. The layout itself comes from a function that **Build & Compile**
writes into the opener include (`Variant_<name>_<variant>()`,
`Initial_<name>_<group>()`). Thus a variant that you change reaches the
game with the next build. The event script includes the opener for these
functions. The build compiles again the scripts that include the opener
([Build and export](#build-and-export)). Thus the layout that the script
opens is the current one.

**Events & Variants** lists the variants with their targets under **Swap
Layout Variants**. **Edit Variant** opens one. **Rename…** renames it,
and its handlers and the calls to its function follow. **Remove** takes
it away. You cannot remove a variant that a handler shows until that
call is gone.

What you see while you edit a variant is a local preview. Try the main
window in **Interact**. Then build it, and try it in the game with [Test
Module](09-build-and-test.md).

## Events

What a window does is NWScript that you write, in its event script
(`<name>_e.nss`). Each event that you handle is a section of that script:

```c
    if (sType == "watch" && sElement == "volume")
    {
        // mg:begin watch volume
        // Your code here.
        // mg:end
        return;
    }
```

Select a control in **Design** and use its **Events**. With nothing
selected, these are the window's events. Pick an event and **Add
Handler**. Moonglow offers only the events that the control sends in the
game:

- **Clicked** for buttons;
- **Focus gained** and **lost** for text inputs;
- **Visible range changed** for lists;
- **Value changed** for a control whose value is bound;
- the mouse events for any control;
- **Window opened** and **Window closed** for the window.

A control without an ID gets one. Its section is in the event script at
once. **Events & Variants** lists every handler, with a selector for
whose event to add. The window's `close` event (the player closes the
window) is not the same as code that closes the window.

If you rename a control's ID, a bind, or a variant, Moonglow renames the
sections of its handlers. It also renames the name where your code names
it in these places:

- as an argument of one of the game's NUI functions
  (`NuiSetBind(oPlayer, nToken, "name", …)`);
- in a comparison (`sElement == "name"`);
- quoted inside a JSON string.

Moonglow leaves as it is another string that happens to spell the name,
for example a message, a tag, or the name of a local variable. It also
leaves the name as it is where you pass it through a function of your
own.

**Edit Code** opens the event script in the script editor, at the code of
the handler. **Insert…** adds ready-made code to it:

- **Close Window**;
- **Set bind**, to its current value, written as NWScript reads it:
  `JsonString("…")`, `JsonInt(…)`, `JsonBool(…)`;
- **Toggle bind**;
- **Show variant**.

A menu with nothing to offer is off. After that, it is ordinary code that
you can change. **Event Script…**, in the header of the source group,
opens the whole script. **Remove** takes the handler away. What you wrote
in it stays in the script, commented out after `main`. It comes back if
you add the handler again. The top section (between `// mg:begin top`
and its `// mg:end`) is the place for `#include` lines and helper
functions. The script's editor can hold unsaved text when the Creator
writes into the script (Insert…, a handler added or removed). Then
Moonglow stores that text first, as a step of its own. Thus **Undo**
takes back what the Creator wrote, and leaves what you typed.

### One event script for several windows

Some modules send the events of every window to one script of their own.
That script is the module's OnNuiEvent script, a dispatcher that hands
each event on by window. Such a module can keep doing so. **Events go to
the module's event script**, under the table of the Bindings panel, makes
the window's `NAME_e.nss` an include, not a script. The sections of its
handlers are the same, inside a function `NAME_OnEvent()`. This function
handles the window's events and returns `TRUE` for them. It returns
`FALSE` for the events of another window, which it knows by the window's
ID. The opener creates the window with no event script of its own. Thus
its events reach the module's script. Include the file there and call the
function:

```c
#include "crier_e"
#include "shop_e"
void main()
{
    if (crier_OnEvent()) return;
    if (shop_OnEvent()) return;
    // The module's other windows.
}
```

In such a handler, end early with `return TRUE;`, not `return;`. Build &
Compile compiles the include through a caller of its own. It also
compiles again the module's scripts that include it. If you switch the
option, the code in the sections stays. Code written while the window
had a script of its own often ends a handler with `return;`. The function
cannot compile that (the compiler's *RETURN TYPE AND FUNCTION TYPE
MISMATCHED*). Thus Build & Compile changes each bare `return;` in the
section of a handler to `return TRUE;`. If you switch back, it changes
`return TRUE;` and `return FALSE;` to `return;` again. It says which
section and line it changed, in the log. `mg nui generate` prints them,
and with `--json` lists them in `returns`. Only the sections of the
handlers change. These stay as you wrote them: the helper functions of
the top section, strings, comments, and a return of anything else
(`return Foo();`). If the compiler still refuses a return, Moonglow says
so, with what the function returns. If you rename the window, Moonglow
renames the function and the `#include` lines.

## The settings file

What the Creator keeps of a window beside its layout is the TXT resource
of its name, `NAME.txt`. It is UTF-8 JSON, with no key twice in one
object. A program or an agent can write it as the Creator does.
`mg nui schema` prints its form as a JSON Schema. Moonglow makes the
schema from the same definitions with which it reads the file. Moonglow
keeps the keys that it does not know, at every level. A key that you
leave out takes its default.

| Key | Default | What it holds |
| --- | --- | --- |
| `format` | (required) | `"moonglow.nui/1"`. A TXT with another value is not the settings of a window. |
| `bindings` | none | The binds by name, each `{"value": …, "watch": false}`. `value` is what the opener sets first. It is a string, number, boolean, color (`{"r","g","b","a"}`), or rectangle (`{"x","y","w","h"}`). For a list's row template, it is an array, with one value for each row. Every bind that the layout reads needs one. `watch`: a change is a `watch` event. A `watch` handler also watches the bind. |
| `actions` | none | The handlers, in the order of the event script: `{"event", "element", "action"}`. `event` is one that the game sends (`click`, `watch`, `open`, `close`, `mousedown`, `mouseup`, `mousescroll`, `focus`, `blur`, `range`). `element` is the control's ID. For `watch`, it is the bind's name. For the window's `open` and `close`, it is empty. `action` is what the handler's section starts with: `code` (a note for your code), `close`, `toggle` (with `bind`), `set` (with `bind` and `value`), or `view` (with `group`, `_window_` for the whole window, and `view`). |
| `views` | none | The swap layout variants by name. Each is a layout: an element, as the JUI's `root` is. |
| `view_targets` | none | The group for which each variant was made, by the variant's name. |
| `swap_hosts` | none | The IDs of the groups made as swap layouts. |
| `window_id` | the window's name | The window's ID in the game (`NuiFindWindow`). |
| `from_resref` | `false` | The opener loads the JUI on the client by name (`NuiCreateFromResRef`). The JUI must be in a hak. |
| `event_function` | `false` | The window's events go to the module's own event script. Build & Compile writes `NAME_e.nss` as an include with `NAME_OnEvent()` ([above](#one-event-script-for-several-windows)). |
| `opener_hash`, `event_hash` | none | Build & Compile writes these, to tell a script changed by hand from its own. Leave them out of a file that you write. |

This is the town crier's window. It has a text box whose watch turns Send
on, and the buttons Send and Cancel:

```json
{
  "format": "moonglow.nui/1",
  "bindings": {
    "can_send": {"value": false},
    "fee_text": {"value": "The fee is 5 silver pieces."},
    "message": {"value": "", "watch": true}
  },
  "actions": [
    {"event": "watch", "element": "message", "action": "code"},
    {"event": "click", "element": "send", "action": "code"},
    {"event": "click", "element": "cancel", "action": "close"}
  ],
  "window_id": "tdod_crier"
}
```

`mg nui schema --layout` prints a new window, and each control as the
Creator adds it, with the fields that the game's `nw_inc_nui` functions
write. The game's `nw_inc_nui.nss` says what the fields mean.
`mg nui schema --jui` prints the form of the layout as a JSON Schema. It
gives the window's properties and the properties of each control by its
type. For each property, it gives the kind of value that the property
takes, and whether a bind may give it or `nw_inc_nui` makes it static.
Moonglow makes this schema from the tables to which the checks hold a
window. Thus the two agree. The checks also hold a window to more than a
property's value: for example, a group's one child, a child that does not
fit across its row, and a text field's `max`. `mg nui validate` reports
these.

## Build and export

**Build & Compile** writes `<name>_o.nss`, an include with
`Open_<name>`, and `<name>_e.nss`, the events. It compiles the event
script to NCS with the API of the installed game and with the compiler
that Compile All uses. That is the built-in compiler, or the external one
chosen in Options › Script Editor. When Generate Debug Information is on,
it also writes debug files (`.ndb`). It checks the opener by compiling a
caller that it makes for this purpose. It never stores that caller in the
module. It changes the module only when that check and the compile of
the event script succeed. One Undo takes back all that it wrote. As with
any edit, what it writes reaches the disk when you save the module. In a
nasher project, File › Save writes the scripts into the project's
sources, where the project's rules put them. The Status Bar shows a
failed build until the next build ([Design](#design)).

Moonglow rebuilds the event script around its handlers. It keeps
everything written between their markers. Build & Compile never
overwrites a script that was changed by hand:

- If an event script was changed outside the markers, the build leaves it
  as it is and says so. Move that code into a section.
- A script written by hand, with no markers, stays as it is.
- If an opener was changed by hand, the build reports a conflict, and
  does not replace the opener.

If there is a compiled `NAME_o.ncs` beside an opener that you have not
changed, the build deletes it in the same Undo step. The opener is an
include, compiled into the scripts that use it. Build & Compile saves the
window's own scripts first. Before you build, save your other open
scripts, also the includes that you changed. What the build says covers
both scripts, the handlers, and the swap layout variants.

The opener has **no `main` and no automatic player selection**. Include
it in your own script, and attach that script to the event that you
want. Choose the player for that event, and call `Open_<name>(oPlayer)`.
For example, an OnClientEnter script of your own:

```c
#include "example_o"
void main()
{
    Open_example(GetEnteringObject());
}
```

Build & Compile compiles again your scripts that include the opener,
also through an include of yours. Thus they hold the current layout. It
does not rewrite them. If one of them does not compile, the log says so,
as Compile All says it. That script keeps the compiled script that it
had. Moonglow builds the window's own scripts all the same. The window's
events go straight to its event script. Building does not change the
module's OnNuiEvent script. A new window has a **Clicked** handler for its
Close button, whose code closes the window. The `mg_close` ID has no
built-in behavior. Without that handler, the button does nothing, and
the checks say so. **Add Close Handler** adds the handler.

The opener sends the layout with `NuiCreate`. With **Load JUI from the
client by resource name** (under the table of the Bindings panel), it
uses `NuiCreateFromResRef` instead. Every client then needs the JUI, for
example in a hak. The window's images and fonts must also be on the
client. A window loaded in this way sends the same events to the same
handlers, also for its swap layout variants (measured in NWN EE 8193.37).

**Export…** compiles first. Then it opens the export dialog, with these
items chosen together:

- the JUI;
- the settings;
- both scripts, source and compiled;
- the image and TXI resources that the window names and that the module
  holds, also those of its swap layout variants.

Moonglow does not export pictures that the window takes from a hak or
the game. The log names those that a client could miss: pictures from a
hak, from this machine's override or development folder, or found
nowhere. Players get these from the hak, or you add them to the module.
The log does not name the game's own pictures, because every client has
them.

**Import…**, in the header's More, brings windows made elsewhere into the
module, as `mg nui import` does. Choose `.jui` files, ERF archives
(`.erf`, `.hak`, `.mod`, `.nwm`), or zip files of windows. Each `.jui`
file brings its `NAME.txt` and `NAME_e.nss` from beside it. Each window
comes with its settings, when they are the Creator's, and with the source
of its event script. It does not come with its opener or its compiled
scripts. Build & Compile writes those for this module. If the module has
a window already, Moonglow asks about it first (**Files Already in the
Module**). **Replace** (with their count) brings every window. **Skip
Those** brings only the windows that the module does not have. The
windows come in as one Undo step. The first window opens in the Creator,
and the log says what their checks found.

Your edits are part of the module's Save, Undo, and recovery, also
unfinished JSON drafts. A draft that does not read cannot be built. The
checks (in **Checks**, above) hold the window to the stock `nw_inc_nui`
API, and to what the build needs. If the window passes them and compiles,
that does **not** prove that the window looks and behaves so in the game.
Build the module, and use [Test Module](09-build-and-test.md) to try the
window there: its edits, clicks, watches, and closing.

## Without the window

You can make a window without opening the Creator, by hand, or with an
agent that works from a brief. [The command line](11-command-line.md) has
every option:

1. `mg nui new MODULE NAME` adds a starting window. `mg nui import MODULE FILE.jui`
   brings a window written elsewhere (with its `.txt`) into a module,
   also into an archive. `mg nui schema` prints the form of the settings.
2. `mg nui validate MODULE NAME` runs the Creator's checks.
3. `mg nui render MODULE NAME -o NAME.png` draws the window as the canvas
   does, off the screen, at a UI scale and a window size that you choose.
   `mg nui layout MODULE NAME --json` gives the rectangle of each control,
   and what does not fit. That is a control that is clipped, out of view,
   with no room, with text cut, or a title longer than its bar. It is also
   what the game refuses to build at all, as the checks say it, such as a
   child that does not fit across its row or column. This is the same
   layout that the picture shows, also the rows of a list that are out of
   its view. Both commands also take a `.jui` file alone. Both can draw
   the window differently from how it opens, with these options:
   - `--state hover:send` (or `pressed`, `disabled`, `normal`). Without
     `:ID`, the state applies to every control. `hover:read@2` applies to
     a list's control in its third row alone.
   - `--binds FILE.json`: the binds as a script sets them. Thus a list
     has the rows that a character would see. If a bind's properties do
     not take a value, the command says so, as the checks say it.
   - `--variant NAME`: a swap layout variant in its group. Give the
     option again for the variant of another group.

   For the crier's list of cries in the tests of this repository:
   `mg nui render cries.jui --binds cries.binds.json --state hover:read --state pressed:read@2`.
4. `mg nui generate MODULE NAME` writes and compiles the window's scripts.

Some nasher projects have sources that take in only scripts and JSON. In
such a project, Moonglow would write a window's files where nasher does
not pack them, and where Moonglow does not read them back. `new`,
`validate`, New NUI Window, and Verify (the `nui-sources` check) say so.
They give the `include` line that takes the files in. **Build › Add
Left-Out Files to nasher.cfg** adds that line once the files are saved.
If only another target of `nasher.cfg` (a hak, for example) packs a
window's files, `validate` and Verify name that target and give no line.

## What the game refuses, and what it does on its own

These were measured in NWN EE 8193.37 with windows built here. The checks
and the preview follow them.

- **A child that does not fit across its row or column.** The game lays a
  window out with a constraint solver. In a row with a fixed height, each
  child's fixed height plus its margins must fit. The margin is 2 on each
  side, unless you set one. A row 30 high with a button 30 high is
  refused with *Error constructing window from json: The constraint can
  not be satisfied*. A row 34 high is fine. A button with margin 0 is also
  fine. The same is true for the fixed width of a column. A column 316
  wide that holds a label 316 wide (320 with its margins) is refused. This
  applies in a row as in a column. A row or column that is the child of a
  group (or a variant shown in a group) is not held to its own size. The
  group lays it out. A column of 100 that holds a label of 150 opens there
  (checked in 8193.37-17). This is an error, so the window cannot be
  built. Along a row or column, children may run past its size. The
  Creator keeps you from getting there:
  - A control that you add or move into such a row or column shrinks to
    fit.
  - A resize handle stops at the room that is left.
  - A size that you give to a row or column (**Set Size**, **Add
    Property**) leaves room for its controls and their margins.
- **Margins.** Every control has a margin of 2. If you set a margin, it
  replaces that margin. Thus a margin of 10 moves a control 8 further
  out, and 0 moves it 2 back.
- **Room left in a column.** The window's column fills the window. The
  room that its controls leave goes to the controls with no height of
  their own that take room. These are labels, text, images, lists,
  charts, color pickers, spacers, groups, and rows or columns that hold
  only such controls (also an empty row). A button with no height is 50
  high, or as high as its row has room for.
- **Text** breaks lines only at spaces. A word wider than the line is
  cut. Its scroll bars move what it holds plus 36 points. A horizontal bar
  always has 36 to move. A short text has nothing to scroll vertically.
- **A disabled slider** still takes a click or a drag, and sets its bind
  to its minimum. A warning says so. Hide such a slider instead, or check
  the value in your event script.
- **A color picker** has no alpha. The game writes 255 to its bind as
  soon as the window opens, and with every pick. Interact does the same.
- **A Close button** with the ID `mg_close` but no **Clicked** handler
  does nothing in the game. A warning says so.
- **Clip to control** (the draw layers of a control,
  `draw_list_scissor`) clips nothing in the game. The layers draw past
  the control either way. On the last draw layers of a window, it blanks
  the whole window. Thus the Creator does not offer it, and it writes the
  draw layers with it off. Moonglow flags a JUI that has it on. On the
  last draw layers, this is an error. **Turn It Off** in **Checks** fixes
  it. The preview does not clip. The draw layers of a group reach past
  the group, out to the window's body, as the game draws them.
- **A group as the window's root** draws no draw layers of its own. The
  draw layers of a row or a column at the root do draw. Put them on the
  group's child. The group's border is 4 points out from where its controls begin,
  in the window's inset. The preview draws both in this way (checked in
  8193.37-17).
- **Events.** *Clicked* comes from buttons. A label or a list cell sends
  only *Mouse pressed* and *released*. Their payload is the button and the
  pointer's position in the control. A text input sends *Focus gained*
  and *lost*. A list sends *Visible range changed*, with the rows in view
  (`a` to `z`), when it opens and when it is scrolled. *Window closed*
  comes only when the player closes the window with its X, never when a
  script does (`NuiDestroy`). A script that sets a watched bind runs the
  bind's *Value changed* handler at once, inside that script. Thus a
  handler that sets its own bind back would never end.
- **Lists.** A list with no width is as wide as its column. It scrolls by
  whole rows. At its end, as many rows stay on top as fit with 36 points
  to spare. Its horizontal bar is drawn, but it has nothing to move. Cells
  past its width are cut.
- **Charts.** Each series scales between its own lowest and highest
  value. Equal values draw nothing. Columns follow the game's formula,
  with its quirks. When every value is above zero, the columns hang from
  the top of the chart. A column can reach past the chart, up to where the
  window or a group cuts it. Columns are a point apart. The column under
  the pointer turns white and shows its value (2.00). With no width, a
  chart stretches like a label. If a line has more samples than twice its
  pixels, the preview draws it by the lowest and highest sample of each
  pixel. If a polyline has more than 8,192 points, the preview draws it
  by as many of them, evenly taken. The picture is the same, with fewer
  shapes.
- **Progress bars** stretch like a label when they have no width. A value
  over 1 draws past the frame of the bar.
- **Options and tabs** place their entries 150 apart, whatever the
  control's width. In a 200-wide Options, the second entry starts 154 in.
- **Image buttons** whose picture is missing show the game's `gui_error`
  across the button. A button with a literal value of its own (Toggle
  button) does not change when it is clicked in the game. Only a bound
  one does.
- **A combo's list** is at most 297 high. Past that, it scrolls.
- **Draw layers with array binds** (`arrayBinds`) take one value per list
  row, as other binds in a list do. Outside a list, the first values are
  drawn, once.
- **The window.** `title` set to false, with collapsing and closing off,
  hides the title bar. The window's **Title bar** check box does this, and
  it brings back the title and buttons that the window had. With
  `accepts_input` false, clicks go through the window. An edge constraint
  keeps the window inside its margins, and it does not change the value
  of a bound geometry. A placeholder is drawn gray. A missing image shows
  the game's `gui_error` picture at its own size, in the middle of the
  image, whatever its aspect and alignment. The preview does the same.
  The title bar is 33 high, and the body below it has its own frame.
- **Groups** scroll until the far edge of what they hold (with 2 points of
  padding on each side) meets the end of the bar's track. The track stops
  short of the view by the bar's two buttons. Thus a group always scrolls
  36 points past its content. The preview scrolls groups both ways.
- **A scroll bar's end buttons** scroll while you hold them. They do not
  scroll by a step for each click. They scroll a hundredth of the bar's
  length for each frame that the game draws. This is the same for a list,
  a group, and a text. A list shows whole rows of it. Thus a click
  scrolls a few points, and the speed of a held button goes with the
  player's frame rate. The preview scrolls as the game does at 60 frames
  a second.
- **Sliders** keep a bound value between their bound minimum and maximum,
  and write the corrected value back. For example, 100 in 0 to 8 becomes
  8, and if you raise the minimum to 5, 0 becomes 5. Interact does the
  same.
- **Bound values take effect at once.** A tooltip or a disabled tooltip,
  and the aspect and alignment of an image, change as soon as a script
  sets their binds.
- **Text that does not fit.** Left-aligned text (a label, a combo's
  choice) loses its last letters whole. The letter that reaches the edge
  stays. Centered and right-aligned text is cut at the edge instead. A
  combo's text stops 14 points before its arrow. Wrapped text (a text box
  with no vertical scroll bar, a label) that runs past the bottom of its
  box is cut there. `mg nui layout` says so, with the height that shows
  all of it (`needs_height`).
- **A combo's list** is as wide as its widest choice plus 67, whatever the
  combo's width. It is 23 points high for each choice, plus 5. It always
  has a scroll bar.
- **Encouraged** controls pulse between their normal look and their hover
  look. The preview shows the hover look.
- **What the game takes all the same.** The game shows a window whose
  root is a label, a button, or a spacer, not a row, column, or group. A
  window ID with punctuation, spaces, or letters outside ASCII opens, and
  the game finds the window by it. The center of an arc can be a point,
  or the rectangle that `nw_inc_nui` documents. The checks say nothing of
  these. The game also shows an alignment, or a draw layer's **Show
  when** or paint order, outside the game's constants. A warning says so,
  because it is likely a slip.
- **Text inputs** count `max` in UTF-8 bytes. Below 4, a letter outside
  ASCII can be stored as garbage. With `max` 1, typing *Ż* stores U+0005.
  A warning says so.
- **UI scale** is capped at the screen's height divided by 720, but never
  below 100%. This does not apply if `ui.unconstrain-scale` is set. At
  150% on a window 800 high, the game draws at 1.11. On a window 993 high,
  it draws at 1.38. **View › Preview on screen** applies the same cap. The
  game rounds each scaled size down to whole pixels: a row 34 high is 37
  at 1.11, not 37.7. The preview does the same. This applies to the size
  of each control, its margins, and the gaps between controls. For
  example, ten buttons 30 high with margins of 5 are 43 pixels apart at
  1.11. It also applies to the rows of a list and the widths of its cells.
- **A control with no width.** A button, image button, toggle button,
  check box, combo box, or slider without a width is 150 points wide. A
  button in a row is too. This is `NUI_STYLE_PRIMARY_WIDTH` in the game's
  `nw_inc_nui.nss`, and the width that the client gives it. Options and
  tabs take 150 for each entry, and a color picker takes 300. A label,
  text, text field, image, spacer, progress bar, list, chart, row, column,
  or group without a width takes the width of its column. A column is as
  wide as its widest control. A label, text, text field, image, or spacer
  counts nothing toward that width. A list, chart, or progress bar counts
  150. The window's own column is the same: it is not as wide as the
  window. The column of a new window is 154 points wide, whatever the
  window's size, and a list or label in it is 150. If you make the window
  wider, they do not stretch. A control as wide as the window less 20
  points fills the window's column. The 20 points are the 8-point inset
  and the column's 2 points of padding on each side. What has no width of
  its own then fills the column with it. The controls of a new window
  have no widths, as the functions of `nw_inc_nui` make them.
  `mg nui schema --layout` shows this. The last button of a row without a
  width stretches to a control with a width of its own that comes after
  the row in its column. It stretches until the row is as wide as that
  control less 2. For example, one button under an image 200 wide is 196,
  and two under an image 400 wide are 150 and 242. It never stretches to a
  control before the row. It does not stretch where the row's buttons are
  wider already.
