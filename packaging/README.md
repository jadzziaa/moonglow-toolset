# Packaging

Moonglow ships as these packages:

- an AppImage and a Flatpak on Linux;
- an installer on Windows;
- a disk image on macOS.

Each package holds the GUI (`moonglow`), the command-line tools (`mg`),
the license, the license notices of third parties, and the user manual
(`docs/manual`). The
[command-line chapter](../docs/manual/11-command-line.md) of the manual
tells you how to run `mg` from each package.

The packages are built with the `dist` Cargo profile. This is the release
profile with thin LTO, and it keeps function names for crash reports.
`mg` is built with its default features. Without `nui-preview`, `mg` has
no `mg nui render` and no `mg nui layout`. These two commands draw with
the library of the GUI, on the GPU.

On a `v*` tag, `.github/workflows/release.yml` builds all three and drafts
a GitHub release with them. If you run the workflow by hand, it leaves the
packages as the artifacts of the run.

## Making a release

The release is the version of the two programs, `mg` and `moonglow`. It
is the `version` line of `[workspace.package]` in the root `Cargo.toml`.
The two programs take it (`version.workspace`), and the package scripts
read it. The libraries keep `version = "0.0.0"`, and a release does not
touch them. Thus a release rebuilds only the two programs.

The libraries state the release in some places: the stamp of an export,
an NWSync manifest, the About box, the update check, the debug log, and
the cache of the compiled shaders. In each place, they read the release
from the program. The program
sets it as it starts (`mg_core::release`).

A release:

1. Changes that one line: `sed -i 's/^version = "2.8.0"/version = "2.9.0"/' Cargo.toml`.
2. Brings `Cargo.lock` along (`cargo metadata --format-version 1 > /dev/null`).
   Only the `mg` and `moonglow` entries change.
3. Adds a `<release version="…" date="…">` entry at the top of
   `<releases>` in `linux/io.github.moonglow_toolset.Moonglow.metainfo.xml`.
4. Is committed ("Version 2.9.0") and tagged `v2.9.0`. The tag builds the
   packages and drafts the GitHub release.
