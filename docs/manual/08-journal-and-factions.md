---
type: Manual Page
title: Journal and factions
description: The Journal Editor and the Faction Editor.
tags: [manual, journal, factions]
generated: { by: codex/gpt-6.3-astra, at: 2027-01-01T22:09:25Z }
sources:
  - id: order
    resource: crates/mg-ui/src/journal_view.rs, crates/mg-ui/tests/app/journal_factions.rs
    title: Moving journal quests and entries
verified:
  - { by: codex/gpt-6.3-astra, at: 2027-01-01T22:09:25Z }
---

# Journal and factions

## The Journal Editor

Choose **Tools › Journal Editor** (Ctrl+Alt+J), or double-click `module.jrl`
under **Journal and Factions** in the module tree. The journal opens in its own
tab and shows the quests (categories) that players see, with each quest's
entries.

The header holds these controls:

- **Add**, with its word.
- **Copy**, **Cut**, **Paste**, **Delete**, **Move Up**, **Move Down**,
  **Expand All**, and **Collapse All**. Point to an icon to see its name.
- **OK** and **Cancel**, at the end. **OK** keeps your changes and closes the
  editor. **Cancel** reverts everything done since you opened it, including
  changes in the Right Dock panels, and closes it.

**Add** works as follows:

- With a quest chosen, it adds an entry to that quest.
- With an entry chosen, it adds an entry to that entry's quest.
- A new entry goes at the end.
- With nothing or Root chosen, it adds a quest.
- It chooses the new quest or entry.

To change the order, select an entry and click **Move Up** or **Move Down**.
The entry stays in its quest and keeps its ID. To move a quest with all
its entries, select the quest and use the same arrows. The quest keeps its
tag. Each click moves the selection one position.

**Delete** chooses the node that took the deleted node's place, or the new last
node if the deleted one was last. After you delete an entry, this is an entry of
the same quest, or the quest itself if no entries are left. After you delete a
quest, it is a quest.

**Paste** puts a copied quest at the end, or a copied entry into the chosen
quest.

The tree lists quests under **Root**, each with its tag in brackets and its entry
count. Quests start closed, as in Aurora. Click a quest's arrow or double-click it
to open it. **Expand All** and **Collapse All** open or close all. Each entry
shows its ID (`[0030]`) and the start of its text, and an entry that ends its
quest has an **End** badge. A quest name or entry text that is a talk-table
string shows that string, as in the original campaign.

Choose a node to edit it in the Right Dock:

- **Entry**, for a chosen entry, with a title giving its ID and quest tag (for
  example "[0030] of M1Q5_Bertrand"). It shows:
  - the ID, which scripts set
  - **Finish category**, which ends the quest
  - the Text, in the language you edit, under a heading naming that language
    (and the string number, for talk-table text). The **…** button gives the
    other languages.
- **Category**, for a chosen quest or the chosen entry's quest, with the quest's
  tag as title. It shows:
  - the Name
  - the Tag, by which scripts and conversations refer to the quest
  - the Priority
  - the XP, the experience the quest gives
  - the Comments

A panel with nothing to show says what to choose. In a window narrower than 1400
points, the two panels are tabs of one bar. In a journal window of its own, they
are in the right pane.

A number (ID, XP) is set as you type. A text is set when you leave its field.
Enter also sets the Name and Tag. In Text and Comments, Enter starts a new line,
so leave the field or choose another node to set them.

What you type stays with its quest or entry. If the journal changes while you type
(a move, cut, deletion, Undo, or module save), Moonglow sets the
text on the quest or entry you typed into. A question about reusing a talk
table line follows the entry too. If something else writes the whole
journal (a plugin, a module-wide Find and Replace, or a rename of something the
journal refers to), Moonglow finds the quest again by tag and the entry by ID. If
that does not identify one (two entries with one ID, as a pasted copy has),
Moonglow drops what you typed rather than set it on the wrong one.

While text waits to be set, **Redo** is unavailable in the Top Bar, the Edit menu,
and by key. Leave the field first.

Each change is one step of **Edit › Undo**. The Status Bar counts the quests and
entries, and says what a click and double-click do over the tree.

