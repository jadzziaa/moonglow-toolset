---
type: Manual Page
title: Troubleshooting
description: Restore game data, graphics, and sound. Recover work and find the logs for a problem report.
tags: [manual, troubleshooting]
generated: { by: codex/gpt-6.3-astra, at: 2026-12-22T08:16:14Z }
sources:
  - { id: installation, resource: crates/mg-resman/src/install.rs }
  - { id: checks, resource: crates/mg-ui/src/renderer_check.rs }
  - { id: drawing, resource: crates/mg-render/src/watch.rs }
  - { id: dx12, resource: crates/mg-render/src/dx12.rs }
  - { id: debug, resource: crates/mg-ui/src/trace.rs }
  - { id: locks, resource: crates/mg-lock/src/lib.rs }
---

# Troubleshooting

## Moonglow does not find the game

Choose **Tools › Options › Folders**. Select the Enhanced Edition folder
that contains both `data/` and `bin/`. For Steam, look in
`steamapps/common/Neverwinter Nights` in the library where you installed
the game. Use the same folder for `mg` with `--root`.

If the path is wrong, read the message below it.

- If you selected `bin/win32` or `data`, go up to the game folder.
- If you selected Steam's `common`, open **Neverwinter Nights** inside it.
- A folder with `chitin.key` and no `data/nwn_base.key` belongs to the
  original game (1.69), including Diamond Edition. Moonglow requires
  Enhanced Edition.

**Flatpak** can read the default Steam installation. For a different
location, replace the path below with the game folder and grant read access.

```sh
flatpak override --user --filesystem="/path/to/Neverwinter Nights:ro" io.github.moonglow_toolset.Moonglow
```

You can recognize a missing installation in three places.

- The Welcome page shows "No game data" beside **Options…**.
- The log says "No Neverwinter Nights installation found". The log starts
  closed. Its last line appears beside **Log** in the Status Bar.
- A wide window also shows "No game install" on the right of the Status Bar.

## The area viewer says "No GPU"

Update the graphics driver. The area viewer and model previews use
Vulkan or Direct3D 12 on Windows, Vulkan on Linux, and Metal on macOS.
On Linux, install your distribution's Vulkan driver, such as Mesa's
`vulkan-radeon` or `vulkan-intel`, or the NVIDIA driver.

Choose **Tools › Options › General › Graphics backend** and restart
Moonglow. Check the `graphics:` line in the debug log for the adapter
and the reason Moonglow chose it.

**Automatic** tries these alternatives only if the usual backends fail.
Look for a notice below the Top Bar and a message in the log.

- **OpenGL** uses one sample per pixel, without anti-aliasing. The
  graphics library cannot read back a multisampled OpenGL image.
  Testing covered Mesa on Linux.
- **Software rendering** may run at only a few frames per second.
  Examples include llvmpipe and Microsoft's Basic Render Driver.
  This can happen in a virtual machine, over remote desktop, or
  without the GPU manufacturer's driver on Windows.

You can use the other editors without a graphics card.

## Moonglow closes as it starts, before its window opens

A graphics driver can stop Moonglow before it displays an error.
On Windows, open **Event Viewer › Windows Logs › Application**. Look
for a driver file such as AMD's `atio6axx.dll` or NVIDIA's `nvoglv64.dll`.

1. Update the graphics drivers. On a laptop with two GPUs, update both.
2. In **Settings › System › Display › Graphics**, select `moonglow.exe`
   and choose **High performance**.
