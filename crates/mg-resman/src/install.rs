//! Finding the game and building the base resource stack.

use std::env;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::container::{Container, DirContainer, ErfContainer, KeyContainer};
use crate::{LayerClass, ResError, ResMan, priority};

/// A game install, the player's user directory and the language to load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameInstall {
    /// The install root (has `data/nwn_base.key`).
    pub root: PathBuf,
    /// The user directory (`override`, `hak`, `modules`, `portraits`, ...);
    /// `None` to use the install alone.
    pub user_dir: Option<PathBuf>,
    /// Two-letter language code (`en`, `de`, ...), a folder under `lang/`.
    pub language: String,
    /// The Steam Workshop items subscribed to are read as well (a Steam
    /// install's `steamapps/workshop/content/704450/*`), as the game
    /// started through Steam reads them: each one's `override/` under the
    /// user's, its `hak/` and `tlk/` after the user's. Off unless asked
    /// for: the other tools and the game started outside Steam don't.
    pub workshop: bool,
    /// The haks the user's `userpatch.ini` names are read as well, from
    /// the folder `nwn.ini` aliases as `PATCH` (`patch/` in the user
    /// directory), between the module and `override/` as the game reads
    /// them ([`GameInstall::userpatch_haks`]). Aurora doesn't read them;
    /// off unless asked for.
    pub userpatch: bool,
    /// The user folder's `nwn.ini` aliases are followed
    /// ([`GameInstall::user_folder`]), as the game follows them unless
    /// started with `-noaliases`. On unless turned off (a builder whose
    /// `nwn.ini` is another install's).
    pub aliases: bool,
}

type HakLookup = Result<Option<PathBuf>, (PathBuf, std::io::Error)>;

impl GameInstall {
    pub fn new(root: impl Into<PathBuf>, user_dir: Option<PathBuf>, language: &str) -> GameInstall {
        GameInstall {
            root: root.into(),
            user_dir,
            language: language.to_string(),
            workshop: false,
            userpatch: false,
            aliases: true,
        }
    }

    /// The game as a player who downloads the module has it: this
    /// install's own files, without the user directory's folders
    /// (`override/`, `development/`, portraits, `userpatch.ini`) or the
    /// Workshop's. A module's haks are still found where this install
    /// finds them ([`ResMan::add_haks`] with the install itself).
    pub fn as_player(&self) -> GameInstall {
        GameInstall { user_dir: None, workshop: false, ..self.clone() }
    }

    /// The haks `userpatch.ini` (in the user directory) names, highest
    /// first, each with its file in the `PATCH` folder if it is there:
    /// `PatchFile000=name` and on, the highest number winning, as the game
    /// reads them. The folder is `nwn.ini`'s `[Alias]` `PATCH=`, else
    /// `patch/` in the user directory. Empty without the file, or with
    /// [`GameInstall::userpatch`] off. A name is a hak's as a module's is
    /// ([`crate::file_name_text`], [`crate::named_file`]): its bytes are
    /// the file's, on Linux a `ñ` written as 0xF1 the file named with
    /// that byte, and one with a folder in it is no file's.
    pub fn userpatch_haks(&self) -> Vec<(String, Option<PathBuf>)> {
        let Some(user) = self.user_dir.as_ref().filter(|_| self.userpatch) else {
            return Vec::new();
        };
        let Ok(ini) = std::fs::read(user.join("userpatch.ini")) else { return Vec::new() };
        let ini = crate::file_name_text(&ini);
        let folder = self.user_folder("patch").unwrap_or_else(|| user.join("patch"));
        let mut haks: Vec<(u32, String)> = ini_section(&ini, "patch")
            .into_iter()
            .filter_map(|(k, v)| {
                let n = k.to_ascii_lowercase().strip_prefix("patchfile")?.parse().ok()?;
                let name = v.strip_suffix(".hak").unwrap_or(&v).to_string();
                (!name.is_empty()).then_some((n, name))
            })
            .collect();
        haks.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
        haks.into_iter()
            .map(|(_, name)| {
                let file = crate::named_file(&name, "hak");
                let path = file.map(|f| folder.join(f)).filter(|p| p.is_file());
                (name, path)
            })
            .collect()
    }

    /// Whether a directory looks like a game install.
    pub fn is_install(root: &Path) -> bool {
        root.join("data").join("nwn_base.key").is_file()
    }

    /// Why `root` is not a game install, for a builder who chose it
    /// (`None`: it is one). The mistakes builders make are told apart: the
    /// original game's folder (1.69, the Diamond Edition's: its
    /// `chitin.key` beside `nwmain.exe`, no `data/nwn_base.key`; GitHub
    /// issue 39), a folder inside the game's (`bin/win32`, `data`), and
    /// one above it (Steam's `common`).
    pub fn why_not(root: &Path) -> Option<String> {
        if Self::is_install(root) {
            return None;
        }
        if root.join("chitin.key").is_file() {
            return Some(
                "this is the original game (1.69, as the Diamond Edition is): Moonglow needs \
                 Enhanced Edition, whose folder has data/nwn_base.key"
                    .into(),
            );
        }
        if let Some(game) = root.ancestors().skip(1).take(3).find(|a| Self::is_install(a)) {
            return Some(format!("this is a folder inside the game's: choose {}", game.display()));
        }
        let children = std::fs::read_dir(root).into_iter().flatten().flatten();
        if let Some(game) = children.map(|e| e.path()).find(|c| Self::is_install(c)) {
            return Some(format!("the game is in {}: choose that folder", game.display()));
        }
        Some("no data/nwn_base.key in it".into())
    }

    /// The game's folder: `NWN_ROOT`, else the first install in the
    /// usual places (each Steam library, then GOG's). The tests find the
    /// game here too, so that they run where the toolset finds it.
    pub fn find_root() -> Option<PathBuf> {
        match env::var_os("NWN_ROOT") {
            Some(r) => Some(PathBuf::from(r)).filter(|p| Self::is_install(p)),
            None => find_install(&Probe::here(), &|p| Self::is_install(p)),
        }
    }

    /// Finds the install (`NWN_ROOT`, then the usual Steam locations) and the
    /// user directory (`NWN_HOME`, `NWN_USER_DIRECTORY`, then the platform
    /// default), in English.
    pub fn detect() -> Option<GameInstall> {
        Some(Self::new(Self::find_root()?, Self::detect_user_dir(), "en"))
    }

    /// The user directory as [`GameInstall::detect`] finds it, with or
    /// without the game: `NWN_HOME`, `NWN_USER_DIRECTORY`, then the
    /// platform default; a folder that is there.
    pub fn detect_user_dir() -> Option<PathBuf> {
        env::var_os("NWN_HOME")
            .or_else(|| env::var_os("NWN_USER_DIRECTORY"))
            .map(PathBuf::from)
            .or_else(default_user_dir)
            .filter(|p| p.is_dir())
    }

    /// `lang/<language>/data`.
    pub fn lang_data(&self) -> PathBuf {
        self.root.join("lang").join(&self.language).join("data")
    }

    /// The talk table for the language (`dialog.tlk`).
    pub fn talk_table(&self) -> PathBuf {
        self.lang_data().join("dialog.tlk")
    }

    fn user(&self, sub: &str) -> Option<PathBuf> {
        self.user_folder(sub)
    }

    /// A folder of the user directory's (`hak`, `tlk`, `override`,
    /// `development`, `modules`, `portraits`, `patch`…) where the game
    /// finds it: the one `nwn.ini`'s `[Alias]` names under the folder's
    /// name in capitals (`HAK=D:\GOG Games\NWN Diamond\hak`: a builder
    /// who keeps haks and talk tables with the original game beside EE),
    /// a relative one within the user directory; else the folder of that
    /// name in it, as the game makes them. `None` without a user
    /// directory. (The game reads the aliases unless started with
    /// `-noaliases`: nwn.wiki's NWMain.)
    pub fn user_folder(&self, sub: &str) -> Option<PathBuf> {
        let user = self.user_dir.as_ref()?;
        let aliased = self.aliases.then(|| alias(user, sub)).flatten();
        Some(aliased.unwrap_or_else(|| user.join(sub)))
    }

