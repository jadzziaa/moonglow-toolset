---
type: Manual Page
title: NUI Creator
description: Design, script, and build NWN Enhanced Edition UI windows (JUI) in the NUI Creator, and what the game does with them.
tags: [manual, nui, scripts]
generated: { by: claude-code/claude-sonnet-5-6, at: 2026-12-22T05:48:21Z }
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

**Tools › New NUI Window** creates an Enhanced Edition UI window. So
does **New NUI Window…** in the right-click menu of **NUI Windows** in
the Module tree. The name is 1–14 lowercase ASCII letters, digits, or
underscores. This leaves room for the suffixes of the window's two
scripts.

Open an existing window from **NUI Windows** in the Module tree. One JUI
resource is one window. Each open window is a tab of the editor area,
like the other editors.

Moonglow applies a typed field when you leave it or press Enter, when
its panel goes, or when the designer closes. It applies a dragged number
when you let go. Each change is one Undo step. The preview shows what
you are typing.

- The panel of a field can go while you type, for example when you
  choose another tab of the Right Dock, fold the dock, or go to another
  page.
- Moonglow also applies the field before it saves the module.
- The designer's **Cancel** drops it.
- If the window changes under the field from elsewhere, Moonglow drops
  what you typed. It never applies it to another control.

**OK**, at the right end of the header, closes the designer. **Cancel**
closes it and restores the window and its settings to what they were
when you opened it. Cancel is one Undo step.

Cancel keeps your code in the sections of the event script, including
code that you wrote since you opened the designer. Moonglow rebuilds the
script around the restored handlers. If Cancel removes a handler again,
Moonglow keeps its code commented out, as Build & Compile does.

If you delete a window in the Module tree, Moonglow also deletes its
settings and two scripts. **Rename…** in the Module tree renames the
settings and scripts with the window:

- Your handler code moves to the new event script.
- Moonglow writes the opener for the new name.
- Moonglow changes your scripts that include the opener to use the new
  include and function names.

If the window was built, Moonglow builds it again under its new name in
the same step. It compiles the window's scripts and your scripts that
open it, as other renames compile what they change.

It cannot do this without a game installation, after a manual change to
the opener, or when code does not compile. The log says why, and
**Build & Compile** does it later.

**Rename…** on the window's `NAME_o.nss` or `NAME_e.nss` renames the
window. From the command line, use `mg rename MODULE NAME.jui NEW`.

## Design

The designer's header holds these items:

- A switch for its pages, **Design**, **Bindings**,
  **Events & Variants**, and **Images**.
- **Build & Compile**, the accented button with the hammer. It is off
  while the checks find an error. Its tooltip counts the errors.
- **Export…**.
- **More**, with **Import…** and **How to Open It…**.
- At the right, **Interact** and **Reset**, **View**, **OK**, and
  **Cancel**.

An item with no room loses its words first, then moves into More.
Nothing is between the header and the canvas.

**The source group.** **View › Layout › Split source** opens the
window's source as its own editor group, right of the design. Its tab
has the window's name (`crier.jui`).

If the designer is in its own window, the source group opens there, and
the window gets wider by the group's room. If the screen edge is in the
way, the window moves left. When the group closes, the window goes back.
If you moved or resized it meanwhile, it keeps your place and gets
narrower again.

The source stays with its design:

- Reopen Closed Tab restores the source beside the design. If the design
  is closed, it opens the design first.
- The source closes with the design, wherever you dragged it.
- A second NUI window opens among the designs, never in a source group.

The group's header holds these items:

- The **JUI Source** switch, which shows the window's text as the module
  holds it, and **Binding JSON**, which shows the window's settings
  (binds, handlers, and variants).
- **Event Script…**, which writes the window's `NAME_e.nss` and opens it
  at its handlers.
- **Opener Script** (`NAME_o.nss`), which is off until Build & Compile
  makes the script.
  makes the script.