Conversations set journal entries from the **Journal** row of a line's **Other
Actions**, on the Data tab of the Node section (see [a line's Data](06-conversations.md#a-lines-data)). Scripts set them with
`AddJournalQuestEntry`.

## The Faction Editor

Choose **Tools › Faction Editor** (Ctrl+Alt+F), or double-click `repute.fac`
under **Journal and Factions** in the module tree. The factions open in their own
tab. They are the five standard factions (PC, Hostile, Commoner, Merchant, and
Defender) and the module's own.

The header holds these controls:

- the switch **Basic | Advanced**
- **Add Faction…**
- **Remove Faction** and **Change Name…**, off for a standard faction
- **OK** and **Cancel**, at the end. **Cancel** reverts everything done since you
  opened the editor, including a removal's renumbering of module objects.

**Advanced** shows a matrix of how each faction (row) regards every other
(column), from 0 (hostile) to 100 (friendly), with 11 to 89 neutral. A hostile
cell has a red frame and a friendly cell a blue one. Row and column headings stay
in place when the matrix scrolls.

Click a cell to choose it. Then:

- the arrow keys move the choice
- a typed number, then Enter, sets the value
- Escape stops typing and sets nothing
- Tab sets what you typed, as Enter does

The matrix keeps the keys, and Tab does not leave it. Press **F6** to go to the
next pane. Drag a cell sideways to change it, or double-click it to type a value.

**Basic** charts how the chosen faction regards each other faction, with a slider
each. **Full detail**, at the foot of the chart, also shows how each other faction
regards the chosen one. In Basic, choose the faction in the Outliner. If the Left
Dock is folded to its strip, the strip's Outliner button opens it. A click on a
name in the chart chooses the other faction, and the Reaction panel tells you
about it.

The Right Dock follows the choice:

- **Faction** shows the faction's Name and Parent, read-only here
  (Change Name… renames a module faction), and **Global effect**. Global effect
  makes a faction act as one, so when a player angers one member, the others
  turn too. It is off for a
  standard faction, because the game has the setting for it.
- **Reaction** shows the chosen cell in words ("Guards is hostile toward
  Commoner."), a slider, the value, and the scale (Hostile 0 to 10, Neutral 11 to
  89, Friendly 90 to 100).
- **Reactions** is in Advanced only (in Basic, the chart shows it). It shows how
  the chosen faction regards each other faction, and a click on a row chooses its
  cell. With **Full detail**, it also shows how each other faction regards the
  chosen one.

In a window narrower than 1400 points, the panels are tabs of one bar. A Faction
Editor in its own window has the factions in an Outliner at the left and the
panels in the right pane.

In the Outliner:

- A click chooses a faction.
- The arrow keys move the choice.
- A letter goes to a faction by name.

You can also choose PC there in Advanced. PC has no matrix row, because its own
feelings are not stored, so the matrix rings no row, as the Reaction panel says.
With Full detail, Reactions shows how the other factions regard PCs.

Each change (a typed value, or a drag or slider you let go) is one step of
**Edit › Undo**. The Status Bar says what the pointer can do:

- over a cell, Click, Drag, and Double Click
- over a name in Basic's chart, Click
- over that name's slider, Drag

At its right end, it counts the factions and those the module added ("49
factions", "44 added by the module").

**Add Faction…** opens the Add Faction window, where you set a Name, **Global
effect**, and the Parent. The new faction starts with its Parent's attitudes.

**Change Name…** (the Change Faction Name window) and **Remove Faction** change
only the module's factions, never the five standard ones. Moonglow does not remove
a faction that still has objects, and the log says which. If a faction is removed
while its Change Faction Name window is open, the window closes.

Moonglow does not edit a `repute.fac` that it cannot read or that has fewer than
the five standard factions. The editor says so in place of the matrix, and the
file stays as it is.

Creatures, doors, placeables, triggers, and encounters belong to a faction. For a
creature, set it in the Palette section of its Basic page, with **Edit Factions**
beside it, which opens this editor. For the others, set it on their Advanced page.

These pages do not offer the PC faction, which belongs to players alone:

- The game puts a loaded PC-faction creature in Hostile, where it fights the
  players.
- A placeable, door, or trigger keeps the PC faction. Others regard it as they
  regard players. It regards a player as hostile, and a player regards it as
  neutral.
- A PC-faction encounter spawns nothing when a player enters it.

An object whose file has the PC faction keeps it until you pick another, and the
page shows "PC (not for objects)". Verify Module warns about it, except on a
trigger, because Aurora writes faction 0 for a trigger whose blueprint has no
faction, so ordinary triggers have it.