    /// The Steam Workshop items read ([`GameInstall::workshop`]): their
    /// folders, by number. None for an install that isn't in a Steam
    /// library.
    pub fn workshop_items(&self) -> Vec<PathBuf> {
        if !self.workshop {
            return Vec::new();
        }
        // `<library>/steamapps/common/<game>`.
        let steamapps = self.root.parent().and_then(Path::parent);
        let Some(content) = steamapps
            .filter(|s| s.file_name().is_some_and(|n| n.eq_ignore_ascii_case("steamapps")))
            .map(|s| s.join("workshop").join("content").join(STEAM_APP))
        else {
            return Vec::new();
        };
        let mut items: Vec<PathBuf> = std::fs::read_dir(content)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        items.sort();
        items
    }

    /// A folder of each Workshop item that has it (`override`, `hak`).
    fn workshop(&self, sub: &str) -> Vec<PathBuf> {
        self.workshop_items().into_iter().map(|i| i.join(sub)).filter(|p| p.is_dir()).collect()
    }

    /// Where hak paks are, in the order the game searches: the user's
    /// `hak/`, the Workshop items' (when read), then the install's
    /// `data/hk/`.
    pub fn hak_dirs(&self) -> Vec<PathBuf> {
        self.user("hak")
            .into_iter()
            .chain(self.workshop("hak"))
            .chain([self.root.join("data").join("hk")])
            .collect()
    }

    /// The user's own hak folder (`hak/` in the user folder), where haks
    /// made or written go; `None` without a user folder.
    pub fn user_hak_dir(&self) -> Option<PathBuf> {
        self.user("hak")
    }

    /// The file of the hak `name` (without `.hak`, as
    /// [`crate::file_name_text`] reads a module's) the game opens: the
    /// first of [`GameInstall::hak_dirs`] that has [`crate::named_file`]
    /// (none for a name with a folder in it: nothing outside the hak
    /// folders is a module's hak).
    pub fn find_hak(&self, name: &str) -> Option<PathBuf> {
        Self::hak_in(&self.hak_dirs(), name).ok().flatten()
    }

    // A blocked folder doesn't rule out a later copy. Keep the first
    // error for the warning only if none of the folders has the file.
    fn hak_in(dirs: &[PathBuf], name: &str) -> HakLookup {
        let Some(file) = crate::named_file(name, "hak") else { return Ok(None) };
        let mut miss = Ok(None);
        for dir in dirs {
            let path = dir.join(&file);
            match path.metadata() {
                Ok(info) if info.is_file() => return Ok(Some(path)),
                Err(source) if source.kind() != std::io::ErrorKind::NotFound && miss.is_ok() => {
                    miss = Err((path, source));
                }
                _ => {}
            }
        }
        miss
    }

    /// The load order's priority for the hak file at `path`: the
    /// install's own (`data/hk/`) [`priority::HAK`], under the user's
    /// ([`priority::HAK_USER`]; a Workshop item's hak counts as the
    /// user's).
    pub fn hak_priority(&self, path: &Path) -> u32 {
        let stock = path.parent() == Some(self.root.join("data").join("hk").as_path());
        if stock { priority::HAK } else { priority::HAK_USER }
    }

    /// The haks in the hak folders, by the names a module names them by
    /// ([`crate::name_of_file`]), sorted and without duplicates.
    pub fn hak_names(&self) -> Vec<String> {
        GameInstall::names_in(&self.hak_dirs(), "hak")
    }

    /// The talk tables in the talk table folders, by the names a module
    /// names them by, sorted and without duplicates.
    pub fn tlk_names(&self) -> Vec<String> {
        GameInstall::names_in(&self.tlk_dirs(), "tlk")
    }

    /// The names a module names the files of an extension in some folders
    /// by ([`crate::name_of_file`]: as they are, not lower case), sorted
    /// and without duplicates. The extension in its case where the file
    /// system has one ([`crate::CASE_IGNORED`]): the game opens `.hak`.
    pub fn names_in(dirs: &[PathBuf], ext: &str) -> Vec<String> {
        let ours = |e: &std::ffi::OsStr| match crate::CASE_IGNORED {
            true => e.eq_ignore_ascii_case(ext),
            false => e == ext,
        };
        let mut out: Vec<String> = (dirs.iter())
            .filter_map(|d| std::fs::read_dir(d).ok())
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(ours))
            .filter_map(|p| p.file_stem().map(crate::name_of_file))
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// Where the game finds no hak `name`: a file in the hak folders whose
    /// name differs from it in case alone ([`crate::Listed::OtherCase`]),
    /// which the game doesn't open on Linux. `None` where it finds one.
    pub fn hak_in_other_case(&self, name: &str) -> Option<PathBuf> {
        self.check_hak_name(name).ok().flatten()
    }

    fn check_hak_name(&self, name: &str) -> HakLookup {
        let dirs = self.hak_dirs();
        let exact = Self::hak_in(&dirs, name);
        if matches!(exact, Ok(Some(_))) {
            return Ok(None);
        }
        if !crate::CASE_IGNORED
            && let crate::Listed::OtherCase(other) =
                crate::listed(&Self::names_in(&dirs, "hak"), name)
            && let Ok(Some(file)) = Self::hak_in(&dirs, &other)
        {
            return Ok(Some(file));
        }
        exact
    }

    /// What every tool says of the hak `name` the game doesn't find (`mg`
    /// after `warning: `, the window's log with a capital): that it isn't
    /// found, with the path and error if a check failed, or the actual
    /// file name if only the case differs.
    pub fn hak_not_found(&self, name: &str) -> String {
        if !crate::is_file_name(name) {
            return format!("hak {name} not found: {}", crate::NO_FILE_NAME);
        }
        match self.check_hak_name(name) {
            Err((path, source)) => {
                format!("hak {name} not found. {source} while checking {}", path.display())
            }
            Ok(Some(file)) => format!(
                "hak {name} not found: the game opens a hak only by its exact name, and {} has \
                 its name in another case (rename the file or the module's hak to match)",
                file.display()
            ),
            Ok(None) => format!("hak {name} not found"),
        }
    }

    /// Where custom talk tables are: the user's `tlk/`, then the install's
    /// `data/tlk/` (the premium campaigns' tables, beside their haks in
    /// `data/hk/`).
    pub fn tlk_dirs(&self) -> Vec<PathBuf> {
        self.user("tlk")
            .into_iter()
            .chain(self.workshop("tlk"))
            .chain([self.root.join("data").join("tlk")])
            .collect()
    }

    /// Where movies are: the user's `movies/`, then the install's.
    pub fn movie_dirs(&self) -> Vec<PathBuf> {
        self.user("movies").into_iter().chain([self.root.join("movies")]).collect()
    }

    /// The names (without extension, lower case) of the files with an
    /// extension in some directories, sorted and without duplicates.
    pub fn file_names(dirs: &[PathBuf], ext: &str) -> Vec<String> {
        let mut out: Vec<String> = dirs
            .iter()
            .filter_map(|d| std::fs::read_dir(d).ok())
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext)))
            .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()))
            .collect();
        out.sort();
        out.dedup();
        out
    }
}

/// The game's number on Steam.
const STEAM_APP: &str = "704450";

/// What finding the game asks of the system it runs on: its name
/// (`std::env::consts::OS`), its environment, a file's bytes and Steam's
/// folders in the registry. The tests stand in for each.
struct Probe<'a> {
    os: &'a str,
    env: &'a dyn Fn(&str) -> Option<std::ffi::OsString>,
    read: &'a dyn Fn(&Path) -> Option<Vec<u8>>,
    registry: &'a dyn Fn() -> Vec<PathBuf>,
}

impl Probe<'static> {
    fn here() -> Probe<'static> {
        Probe {
            os: env::consts::OS,
            env: &|name| env::var_os(name),
            read: &|path| std::fs::read(path).ok(),
            registry: &steam_from_registry,
        }
    }
}

/// The first install among the places the game may be: the usual ones
/// first ([`candidate_roots`]), and only when none of them has it the
/// folders on every drive letter, which cost a wait each on a drive that
/// doesn't answer (a network drive that is mapped and away).
fn find_install(probe: &Probe, is_install: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    [false, true]
        .into_iter()
        .find_map(|far| candidate_roots(probe, far).into_iter().find(|p| is_install(p)))
}

