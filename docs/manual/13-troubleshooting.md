---
type: Manual Page
title: Troubleshooting
description: Troubleshooting - the game is not found, no GPU in the area viewer, Moonglow closing as it starts (a graphics driver; OpenGL started only where nothing else draws), an area that draws nothing or loses its tiles on AMD under Windows (the graphics backend, its startup check, the lit check and the area view's watch; what to send), Direct3D 12's shader compiler (the DXC shipped beside Moonglow, and FXC where it is missing), Test Module does nothing, no sound, after a crash, text that shows boxes, mg lock waiting or refusing, and where Moonglow keeps its files.
tags: [manual, troubleshooting]
generated: { by: claude-code/claude-opus-5-5, at: 2026-12-12T07:57:37Z }
---

# Troubleshooting

## Moonglow does not find the game

If Moonglow does not find the game, you see these messages:

- The log says "No Neverwinter Nights installation found". If the log is closed, this message is its last line in the Status Bar, beside the Log switch. A new installation starts with the log closed.
- If the window is wide enough, the Status Bar says "No game install" at
  its right end.
- The Status of the Welcome page says  "No game data" beside
  **Options…**.

Choose **Tools › Options › Folders** and set the game's folder. This is
the folder that contains `data/` and `bin/`. For Steam, it is
`steamapps/common/Neverwinter Nights` in the library that you installed
the game to. Moonglow needs Enhanced Edition. Moonglow does not support
the original 1.69 release.

If a folder is not the game's folder, the page tells you why under the
folder, and it tells you which folder to choose. The reasons are:

- The folder is the original game's folder (1.69). The Diamond Edition is
  like this: it has a `chitin.key` and no `data/nwn_base.key`.
- The folder is inside the game's folder (`bin/win32`, `data`).
- The folder is above the game's folder (Steam's `common`).

`mg` tells you the same about `--root`.

The sandbox of the **Flatpak** sees the game only in the folder where Steam installs it by default. To allow a different folder, use this command:

```sh
flatpak override --user --filesystem="/path/to/Neverwinter Nights:ro" io.github.moonglow_toolset.Moonglow
```

## The area viewer says "No GPU"

The area viewer and the model previews need a graphics card with one of
these: Vulkan or Direct3D 12 (Windows), Vulkan (Linux), or Metal (macOS).

- If only OpenGL is there, Moonglow draws with OpenGL. It then draws with
  one sample per pixel, so there is no anti-aliasing. The reason is that
  wgpu's OpenGL backend cannot read a multisampled picture back. The
  OpenGL path was tried only on Mesa's drivers on Linux.
- If only a software adapter is there, the 3D views are drawn at a few
  frames per second. Software adapters are llvmpipe and Microsoft's Basic
  Render Driver. You get one in a virtual machine, on a remote desktop, or
  on Windows without the driver of the GPU maker.

Automatic takes OpenGL or a software adapter only if nothing else is
there. Then a notice under the Top Bar and the log tell you what Moonglow
draws through, and what to install. Everything else in Moonglow works
without a graphics card.

Update the graphics driver. On Linux, install the Vulkan driver of your
distribution: Mesa's `vulkan-radeon` or `vulkan-intel`, or NVIDIA's
driver. **Tools › Options › General › Graphics backend** chooses the
backend. The choice applies from the next start. The `graphics:` line of
the debug log tells you which adapter Moonglow took, and why.

## Moonglow closes as it starts, before its window opens