5. Is signed on the owner's machine before it is published:
   `packaging/sign-release.sh v2.9.0` ([Signing a release](#signing-a-release)).
   If a release is published unsigned, the app offers it only with its
   page. Nothing installs it.
6. After the release is published, the Scoop manifest follows ([Scoop](#scoop)).

| Folder | What |
| --- | --- |
| `icons/` | The icon (`moonglow.svg`, made for Moonglow) and what `render.sh` makes of it: PNGs from 16 to 512 pixels, `moonglow.ico`, and `moonglow.icns`. The 256-pixel PNG is also the icon of the window. It is built into the program. |
| `linux/` | The desktop entry, the AppStream metadata, the `.mod` MIME type, and `build-appimage.sh`. The `.mod` MIME type is weaker than the MIME type of tracker music. Thus the header of a file decides between them. |
| `flatpak/` | The Flatpak manifest, `cargo_sources.py`, and `build-flatpak.sh`. |
| `windows/` | The Inno Setup script, `build-installer.ps1`, and `dxc.ps1` with `dxc/`. These two are for the pinned DirectX Shader Compiler ([DXC](#dxc-direct3d-12s-shader-compiler)). The icon and the version information of the executable come from `apps/moonglow/build.rs`. |
| `macos/` | `Info.plist` and `build-app.sh`. |
| `sign-release.sh` | Signs the checksums of the packages of a release with the owner's minisign key, and uploads them ([Signing a release](#signing-a-release)). Once it is made, `minisign.pub` beside it is the public key that is built into the app. |
| `third_party_licenses.py` | Writes `THIRD-PARTY-LICENSES.txt`. The file holds every crate that the programs are built from, its license, and the license texts. It also holds the licenses of what Moonglow's own crates bundle: `fonts/` and `icons/` (the Ubuntu Bold of mg-uikit, and the Lucide notice of its icons). On Windows, it also holds the licenses of DXC (`--dxc`). `crates/mg-uikit/tests/kit/licenses.rs` runs it. |

The application ID is `io.github.moonglow_toolset.Moonglow`. On macOS, it
is `io.github.moonglow-toolset.Moonglow`, because bundle IDs take no
underscores. The ID names the desktop entry, the icon, the AppStream
component, and the Wayland app ID (`APP_ID` in
`apps/moonglow/src/main.rs`). Change them together. The AppStream metadata
uses the [project repository](https://github.com/jadzziaa/moonglow-toolset)
as its homepage.

## Signing a release

Moonglow installs an update only if all of these are true:

- The release's `SHA256SUMS` is signed with the project's
  [minisign](https://jedisct1.github.io/minisign/) key. `SHA256SUMS` holds
  the SHA-256 checksums of the packages, as the lines of `sha256sum`.
- Its trusted comment names the tag of the release
  (`Moonglow Toolset v2.9.0`).
- The checksum of the downloaded package is the one in it.

See `docs/update-install-proposal.md` and `crates/mg-update`.

The public key is built into the app from `packaging/minisign.pub`
(`apps/moonglow/build.rs`). A build without that file has no key and
installs nothing. It links the release page, as before.

The secret key is the owner's. It is kept off GitHub and out of the
repository: `.gitignore` refuses `packaging/*.key` and `minisign.key`. It
is used only on the owner's machine.

To make the key, do this once. minisign asks for a password, which
protects the secret key. Keep a backup of both the key file and the
password. If you lose the key, you must make a new public key. Copies
built with the old public key cannot install updates signed with the new
key.

```sh
minisign -G -p packaging/minisign.pub -s ~/.minisign/moonglow.key
git add packaging/minisign.pub
git commit -m "The update key"
```

For each release, run this after the workflow of the tag has drafted the
release and before you publish it:

```sh
packaging/sign-release.sh v2.9.0
```

The script does these steps:

1. It downloads the packages of the draft (`Moonglow-*`) with `gh` into a
   scratch folder.
2. It writes `SHA256SUMS`.
3. It signs it (`minisign -S -s
   ~/.minisign/moonglow.key -m SHA256SUMS -t "Moonglow Toolset v2.9.0"`).
   minisign asks for the password.
4. It verifies the signature against `packaging/minisign.pub`.
5. It uploads `SHA256SUMS` and `SHA256SUMS.minisig` to the release
   (`gh release upload --clobber`).

Then publish the release. If you add or rebuild a package after signing,
run the script again. `MOONGLOW_MINISIGN_KEY` names a different secret
key file. `crates/mg-update/tests/sign_release.rs` runs the script with
stand-ins for `gh` and `minisign`. Thus the test holds the file that the
script writes to what the app reads.

## Linux: AppImage

```sh
packaging/linux/build-appimage.sh
```

The script needs
[appimagetool](https://github.com/AppImage/appimagetool/releases) on
`PATH`, or named by `$APPIMAGETOOL`. As appimagetool builds the image,
it fetches the AppImage runtime from GitHub. Without appimagetool, the script stops
after it assembles `target/dist/AppDir`. That folder runs as it is
(`target/dist/AppDir/AppRun`).

Keep the version and architecture in the release asset name. For a new
installation, use `Moonglow.AppImage` in a writable folder. A link named
`mg` to the same image runs the command-line tools. Use `mg --version` to
check the installation. The image links the system's glibc, libstdc++, and ALSA
(`libasound.so.2`). It loads Vulkan, Wayland, and X11 at run time. Build
it on the oldest distribution that it must run on. The workflow uses
Ubuntu 22.04. File dialogs go through the desktop portal
(`xdg-desktop-portal`), as on every current desktop.

## Linux: Flatpak

```sh
packaging/flatpak/build-flatpak.sh
flatpak install --user target/dist/Moonglow-*.flatpak
flatpak run io.github.moonglow_toolset.Moonglow
```

The script lists the crates in `Cargo.lock` as the sources of the build.
`flatpak/cargo_sources.py` writes `cargo-sources.json`, which is not
committed. Thus the build itself runs offline. The crates come from the
download cache of Cargo where they are there. If not, they come from
crates.io.

The build uses the Freedesktop 25.08 SDK and its `rust-stable` extension.
If they are missing, the script installs them from Flathub for the user.
With the runtime, they take about 1.6 GB. The build goes into
`target/flatpak-repo`. The script bundles that as
`target/dist/Moonglow-<version>-<arch>.flatpak`. When you install the
bundle, it fetches the runtime from Flathub.

The sandbox sees the game where Steam installs it (natively or as a
Flatpak). It also sees the game's user folder,
`~/.local/share/Neverwinter Nights`. If the game is in a different place
(a different Steam library, GOG, or Beamdog's client), you must add its
folder:

```sh
flatpak override --user --filesystem="/path/to/Neverwinter Nights:ro" io.github.moonglow_toolset.Moonglow
```

Test Module starts the game inside the sandbox, with the libraries of the
Flatpak runtime. If the game does not start there, use the AppImage.

The accessibility tree of the window (AccessKit, for screen readers and
desktop agents) goes over the AT-SPI bus. Flatpak proxies that bus on its
own. AccessKit also reads whether a screen reader is on from
`org.a11y.Bus` on the session bus. The manifest's
`--talk-name=org.a11y.Bus` allows this. Without it, the Flatpak never
offers the tree.

## Windows: installer

```powershell
packaging\windows\build-installer.ps1
```

The script needs Rust (MSVC), Python 3,
[Inno Setup 6](https://jrsoftware.org/isinfo.php), and the network the
first time. The first time, it downloads
[DXC](#dxc-direct3d-12s-shader-compiler).

The script writes `target\dist\Moonglow-<version>-windows-x64-setup.exe`.
It also writes the same files as `Moonglow-<version>-windows-x64.zip`,
which you can unpack anywhere and run. The installer installs for the
current user, or for all users if that is chosen. It adds a Start menu
entry. As options, it adds a desktop icon and the `.mod` association.
The programs carry the C runtime (`.cargo/config.toml`). Thus no Visual
C++ Redistributable is needed.

### DXC: Direct3D 12's shader compiler

Both the installer and the zip put Microsoft's DirectX Shader Compiler,
`dxcompiler.dll` (x64), beside `moonglow.exe` and `mg.exe`.

- Direct3D 12 compiles shaders with the DLL beside the program
  (`crates/mg-render/src/dx12.rs`). The `graphics:` line of the debug log
  tells you which compiler it took.
- If there is none, Direct3D 12 compiles with FXC, the compiler of
  Windows. FXC cannot compile the game's normal-mapped lit shaders
  (`fslit_nm`, `fslit_sm_nm`). These shaders read a texture with
  derivatives in a loop whose count varies by pixel.

`windows/dxc.ps1` fetches the DLL while the installer is built:

1. It takes the release pinned there (`v1.9.2609`, `dxc_2026_09_29.zip`,
   SHA-256
   `ad31b1fc8443175d204f77a611fdb3ef2ec42759bdc2f1167368de24a4a7e7f1`).
2. It downloads it from GitHub into `target\dxc\<tag>`.
3. It checks the hash.
4. It copies out `bin\x64\dxcompiler.dll`.

`dxil.dll` is not needed, and it is not shipped. Since 1.8.2505,
`dxcompiler.dll` validates and signs what it compiles on its own.

The Windows job of CI puts the same DLL beside every test binary. It puts
it in the folders that Cargo names for them. Since Cargo 1.100, each test
binary has its own folder, `target\debug\build\<crate>\<hash>\out`. They
are no longer all in `target\debug\deps`. The job also sets
`MOONGLOW_REQUIRE_DXC=1`. Thus the compiler check of mg-render
(`a_texture_read_in_a_loop_of_a_varying_count_compiles_and_draws`) fails
unless Direct3D 12 compiled with DXC and drew such a loop correctly.

DXC is under the University of Illinois/NCSA Open Source License (the
license of LLVM). Microsoft's own code in it is under MIT. Both are
permissive, and both allow us to ship DXC with a GPL-3.0 program.
`THIRD-PARTY-LICENSES.txt` has both texts, from the zip. It also has the
repository's `ThirdPartyNotices.txt` at the tag (`windows/dxc/`), for what
DXC incorporates (`third_party_licenses.py --dxc`).

The zip also holds `LICENSE-MS.txt`, a proprietary Microsoft license that
names no file. We read it as covering what is closed in the zip:
`dxil.dll`, the validator. The validator is built apart from the open
source that the README of the repository puts under NCSA. We do not ship
`dxil.dll`. That reading is an inference. The zip does not state it. The
owner was asked to confirm it.

To take a newer DXC:

1. Change the tag, the name of the zip, and its hash in `windows/dxc.ps1`.
   The hash is the digest of the release asset on GitHub. Check it against
   the file.
2. Replace `windows/dxc/ThirdPartyNotices.txt` with the file of the new
   tag.
3. Run the corpus HLSL test through it (`MOONGLOW_DXC`,
   `tools/dx12/dxc.sh`).
4. Run the Windows job of CI.

wgpu 30 needs 1.8.2502 or later.

### Scoop

The repository is its own [Scoop](https://scoop.sh) bucket.
`bucket/moonglow.json` installs the zip of the release, which holds the
files of the installer. The reason is that the unpacker of Scoop cannot
read the Inno Setup 6.7 installer. The manifest puts `mg` on the PATH and
adds a Start menu entry.

```powershell
scoop bucket add moonglow https://github.com/jadzziaa/moonglow-toolset
scoop install moonglow
scoop update moonglow
```

After you publish a release, point the manifest at it and commit it:

```sh
packaging/scoop/update-manifest.sh <version>
```

The script takes the SHA-256 of the zip from the release on GitHub. Until
you commit the manifest, Scoop users stay on the release before.

### Updates in package-managed installs

The GUI asks GitHub for the latest release at most once a day (Options ›
Updates). Where Moonglow updates itself, it installs the release from the
app ([Signing a release](#signing-a-release); the main-window chapter of
the manual). Where a package manager installed Moonglow, it does not:

- Moonglow tells these installs apart at start (`mg_update::Kind`):
  - the Flatpak (`FLATPAK_ID` is set, or `/.flatpak-info` is there);
  - Scoop (the program is under a `scoop\apps\` folder);
  - Nix (the program is under `/nix/store`).
- For these, Help › Check for Updates… tells you to update through the
  package manager. Moonglow never writes their files.

These installs check and install updates:

- the AppImage (found by `$APPIMAGE`);
- the installer (its `unins000.exe` is beside `moonglow.exe`);
- the zip (no uninstaller);
- the macOS app (the program is inside `*.app/Contents/MacOS/`).

The Flatpak does not get the network (`finish-args`). Its Check for
Updates… asks nothing. It tells you to update with `flatpak update`. A
new way to install that updates Moonglow itself belongs in that list.

This is how Moonglow installs each kind. The steps are those of
`mg_update::install::plan`.

- **AppImage:** Moonglow stages and verifies the download beside the image.
  **Install Now** replaces it immediately. **Install on Exit** waits for
  the window to close. Both restart from the installed path if requested.
  A standard versioned installation moves to `Moonglow.AppImage`. The
  previous name becomes a link for custom launchers. The updater also
  adjusts matching user desktop entries and `mg` and `moonglow` links.
  Custom filenames stay in use. The AppImage runtime uses the resolved
  name to find portable `.home` and `.config` folders. If either the old
  or the new name has one of these folders, the updater keeps the old
  path. On a filesystem without links it also keeps the original path
  and saves a complete copy before it gives the backup its final name.
  The updater keeps the previous image as
  `Moonglow-<version>-<arch>.AppImage.rollback` or `<custom-name>.<version>.rollback`.
  A number before `.rollback` avoids a name conflict. After a successful
  update, Moonglow removes the previous backup only if it still matches
  the record in the update cache. Clearing the cache or interrupting
  the update can leave an extra backup. Moonglow keeps a copy if it
  cannot confirm that it made it.
  To roll back, close Moonglow and copy that file to a spare name in the
  same folder. Rename the copy over the active image.
- **Windows installer:** Moonglow downloads the installer to its cache
  folder (`updates\`) and checks it. It runs it as Moonglow closes:
  `setup.exe /SILENT /SUPPRESSMSGBOXES /NORESTART /SP- /CLOSEAPPLICATIONS
  /CURRENTUSER|/ALLUSERS /DIR=<folder> /LOG=<cache>\updates\install.log
  [/MOONGLOWRESTART=1]`. `/MOONGLOWRESTART=1` runs the second `[Run]`
  entry of `moonglow.iss`, which starts Moonglow again.
- **Windows zip:** Moonglow unpacks the update into
  `.moonglow-update-<version>` beside the program. Then it moves each of
  its files in. It moves each old file into `.moonglow-update-old`, which
  it removes at the next start. If a move fails, Moonglow undoes the
  moves.
- **macOS:** Moonglow copies the app out of the disk image
  (`hdiutil attach -nobrowse -readonly`, `ditto`, `hdiutil detach`) to
  `.moonglow-update-<version>.app` beside the app. As Moonglow closes, it
  moves the old app aside and replaces it. Then it starts the new app with
  `open -n`.

Here, the steps of the Windows installer, the Windows zip, and the macOS
swap are unit tests only. They wait to be tried on Windows and on a Mac
(`docs/deferred.md`).

## macOS: app and disk image

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
packaging/macos/build-app.sh
```

The script writes `target/dist/Moonglow Toolset.app` and
`target/dist/Moonglow-<version>-macos.dmg`. The app is a universal binary
for Apple silicon and Intel, for macOS 11 or later.

The app is signed ad hoc. Thus Gatekeeper refuses its first start. The
user allows it in System Settings › Privacy & Security › Open Anyway.
Since macOS 15, right-click › Open no longer does it.

For a release that Gatekeeper accepts, sign with a Developer ID
(`CODESIGN_IDENTITY="Developer ID Application: ..."`). Then notarize the
disk image (`xcrun notarytool submit --wait`, then `xcrun stapler
staple`).

You cannot yet open a module by double-clicking it in the Finder. The app
would start without the module. Open modules from the app.