/// Where the game may be: in each Steam library (Steam's own folder, and
/// those it lists on other drives), then where GOG and Beamdog put it;
/// or (`far`, Windows alone) what is tried after all of those: Steam, a
/// library of its own or GOG's folder at the top of any drive.
fn candidate_roots(probe: &Probe, far: bool) -> Vec<PathBuf> {
    let var = |name: &str| (probe.env)(name);
    let (linux, macos, windows) = (probe.os == "linux", probe.os == "macos", probe.os == "windows");
    let home = var("HOME").map(PathBuf::from);
    let game = Path::new("steamapps").join("common").join("Neverwinter Nights");
    let gog = "Neverwinter Nights Enhanced Edition";
    // Steam's own folders.
    let mut steam: Vec<PathBuf> = Vec::new();
    let mut other: Vec<PathBuf> = Vec::new();
    if far {
        if windows {
            for drive in 'C'..='Z' {
                let drive = PathBuf::from(format!("{drive}:\\"));
                steam.push(drive.join("Steam"));
                steam.push(drive.join("SteamLibrary"));
                other.push(drive.join("GOG Games").join(gog));
            }
        }
    } else if linux {
        if let Some(h) = &home {
            steam.push(h.join(".local/share/Steam"));
            steam.push(h.join(".steam/steam"));
            steam.push(h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
            steam.push(h.join("snap/steam/common/.local/share/Steam"));
            steam.push(h.join(".steam/debian-installation"));
            let root = h.join("GOG Games").join(gog);
            other.push(root.clone());
            other.push(root.join("game"));
        }
        if let Some(data) = var("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute()) {
            let root = data.join("Steam");
            if !steam.contains(&root) {
                steam.push(root);
            }
        }
    } else if macos {
        if let Some(h) = &home {
            steam.push(h.join("Library/Application Support/Steam"));
        }
    } else if windows {
        for pf in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Some(p) = var(pf) {
                steam.push(PathBuf::from(&p).join("Steam"));
                other.push(PathBuf::from(p).join("GOG Galaxy").join("Games").join(gog));
            }
        }
        // Steam where its installer put it, as the registry says (a
        // folder of the user's choosing).
        steam.extend((probe.registry)());
    }
    // The libraries each lists (a game put on a second drive is in one).
    let mut libraries = steam.clone();
    for s in &steam {
        for list in [s.join("steamapps"), s.join("config")] {
            if let Some(text) = (probe.read)(&list.join("libraryfolders.vdf")) {
                libraries.extend(steam_libraries(&text));
            }
        }
    }
    if !far {
        // Beamdog's client: its library folders (its settings, else its
        // usual one), the stable release before the development one.
        let beamdog_settings = if windows {
            var("APPDATA")
                .map(PathBuf::from)
                .or_else(|| var("USERPROFILE").map(|h| Path::new(&h).join("AppData/Roaming")))
        } else if macos {
            home.as_ref().map(|h| h.join("Library/Application Support"))
        } else {
            var("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| home.as_ref().map(|h| h.join(".config")))
        }
        .map(|d| d.join("Beamdog Client").join("settings.json"));
        let beamdog_home = if windows { var("USERPROFILE").map(PathBuf::from) } else { home };
        let settings = beamdog_settings.and_then(|p| (probe.read)(&p));
        other.extend(beamdog_roots(settings.as_deref(), beamdog_home.as_deref()));
    }
    let mut v: Vec<PathBuf> = Vec::new();
    for root in libraries.into_iter().map(|l| l.join(&game)).chain(other) {
        if !v.contains(&root) {
            v.push(root);
        }
    }
    v
}

/// The library folders a Steam `libraryfolders.vdf` lists: the value of
/// each `"path"` key (and, in the files of older Steam versions, of each
/// numbered key). Read as bytes: a label or folder name that isn't UTF-8
/// does not hide other libraries. On Unix a path keeps its original bytes.
/// Accept several pairs on one line, or a folder per line. Leave comments
/// and unclosed strings alone without losing records on the next line.
fn steam_libraries(vdf: impl AsRef<[u8]>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let vdf = vdf.as_ref();
    let vdf = vdf.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(vdf);
    for mut line in vdf.split(|&b| b == b'\n') {
        loop {
            line = line.trim_ascii_start();
            if let [b'{' | b'}', rest @ ..] = line {
                line = rest;
                continue;
            }
            let Some((key, tail)) = vdf_string(line) else { break };
            line = tail.trim_ascii_start();
            if line.starts_with(b"{") {
                continue;
            }
            let Some((value, tail)) = vdf_string(line) else { break };
            line = tail;
            // A numbered key can also be an app id followed by its size.
            let numbered = !key.is_empty()
                && key.iter().all(u8::is_ascii_digit)
                && value.iter().any(|b| matches!(b, b'/' | b'\\'));
            if key.eq_ignore_ascii_case(b"path") || numbered {
                out.extend(path_from_bytes(value));
            }
        }
    }
    out
}

/// The quoted string at the start of `s`, its `\\` and `\"`
/// undone, and what follows its closing quote; `None` where `s` doesn't
/// open with a quote or the string isn't closed.
fn vdf_string(s: &[u8]) -> Option<(Vec<u8>, &[u8])> {
    let mut rest = s.strip_prefix(b"\"")?;
    let mut out = Vec::new();
    loop {
        match *rest.first()? {
            b'"' => return Some((out, &rest[1..])),
            b'\\' if matches!(rest.get(1), Some(b'\\' | b'"')) => {
                out.push(rest[1]);
                rest = &rest[2..];
            }
            c => {
                out.push(c);
                rest = &rest[1..];
            }
        }
    }
}

/// A path from bytes a file holds: on Unix its own bytes; elsewhere it
/// must be UTF-8 (never a substitute for what isn't). `None` for no path
/// or one with a NUL.
fn path_from_bytes(bytes: Vec<u8>) -> Option<PathBuf> {
    if bytes.is_empty() || bytes.contains(&0) {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        Some(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
    }
    #[cfg(not(unix))]
    {
        String::from_utf8(bytes).ok().map(PathBuf::from)
    }
}

/// Beamdog's numbers for the game: the stable release, then the
/// development one (neverwinter.nim's `findNwnRoot` looks for both).
const BEAMDOG_RELEASES: [&str; 2] = ["00785", "00829"];

/// Where Beamdog's client may have put the game: in each library folder
/// its `settings.json` lists (`"folders"`), else in its usual one
/// (`Beamdog Library` in the home folder), each release's folder. The
/// reader accepts one leading UTF-8 byte order mark.
fn beamdog_roots(settings: Option<&[u8]>, home: Option<&Path>) -> Vec<PathBuf> {
    let listed: Vec<PathBuf> = settings
        .and_then(|s| {
            let s = s.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(s);
            serde_json::from_slice::<serde_json::Value>(s).ok()
        })
        .and_then(|j| {
            j.get("folders")?
                .as_array()
                .map(|a| a.iter().filter_map(|f| f.as_str()).map(PathBuf::from).collect::<Vec<_>>())
        })
        .unwrap_or_default();
    let folders = if listed.is_empty() {
        home.map(|h| vec![h.join("Beamdog Library")]).unwrap_or_default()
    } else {
        listed
    };
    BEAMDOG_RELEASES.iter().flat_map(|r| folders.iter().map(move |f| f.join(r))).collect()
}

/// Steam's own folder as Windows' registry has it: the user's
/// `SteamPath`, then the machine's `InstallPath` (Steam installed where
/// its installer was told to). Elsewhere, none.
fn steam_from_registry() -> Vec<PathBuf> {
    if !cfg!(windows) {
        return Vec::new();
    }
    [
        (r"HKCU\Software\Valve\Steam", "SteamPath"),
        (r"HKLM\SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
        (r"HKLM\SOFTWARE\Valve\Steam", "InstallPath"),
    ]
    .into_iter()
    .filter_map(|(key, name)| {
        // (Windows' own, by its place where the system says it; stopped
        // if it doesn't answer.)
        let program = std::env::var_os("SystemRoot")
            .map(|root| PathBuf::from(root).join("System32").join("reg.exe"))
            .filter(|reg| reg.is_file())
            .unwrap_or_else(|| PathBuf::from("reg"));
        let mut reg = std::process::Command::new(program);
        reg.args(["query", key, "/v", name]);
        #[cfg(windows)]
        {
            // (No console window flashing up from the window's program.)
            use std::os::windows::process::CommandExt;
            reg.creation_flags(0x0800_0000);
        }
        let limit = std::time::Duration::from_secs(10);
        let out = mg_core::process::output_within(&mut reg, limit).ok()?;
        let out = Some(out).filter(|o| o.status.success())?;
        reg_value(&String::from_utf8_lossy(&out.stdout), name)
    })
    .map(PathBuf::from)
    .collect()
}

/// A value of `reg query KEY /v NAME`'s output (`    NAME    REG_SZ
/// VALUE`), its slashes as they are.
fn reg_value(output: &str, name: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let line = line.trim_start();
        let rest = line.strip_prefix(name)?;
        let rest = rest.trim_start().strip_prefix("REG_")?;
        // (The type's name, then the value, which may hold spaces.)
        let (_, value) = rest.split_once(char::is_whitespace)?;
        Some(value.trim().to_string()).filter(|v| !v.is_empty())
    })
}

/// The `key=value` lines of an INI file's `[section]` (names compared
/// without case), in order; comments (`;`, `#`) and blank lines left out.
fn ini_section(text: &str, section: &str) -> Vec<(String, String)> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            inside = name.trim().eq_ignore_ascii_case(section);
        } else if inside
            && !line.starts_with(';')
            && !line.starts_with('#')
            && let Some((k, v)) = line.split_once('=')
        {
            out.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    out
}