3. Try [a different graphics backend](#try-another-backend) with
   `WGPU_BACKEND` set to `dx12` or `vulkan`.

Moonglow starts the selected backend. **Automatic** tries the platform's
usual backends before OpenGL. Versions through 5.23.0 started OpenGL
every time, which caused startup failures on some laptops with AMD
and NVIDIA graphics.

## The window stops drawing: the graphics device was lost

Close Moonglow and restart it. Look for the recovery offer at startup.

A driver reset, a driver update, disconnecting a dock, or ending a
remote desktop session can disconnect the GPU. The window then stays
on its last image. Moonglow writes a recovery copy of unsaved work
unless you disabled recovery in **Options › General**. A system dialog
tells you what happened.

## An area draws nothing, or loses its tiles, on an AMD GPU under Windows

If tiles disappear or you see only the start marker and door arrows,
try **Restart with …** in the notice below the Top Bar. Moonglow asks
about unsaved work as it does on **File › Exit**, then opens the same
module with the other backend. The markers and arrows draw over the
scene and can remain visible even when the ground disappears.

If the problem persists, update the driver. Try switching **Shaders**
off under **Lighting** in the area header.

### Try another backend

In **Options › General › Graphics backend**, **Automatic** tries
Direct3D 12 first on Windows with AMD graphics. You can choose Vulkan
or Direct3D 12 yourself. Moonglow honors your choice even if a check
fails and offers the other backend in a notice.

For one run, set `WGPU_BACKEND` to `dx12`, `vulkan`, or `gl`. This
overrides Options. Moonglow logs and ignores an empty or unknown value,
such as `d3d`. For example, open Command Prompt in the installation
folder and run the following commands.

```bat
set WGPU_BACKEND=dx12
moonglow.exe
```

The best choice depends on the card and driver. Two builders reported
opposite results in October 2026. Testing reproduced the symptoms by
simulation. Confirmation on the original machines is still pending.

| Hardware | Symptom | What worked |
| --- | --- | --- |
| Radeon PRO, AMD Vulkan driver 25.10.37.03 | Tiles disappeared one by one after opening an area. | Direct3D 12 |
| Radeon RX 580, Windows 10 | Direct3D 12 drew only the markers. | Vulkan |

### How Moonglow checks graphics

**At startup**, Moonglow draws a small scene offscreen. If the check
fails on Automatic, it tries the other backend on the same GPU once.
If both fail, it keeps the first and shows a notice. The log explains
the result. The `graphics:` line of the debug log covers each backend.

- If the image is wrong or the GPU reports an error, Automatic skips
  that backend for this GPU and driver until you update the driver or
  Moonglow. If a crash interrupts the check, Moonglow detects it on
  the next start and remembers the failure.
- If the check cannot open a device, loses the device, or times out,
  the change lasts for one run. Another program may be using the GPU's
  memory. Moonglow tries again next time.

**After loading game data**, Moonglow draws a red, lit, textured mesh
like a tile. It checks for a missing mesh or wrong colors with both
Moonglow's shaders and the game's shaders.

- If Moonglow's shaders fail, the notice offers **Restart with …**.
- If only the game's shaders fail, Moonglow uses its own for the rest
  of the session. To try the game's shaders again, turn on **Shaders**
  under **Lighting**.
- Some Radeon RX 480 and 580 cards draw washed-out pink through AMD's
  Vulkan driver. **Don't Show Again** keeps the fallback and hides its
  notice for that GPU, driver, and backend. The log still records it.
  A driver update or **Show Again** in **Options › General** restores
  the notice.

The check uses the original game shaders because their expected colors
are known. The debug log line `graphics: the lit check` gives the colors
and lists replacements from `override`, `development`, Workshop, or a
hak, such as a custom `inc_lighting`. The area view uses the replacements
in the game's load order.

**While an area is open**, Moonglow compares the visible ground with
what the camera should see about once per second. This includes tiles
whose models failed and game shaders once compiled. If less than a fifth
of the ground appears for five seconds, the notice names the GPU and
backend and offers a restart.

- On Automatic, a restart records the failure. If you chose a backend
  in Options, the restart changes that setting. A backend set through
  `WGPU_BACKEND` changes only for the new run.
- If models failed to build or textures never arrived, the area content
  could be at fault. Moonglow tries the other backend for one run
  without recording a failure.
- The check pauses for empty areas, Fade Geometry, a camera aimed at
  the sky, zooming, and shader or texture loading. After twenty seconds
  without progress loading textures or shaders, it checks the image
  anyway.

If the driver cannot compile a game shader, Moonglow uses its own
shader for the affected meshes. The log identifies the shader.

### Reporting a graphics problem

Paste `%APPDATA%\Moonglow` into File Explorer. Include these files
from the affected session in your report.

- `logs\debug-log-<date>-<time>.txt`. Lines starting with `graphics`
  show the check results.
- Any `crash-<time>.txt`, `graphics-check-<time>.txt`, or
  `model-failure-<time>.txt` from that session. A graphics check can
  fail completely even if Moonglow stays open.

Mention whether the area appeared with **Shaders** off.

## Direct3D 12's shader compiler

Check the `graphics:` line of the debug log. With the DirectX Shader
Compiler (DXC), it ends with "Direct3D 12 compiles shaders with DXC
(…\dxcompiler.dll)". Both the Windows installer and ZIP include
`dxcompiler.dll` beside `moonglow.exe` and `mg.exe`.

If the log says "with FXC (no dxcompiler.dll beside moonglow.exe)",
**reinstall Moonglow or unpack the ZIP again**. Without that file,
Moonglow uses the older Windows compiler, FXC.

FXC cannot compile the game's normal-mapped lit shaders `fslit_nm`
and `fslit_sm_nm` or their copies in haks. They read the height map
in a loop whose length depends on the view. Moonglow uses its own
shader for those meshes and lists them in the log. Other meshes
draw as usual.

DXC needs a driver with shader model 6. With an older driver, Moonglow
can fall back to Vulkan and omit Direct3D 12. To try Direct3D 12 with
FXC, set `WGPU_DX12_COMPILER` to `fxc`. This overrides the bundled
compiler. The value `dxc` uses a `dxcompiler.dll` that Windows can find.

```bat
set WGPU_DX12_COMPILER=fxc
moonglow.exe
```

## Test Module does nothing

Check the log, then check these three things.

1. Use **File › Save As** to save the module in `modules` under your
   NWN user folder.
2. Check the game installation under **Options › Folders**.
3. Make sure you have a local character. The game starts with the
   first one. If you have none, create one in the game.

## Sounds do not play

Check your sound device. On Linux, Moonglow uses ALSA, which PulseAudio
and PipeWire also provide. In the area header, open **Audio** and turn
on **Play Placed Sounds**, **Play Ambient Sound**, or **Play Ambient Music**.

The log identifies missing sounds, unsupported files, and sounds you
can hear in Moonglow that would be silent in the game. Run **Build ›
Verify Module** and look for `sound-silent` in **Problems**. It checks
music, ambient sounds, and placed sounds in every area.
See [Area sounds](04-areas.md#area-sounds) for supported files.

## A model is left out

If Moonglow cannot build or pose a model, the object stays in the module
and the module stays open. Look for the model's name beside "A model
could not be shown and is left out". Include `model-failure-<time>.txt`
from the data folder and, if possible, the model with your report.

If the GPU refuses part of a view, Moonglow omits that part and continues.
The log says "The GPU refused part of what is drawn and it is left out"
once per texture or error.

An oversized texture appears as missing. Moonglow reads textures up to
16384 pixels per side. Many cards accept only 8192. Check
`limits: texture … px` on the `graphics:` line of the debug log.

## After a crash

Restart Moonglow and look for **Recover Unsaved Work**. Unless you
disabled recovery copies in **Options › General**, Moonglow tries to
save unsaved changes separately as it stops. The module file stays as
you last saved it.

Include `crash-<time>.txt` from the data folder in your report. It lists
enabled [plugins](15-plugins.md). To check whether a plugin contributed
to the crash, start Moonglow with `--no-plugins` and try again.

If a background task crashes, the window may stay open. Moonglow tries
to write a recovery copy of unsaved work. Check the log for confirmation.
If the write fails, the log warns you once. Moonglow tries again at the
next interval.

**Later** keeps the crashed session's copy for the next start, even if you
open and save the same module. See [Modules](03-modules.md) for how to
recover or discard a copy.

## The window shows only the module tree

Drag the edge of the Left Dock to resize it, or fold the dock. It uses
at most two fifths of the window. Scroll the tree sideways to read
long area names.

## Text shows boxes in place of characters

Install a font that includes the missing characters, such as Noto CJK
for Japanese, Chinese, or Korean on Linux. Moonglow includes fonts for
Western scripts and its own symbols. For other characters, it checks
installed fonts through fontconfig on Linux, DirectWrite on Windows,
or Core Text on macOS. A box means it found no matching character.

## Something fails without a word

If an area fails to open, a pane stays empty, or the program crashes,
include the newest `debug-log-<date>-<time>.txt` in your report.
Look in `logs` in the [data folder](#where-moonglow-keeps-its-files).

Each line gives UTC and the seconds since startup. The log records
commands, tabs, pane positions, area and palette loading, the graphics
adapter, and graphics warnings. It includes module file and folder
names without file contents.

Moonglow keeps the last five session logs. The last line of a crashed
session can show where it stopped. At 4 MiB, the log rolls over to
`.1.txt` and starts again. **Include both files**. Five sessions use
about 40 MiB at most.

To disable logging, clear **Tools › Options › General › Write a debug
log**. Setting `MOONGLOW_DEBUG_LOG` forces logging on.

## `mg lock` waits, or exits with status 2

A wait means another run holds a lock. Check standard error for the
run or folder involved. Moonglow's own tests and scripts use these
locks too.

| Message | Meaning |
| --- | --- |
| `waiting for the machine to be quiet (2 runs hold it: PIDs 1234, 5678)` | A timing run is waiting for the listed jobs to finish. |
| `waiting for a quiet run to end: held by PID ...` | A timing run needs the machine to itself. |
| `waiting for the off-screen display: held by PID ...` | Another run is using the display for the game client or Aurora. |
| `waiting for library (PATH): held by PIDs ...` | Another run holds the named lock file. |

`MOONGLOW_LOCK_WAIT` sets the timeout in seconds. The default is
30 minutes. After `... still held after 30 min: nothing was run`,
the command exits with status 2 without starting the job. Let the
named run finish, then try again.

If the message says `an ancestor shares ...` or `... comes before ...`,
take the named lock outside the other one. The message gives the order.

## Where Moonglow keeps its files

| Folder | Linux | Windows | macOS |
| --- | --- | --- | --- |
| Settings | `~/.local/share/moonglowtoolset` | `%APPDATA%\Moonglow Toolset\data` | `~/Library/Application Support/Moonglow-Toolset` |
| Data | `~/.local/share/moonglow` | `%APPDATA%\Moonglow` | `~/Library/Application Support/Moonglow` |
| Cache | `~/.cache/moonglow` | `%LOCALAPPDATA%\Moonglow\cache` | `~/Library/Caches/Moonglow` |

- **Data** holds recovery copies, crash reports, debug logs (`logs`),
  prefabs (`prefabs`), variable sets (`variable-sets`), conversation
  parameter sets (`parameter-sets`), backups (`conversation-backups`),
  plugins (`plugins`), and each module's tabs (`open-tabs`).
- **Cache** holds compiled game shaders, scripts for `mg lsp`, and
  per-run folders under `scratch` for external editing, printing, and
  Round-Trip Check copies.

On Linux, `$XDG_DATA_HOME` replaces `~/.local/share` when set. In the
Flatpak, it is `~/.var/app/io.github.moonglow_toolset.Moonglow/data`.

For a separate run on any system, set `MOONGLOW_DATA_DIR` for the data
folder and `MOONGLOW_CACHE_DIR` for the cache.