The text has line numbers, in the script editor's font and colors. While
the source group is in front, **View › Wrap Lines** wraps long lines, as
in the [script editor](07-scripts.md#the-script-editor). A long string,
such as a label's text, then shows whole. Only the first row of a line
has a number, and the cursor's line mark covers all its rows.

Moonglow keeps this setting separate from the one for scripts. The
command has no key at first. A key that you give it in Options ›
Keyboard works in both editors.

Moonglow applies your source text when you leave the source. You leave
it when you choose the other position of the switch, click elsewhere, or
close the group or design while the keyboard is still in it. Moonglow
also applies it before it saves the module. This is one Undo step.

- If the text that you typed over changed elsewhere meanwhile, Moonglow
  drops what you typed.
- Moonglow also applies a draft that does not read. It keeps the draft,
  and the pages ask you to fix it.
- The canvas shows what you type wherever it reads.

The design and the source follow each other:

- Choose a control on the canvas or in the Outliner, and the text cursor
  goes to its first line, which is marked.
- A click in the text chooses the control around the click.
- If the text chose the control, moving the cursor with the keys keeps
  choosing controls.
- If you chose it on the canvas or in the Outliner, it stays chosen
  while you read with the keys.
- The cursor never clears a selection of several controls.

If you choose a swap layout variant to edit, the switch moves to Binding
JSON, where the variant is written. Moonglow keeps the switch for each
window while Moonglow runs, and with the module's open tabs when you
reopen the module.

**Editor** or **Preview only** in **View › Layout** closes the group. So
does its own ×, or closing the design. While the source group is in
front, it has the keys (Delete and Tab belong to the text). Click the
canvas to give them back to the design.

**Checks** is a panel of the Bottom Dock. Its switch is in the Status
Bar, with the number of errors and warnings found together. The number
is in the error color if any is an error, and in the warning color
otherwise. With no findings, there is no number.

The panel has one row for each finding, with errors first. A window or
settings that do not read come first of all. Each row has these items:

- Its kind.
- Its control. A click chooses it on the canvas, in the Outliner, and in
  the source.
- Its message, whole in the tooltip.
- Its fix, **Bind It**, **Turn It Off**, or **Add Close Handler**.

The panel bar shows the window's count (`crier: 0 errors · 1 warning`).

To open a row's menu, right-click the row, or press Shift+F10 while the
keyboard is on its control name. Tab takes the keyboard there. **Copy**
copies the row's kind, control, and whole message as one line. The menu
also has **Copy All**. Ctrl+C copies the row that the keyboard is on.

New errors open the Bottom Dock and bring Checks to the front. Warnings
open nothing. A designer in its own window shows Checks in the window's
bottom pane.

The Outliner marks each control that a check names with a warning or
error mark at the right of its row. Its tooltip is the message, and a
click goes to Checks.

**The Status Bar** shows these while the designer is in front:

- What the last Build & Compile left, in the warning color.
  **Not built** means that the module's scripts differ from what Build &
  Compile would make of the current window. **Build failed** shows the
  reason on hover.
- The window's count of binds and handlers (`3 binds, 3 handlers`).

A designer in its own window shows the first of these in its header.

The Status Bar hints are for the canvas, with the keys from Options ›
Keyboard. They are **Click** Select, **Drag** Resize by handle, and
**Esc** Cancel resize. With a control chosen, they add **Ctrl+D**
Duplicate, **Alt+Up** Move up, and **Delete**. In Interact, the hint is
**Click** Try a control. No hints show while you type in a field or a
popover is open, on the other pages, or while the source group is in
front.

The designer's panels are dock panels, on every page and in every
**Layout**. The editor keeps its width as you switch. The panels are:

- **Components** over **Properties** over **Bindings**, in the Right
  Dock. In a window narrower than 1400 points, or a narrow editor, they
  are one bar of three tabs. Properties is always a panel, never a menu,
  and its dropdowns open and choose as anywhere.
- The window as a tree, in the **Outliner** under the Left Dock's tabs.

A designer in its own window brings the panels with it. The three are at
its right. The Outliner is at its left if there is room. Otherwise it is
a strip at the left of the canvas, whose icon unfolds the panels over
the canvas.

Two designers in two groups each bring their own panels when you choose
their group. A designer's source group brings that designer's panels.

**Properties** is a form, with each label beside its field. A label goes
over its field only where the panel is too narrow for both. Bold section
headings fold and unfold with a click. The sections are
**Property Binding**, **Content**, **Size & Layout**, **Appearance**,
and **Behavior**, then the control's own sections, such as
**List Cell**, **Row Data**, **Events**, **Draw Layers**, and
**Variants**. The window's **Title bar** check box is over its Content.

**Width** and **Height** share a row, with one `…` for both. A control
with no size shows **Automatic** beside **Set Size**, which gives it a
size that fits. A property's description is the tooltip of its label.
Buttons that add something have a plus, for example **Add Property**,
**Add Handler**, **Create Bind**, **Draw Primitive**, **Add Variant**,
and **Add Option**.

**Adding and arranging controls.** To select a control, click it on the
canvas or in the **Outliner**. Ctrl+click in the Outliner adds to the
selection, so that you can delete several at once.

To add a component, click it in **Components**. **Find a control…**
narrows the list. The component goes into the selected layout, or into
the parent of the selected control. To choose where it goes, drag it
into the Outliner or onto the canvas instead:

- On the middle of a row, column, or list, it becomes the last child.
- On the upper or lower edge of a control, it goes before or after that
  control.
- On the middle of a control that holds nothing, it also goes after it.

A line or an outline shows where it will land. A component added to a
list adds template cells. To reorder controls or move them to another
container, drag them in the same way. A control that you move from list
to list keeps its cell width and variable-width settings.

**Element Actions** (the `…` at the header of the Properties panel) and
**Outliner Actions** (the `…` at the Outliner's header) move, duplicate,
wrap (in a row, column, or group), delete, copy, cut, and paste. The
Properties header names the selected control. The Bindings header counts
the binds.

The **Outliner** is a tree whose branches fold. It lays out only the
rows in sight. Fold with its arrows, or with **Expand All** and
**Collapse All** at its header. **Find a layer or ID…** lists the
controls that hold what you type, with their branches unfolded. When you
select a control on the canvas, the Outliner unfolds its ancestors and
shows its row.

A click in the Outliner, or F6 through the panes, gives it the keys:

- Up and Down visit the visible rows.
- Home and End go to the first and last row.
- Page Up and Page Down go by a page.
- Left and Right fold and unfold branches. Left on a folded branch, or
  on a row with no branch, goes to its parent.
- Enter folds or unfolds.
- Letters go to a control by its words.
- Delete, Duplicate, Move Up, and Move Down use the NUI keys of Options
  › Keyboard.
- Escape returns the keys to the canvas.

A new list starts with an empty row template and a height of 150 points.
Add the controls to repeat in each row. Only the editor shows the hint
in an empty list. Moonglow keeps the contents of an existing list.

**Resizing.** To resize the whole window, select **Window** in the
Outliner, or click the preview's title. To resize a list or another
control, select it. Then drag its right, bottom, or corner handle to
change its width, height, or both.

- Each release is one Undo step. Esc cancels.
- The handles hide in Clean view and stay in Interact.
- Resizing the window keeps its position and its `resizable` setting,
  which decides whether players may resize it in the game.
- List template cells take their width from the template. To change
  them, resize their list, or change the cell settings in JUI Source.
- If a bind gives a size, it stays a bind when you drag a handle.

A control with no width is as wide as the game makes it, and the preview
does the same. See [a control with no
width](#what-the-game-refuses-and-what-it-does-on-its-own) below. Set
**Width** for a wider label, button, or text field.

**The canvas.** **Fit** and **100%**, at the bottom right, set the zoom,
as **View › Zoom** does. The canvas shows these notes, which take no
clicks beside them:

- At the top left, **Game preview** with the UI scale and state shown.
  The tooltip gives the window's size. While you try the window, it says
  **Interact**.
- Under that, the issues of the resources. With **View › Resources**,
  also where each picture and font came from.
- At the bottom left, what is not drawn here, and the last Interact
  event.

The preview reads `nui_skin.tml`, the textures, and the TrueType fonts
from your NWN installation and the module. Moonglow includes no game
artwork. It draws the game's art with its own layout and font rendering,
and it runs neither the game's engine nor its scripts.

- Images and image buttons show their game resource, with its image
  region, alignment, and aspect mode.
- List rows show the values of their bind arrays.
- Stock frames keep their bevels when resized.
- Font sizes follow the vertical metrics of the installed font.

The header's **View** sets how the canvas shows the window. Moonglow
keeps these settings for the designer while Moonglow runs:

- **Layout** is **Editor** (the full editor), **Preview only**, or
  **Split source** (the source group, above).
- **UI scale** is 100–200%, and **Zoom** is Fit or 100%.
- **State** is **Follow pointer**, where controls look as the pointer
  makes them look, or **Normal**, **Hover**, **Pressed**, or
  **Disabled** for the selected control. State is off in Interact.
- **Resources** (below).
- **Clean view** hides the selection outlines and editor guides.
- **Preview on screen** shows the window on a screen of the **Screen**
  size, 1280 × 720, 1920 × 1080, or 2560 × 1440. Choosing a screen turns
  it on. Drag the title to place the window. The move lands when you
  release, and Esc cancels it. A geometry from a bind stays a bind.

The dropdowns of View open inside it, and Escape closes only the
dropdown.

**Resources** shows where the skin, images, and fonts came from, and
which are missing or do not read.

- A hak comes before the module, and the module before the lower layers.
- Moonglow takes a NUI image from a DDS file only where no other format
  that it reads has the image.
- **Tools › Reload Resources** reads changed files again. Changes to the
  module's own resources also reach the preview.
- A missing resource never changes the JUI.
**Resources** shows where the skin, the images, and the fonts came from.
It reports those that are missing or that do not read. A hak comes
before the module, and the module comes before the lower layers. Moonglow
takes a NUI image from a DDS file only where no other format that it
reads has the image. **Tools › Reload Resources** reads changed files
again. A change to the module's own resources also reaches the preview. A
missing resource never changes the JUI.

**Interact.** To try the window, turn on **Interact** (the play button
in the header).

- You can try check boxes, toggle buttons, sliders, text fields,
  dropdowns, options, tabs, the color picker, and the window's collapse
  button. A static `collapsed: false` hides that button.
- A multiline text field takes no Page Down or Page Up, as in the game.
- Lists scroll with the wheel or their scroll bar.
- Disabled and hidden controls keep their values.
- Event handlers are NWScript and run only in the game. But Interact
  closes the window for a handler that starts by closing it (the Close
  button's handler).

The values that you set, including list rows, belong only to the
preview. The JUI, initial bind values, module's unsaved state, and Undo
history do not change. **Reset** restores the initial values. So does
any change to the window, in its source or panels. When you leave
Interact, Moonglow drops them.

Components, the Outliner, and Properties stay editable in Interact. You
can drag components into the layout and select controls in the Outliner
while the preview takes their input. The element keys work in the
Outliner, and over the canvas outside Interact. Over the canvas in
Interact, the keys belong to the controls.

Interact simulates local input only. Test the game's event timing and
layout solver in the game.

**Values and properties.** Select a list cell to edit its width and
whether it stretches. Select the list to edit its **Row Data**, where
you add, duplicate, or remove a row across its bind arrays.

Properties and Bindings edit structured arrays, colors, and rectangles.
Their forms show the first 200 items of an array and the first 200 rows
of Row Data, and say how many more there are. To edit thousands of rows,
use **Binding JSON** in the source group. A dropdown shows entry numbers
apart from their labels. **Bind Formatting** offers the stock number
flags, decimal places, and text flags.

The window keeps fields and control types that Moonglow does not know.
If a JSON key occurs twice, Moonglow reports it and drops neither value.

- Properties hides a null and unused `label` or `value`.
- **Set Value…** on a known property starts it with a value of the right
  type. It does not offer any JSON type. Write other data in
  **JUI Source**.
- **Advanced Properties** appears only when the control has more fields
  to edit, never for only its type and version.
- **Tooltip when disabled** is optional text shown on hover that tells
  why a control cannot be used, for example too little gold. It does not
  turn off the plain tooltip. For no tooltip, remove the tooltip
  property.

**Charts and drawings.** A chart draws the series that you give it.
**Chart series** edits its line and column series and data.
**Draw Layers** adds polylines, curves, ellipses, arcs, text, images,
lines, and rectangles. Their canvas handles move a shape or its control
points and size a rectangle. Their fields set binds, paint order, and
the mouse conditions on which they draw.

A drawing with **Per-row values (in a list)** takes one value per list
row from its bound arrays and draws once in each row.

A number bound to text is written as the game writes it. The bind value
is a 32-bit float, written to as many places as its precision asks, with
ties rounded to even (1/3 at 17 places is 0.33333334326744080, and 2.5
at none is 2).

Check exact spacing, drawing, scrolling, and events in the game.

For a swap layout, which a script fills with one of several contents, see
[Swap layout variants](#swap-layout-variants).

## Images

**Images** (the header's switch) lists the pictures that the window
shows in its Images, Image buttons, and draw layers, including those of
its variants. It lists where the game finds each one (module, hak, game,
or nowhere). The game shows its `gui_error` picture for one found
nowhere.

**Add Images from Disk…** puts PNG, TGA, DDS, JPG, or BMP pictures into
the module, for use while you work. The file name is the picture name.
Moonglow shortens a name over 16 characters, or with other symbols, to
at most 16 letters, digits, `_`, or `-`.

Players get custom pictures from a hak. **Add Images to a New Hak…**
writes pictures into a new hak. **Move Module Images into a New Hak**
moves this window's pictures from the module into a new hak. If the
module has haks, **Into** offers them too.

- Moonglow makes a new hak in the game's hak folder, and copies it there
  if you save it elsewhere. It adds the hak at the top of the module's
  haks. Undo removes it from the list and returns the pictures to the
  module. The hak file keeps them.
- A listed hak that the game finds elsewhere (its data or the Workshop)
  cannot take pictures. Choose a new hak.
- A hak open in the hak editor takes the pictures there. Moonglow saves
  it at once and keeps the old copy as `.hak.bak`. If the hak has other
  unsaved changes, the log asks you to save it there. Until then, a Move
  leaves the pictures in the module.
- Moonglow writes a hak as a job, shown under way in the job's window. A
  hak open in the hak editor shows progress and **Cancel**, as its own
  Save does. Once it is on disk, the log says what was written, and the
  module's list and pictures change.

The page also lists module pictures that the window does not show yet,
ready to be the background. **Use as Background** puts a picture under
the controls, stretched over the window. It is a draw layer of the root
column, painted before the column. Change its rectangle and fit in Draw
Layers.

**From Disk…**, beside the picture of an Image, Image button, or draw
layer, puts a picture file into the module under its file name and uses
it there.

- If the game cannot read the name (over 16 characters or other
  symbols), Moonglow shortens it and the log says to what.
- A file with a name that the module has replaces that picture, and the
  log says so. Undo restores it.
- Moonglow refuses a file over 64 MB.

The **Outliner** lists each control's draw layers under it. Choose a
layer to see its outline on the canvas. Drag inside it to move it, or
drag its corner to size it. You can also drag its points (the ends of a
line or curve, or the center of an arc). Each release is one Undo step.

**Choose image** searches the resources in the load order and shows up
to 24 matching thumbnails. Moonglow crops a picture with the game's own
image region. Edit list row pictures in Row Data.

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
Right), and reorder. The action menus show the bound keys. A text field
keeps its own editing keys.

You cannot delete a window's root, or the child that a group needs. A
paste keeps a list's cell settings and the initial bind values. If the
destination has a bind of the same name, Moonglow renames the pasted
bind and does not replace the value.

The element clipboard is Moonglow's own. A copy puts a short marker on
the system clipboard, so that the paste keys work even if it was empty.
A paste never reads other clipboard text as a layout.

## Bindings

In **Design**, select a control and open **Property Binding** at the top
of its Properties. Choose the property, then the plus beside **Source**
(**New Bind for a Property**). Moonglow suggests a name and initial
value from the control. **Create** makes and connects the bind in one
Undo step. **Cancel** leaves the module unchanged.

**Source** offers existing binds of the right kind and
**Constant (no bind)**. Constant takes the property off its bind and
keeps its initial value (the first row's value for a list). Other
controls on the same bind keep it.

A bound property's row shows a chip beside its label, with the link icon
and bind name. Click the chip to show the property in Property Binding.
There, **Source** changes the bind or removes it, with its initial value
and **Bind Formatting**.

**Make Dynamic (Bind)**, in a property's **…** menu, binds it in one
click. It makes a bind named after the property (for example `label_1`)
that holds the property's value. Moonglow offers it where the stock NUI
API takes a dynamic argument. Layout arguments, such as a list's row
height and a group's border, are constants. To change them while the
window is open, replace the layout.

A bind for a property of a list's row template is an array, with one
value per row. Any other bind holds one value (a scalar, rectangle, or
color), never an array of rows.

The **Bindings** panel is a table of the window's binds, with the
columns **Name**, **Initial Value**, and **Watch**. The row of the bind
behind the property in Property Binding is filled. The bind chosen in
the table has a ring. **New Bind**, the plus on the panel's header,
creates a named, typed value with an explicit initial value. **Watch**
adds or removes a bind's **Value changed** handler, which the window
watches the bind for.

Choose a row to show its form under the table, where you can:

- Rename the bind.
- Edit its initial value, by its kind.
- Write its handlers (**When This Value Changes**).
- See where it is used.
- Delete it.

A bind that the layout names but has no value is listed under the table
(`name needs an initial value`), with **Add Value**. The build needs the
value.

Under the table are **Custom window ID** and two choices of client
delivery. **Custom window ID** is the window's ID in the game, separate
from its resource name. If it is empty, the ID is the window's name.
Each delivery choice has a tooltip that says what it does:

- **Load JUI from the client by resource name** (see [Build and
  export](#build-and-export)).
- **Events go to the module's event script** (see [One event script for
  several windows](#one-event-script-for-several-windows)).

The **Bindings** page shows every bind's form at once, with
**Create Bind**. The panel beside it then shows only the table.

**Binding JSON**, in the source group, shows the settings. Enter a
bind's name in **Create Bind**, in **New Bind for a Property**, or with
its **Rename**. A name cannot hold a line break, tab, or other control
character, because the event script's section lines cannot carry them.

Every bind needs an initial value. The opener sets all values before it
watches any bind. The settings are the window's `NAME.txt` ([the
settings file](#the-settings-file)), marked `moonglow.nui/1`. The JUI
holds only the game's UI data. Both files are UTF-8.

## Swap layout variants

A swap layout is an area of the window whose contents a script replaces
with one of several variants. To make one, add **Swap Layout** from
**Components**. To make part of an existing layout swappable, select it
and choose **Convert to Swap Layout** at the foot of its Properties.

Moonglow wraps that part in a Group with no border and its own ID. The
children keep their IDs, and the part keeps its explicit size. Check the
Group's size, because in the game a Group does not size itself from its
children.

Select the swap layout and use **Variants** in its Properties:

- **Edit Initial Contents**.
- **Edit Variant · NAME**, for each variant.
- **Add Variant**, which adds an empty variant.
- **Copy Initial Contents**, which adds a variant that copies the
  initial contents.

The conversion and each new variant are one Undo step each. Neither adds
an event. A variant can also target the **Whole window**. It replaces
the root's contents and keeps the window's title and geometry.

The **Outliner** names a swap layout **Swap layout · ID**, with
**Initial Contents** and the variants (**Variant · NAME**) under it.
Choose a variant to edit it in place, inside the rest of the window,
which is then read-only. Components that you drag into the variant land
in it.

A bar over the canvas names the variant. Its **Swap layout · ID** button
goes to that area's properties, as **Swap Layout Properties** in
Properties does. **Back to Main Window**, or **Initial Contents** in the
Outliner, ends the editing. Moonglow finds a target nested in another
variant through its declared parent target. Choosing a variant to edit
changes nothing in what the game shows first, and sends no event.

A variant shows when a script sets it. Add a handler, for example a
button's **Clicked** handler, and choose **Show variant** with the
variant in its **Insert…**. To switch back, choose it with
**Initial Contents · ID**. This adds a `NuiSetGroupLayout` call to the
handler's code.

The layout comes from a function that **Build & Compile** writes into
the opener include (`Variant_<name>_<variant>()`,
`Initial_<name>_<group>()`). The event script includes the opener for
these functions. So a changed variant reaches the game with the next
build. The build also recompiles the scripts that include the opener
([Build and export](#build-and-export)), so the script opens the current
layout.

**Events & Variants** lists the variants with their targets under
**Swap Layout Variants**. **Edit Variant** opens one. **Rename…**
renames it, and its handlers and function calls follow. **Remove**
deletes it. You cannot remove a variant that a handler shows until that
call is gone.

Editing a variant is a local preview. Try the main window in
**Interact**, then build it and try it in the game with [Test
Module](09-build-and-test.md).

## Events

A window's behavior is the NWScript that you write in its event script
(`<name>_e.nss`). Each event that you handle is a section of that
script:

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
selected, these are the window's events. Pick an event and
**Add Handler**. Moonglow offers only the events that the control sends
in the game:

- **Clicked** for buttons.
- **Focus gained** and **lost** for text inputs.
- **Visible range changed** for lists.
- **Value changed** for a control with a bound value.
- The mouse events for any control.
- **Window opened** and **Window closed** for the window.

A control without an ID gets one. The handler's section is in the event
script at once. **Events & Variants** lists every handler, with a
selector for whose event to add. The window's `close` event (the player
closes the window) is not the same as code that closes the window.

If you rename a control ID, bind, or variant, Moonglow renames its
handler sections. It also renames the name where your code uses it in
these places:

- As an argument of a game NUI function
  (`NuiSetBind(oPlayer, nToken, "name", …)`).
- In a comparison (`sElement == "name"`).
- Quoted inside a JSON string.

Moonglow leaves other strings that spell the name, such as a message,
tag, or local variable name. It also leaves the name where you pass it
through your own function.

**Edit Code** opens the event script in the script editor at the
handler's code. **Insert…** adds ready-made code to it:

- **Close Window**.
- **Set bind**, to its current value, written as NWScript reads it
  (`JsonString("…")`, `JsonInt(…)`, `JsonBool(…)`).
- **Toggle bind**.
- **Show variant**.

A menu with nothing to offer is off. Inserted code is ordinary code that
you can change. **Event Script…**, in the source group's header, opens
the whole script.

**Remove** deletes the handler. Your code stays in the script, commented
out after `main`, and returns if you add the handler again. Put
`#include` lines and helper functions in the top section (between
`// mg:begin top` and its `// mg:end`).

The script editor can hold unsaved text when the Creator writes into the
script (Insert…, or a handler added or removed). Moonglow then stores
that text first, as its own step. So **Undo** removes what the Creator
wrote and keeps what you typed.

### One event script for several windows

Some modules send every window's events to one script of their own, the
module's OnNuiEvent script, a dispatcher that passes each event on by
window. Such a module can keep doing so.

**Events go to the module's event script**, under the table of the
Bindings panel, makes the window's `NAME_e.nss` an include, not a
script. The handler sections are the same, inside a function
`NAME_OnEvent()`. It handles this window's events and returns `TRUE` for
them. It returns `FALSE` for another window's events, which it knows by
the window's ID. The opener creates the window with no event script of
its own, so its events reach the module's script. Include the file there
and call the function:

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
Compile compiles the include through its own caller, and recompiles the
module's scripts that include it.

If you switch the option, the code in the sections stays. Code written
for a window with its own script often ends a handler with `return;`,
which the function cannot compile (*RETURN TYPE AND FUNCTION TYPE
MISMATCHED*). So Build & Compile changes each bare `return;` in a
handler section to `return TRUE;`. If you switch back, it changes
`return TRUE;` and `return FALSE;` to `return;`.

- The log says which section and line it changed. `mg nui generate`
  prints them, and with `--json` lists them in `returns`.
- Only handler sections change. Helper functions of the top section,
  strings, comments, and returns of anything else (`return Foo();`) stay
  as you wrote them.
- If the compiler still refuses a return, Moonglow says so, with what
  the function returns.
- If you rename the window, Moonglow renames the function and the
  `#include` lines.

## The settings file

What the Creator keeps of a window beside its layout is the TXT resource
with its name, `NAME.txt`. It is UTF-8 JSON, with no key twice in one
object. A program or agent can write it as the Creator does.
`mg nui schema` prints its form as a JSON Schema, made from the
definitions that Moonglow reads the file with. Moonglow keeps unknown
keys at every level. An omitted key takes its default.

| Key | Default | What it holds |
| --- | --- | --- |
| `format` | (required) | `"moonglow.nui/1"`. A TXT with another value is not the settings of a window. |
| `bindings` | none | The binds by name, each `{"value": …, "watch": false}`. `value` is what the opener sets first, a string, number, boolean, color (`{"r","g","b","a"}`), or rectangle (`{"x","y","w","h"}`). For a list's row template, it is an array with one value per row. Every bind that the layout reads needs one. With `watch`, a change is a `watch` event. A `watch` handler also watches the bind. |
| `actions` | none | The handlers, in event script order, as `{"event", "element", "action"}`. `event` is one that the game sends (`click`, `watch`, `open`, `close`, `mousedown`, `mouseup`, `mousescroll`, `focus`, `blur`, `range`). `element` is the control ID, the bind name for `watch`, or empty for the window's `open` and `close`. `action` is what the handler's section starts with, namely `code` (a note for your code), `close`, `toggle` (with `bind`), `set` (with `bind` and `value`), or `view` (with `group`, `_window_` for the whole window, and `view`). |
| `views` | none | The swap layout variants by name. Each is a layout, an element as the JUI's `root` is. |
| `view_targets` | none | The group for which each variant was made, by the variant's name. |
| `swap_hosts` | none | The IDs of the groups made as swap layouts. |
| `window_id` | the window's name | The window's ID in the game (`NuiFindWindow`). |
| `from_resref` | `false` | The opener loads the JUI on the client by name (`NuiCreateFromResRef`). The JUI must be in a hak. |
| `event_function` | `false` | The window's events go to the module's own event script. Build & Compile writes `NAME_e.nss` as an include with `NAME_OnEvent()` ([above](#one-event-script-for-several-windows)). |
| `opener_hash`, `event_hash` | none | Build & Compile writes these, to tell a script changed by hand from its own. Leave them out of a file that you write. |

This is the town crier's window. It has a text box whose watch turns on
Send, and the buttons Send and Cancel:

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

`mg nui schema --jui` prints the layout's form as a JSON Schema. It
gives the properties of the window and of each control type, with each
property's kind of value and whether a bind may give it or `nw_inc_nui`
makes it static. Moonglow makes it from the same tables as the checks,
so the two agree.

The checks also test more than property values, for example a group's
one child, a child that does not fit across its row, and a text field's
`max`. `mg nui validate` reports these.

## Build and export

**Build & Compile** writes `<name>_o.nss`, an include with
`Open_<name>`, and `<name>_e.nss`, the events. It compiles the event
script to NCS with the installed game's API and the Compile All
compiler, either built-in or the external one chosen in Options › Script
Editor. With Generate Debug Information on, it also writes debug files
(`.ndb`).

It checks the opener by compiling a caller that it makes for this and
never stores in the module. It changes the module only when that check
and the event script compile succeed.

One Undo removes all that it wrote. As with any edit, it reaches disk
when you save the module. In a nasher project, File › Save writes the
scripts into the project's sources, where the project's rules put them.
The Status Bar shows a failed build until the next build
([Design](#design)).

Moonglow rebuilds the event script around its handlers and keeps
everything between their markers. Build & Compile never overwrites a
script changed by hand:

- An event script changed outside the markers stays as it is, and the
  build says so. Move that code into a section.
- A script written by hand, with no markers, stays as it is.
- For an opener changed by hand, the build reports a conflict and does
  not replace it.

If a compiled `NAME_o.ncs` is beside an opener that you have not
changed, the build deletes it in the same Undo step, because the opener
is an include compiled into the scripts that use it. Build & Compile
saves the window's own scripts first. Before you build, save your other
open scripts, including changed includes. The build report covers both
scripts, the handlers, and the swap layout variants.

The opener has **no `main` and no automatic player selection**. Include
it in your own script, and attach that script to the event you want.
Choose the player for that event, and call `Open_<name>(oPlayer)`. For
example, in an OnClientEnter script:

```c
#include "example_o"
void main()
{
    Open_example(GetEnteringObject());
}
```

Build & Compile also recompiles your scripts that include the opener,
even through an include of yours, so they hold the current layout. It
does not rewrite them. If one does not compile, the log says so, as
Compile All does, and that script keeps its old compiled script.
Moonglow still builds the window's own scripts.

The window's events go straight to its event script. Building does not
change the module's OnNuiEvent script.

A new window has a **Clicked** handler for its Close button, whose code
closes the window. The `mg_close` ID has no built-in behavior. Without
that handler, the button does nothing, the checks say so, and
**Add Close Handler** adds it.

The opener sends the layout with `NuiCreate`. With **Load JUI from the
client by resource name** (under the table of the Bindings panel), it
uses `NuiCreateFromResRef`. Every client then needs the JUI, for example
in a hak. The window's images and fonts must also be on the client. Such
a window sends the same events to the same handlers, also for its swap
layout variants (measured in NWN EE 8193.37).

**Export…** compiles first, then opens the export dialog with these
items chosen together:

- The JUI.
- The settings.
- Both scripts, source and compiled.
- The module's image and TXI resources that the window names, including
  those of its swap layout variants.

Moonglow does not export pictures from a hak or the game. The log names
those that a client could miss, namely pictures from a hak, from this
machine's override or development folder, or found nowhere. Players get
them from the hak, or you add them to the module. The log does not name
the game's own pictures, because every client has them.

**Import…**, in the header's More, brings windows made elsewhere into
the module, as `mg nui import` does. Choose `.jui` files, ERF archives
(`.erf`, `.hak`, `.mod`, `.nwm`), or zip files of windows. Each `.jui`
file brings its `NAME.txt` and `NAME_e.nss` from beside it. A window
comes with its settings, when they are the Creator's, and its event
script source, but not its opener or compiled scripts. Build & Compile
writes those for this module.

If the module already has a window, Moonglow asks first
(**Files Already in the Module**). **Replace** (with their count) brings
every window. **Skip Those** brings only the windows that the module
does not have. The windows come in as one Undo step. The first one opens
in the Creator, and the log says what their checks found.

Your edits, including unfinished JSON drafts, are part of the module's
Save, Undo, and recovery. A draft that does not read cannot be built.
The checks (in **Checks**, above) hold the window to the stock
`nw_inc_nui` API and to what the build needs.

A window that passes them and compiles is **not** proven to look and
behave that way in the game. Build the module, and use [Test
Module](09-build-and-test.md) to try its edits, clicks, watches, and
closing there.

## Without the window

You can make a window without opening the Creator, by hand or with an
agent that works from a brief. [The command line](11-command-line.md)
has every option:
every option:

1. `mg nui new MODULE NAME` adds a starting window.
   `mg nui import MODULE FILE.jui` brings a window written elsewhere
   (with its `.txt`) into a module or archive. `mg nui schema` prints
   the form of the settings.
2. `mg nui validate MODULE NAME` runs the Creator's checks.
3. `mg nui render MODULE NAME -o NAME.png` draws the window as the
   canvas does, off screen, at a UI scale and window size that you
   choose. `mg nui layout MODULE NAME --json` gives each control's
   rectangle and what does not fit. That means a control that is
   clipped, out of view, with no room, or with cut text, or a title
   longer than its bar. It also reports what the game refuses to build
   at all, as the checks do, such as a child that does not fit across
   its row or column. Both commands use the same layout, including list
   rows out of view, and also take a `.jui` file alone. These options
   draw the window differently from how it opens:
   - `--state hover:send` (or `pressed`, `disabled`, `normal`). Without
   `:ID`, the state applies to every control. `hover:read@2` applies to
   a list's control in its third row alone.
   - `--binds FILE.json` gives binds as a script sets them, so a list
   has the rows that a character would see. If a property does not take
   a bind's value, the command says so, as the checks do.
   - `--variant NAME` shows a swap layout variant in its group. Repeat
   it for another group's variant.

   For the crier's list of cries in this repository's tests:
   `mg nui render cries.jui --binds cries.binds.json --state hover:read --state pressed:read@2`.
4. `mg nui generate MODULE NAME` writes and compiles the window's
   scripts.

Some nasher projects take in only scripts and JSON as sources. There,
Moonglow would write a window's files where nasher does not pack them
and Moonglow does not read them back. `new`, `validate`, New NUI Window,
and Verify (the `nui-sources` check) say so and give the `include` line
that takes the files in. **Build › Add Left-Out Files to nasher.cfg**
adds that line once the files are saved. If only another target of
`nasher.cfg` (a hak, for example) packs the files, `validate` and Verify
name that target and give no line.

## What the game refuses, and what it does on its own

These were measured in NWN EE 8193.37 with windows built here. The checks
and the preview follow them.

- **A child that does not fit across its row or column.** The game lays
  a window out with a constraint solver. In a row with a fixed height,
  each child's fixed height plus its margins must fit. The margin is 2
  on each side unless you set one. A row 30 high with a button 30 high
  is refused with *Error constructing window from json: The constraint
  can not be satisfied*. A row 34 high is fine, and so is a button with
  margin 0. The same applies to a column's fixed width, so a column 316
  wide refuses a label 316 wide (320 with margins). A row or column that
  is the child of a group (or of a variant shown in a group) is not held
  to its own size, because the group lays it out. A column of 100
  holding a label of 150 opens there (checked in 8193.37-17). This is an
  error, so the window cannot be built. Along a row or column, children
  may run past its size. The Creator keeps you from getting there:
  - A control that you add or move into such a row or column shrinks to
  fit.
  - A resize handle stops at the remaining room.
  - A size that you give a row or column (**Set Size**,
  **Add Property**) leaves room for its controls and margins.
- **Margins.** Every control has a margin of 2. A margin that you set
  replaces it. So a margin of 10 moves a control 8 further out, and 0
  moves it 2 back.
- **Room left in a column.** The window's column fills the window. The
  room that its controls leave goes to those with no height of their own
  that take room. These are labels, text, images, lists, charts, color
  pickers, spacers, groups, and rows or columns that hold only such
  controls (also an empty row). A button with no height is 50 high, or
  as high as its row has room for.
- **Text** breaks lines only at spaces. A word wider than the line is
  cut. Its scroll bars move what it holds plus 36 points. A horizontal
  bar always has 36 to move. A short text has nothing to scroll
  vertically.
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
- **A group as the window's root** draws no draw layers of its own.
  Those of a row or column at the root do draw, so put them on the
  group's child. The group's border is 4 points out from where its
  controls begin, in the window's inset. The preview draws both this way
  (checked in 8193.37-17).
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
  the top of the chart. A column can reach past the chart, up to where
  the window or a group cuts it. Columns are a point apart. The column
  under the pointer turns white and shows its value (2.00). With no
  width, a chart stretches like a label. The preview draws a line with
  more samples than twice its pixels by the lowest and highest sample of
  each pixel. It draws a polyline with more than 8,192 points by that
  many, evenly taken. The picture is the same, with fewer shapes.
- **Progress bars** stretch like a label when they have no width. A value
  over 1 draws past the frame of the bar.
- **Options and tabs** place their entries 150 apart, whatever the
  control's width. In a 200-wide Options, the second entry starts 154 in.
- **Image buttons** whose picture is missing show the game's `gui_error`
  across the button. A button with a literal value of its own (Toggle
  button) does not change when it is clicked in the game. Only a bound
  one does.
- **A combo's list** is as wide as its widest choice plus 67, whatever
  the combo's width. It is 23 points high for each choice plus 5, and at
  most 297 high, after which it scrolls. It always has a scroll bar.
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
- **UI scale** is capped at the screen's height divided by 720, but
  never below 100%, unless `ui.unconstrain-scale` is set. At 150% on a
  window 800 high, the game draws at 1.11, and on a window 993 high at
  1.38. **View › Preview on screen** applies the same cap. The game
  rounds each scaled size down to whole pixels, so a row 34 high is 37
  at 1.11, not 37.7. The preview does the same. This applies to the size
  of each control, its margins, and the gaps between controls. For
  example, ten buttons 30 high with margins of 5 are 43 pixels apart at
  1.11. It also applies to list rows and cell widths.
- **A control with no width.** The controls of a new window have no
  widths, as the `nw_inc_nui` functions make them
  (`mg nui schema --layout` shows this).
  - A button, image button, toggle button, check box, combo box, or
  slider is 150 points wide, also a button in a row. This is
  `NUI_STYLE_PRIMARY_WIDTH` in the game's `nw_inc_nui.nss`, and the
  width that the client gives it.
  - Options and tabs take 150 for each entry, and a color picker takes
  300.
  - A label, text, text field, image, spacer, progress bar, list, chart,
  row, column, or group takes the width of its column.
  - A column is as wide as its widest control. A label, text, text
  field, image, or spacer counts nothing toward that width. A list,
  chart, or progress bar counts 150.
  - The window's own column is the same, so it is not as wide as the
  window. A new window's column is 154 points wide, whatever the
  window's size, and a list or label in it is 150. They do not stretch
  if you widen the window.
  - A control as wide as the window less 20 points fills the window's
  column. The 20 points are the 8-point inset and the column's 2 points
  of padding on each side. Controls with no width of their own then fill
  the column with it.
  - The last button of a row without a width stretches to a control with
  its own width that comes after the row in its column, until the row is
  as wide as that control less 2. For example, one button under a
  200-wide image is 196, and two under a 400-wide image are 150 and 242.
  It never stretches to a control before the row, or where the row's
  buttons are already wider.