/// One value of an INI file's section, by name (without case).
fn ini_value(text: &str, section: &str, key: &str) -> Option<String> {
    ini_section(text, section)
        .into_iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v)
        .filter(|v| !v.is_empty())
}

/// The folder `nwn.ini` (in the user directory `user`) names under
/// `[Alias]` for the user folder `sub` (its name in any case), a relative
/// one within `user`; `None` where it names none.
fn alias(user: &Path, sub: &str) -> Option<PathBuf> {
    // (UTF-8, else Windows' letters: a path the game wrote on Windows.)
    let ini = std::fs::read(user.join("nwn.ini")).ok()?;
    let ini = String::from_utf8(ini)
        .unwrap_or_else(|e| e.as_bytes().iter().map(|&c| c as char).collect());
    let path = native_path(user, &ini_value(&ini, "alias", sub)?)?;
    Some(if path.is_relative() { user.join(path) } else { path })
}

/// A folder `nwn.ini` names, as this system reaches it. On Windows, as it
/// is. Elsewhere, a Windows path (`C:\users\steamuser\Documents\…`, as
/// the game writes it under Proton or Wine) through the Wine prefix the
/// user folder is in: its drive under `dosdevices`, else `drive_c` for
/// `C:`; and `\` as `/`. `None` for a drive the user folder is in no
/// prefix of (a builder's report: under Proton every alias was joined to
/// the user folder as it was written, and no hak was found).
fn native_path(user: &Path, raw: &str) -> Option<PathBuf> {
    if cfg!(windows) {
        return Some(PathBuf::from(raw));
    }
    let b = raw.as_bytes();
    let drive = b.len() >= 2 && b[1] == b':' && b[0].is_ascii_alphabetic();
    let slashed = raw.replace('\\', "/");
    if !drive {
        return Some(PathBuf::from(slashed));
    }
    let letter = raw[..1].to_ascii_lowercase();
    let tail = slashed[2..].trim_start_matches('/');
    for at in user.ancestors() {
        let device = at.join("dosdevices").join(format!("{letter}:"));
        if device.exists() {
            return Some(device.join(tail));
        }
        if letter == "c" && at.file_name().is_some_and(|n| n == "drive_c") {
            return Some(at.join(tail));
        }
    }
    None
}

/// The player's NWN folder where the game puts it on this system.
pub fn default_user_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        env::var_os("USERPROFILE")
            .map(|h| PathBuf::from(h).join("Documents").join("Neverwinter Nights"))
    } else if cfg!(target_os = "macos") {
        env::var_os("HOME").map(|h| PathBuf::from(h).join("Documents/Neverwinter Nights"))
    } else {
        env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/Neverwinter Nights"))
    }
}

#[derive(Debug)]
struct SharedLayer {
    label: String,
    priority: u32,
    class: LayerClass,
    container: Arc<dyn Container>,
}

/// Immutable base-install layers (`data/{prt,amb,mus}` and the `data/*.key`
/// archives) opened once and shared across [`ResMan`] stacks in tests.
#[derive(Debug)]
pub struct SharedGameBase {
    root: PathBuf,
    language: String,
    layers: Vec<SharedLayer>,
}

impl SharedGameBase {
    /// Opens the base install's directories and KEY/BIF archives for `(root, language)`.
    pub fn open(root: &Path, language: &str) -> Result<SharedGameBase, ResError> {
        let install = GameInstall::new(root, None, language);
        let mut layers = Vec::new();
        for_each_base_dir(&install, |p, label, c| {
            layers.push(SharedLayer {
                label: label.into(),
                priority: p,
                class: LayerClass::Directory,
                container: Arc::new(c),
            });
        });
        for_each_base_key(&install, |label, c| {
            layers.push(SharedLayer {
                label,
                priority: priority::KEY,
                class: LayerClass::Key,
                container: Arc::new(c),
            });
        })?;
        Ok(SharedGameBase { root: root.to_path_buf(), language: language.to_string(), layers })
    }

    /// Builds a [`ResMan`] stack for `install`, sharing these base layers via `Arc`.
    pub fn stack(&self, install: &GameInstall) -> Result<ResMan, ResError> {
        if install.root != self.root || install.language != self.language {
            return ResMan::for_game(install);
        }
        let mut rm = ResMan::new();
        add_user_layers(&mut rm, install);
        for l in &self.layers {
            rm.add(l.priority, l.label.clone(), l.class, Arc::clone(&l.container));
        }
        Ok(rm)
    }
}