A graphics driver can stop Moonglow before the window opens. Then no
message shows. On Windows, the Event Viewer (Windows Logs › Application)
names the driver's file, for example `atio6axx.dll` (AMD's OpenGL
driver) or `nvoglv64.dll` (NVIDIA's).

Moonglow starts only the backends that it can draw with: the backend
chosen in **Tools › Options › General › Graphics backend**, or on
Automatic the platform's backends. It starts OpenGL only if no GPU draws
through those. Moonglow 5.23.0 and earlier started OpenGL at every
start, and AMD's OpenGL driver stopped it on some laptops that have an
AMD GPU and an NVIDIA GPU.

If Moonglow still closes as it starts:

- Update the drivers of both GPUs.
- On a laptop with two GPUs, open Windows' **Settings › System › Display
  › Graphics**, choose `moonglow.exe`, and set **High performance**.
- Set the `WGPU_BACKEND` environment variable to `dx12` or `vulkan`
  before you start Moonglow. Moonglow then starts that backend alone.

## The window stops drawing: the graphics device was lost

The window's graphics device can be lost in these cases:

- the graphics driver is reset or updated while Moonglow runs;
- the GPU is removed (a laptop's dock, or a remote desktop session that
  ends).

Then Moonglow cannot draw anything more in that run. The window keeps its
last picture. Moonglow at once writes a recovery copy of the unsaved work,
unless Options › General is set to keep no recovery copies. Moonglow tells
you so in a dialog of the system. Close Moonglow and start it again.
Moonglow then offers the copy back.

## An area draws nothing, or loses its tiles, on an AMD GPU under Windows

On the AMD GPUs of two builders under Windows, Moonglow went wrong in
opposite ways (October 2026):

- A Radeon PRO, through AMD's **Vulkan** driver (25.10.37.03), drew the
  tiles of an area when the area opened. Then it lost them one by one.
  Through Direct3D 12, the tiles stayed.
- A Radeon RX 580 (Windows 10), through **Direct3D 12**, drew nothing of
  an area but the marker of the start location and the arrows of the
  doors. Through Vulkan, it drew everything. (The marker and the arrows
  are drawn over the picture, not in it. Thus they show whatever the GPU
  draws.)

Thus no fixed rule serves every AMD GPU. For AMD on Windows, Automatic
(**Options › General › Graphics backend**) takes Direct3D 12 first.
Moonglow then looks at what it draws:

- **As it starts**, before the window opens, Moonglow draws a small scene
  offscreen and checks it.
  - If nothing is drawn, Moonglow takes the other backend of the same GPU.
    It does this once. If the other backend also fails, Moonglow keeps the
    first one, and it tells you so in a notice under the Top Bar.
  - Moonglow remembers the backend that failed for this GPU and driver.
    Automatic passes over that backend until a driver update, or an update
    of Moonglow. A new version of Moonglow tries the backend again,
    because what failed may now be repaired.
  - Moonglow remembers the backend only in two cases: the check drew the
    scene and found it wrong, or the GPU gave an error.
  - In other cases, the check takes the other backend for that run only,
    and Moonglow makes the check again at the next start. These cases are:
    the check could open no device (the memory of the GPU taken by another
    program), the check did not finish, or the check lost its
    device.
  - If Moonglow itself ends during the check (the driver ends the
    program), the next start finds this out. It then remembers the backend
    and passes over it.
  - The log tells you what happened. The `graphics:` line of the debug log
    tells you what the check found on each backend.
- **Once the game's data is read**, Moonglow draws a lit, textured test
  mesh (red), as it draws a tile. It draws the mesh with Moonglow's own
  shader and with the game's shader. It then tells you, for each shader,
  whether the shader drew nothing of the mesh or drew it in the wrong
  colors.
  - If Moonglow's own shader draws it wrong, the notice offers
    **Restart with …** (see below).
  - If only the game's shaders draw it wrong, Moonglow draws with its own
    shaders for the rest of the session, and the notice tells you so. The
    area is still drawn, but not by the game's shaders. **Shaders** in the
    Lighting popover of the area header turns the game's shaders on again.
  - On some GPUs, Moonglow finds this every time. Two Radeon
    RX 480 and 580 cards are such GPUs: through AMD's Vulkan driver, they draw the red of the
    game's shaders as a washed-out pink. On such a GPU, **Don't Show
    Again** in that notice hides the notice for that GPU, driver, and
    backend. Moonglow then draws with its own shaders there each time, and
    only the log tells you so. A driver update shows the notice again.
    **Show Again** in Options › General also shows it again.
  - The check draws the game's own shader files, as the game installs
    them. It does this even if `override`, `development`, a Workshop item,
    or a hak has its own copy of a shader (for example, a builder's
    `inc_lighting`). The reason is that Moonglow knows what the game's own
    shaders draw. The `graphics: the lit check` line of the debug log
    names such copies, and the colors that each shader drew. The area view
    draws with the copies that the game reads.
- **While an area is open**, Moonglow looks about once per second at how
  much of the area's ground the GPU drew. It compares this with what the
  camera should see. This includes the game's shaders, once they are
  compiled. It also includes tiles whose models failed.
  - If the GPU drew less than a fifth of it for five seconds, a notice
    under the Top Bar names the GPU and the backend. The notice offers
    **Restart with …** the other backend.
  - **Restart with …** closes Moonglow as File › Exit does. It first asks
    you about unsaved work. Then it starts Moonglow again with the same
    module.
  - On Automatic, Moonglow remembers the failing backend, as above. If you
    chose a backend in Options, Moonglow changes it there.
  - Sometimes the models of tiles could not be built, or textures never
    came. Then the content of the area, not the backend, may be what is
    wrong. In that case, the restart uses the other backend for that run
    only, and Moonglow remembers nothing.
  - The watch says nothing in these cases: on an empty area, while the
    game's shaders are being compiled or textures read, with Fade
    Geometry, with the camera turned to the sky, or while you zoom.
    But if an area waits twenty seconds for textures or shaders and none
    come, the watch judges what is drawn all the same.

If the graphics driver cannot compile a shader of the game, Moonglow draws
with its own shader instead. The log tells you which shader. (For
Direct3D 12, see the next section.)

The machines of the two builders were not reproduced where Moonglow is
developed. Both failures were imitated there. The checks are waiting for
the two builders to confirm them.

If an area still draws nothing, these files from `%APPDATA%\Moonglow`
help a report most. (Paste that path into the address bar of File
Explorer.)

- The **debug log** of the session
  (`logs\debug-log-<date>-<time>.txt`). Its lines that start with
  `graphics` tell you what the checks found.
- Any `crash-<time>.txt`, `graphics-check-<time>.txt`, or
  `model-failure-<time>.txt` that was written then, even if Moonglow went
  on. A `graphics-check-<time>.txt` is from a check that failed
  completely, which Moonglow continues after.

Also say whether the area is drawn with **Shaders** off in the Lighting
popover of the area header.

If you set a backend in Options yourself, Moonglow keeps it, even if the
check fails. The notice then offers the other backend. If nothing helps,
update the graphics driver. Or turn off the game's shaders with
**Shaders** in the Lighting popover of the area header.

To try a backend without a change to the setting, start Moonglow with the
`WGPU_BACKEND` environment variable set (`dx12`, `vulkan`, or `gl`). The
variable decides over the setting. If the variable is set but empty, or
names no backend (`d3d`), Moonglow passes over it as if it were not set.
The log then tells you so. In a Command Prompt, in the folder that
Moonglow is installed in, type:

```bat
set WGPU_BACKEND=dx12
moonglow.exe
```

## Direct3D 12's shader compiler

Under Direct3D 12, Moonglow compiles shaders with Microsoft's DirectX
Shader Compiler (DXC). This is the `dxcompiler.dll` that is installed
beside `moonglow.exe` and `mg.exe`. The installer and the zip both contain
it. The `graphics:` line of the debug log ends with the compiler that
Moonglow took: "Direct3D 12 compiles shaders with DXC (…\dxcompiler.dll)".

If that file is missing (deleted, or not copied with the programs),
Moonglow takes FXC, the older compiler of Windows. The line then says
"with FXC (no dxcompiler.dll beside moonglow.exe)". FXC cannot compile the
game's normal-mapped lit shaders. These are `fslit_nm`, `fslit_sm_nm`,
and copies of them in the haks of a module, for example the copy of a
skin tile. The reason is that these shaders read their height map in a
loop of as many steps as the view asks for. Moonglow then draws those
meshes with its own shader, and the log tells you which meshes. The rest
draws as before. To put the file back, install Moonglow again, or unpack
the zip again.

With DXC, Direct3D 12 needs a driver with shader model 6. Current drivers
have it. With an older driver, Moonglow does not offer Direct3D 12 at all,
and it draws with Vulkan. To use Direct3D 12 with FXC on such a driver,
start Moonglow with the `WGPU_DX12_COMPILER` environment variable set to
`fxc`. The variable decides over the file. The value `dxc` takes a
`dxcompiler.dll` wherever Windows finds one.

```bat
set WGPU_DX12_COMPILER=fxc
moonglow.exe
```

## Test Module does nothing

The log tells you why. You must save the module in the `modules` folder
of the user folder (File › Save As). The game must be installed where
Options › Folders says. The game starts with your first local character.
If you have none, make one in the game first.

## Sounds do not play

Sounds need a sound device. On Linux, Moonglow plays through ALSA.
PulseAudio and PipeWire provide ALSA. The sounds of the area also need
**Play Placed Sounds**, **Play Ambient Sound**, or **Play Ambient Music** on in the Audio popover of the area
header.

If a sound does not play, the log tells you why: that Moonglow did not
find the sound, or what kind of file it is. The log also tells you when a
sound that plays in Moonglow would be silent in the game.
**Build › Verify Module** lists such music, ambient sounds, and placed
sounds of every area in the Problems panel (`sound-silent`).
[Area sounds](04-areas.md#area-sounds) lists the files that the game plays
as music and as ambient sounds.

## A model is left out

Sometimes Moonglow reads a model but cannot build or pose it. This can
happen with custom content that has something in it that no model had
before. Moonglow then leaves the model out of what it draws:

- The object shows without the model, as an object with a missing model
  does.
- The log says "A model could not be shown and is left out", with the
  model's name.
- The module is not damaged, and it stays open.
- Moonglow writes a report (`model-failure-<time>.txt`) in its data
  folder, beside the crash reports. When you report the problem, please
  send this report, and the model if you can.

Moonglow leaves out what the graphics card refuses in the same way:

- A texture larger than the card holds is drawn as a missing texture.
  Moonglow reads textures up to 16384 pixels per side. Many cards take
  8192.
- If an error occurs when Moonglow draws a view, Moonglow leaves out what
  the card refused, and goes on.

The log says "The GPU refused part of what is drawn and it is left out",
with the texture or the error, once for each. The `graphics:` line of the
debug log gives the largest texture that the card takes
(`limits: texture … px`).

## After a crash

Moonglow writes a crash report (`crash-<time>.txt`) in its data folder.
If the module had unsaved changes, Moonglow writes a recovery copy of them
as it stops. It does not do this if Options › General is set to keep no
recovery copies. At the next start, Moonglow offers the copy back in
**Recover Unsaved Work**. The module's own file is as you last saved it.
When you report the problem, please include the crash report.

Sometimes a thing fails in the background: long work, an autosave, a run
of a plugin, or an area that Moonglow reads. The window then keeps
going. The log tells you about the failure. Moonglow keeps the unsaved
work in a recovery copy at once, in case the failure has effects later.
If you save, or close the module without saving, Moonglow removes the copy
as usual.

The report names the [plugins](15-plugins.md) that were enabled. To find
out whether one of them is the cause, start Moonglow with `--no-plugins`
and try again. Then Moonglow loads no plugin.

## The window shows only the module tree

A very long name in the module tree (an area listed by name)
does not widen the tree over the window. The Left Dock takes at most two
fifths of the window. A long name goes on past the edge of the dock, and
the tree scrolls sideways to show it. To make the dock wider or narrower,
drag its edge. You can also fold the dock.

## Text shows boxes in place of characters

Moonglow's own fonts cover Western scripts and the symbols that Moonglow
draws. Some characters are not in these fonts (a builder's Japanese, Chinese,
or Korean text, a rare symbol). Moonglow draws such a
character with a font of your system that has it. Moonglow finds that font
through the font service of the system: fontconfig on Linux, DirectWrite
on Windows, and Core Text on macOS. A box means that no installed font has
that character. Install a font that has it, for example the Noto CJK fonts
on Linux.

## Something fails without a word

Sometimes a thing does not happen and nothing tells you why (an area that
does not open, an empty pane). In that case, or after a
crash, send the newest `debug-log-<date>-<time>.txt` with your report. It
is in the `logs` folder of Moonglow's data folder.

Moonglow writes this debug log unless you switch off **Tools › Options ›
General › Write a debug log**. (If the `MOONGLOW_DEBUG_LOG` environment
variable is set, Moonglow writes the debug log with the option off.)

- Each line has the time of day (UTC) and the seconds since Moonglow
  started.
- The log records each thing that you asked for, the tabs that you
  opened, and where the panes are.
- It records what the view of an area and the palettes find as they load.
- It records the graphics adapter and the warnings of the graphics
  libraries.
- It holds the names of the files and folders of your module, not their
  contents.

Moonglow starts a new debug log each time it starts. The name of the log
gives the time. Moonglow keeps the last five. Thus, after a crash, the log
of the session that crashed is still there when you start again. Its last
line tells you where it stopped. When a log passes 4 MB, Moonglow puts it
aside (with the same name, ending in `.1.txt`) and starts it again. Then
send both files. Thus the five logs take 40 MB at most.

## `mg lock` waits, or exits with status 2

`mg lock` waits while another run holds the lock that it asks for.
Moonglow's own test runs and scripts do the same. They tell you so on
standard error:

- `waiting for the machine to be quiet (2 runs hold it: PIDs 1234, 5678)`:
  A timing run waits for the heavy runs that the line names to end.
- `waiting for a quiet run to end: held by PID ...`: A timing run has the
  machine. The line names that run and its folder.
- `waiting for the off-screen display: held by PID ...`: A different run
  drives the game client or Aurora on that display.
- `waiting for library (PATH): held by PIDs ...`: A lock file is held.

The wait lasts `MOONGLOW_LOCK_WAIT` seconds, 30 minutes by default. After
the wait, the command says `... still held after 30 min: nothing was run`
and exits with status 2. It has run nothing. Let the named run end, or end
it if it hangs. Then run again.

A refusal that names an ancestor (`an ancestor shares ...`,
`... comes before ...`) means that the locks were asked for in the wrong
order. Take the lock that the message names outside the other lock, as the
message says.

## Where Moonglow keeps its files

| What | Linux | Windows | macOS |
| --- | --- | --- | --- |
| Settings | `~/.local/share/moonglowtoolset` | `%APPDATA%\Moonglow Toolset\data` | `~/Library/Application Support/Moonglow-Toolset` |
| Recovery copies, crash reports, debug logs (`logs`), prefabs (`prefabs`), variable sets (`variable-sets`), conversation parameter sets (`parameter-sets`), conversation backups (`conversation-backups`), plugins (`plugins`), the open tabs of each module (`open-tabs`) | `~/.local/share/moonglow` | `%APPDATA%\Moonglow` | `~/Library/Application Support/Moonglow` |
| What Moonglow makes and can make again (`MOONGLOW_CACHE_DIR`): the game's shaders, compiled, and a folder for each run (`scratch`). The run's folder holds a script opened in the external editor, a page to print, and the copy of a Round-Trip Check. | `~/.cache/moonglow` | `%LOCALAPPDATA%\Moonglow\cache` | `~/Library/Caches/Moonglow` |

On Linux, if `$XDG_DATA_HOME` is set, it takes the place of
`~/.local/share`. In the Flatpak, it is
`~/.var/app/io.github.moonglow_toolset.Moonglow/data`.

On every system, two environment variables name folders when they are
set:

- `MOONGLOW_DATA_DIR` names the folder of the second row itself.
- `MOONGLOW_CACHE_DIR` names the folder of what Moonglow makes and can
  make again: the game's shaders, compiled, and the scripts of `mg lsp`.

Use them for a run that must stay apart from yours, as the tests do.

Moonglow never writes into the game's folder. In your user folder, it
writes only what you save there: modules, and exported archives where you
choose.