fn for_each_base_dir(install: &GameInstall, mut push: impl FnMut(u32, &'static str, DirContainer)) {
    let data = install.root.join("data");
    for (p, label, dir) in [
        (priority::PORTRAITS, "portraits", data.join("prt")),
        (priority::AMBIENT, "ambient", data.join("amb")),
        (priority::MUSIC, "music", data.join("mus")),
    ] {
        push(p, label, DirContainer::open(&dir));
    }
}

fn for_each_base_key(
    install: &GameInstall,
    mut push: impl FnMut(String, KeyContainer),
) -> Result<(), ResError> {
    let root = &install.root;
    let data = root.join("data");
    let lang_data = install.lang_data();
    for key in ["nwn_retail_loc", "nwn_retail", "nwn_base_loc", "nwn_base"] {
        let file = format!("{key}.key");
        let label = format!("key:{key}");
        if let Some(p) = Some(lang_data.join(&file)).filter(|p| p.is_file()) {
            push(label, KeyContainer::open_localized(&p, root, &lang_data)?);
        } else if let Some(p) = Some(data.join(&file)).filter(|p| p.is_file()) {
            push(label, KeyContainer::open(&p, root)?);
        }
    }
    Ok(())
}

fn add_user_layers(rm: &mut ResMan, install: &GameInstall) {
    let workshop = |rm: &mut ResMan, p: u32, sub: &str| {
        for item in install.workshop(sub) {
            let id = item.parent().and_then(Path::file_name).unwrap_or_default();
            let label = format!("workshop:{}", id.to_string_lossy());
            rm.add(p, label, LayerClass::Directory, DirContainer::open(&item));
        }
    };
    let dir = |rm: &mut ResMan, p: u32, label: &str, path: Option<PathBuf>| {
        if let Some(path) = path {
            rm.add(p, label, LayerClass::Directory, DirContainer::open(&path));
        }
    };
    dir(rm, priority::PORTRAITS_USER, "user portraits", install.user("portraits"));
    workshop(rm, priority::PORTRAITS, "portraits");
    dir(rm, priority::DEVELOPMENT_USER, "development", install.user("development"));
    dir(rm, priority::OVERRIDE, "override", install.user("override"));
    workshop(rm, priority::WORKSHOP, "override");
    dir(rm, priority::AMBIENT_USER, "user ambient", install.user("ambient"));
    dir(rm, priority::MUSIC_USER, "user music", install.user("music"));
    workshop(rm, priority::AMBIENT, "ambient");
    workshop(rm, priority::MUSIC, "music");
    for (name, path) in install.userpatch_haks() {
        if let Some(c) = path.and_then(|p| ErfContainer::open(&p).ok()) {
            rm.add(priority::USERPATCH, format!("userpatch:{name}"), LayerClass::Erf, c);
        }
    }
}

impl ResMan {
    /// The stack the toolset sees with no module open (see [`priority`]):
    /// portraits, `development/`, `override/`, ambient and music folders
    /// (with Steam Workshop items' own under the user's, when read) and
    /// the keys (`nwn_retail*` over `nwn_base*`, localized keys over their
    /// base). The install's `ovr/` is not searched: EE keeps `nwscript.nss`
    /// there for external tools only, and the engine resolves it from the keys.
    /// `data/txpk/*.erf` are empty stubs in EE; textures ship in the keys.
    ///
    /// Open a module with [`ResMan::add_haks`] and a layer at
    /// [`priority::MODULE`].
    pub fn for_game(install: &GameInstall) -> Result<ResMan, ResError> {
        let mut rm = ResMan::new();
        add_user_layers(&mut rm, install);
        for_each_base_dir(install, |p, label, c| rm.add(p, label, LayerClass::Directory, c));
        for_each_base_key(install, |label, c| rm.add(priority::KEY, label, LayerClass::Key, c))?;
        Ok(rm)
    }

    /// Adds a module's haks (`Mod_HakList` order, first highest), each from
    /// the user's `hak/` directory if it is there (priority
    /// [`priority::HAK_USER`]), else from the install's `data/hk/`
    /// ([`priority::HAK`]). Returns the names that were found nowhere.
    pub fn add_haks(
        &mut self,
        install: &GameInstall,
        names: &[impl AsRef<str>],
    ) -> Result<Vec<String>, ResError> {
        let (missing, error) = self.mount_haks(install, names);
        error.map_or(Ok(missing), Err)
    }

    /// Add every readable hak in order. Report both the missing names
    /// and the first archive that failed to open.
    pub fn mount_haks(
        &mut self,
        install: &GameInstall,
        names: &[impl AsRef<str>],
    ) -> (Vec<String>, Option<ResError>) {
        if names.is_empty() {
            return (Vec::new(), None);
        }
        let dirs = install.hak_dirs();
        let (mut missing, mut error) = (Vec::new(), None);
        for name in names {
            let name = name.as_ref();
            let Ok(Some(path)) = GameInstall::hak_in(&dirs, name) else {
                missing.push(name.to_owned());
                continue;
            };
            match ErfContainer::open(&path) {
                Ok(c) => {
                    self.add(install.hak_priority(&path), format!("hak:{name}"), LayerClass::Erf, c)
                }
                Err(e) => {
                    error.get_or_insert(e);
                }
            }
        }
        (missing, error)
    }
}

#[cfg(test)]
mod install_tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn a_blocked_hak_folder_explains_a_miss_but_does_not_hide_a_stock_hak() {
        let user = mg_testkit::scratch_dir("hak-link-error");
        let stock = user.join("data/hk");
        std::fs::create_dir_all(&stock).unwrap();
        let install = GameInstall::new(&user, Some(user.clone()), "en");
        assert_eq!(install.hak_not_found("mine"), "hak mine not found");

        // A link loop fails even when the test user can read every folder.
        let link = user.join("hak");
        std::os::unix::fs::symlink("hak", &link).unwrap();
        let file = link.join("mine.hak");
        let reason = file.metadata().unwrap_err();
        let said = install.hak_not_found("mine");
        assert!(said.contains(&file.display().to_string()), "{said}");
        assert!(said.contains(&reason.to_string()), "{said}");

        if !crate::CASE_IGNORED {
            std::fs::write(stock.join("Mine.hak"), []).unwrap();
            assert_eq!(install.hak_in_other_case("mine"), Some(stock.join("Mine.hak")));
        }
        std::fs::write(stock.join("mine.hak"), []).unwrap();
        assert_eq!(install.find_hak("mine"), Some(stock.join("mine.hak")));
        assert_eq!(install.hak_in_other_case("mine"), None);
        std::fs::remove_file(link).unwrap();
    }

    /// A hak of the install's own folder is under one of the user's or
    /// anywhere else (a Workshop item's).
    #[test]
    fn a_stock_hak_is_under_the_users() {
        let gi = GameInstall::new(Path::new("/game"), Some(PathBuf::from("/user")), "en");
        assert_eq!(gi.hak_priority(Path::new("/game/data/hk/stock.hak")), priority::HAK);
        assert_eq!(gi.hak_priority(Path::new("/user/hak/mine.hak")), priority::HAK_USER);
        assert_eq!(gi.hak_priority(Path::new("/workshop/123/item.hak")), priority::HAK_USER);
        assert_eq!(gi.hak_priority(Path::new("/game/data/hk/sub/deep.hak")), priority::HAK_USER);
    }

    /// On Windows the game in Steam's usual folder (or a library it
    /// lists, GOG's or Beamdog's) is found without a look at any other
    /// drive letter: a drive that is mapped and away costs a wait for
    /// each file asked of it. Only when none of those has the game are
    /// the drives' own folders tried.
    #[test]
    fn the_usual_folders_are_tried_before_any_drive_letter() {
        use std::cell::RefCell;
        let asked: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let note = |path: &Path| asked.borrow_mut().push(path.to_string_lossy().into_owned());
        let env = |name: &str| match name {
            "ProgramFiles(x86)" => Some(r"C:\Program Files (x86)".into()),
            "USERPROFILE" => Some(r"C:\Users\me".into()),
            _ => None,
        };
        let read = |path: &Path| {
            note(path);
            let listed = path.to_string_lossy().starts_with(r"C:\Program Files (x86)")
                && path.ends_with("steamapps/libraryfolders.vdf");
            listed.then(|| {
                "\"libraryfolders\"\n{\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"G:\\\\Games\"\n\t}\n}\n"
                    .into()
            })
        };
        let registry = || vec![PathBuf::from(r"C:\Tools\Steam")];
        let probe = Probe { os: "windows", env: &env, read: &read, registry: &registry };
        let other_drive = |asked: &[String]| {
            asked
                .iter()
                .find(|p| ('D'..='Z').any(|d| p.starts_with(&format!("{d}:\\")) && d != 'G'))
                .cloned()
        };
        // In Steam's own folder.
        // (Joined as the candidates are: the tests run where `\` is no
        // separator.)
        let game =
            |library: PathBuf| library.join("steamapps").join("common").join("Neverwinter Nights");
        let at = |drive: &str, folder: &str| PathBuf::from(drive).join(folder);
        let default = game(at(r"C:\Program Files (x86)", "Steam"));
        let found = find_install(&probe, &|p| {
            note(p);
            p == default
        });
        assert_eq!(found.as_ref(), Some(&default));
        assert_eq!(other_drive(&asked.borrow()), None, "{:?}", asked.borrow());
        // In a library Steam lists on another drive: that drive alone.
        asked.borrow_mut().clear();
        let listed = game(r"G:\Games".into());
        let found = find_install(&probe, &|p| {
            note(p);
            p == listed
        });
        assert_eq!(found.as_ref(), Some(&listed));
        assert_eq!(other_drive(&asked.borrow()), None, "{:?}", asked.borrow());
        assert!(asked.borrow().iter().any(|p| p.starts_with(r"C:\Tools\Steam")), "the registry's");
        // Nowhere usual: the drives' own folders, each letter's.
        asked.borrow_mut().clear();
        let far = game(at("E:\\", "SteamLibrary"));
        let found = find_install(&probe, &|p| {
            note(p);
            p == far
        });
        assert_eq!(found.as_ref(), Some(&far));
        // (Every place the game was looked for before is still one.)
        let all: Vec<PathBuf> =
            [false, true].into_iter().flat_map(|f| candidate_roots(&probe, f)).collect();
        for place in [
            game(at(r"C:\Program Files (x86)", "Steam")),
            game(r"C:\Tools\Steam".into()),
            game(r"G:\Games".into()),
            game(at("Z:\\", "Steam")),
            game(at("D:\\", "SteamLibrary")),
            PathBuf::from(r"C:\Program Files (x86)")
                .join("GOG Galaxy")
                .join("Games")
                .join("Neverwinter Nights Enhanced Edition"),
            at("F:\\", "GOG Games").join("Neverwinter Nights Enhanced Edition"),
            at(r"C:\Users\me", "Beamdog Library").join("00785"),
        ] {
            assert!(all.contains(&place), "{}", place.display());
        }
        // Elsewhere, no second round at all.
        let linux = Probe { os: "linux", ..probe };
        assert!(candidate_roots(&linux, true).is_empty());
    }

    /// Why a folder isn't the game, as a builder who chose it is told: the
    /// original game's (GitHub issue 39, the Diamond Edition), a folder
    /// inside the game's or above it, or none of those.
    #[test]
    fn a_folder_that_isn_t_the_game_says_why() {
        let base = mg_testkit::scratch_dir("moonglow-why-not");
        let _ = std::fs::remove_dir_all(&base);
        let ee = base.join("common").join("Neverwinter Nights");
        std::fs::create_dir_all(ee.join("data")).unwrap();
        std::fs::create_dir_all(ee.join("bin").join("win32")).unwrap();
        std::fs::write(ee.join("data").join("nwn_base.key"), b"KEY V1  ").unwrap();
        let diamond = base.join("NWN Diamond");
        std::fs::create_dir_all(&diamond).unwrap();
        std::fs::write(diamond.join("chitin.key"), b"KEY V1  ").unwrap();
        let why = |p: &Path| GameInstall::why_not(p).unwrap_or_default();
        assert_eq!(GameInstall::why_not(&ee), None);
        assert!(why(&diamond).contains("original game (1.69"), "{}", why(&diamond));
        let inside = why(&ee.join("bin").join("win32"));
        assert_eq!(inside, format!("this is a folder inside the game's: choose {}", ee.display()));
        let above = why(&base.join("common"));
        assert_eq!(above, format!("the game is in {}: choose that folder", ee.display()));
        assert_eq!(why(&base.join("nowhere")), "no data/nwn_base.key in it");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn steam_s_library_list_is_read() {
        // Steam's own, as it writes it now.
        let now = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"/home/me/.local/share/Steam\"\n\
                   \t\t\"label\"\t\t\"\"\n\t\t\"apps\"\n\t\t{\n\t\t\t\"704450\"\t\t\"123\"\n\t\t}\n\t}\n\
                   \t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}\n";
        assert_eq!(
            steam_libraries(now),
            [PathBuf::from("/home/me/.local/share/Steam"), PathBuf::from("D:\\SteamLibrary")]
        );
        // And as older versions did: a path under each number.
        let old = "\"LibraryFolders\"\n{\n\t\"TimeNextStatsReport\"\t\"1\"\n\t\"1\"\t\t\"/mnt/games/Steam\"\n}\n";
        assert_eq!(steam_libraries(old), [PathBuf::from("/mnt/games/Steam")]);
        assert!(steam_libraries("not a list at all").is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn linux_libraries_use_the_real_file_reader_and_keep_their_order() {
        let home = mg_testkit::scratch_dir("resman-linux-libraries");
        let data = home.join("other");
        let steam = data.join("Steam");
        let steam_apps = steam.join("steamapps");
        let beamdog = home.join(".config/Beamdog Client");
        std::fs::create_dir_all(&steam_apps).unwrap();
        std::fs::create_dir_all(&beamdog).unwrap();
        std::fs::write(
            steam_apps.join("libraryfolders.vdf"),
            b"\"libraryfolders\" { \"1\" { \"label\" \"\xFF\" } \"2\" { \"path\" \"/mnt/Two\" } }",
        )
        .unwrap();
        std::fs::write(
            beamdog.join("settings.json"),
            b"\xEF\xBB\xBF{\"folders\": [\"/mnt/Library\"]}",
        )
        .unwrap();
        let env = |key: &str| match key {
            "HOME" => Some(home.clone().into_os_string()),
            "XDG_DATA_HOME" => Some(data.clone().into_os_string()),
            _ => None,
        };
        let probe = Probe { os: "linux", env: &env, registry: &Vec::new, ..Probe::here() };
        let roots = candidate_roots(&probe, false);
        let game = "steamapps/common/Neverwinter Nights";
        let gog = home.join("GOG Games/Neverwinter Nights Enhanced Edition");
        let expected = [
            home.join(".local/share/Steam").join(game),
            home.join(".steam/debian-installation").join(game),
            steam.join(game),
            Path::new("/mnt/Two").join(game),
            gog.clone(),
            gog.join("game"),
            PathBuf::from("/mnt/Library/00785"),
            PathBuf::from("/mnt/Library/00829"),
        ];
        let positions = expected.map(|path| roots.iter().position(|p| *p == path).unwrap());
        assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{roots:?}");
    }

    /// Escapes, comments, the old keys and records that aren't folders.
    #[test]
    fn steam_s_library_list_is_read_as_the_file_is_written() {
        let p = PathBuf::from;
        // CRLF, blanks before a line, a trailing comment, a key in capitals.
        let crlf = "\"libraryfolders\"\r\n{\r\n  \"0\"\r\n  {\r\n    \"PATH\"  \"/a\" // here\r\n  }\r\n}\r\n";
        assert_eq!(steam_libraries(crlf), [p("/a")]);
        // A commented-out `path`, a `path` that isn't a line's key, no
        // value, an empty one, one never closed.
        let none = "// \"path\" \"/x\"\n\"label\" \"path\" \"/y\"\n\"path\"\n\"path\" {\n\
                    \"path\" \"\"\n\"path\" \"/unclosed\n\"x\" \"path\" \"/z\"\n";
        assert!(steam_libraries(none).is_empty(), "{:?}", steam_libraries(none));
        // An escaped quote doesn't end a value; a doubled backslash is one.
        let quoted = r#""path" "/mnt/say \"hi\" there"
"path" "E:\\Steam Games\\x"
"#;
        assert_eq!(steam_libraries(quoted), [p("/mnt/say \"hi\" there"), p(r"E:\Steam Games\x")]);
        // Old numbered keys hold a folder; an app's size (no slash) is none.
        let old = "\"1\" \"D:\\\\Lib\"\n\"2\" \"/mnt/lib\"\n\"704450\" \"123\"\n\"1a\" \"/no\"\n";
        assert_eq!(steam_libraries(old), [p(r"D:\Lib"), p("/mnt/lib")]);
        // Binary noise, cut-off lines, an empty file, a NUL: no panic, no folder.
        let noise: [&[u8]; 5] =
            [b"\"\xFF\x00\"", b"\"", b"\"path\" \"\\", b"", b"\"path\" \"/a\x00b\"\n"];
        for noise in noise {
            assert!(steam_libraries(noise).is_empty(), "{noise:?}");
        }
    }

    /// Bytes that aren't UTF-8 in the list: in a label they cost nothing,
    /// in a folder's name they are the folder's own bytes.
    #[cfg(unix)]
    #[test]
    fn steam_s_library_list_with_bytes_that_are_not_utf_8() {
        use std::os::unix::ffi::OsStrExt;
        let vdf = b"\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"/mnt/a\"\n\
                    \t\t\"label\"\t\t\"Caf\xE9 \xFF\"\n\t}\n\t\"1\"\n\t{\n\
                    \t\t\"path\"\t\t\"/mnt/Jos\xE9/Steam\"\n\t\t\"label\"\t\t\"\"\n\t}\n}\n";
        let found = steam_libraries(vdf);
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(found[0], PathBuf::from("/mnt/a"));
        assert_eq!(found[1].as_os_str().as_bytes(), b"/mnt/Jos\xE9/Steam");
        // And the game is looked for in it, as read from the file.
        let read = |_: &Path| Some(vdf.to_vec());
        let env = |name: &str| (name == "HOME").then(|| "/home/me".into());
        let registry = Vec::new;
        let probe = Probe { os: "linux", env: &env, read: &read, registry: &registry };
        let roots = candidate_roots(&probe, false);
        let want = b"/mnt/Jos\xE9/Steam/steamapps/common/Neverwinter Nights";
        assert!(roots.iter().any(|r| r.as_os_str().as_bytes() == want), "{roots:?}");
    }

    /// Where paths are Unicode, a folder that isn't UTF-8 is left out, not
    /// changed into another.
    #[cfg(not(unix))]
    #[test]
    fn steam_s_library_list_leaves_out_a_folder_that_is_not_utf_8() {
        let vdf = b"\"path\" \"C:\\\\Jos\xE9\"\n\"path\" \"C:\\\\ok\"\n";
        assert_eq!(steam_libraries(vdf), [PathBuf::from(r"C:\ok")]);
    }

    /// Beamdog's client: the game in each library its settings list, the
    /// stable release before the development one; without its settings,
    /// in its usual library.
    #[test]
    fn beamdog_s_libraries_are_looked_in() {
        let settings = r#"{"folders": ["D:\\Games\\Beamdog Library", "/mnt/bd"], "other": 1}"#;
        let home = Path::new("/home/me");
        let settings = settings.as_bytes();
        assert_eq!(
            beamdog_roots(Some(settings), Some(home)),
            [
                PathBuf::from("D:\\Games\\Beamdog Library").join("00785"),
                PathBuf::from("/mnt/bd/00785"),
                PathBuf::from("D:\\Games\\Beamdog Library").join("00829"),
                PathBuf::from("/mnt/bd/00829"),
            ]
        );
        let usual = [home.join("Beamdog Library/00785"), home.join("Beamdog Library/00829")];
        assert_eq!(beamdog_roots(None, Some(home)), usual);
        assert_eq!(beamdog_roots(Some(b"not json"), Some(home)), usual);
        assert_eq!(beamdog_roots(Some(br#"{"folders": []}"#), Some(home)), usual);
        assert!(beamdog_roots(None, None).is_empty());
    }

    /// Settings written with a byte order mark are read (the one at the
    /// start, nothing else). The JSON still has to be valid UTF-8.
    #[test]
    fn beamdog_s_settings_with_a_byte_order_mark_are_read() {
        let home = Path::new("/home/me");
        let usual = [home.join("Beamdog Library/00785"), home.join("Beamdog Library/00829")];
        let mark = b"\xEF\xBB\xBF";
        let marked = [&mark[..], br#"{"folders": ["/mnt/bd"]}"#].concat();
        let want = [PathBuf::from("/mnt/bd/00785"), PathBuf::from("/mnt/bd/00829")];
        assert_eq!(beamdog_roots(Some(&marked), Some(home)), want);
        // A second mark, or one after a blank, is not the file's mark.
        assert_eq!(beamdog_roots(Some(&[&mark[..], &marked].concat()), Some(home)), usual);
        assert_eq!(beamdog_roots(Some(&[&b" "[..], &marked].concat()), Some(home)), usual);
        // U+FFFD written as such is a real file name character.
        let valid = br#"{"folders": ["/mnt/\ufffd"]}"#;
        assert_eq!(beamdog_roots(Some(valid), Some(home))[0], Path::new("/mnt/�/00785"));
        let only = b"{\"folders\": [\"/mnt/\xFF\"]}";
        assert_eq!(beamdog_roots(Some(only), Some(home)), usual);
        // Not an object, a bad `folders`, a lone mark, nothing: no panic.
        let bad: [&[u8]; 5] = [mark, b"", b"[]", b"{\"folders\": 3}", b"{\"folders\": [1, null]}"];
        for bad in bad {
            assert_eq!(beamdog_roots(Some(bad), Some(home)), usual, "{bad:?}");
        }
    }

    /// Steam's folder from `reg query`'s output, spaces in it kept.
    #[test]
    fn the_registry_s_steam_folder_is_read() {
        let out = "\r\nHKEY_CURRENT_USER\\Software\\Valve\\Steam\r\n    SteamPath    REG_SZ    \
                   e:/my games/steam\r\n\r\n";
        assert_eq!(reg_value(out, "SteamPath").as_deref(), Some("e:/my games/steam"));
        let machine = "HKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node\\Valve\\Steam\n    InstallPath    \
                       REG_SZ    E:\\Steam\n";
        assert_eq!(reg_value(machine, "InstallPath").as_deref(), Some("E:\\Steam"));
        assert_eq!(reg_value(machine, "SteamPath"), None);
        assert_eq!(reg_value("ERROR: The system was unable to find the key", "SteamPath"), None);
        assert!(steam_from_registry().is_empty() || cfg!(windows));
    }

    /// This machine's registry asked (run by hand on Windows, or under
    /// Wine with `wine reg add HKCU\Software\Valve\Steam /v SteamPath /t
    /// REG_SZ /d "c:/my games/steam"`): `MG_STEAM_EXPECTED` is what it
    /// should find first.
    #[test]
    #[ignore]
    fn steam_folder_from_this_machine_s_registry() {
        let found = steam_from_registry();
        eprintln!("{found:?}");
        if let Some(expected) = env::var_os("MG_STEAM_EXPECTED") {
            assert_eq!(found.first(), Some(&PathBuf::from(expected)));
        }
    }

    /// A Steam install's Workshop items are read when asked for: their
    /// overrides under the user's own, their haks found by name.
    #[test]
    fn workshop_items_are_read_when_asked_for() {
        let lib = mg_testkit::scratch_dir("moonglow-workshop-test");
        let _ = std::fs::remove_dir_all(&lib);
        let root = lib.join("steamapps/common/Neverwinter Nights");
        let item = lib.join("steamapps/workshop/content/704450/123");
        let user = lib.join("user");
        for d in [root.join("data"), item.join("override"), item.join("hak"), user.join("override")]
        {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(item.join("override/mg_ws.2da"), "workshop").unwrap();
        std::fs::write(item.join("override/mg_both.2da"), "workshop").unwrap();
        std::fs::write(user.join("override/mg_both.2da"), "user").unwrap();
        std::fs::write(item.join("hak/mg_ws_hak.hak"), "").unwrap();
        // Its portraits, ambient sounds and music: under the user's, over
        // the install's.
        for (sub, name, ext) in [
            ("portraits", "po_mgws_m", mg_core::ResType::TGA),
            ("ambient", "al_mg_ws", mg_core::ResType::WAV),
            ("music", "mus_mg_ws", mg_core::ResType::BMU),
        ] {
            std::fs::create_dir_all(item.join(sub)).unwrap();
            let file = format!("{name}.{}", ext.extension().unwrap());
            std::fs::write(item.join(sub).join(file), sub).unwrap();
        }
        std::fs::create_dir_all(user.join("portraits")).unwrap();
        std::fs::write(user.join("portraits/po_mgws_m.tga"), "user").unwrap();
        let key = |n: &str| crate::ResKey::parse(n, mg_core::ResType::TWODA).unwrap();
        let mut install = GameInstall::new(&root, Some(user.clone()), "en");
        let without = ResMan::for_game(&install).unwrap();
        assert!(!without.contains(&key("mg_ws")));
        assert!(install.workshop_items().is_empty());
        install.workshop = true;
        let with = ResMan::for_game(&install).unwrap();
        assert_eq!(&*with.get(&key("mg_ws")).unwrap(), b"workshop");
        assert_eq!(&*with.get(&key("mg_both")).unwrap(), b"user", "the user's own comes first");
        assert!(install.hak_dirs().contains(&item.join("hak")));
        let res = |n: &str, t| crate::ResKey::parse(n, t).unwrap();
        let (tga, wav, bmu) = (mg_core::ResType::TGA, mg_core::ResType::WAV, mg_core::ResType::BMU);
        assert_eq!(&*with.get(&res("po_mgws_m", tga)).unwrap(), b"user", "the user's portrait");
        assert_eq!(&*with.get(&res("al_mg_ws", wav)).unwrap(), b"ambient");
        assert_eq!(&*with.get(&res("mus_mg_ws", bmu)).unwrap(), b"music");
        assert_eq!(with.origin(&res("mus_mg_ws", bmu)), Some("workshop:123"));
        std::fs::remove_file(user.join("portraits/po_mgws_m.tga")).unwrap();
        let with = ResMan::for_game(&install).unwrap();
        assert_eq!(&*with.get(&res("po_mgws_m", tga)).unwrap(), b"portraits");
        assert!(!without.contains(&res("mus_mg_ws", bmu)));
        // Not for a game outside a Steam library.
        let elsewhere = GameInstall { root: lib.join("game"), ..install };
        assert!(elsewhere.workshop_items().is_empty());
        let _ = std::fs::remove_dir_all(&lib);
    }

    /// The user folders `nwn.ini` aliases are where the game finds them
    /// (a builder's report, Carcerian: haks and talk tables kept with the
    /// original game beside EE): haks, talk tables and `override/` read
    /// from there, an alias relative to the user directory within it,
    /// any case of the key; a folder it doesn't name is the user
    /// directory's own.
    #[test]
    fn nwn_ini_s_aliases_name_the_user_s_folders() {
        let dir = mg_testkit::scratch_dir("moonglow-alias-test");
        let _ = std::fs::remove_dir_all(&dir);
        let (root, user, diamond) = (dir.join("game"), dir.join("user"), dir.join("Diamond"));
        for d in [root.join("data"), user.join("tlk"), diamond.join("hak"), diamond.join("tlk")] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::create_dir_all(user.join("mine/override")).unwrap();
        let mut w = mg_erf::ErfWriter::new(*b"HAK ");
        w.add(mg_core::ResRef::from_str("mg_cep").unwrap(), mg_core::ResType::TWODA, b"cep")
            .unwrap();
        std::fs::write(diamond.join("hak/cep2_top.hak"), w.to_bytes().unwrap()).unwrap();
        std::fs::write(diamond.join("tlk/cep.tlk"), b"TLK V3.0").unwrap();
        std::fs::write(user.join("mine/override/mg_over.2da"), "aliased").unwrap();
        std::fs::write(
            user.join("nwn.ini"),
            format!(
                "[Display Options]\nHAK=no\n[Alias]\nhak={}\nTlk={}\nOVERRIDE=mine/override\n\
                 MODULES=\n",
                diamond.join("hak").display(),
                diamond.join("tlk").display()
            ),
        )
        .unwrap();
        let install = GameInstall::new(&root, Some(user.clone()), "en");
        assert_eq!(install.user_hak_dir(), Some(diamond.join("hak")));
        assert_eq!(install.find_hak("cep2_top"), Some(diamond.join("hak/cep2_top.hak")));
        assert_eq!(install.tlk_names(), ["cep"]);
        assert_eq!(install.user_folder("override"), Some(user.join("mine/override")));
        assert_eq!(install.user_folder("modules"), Some(user.join("modules")), "an empty alias");
        assert_eq!(install.user_folder("portraits"), Some(user.join("portraits")), "none");
        let rm = ResMan::for_game(&install).unwrap();
        let key = |n: &str| crate::ResKey::parse(n, mg_core::ResType::TWODA).unwrap();
        assert_eq!(&*rm.get(&key("mg_over")).unwrap(), b"aliased");
        // Without nwn.ini, the user directory's own.
        std::fs::remove_file(user.join("nwn.ini")).unwrap();
        assert_eq!(install.user_hak_dir(), Some(user.join("hak")));
        assert_eq!(install.find_hak("cep2_top"), None);

        // A builder can link the hak folder itself, independently of nwn.ini.
        #[cfg(any(unix, windows))]
        {
            #[cfg(unix)]
            std::os::unix::fs::symlink("../Diamond/hak", user.join("hak")).unwrap();
            #[cfg(windows)]
            {
                // Exercise a junction even on runners allowed to create symbolic links.
                let made = std::process::Command::new("cmd.exe")
                    .current_dir(&dir)
                    .args(["/d", "/c", "mklink", "/J", r"user\hak", r"Diamond\hak"])
                    .output()
                    .unwrap();
                assert!(made.status.success(), "{made:?}");
            }
            let linked = |gi: &GameInstall| {
                assert_eq!(gi.hak_names(), ["cep2_top"]);
                let mut stack = ResMan::new();
                assert!(stack.add_haks(gi, &["cep2_top"]).unwrap().is_empty());
                assert_eq!(&*stack.get(&key("mg_cep")).unwrap(), b"cep");
            };
            linked(&install);
            std::fs::write(user.join("nwn.ini"), "[Alias]\nHAK=elsewhere\n").unwrap();
            assert_eq!(install.find_hak("cep2_top"), None);
            linked(&GameInstall { aliases: false, ..install });
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Under Proton or Wine the game writes Windows paths into `nwn.ini`
    /// (a builder's report: `C:\\users\\steamuser\\Documents\\…`, every hak
    /// not found): they are read through the Wine prefix the user folder
    /// is in, `C:` as its `drive_c` and another drive as its `dosdevices`
    /// link; a drive outside any prefix is left as the user folder's own
    /// folder. With the aliases off, the user folder's own folders.
    #[cfg(unix)]
    #[test]
    fn a_proton_prefix_s_windows_aliases_are_read_through_it() {
        let dir = mg_testkit::scratch_dir("moonglow-proton-test");
        let _ = std::fs::remove_dir_all(&dir);
        let pfx = dir.join("compatdata/704450/pfx");
        let user = pfx.join("drive_c/users/steamuser/Documents/Neverwinter Nights");
        let elsewhere = dir.join("games");
        for d in [user.join("hak"), user.join("tlk"), pfx.join("dosdevices"), elsewhere.join("tlk")]
        {
            std::fs::create_dir_all(d).unwrap();
        }
        std::os::unix::fs::symlink(&elsewhere, pfx.join("dosdevices/d:")).unwrap();
        std::fs::write(
            user.join("nwn.ini"),
            "[Alias]\r\nHAK=C:\\users\\steamuser\\Documents\\Neverwinter Nights\\hak\r\n\
             TLK=D:\\tlk\r\nOVERRIDE=Q:\\nowhere\\override\r\nPATCH=.\\patches\r\n",
        )
        .unwrap();
        let mut install = GameInstall::new(dir.join("game"), Some(user.clone()), "en");
        assert_eq!(install.user_hak_dir(), Some(user.join("hak")));
        assert_eq!(install.user_folder("tlk"), Some(pfx.join("dosdevices/d:/tlk")));
        assert_eq!(install.user_folder("override"), Some(user.join("override")), "no Q: drive");
        assert_eq!(install.user_folder("patch"), Some(user.join("patches")), "relative, slashed");
        install.aliases = false;
        assert_eq!(install.user_folder("tlk"), Some(user.join("tlk")), "the aliases off");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// userpatch.ini's haks are read when asked for, the highest number
    /// winning, from `nwn.ini`'s PATCH folder, over `override/`.
    #[test]
    fn userpatch_haks_are_read_when_asked_for() {
        let dir = mg_testkit::scratch_dir("moonglow-userpatch-test");
        let _ = std::fs::remove_dir_all(&dir);
        let root = dir.join("game");
        let user = dir.join("user");
        let patches = dir.join("elsewhere");
        for d in [root.join("data"), user.join("override"), user.join("patch"), patches.clone()] {
            std::fs::create_dir_all(d).unwrap();
        }
        let hak = |at: &Path, text: &str| {
            let mut w = mg_erf::ErfWriter::new(*b"HAK ");
            for n in ["mg_both", &format!("mg_{text}")] {
                w.add(
                    mg_core::ResRef::from_str(n).unwrap(),
                    mg_core::ResType::TWODA,
                    text.as_bytes(),
                )
                .unwrap();
            }
            std::fs::write(at, w.to_bytes().unwrap()).unwrap();
        };
        hak(&user.join("patch/low.hak"), "low");
        hak(&user.join("patch/high.hak"), "high");
        std::fs::write(user.join("override/mg_low.2da"), "override").unwrap();
        // Comments, blank lines, any case, the extension or none, a hak
        // that isn't there and another section's keys.
        std::fs::write(
            user.join("userpatch.ini"),
            "; mine\r\n[Other]\r\nPatchFile009=nope\r\n\r\n[PATCH]\r\nPatchFile000=low\r\n\
             patchfile002=high.hak\r\nPatchFile001=gone\r\n",
        )
        .unwrap();
        let key = |n: &str| crate::ResKey::parse(n, mg_core::ResType::TWODA).unwrap();
        let mut install = GameInstall::new(&root, Some(user.clone()), "en");
        assert!(install.userpatch_haks().is_empty(), "off unless asked for");
        assert!(!ResMan::for_game(&install).unwrap().contains(&key("mg_high")));
        install.userpatch = true;
        let names: Vec<_> =
            install.userpatch_haks().into_iter().map(|(n, p)| (n, p.is_some())).collect();
        assert_eq!(names, [("high".into(), true), ("gone".into(), false), ("low".into(), true)]);
        let rm = ResMan::for_game(&install).unwrap();
        assert_eq!(&*rm.get(&key("mg_both")).unwrap(), b"high", "the highest number wins");
        assert_eq!(&*rm.get(&key("mg_low")).unwrap(), b"low", "over override/");
        assert_eq!(rm.origin(&key("mg_high")), Some("userpatch:high"));
        // nwn.ini's PATCH alias names the folder.
        std::fs::rename(user.join("patch/high.hak"), patches.join("high.hak")).unwrap();
        std::fs::write(
            user.join("nwn.ini"),
            format!("[Alias]\nTLK=x\nPATCH={}\n[Game Options]\nPATCH=no\n", patches.display()),
        )
        .unwrap();
        let found: Vec<_> =
            install.userpatch_haks().into_iter().filter(|(_, p)| p.is_some()).collect();
        assert_eq!(found, [("high".into(), Some(patches.join("high.hak")))]);
        // A name's bytes are its file's, as a module's hak's are: on Linux
        // `se\xF1or` is the file with the byte 0xF1, not the one named in
        // UTF-8; and a name with a folder in it is no file's. Linux only:
        // macOS refuses a file name that isn't UTF-8 ("Illegal byte
        // sequence"), Windows names are UTF-16.
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::ffi::OsStrExt;
            let byte = patches.join(std::ffi::OsStr::from_bytes(b"se\xF1or.hak"));
            hak(&byte, "byte");
            hak(&dir.join("outside.hak"), "outside");
            std::fs::write(
                user.join("userpatch.ini"),
                b"[Patch]\nPatchFile000=se\xF1or\nPatchFile001=../outside\n",
            )
            .unwrap();
            let found = install.userpatch_haks();
            assert_eq!(
                found,
                [("../outside".to_string(), None), ("se\u{f1}or".to_string(), Some(byte))]
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
