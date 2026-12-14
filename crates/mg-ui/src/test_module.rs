//! Build › Test Module (F9), as Aurora's: saves the module, then starts the
//! game on it (`nwmain -userdirectory <dir> +TestNewModule <module>`): the
//! first local-vault character, at the start location. The game finds the
//! module by name in the user directory's `modules` folder, so the module
//! must be saved there.

use mg_module::links::{link_dir, link_file};
use std::path::{Path, PathBuf};
use std::process::Command;

pub mod local;
pub use local::{Character, Join, LocalPlan, LocalRun, Progress};

/// The game client of the install at `root`, for this platform.
pub fn client_binary(root: &Path) -> Option<PathBuf> {
    let rel = if cfg!(target_os = "linux") {
        if cfg!(target_arch = "aarch64") {
            "bin/linux-arm64/nwmain-linux"
        } else {
            "bin/linux-x86/nwmain-linux"
        }
    } else if cfg!(target_os = "macos") {
        "bin/macos/nwmain.app/Contents/MacOS/nwmain"
    } else {
        "bin/win32/nwmain.exe"
    };
    Some(root.join(rel)).filter(|p| p.is_file())
}

/// The module's name for `+TestNewModule`, if `module` (a `.mod` file or a
/// module folder) is in the game's modules folder `modules` (the user
/// directory's, or the one `nwn.ini` aliases: `GameInstall::user_folder`).
pub fn module_name(modules: &Path, module: &Path) -> Option<String> {
    let folder = module.parent()?;
    let same = |a: &Path, b: &Path| {
        a.canonicalize().ok().zip(b.canonicalize().ok()).is_some_and(|(a, b)| a == b)
    };
    if !same(folder, modules) {
        return None;
    }
    // A module folder can itself have a name such as Castle.mod.
    let is_mod =
        module.extension().is_some_and(|e| e.eq_ignore_ascii_case("mod")) && !module.is_dir();
    let name = if is_mod { module.file_stem()? } else { module.file_name()? };
    Some(name.to_string_lossy().into_owned())
}

/// The game's number on Steam.
const STEAM_APP: &str = "704450";

/// The environment variables that tell a Steam copy of the game it is
/// Steam's.
const STEAM_VARS: [&str; 2] = ["SteamAppId", "SteamGameId"];

/// Whether the client is a Steam copy of the game: in a Steam library's
/// `steamapps` (`SteamApps` in older Windows libraries).
pub fn steam_copy(client: &Path) -> bool {
    client.ancestors().any(|a| a.file_name().is_some_and(|n| n.eq_ignore_ascii_case("steamapps")))
}

/// The command Test Module runs: the client, from its own folder. The game
/// starts the module with the first character of the list
/// (`+TestNewModule`, as Aurora's F9 does), or, with `choose`, shows its
/// character selection for the module (`+LoadNewModule`). With `steam`, a
/// Steam copy is told it is Steam's: Moonglow then reads the Workshop's
/// content too (Options › Folders' Read Steam Workshop content,
/// [`crate::Settings::test_through_steam`]).
pub fn command(client: &Path, user_dir: &Path, module: &str, choose: bool, steam: bool) -> Command {
    let mut c = client_command(client, user_dir, steam);
    let how = if choose { "+LoadNewModule" } else { "+TestNewModule" };
    c.arg(how).arg(module);
    c
}

/// The client from its own folder, given its user directory, and told
/// whether it is Steam's ([`command`]).
fn client_command(client: &Path, user_dir: &Path, steam: bool) -> Command {
    let mut c = Command::new(client);
    if let Some(dir) = client.parent() {
        c.current_dir(dir);
    }
    c.arg("-userdirectory").arg(user_dir);
    // A Steam copy told which game it is reaches Steam when Steam is
    // running and is expected to load what Steam brings it (the Workshop
    // items subscribed to: overrides of the game's textures, materials),
    // as when started from Steam. Started without the app ID (as Aurora
    // starts it) it is expected to run without Steam's Workshop content,
    // so that the test is nearer what Moonglow's views show (a builder's
    // report of 2026-11-22; the owner's ruling). Not tried with Steam
    // running: the client here only ever runs with Steam hidden. Only the
    // two variables are taken away: what else a Moonglow started from
    // Steam inherits (the overlay's LD_PRELOAD) is passed on.
    // (That the client has no relaunch through Steam rests on reading the
    // binaries' strings, not on a run: they load Steam's library
    // themselves and name no RestartAppIfNecessary. A bare start is how
    // the tests here run the Steam copy, Steam hidden.)
    if steam_copy(client) {
        if steam {
            for var in STEAM_VARS {
                c.env(var, STEAM_APP);
            }
        } else {
            // (Not passed on from Moonglow's own, where Steam started it.)
            for var in STEAM_VARS {
                c.env_remove(var);
            }
        }
    }
    c
}

/// The game joining a server for a test (Options › Test Module's Then
/// start the game): the client, from its own folder, with `+connect` (and
/// `+password` where the server has one). The game shows the server's
/// character list. `steam` as for [`command`].
pub fn join_command(
    client: &Path,
    user_dir: &Path,
    address: &str,
    password: &str,
    steam: bool,
) -> Command {
    let mut c = client_command(client, user_dir, steam);
    c.arg("+connect").arg(address);
    if !password.is_empty() {
        c.arg("+password").arg(password);
    }
    c
}

/// How the game joins Test Module's local server: with `chosen`, the
/// project's character, where Options › Test Module's quick start is `on`
/// and the file is there, else at the character list; and what the Log
/// says of it (with the quick start on).
pub fn quick_start_join(on: bool, chosen: Option<&Path>) -> (Join, Option<(crate::Level, String)>) {
    use crate::Level;
    if !on {
        return (Join::CharacterList, None);
    }
    let said = match chosen {
        Some(bic) if bic.is_file() => {
            let text = format!(
                "Test Module: joining with {} (confirm it once on the character list)",
                bic.display()
            );
            return (
                Join::QuickStart(Character::Bic(bic.to_path_buf())),
                Some((Level::Info, text)),
            );
        }
        Some(bic) => (
            Level::Warning,
            format!(
                "Test Module: the quick start's character {} is gone: the game shows your own \
                 characters",
                bic.display()
            ),
        ),
        None => (
            Level::Info,
            "Test Module: no character chosen for the quick start (Options › Test Module): the \
             game shows your own characters"
                .into(),
        ),
    };
    (Join::CharacterList, Some(said))
}

/// The player's own characters, for the quick start's character: each
/// `.bic` of the user folder's `localvault` (read, never written) with the
/// name it carries (first and last, in English), else its file's name;
/// in the order of their names.
pub fn local_characters(user_dir: &Path) -> Vec<(String, PathBuf)> {
    use mg_core::lang::{Gender, Language};
    let Ok(entries) = std::fs::read_dir(user_dir.join("localvault")) else { return Vec::new() };
    let mut found: Vec<(String, PathBuf)> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("bic")))
        .map(|path| {
            let gff = std::fs::read(&path).ok().and_then(|b| mg_gff::Gff::read(&b).ok());
            let part = |label: &str| {
                let text =
                    gff.as_ref()?.root.locstring(label)?.text(Language::ENGLISH, Gender::Male)?;
                Some(text.trim().to_string()).filter(|t| !t.is_empty())
            };
            let name =
                [part("FirstName"), part("LastName")].into_iter().flatten().collect::<Vec<_>>();
            let name = match name.is_empty() {
                true => path.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
                false => name.join(" "),
            };
            (name, path)
        })
        .collect();
    found.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()).then(a.1.cmp(&b.1)));
    found
}

/// Options › Test Module's address of the server the game joins, when none
/// is typed: the game's own port on this machine.
pub const DEFAULT_ADDRESS: &str = "127.0.0.1:5121";

/// Options › Test Module's command with `{module_path}` and
/// `{module_name}` filled in, as they are: a builder whose module's path
/// may have spaces puts quotes around it, as the shell wants.
pub fn fill_in(line: &str, module_path: &Path, module_name: &str) -> String {
    line.replace("{module_path}", &module_path.display().to_string())
        .replace("{module_name}", module_name)
}

/// The log's line for a test of a Steam copy of the game, which says
/// whether it was started through Steam and why; none for
/// another copy (GOG's, Beamdog's), where Steam has no part.
pub fn steam_line(client: &Path, steam: bool) -> Option<&'static str> {
    if !steam_copy(client) {
        return None;
    }
    Some(if steam {
        "Test Module: started through Steam, as Read Steam Workshop content is on \
         (Options › Folders)."
    } else {
        "Test Module: started without Steam, as Read Steam Workshop content is off \
         (Options › Folders)."
    })
}

/// The module Test From Here writes into the modules folder (and replaces
/// each time).
pub const FROM_HERE: &str = "moonglow-test";

/// Lets a program Moonglow started run on its own: a thread waits for it
/// to end, so that the system forgets it then. (A program its parent never
/// waits for stays listed, as a "defunct" process, until the parent ends:
/// the game, after Test Module, for as long as Moonglow ran.)
pub(crate) fn let_run(mut child: std::process::Child) {
    std::thread::spawn(move || {
        let _ = child.wait();
    });
}

/// The games started for a test that are still running, by process id.
static GAMES: std::sync::Mutex<Vec<u32>> = std::sync::Mutex::new(Vec::new());

/// [`let_run`] for the game started for a test: known while it runs.
pub(crate) fn let_game_run(mut child: std::process::Child) {
    let pid = child.id();
    GAMES.lock().unwrap_or_else(|e| e.into_inner()).push(pid);
    std::thread::spawn(move || {
        let _ = child.wait();
        GAMES.lock().unwrap_or_else(|e| e.into_inner()).retain(|p| *p != pid);
    });
}

/// Whether a game Moonglow started for a test is still running. A second
/// test would write the test module under it (Test From Here writes it
/// anew each time), and the game then reports a corrupt module.
/// (Public for the UI tests: a stand-in game that ends at once is known
/// until its wait is over.)
pub fn game_running() -> bool {
    !GAMES.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

/// The game client's program names, on the three systems.
pub(crate) const CLIENT_NAMES: [&str; 3] = ["nwmain-linux", "nwmain", "nwmain.exe"];

/// A program running on this machine, found by its name ([`running`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Running {
    pub pid: u32,
    /// Its arguments, where the system tells another program's (Linux and
    /// macOS; not Windows).
    pub args: Option<Vec<String>>,
}

impl Running {
    /// Whether it was started on the module `name` (`+TestNewModule` or
    /// `+LoadNewModule` and the name, as a test starts the game); `None`
    /// where its arguments are not known.
    pub(crate) fn plays(&self, name: &str) -> Option<bool> {
        let args = self.args.as_ref()?;
        let start = |a: &str| a == "+TestNewModule" || a == "+LoadNewModule";
        if args.windows(2).any(|w| start(&w[0]) && w[1].eq_ignore_ascii_case(name)) {
            return Some(true);
        }
        // (macOS's `ps` gives the command line as one, its arguments by
        // spaces, a name's own spaces too: the name then ends it, or is
        // followed by another option.)
        let line = args.join(" ").to_lowercase();
        let name = name.to_lowercase();
        let plays = ["+testnewmodule ", "+loadnewmodule "].iter().any(|start| {
            line.match_indices(start).any(|(at, _)| {
                let rest = &line[at + start.len()..];
                rest.strip_prefix(name.as_str())
                    .is_some_and(|r| r.is_empty() || r.starts_with(" +") || r.starts_with(" -"))
            })
        });
        Some(plays)
    }
}

/// How long the system's own tool that lists what runs (`ps`, `tasklist`)
/// is waited for: `mg_core::process::output_within` stops it then.
#[cfg(any(target_os = "macos", windows))]
const SYSTEM_TOOL: std::time::Duration = std::time::Duration::from_secs(10);

/// The programs running whose name is one of `names` (case aside), as the
/// system lists them; read only: nothing is ever stopped (the user may be
/// playing). Empty where the list can't be read.
pub(crate) fn running(names: &[&str]) -> Vec<Running> {
    let named = |n: &str| names.iter().any(|m| m.eq_ignore_ascii_case(n));
    let mut out = Vec::new();
    #[cfg(target_os = "linux")]
    {
        let Ok(entries) = std::fs::read_dir("/proc") else { return out };
        for e in entries.flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else {
                continue;
            };
            // (By the program's file, or by the name it was started by,
            // `comm`, cut at 15 bytes: a link's.)
            let exe = std::fs::read_link(e.path().join("exe")).ok();
            let exe = exe.as_deref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy());
            let comm = std::fs::read_to_string(e.path().join("comm")).unwrap_or_default();
            if !exe.is_some_and(|n| named(n.trim_end_matches(" (deleted)")))
                && !named(comm.trim_end())
            {
                continue;
            }
            let args = std::fs::read(e.path().join("cmdline")).ok().map(|b| {
                b.split(|c| *c == 0)
                    .filter(|a| !a.is_empty())
                    .map(|a| String::from_utf8_lossy(a).into_owned())
                    .collect()
            });
            out.push(Running { pid, args });
        }
    }
    #[cfg(target_os = "macos")]
    {
        // (`ps`'s accounting name, the program's own without its path,
        // which has spaces: `Neverwinter Nights`; then its command line.)
        // (Within a time: one that hangs held the window.)
        let mut ps = Command::new("ps");
        ps.args(["-ax", "-o", "pid=,ucomm=,args="]);
        let Ok(ps) = mg_core::process::output_within(&mut ps, SYSTEM_TOOL) else {
            return out;
        };
        for line in String::from_utf8_lossy(&ps.stdout).lines() {
            if let Some((pid, name, args)) = ps_line(line)
                && named(name)
            {
                out.push(Running { pid, args: Some(vec![args.to_string()]) });
            }
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // (No console window flashing up for it.)
        const NO_WINDOW: u32 = 0x0800_0000;
        // (Within a time: one that hangs held the window.)
        let mut list = Command::new("tasklist");
        list.args(["/FO", "CSV", "/NH"]).creation_flags(NO_WINDOW);
        let Ok(list) = mg_core::process::output_within(&mut list, SYSTEM_TOOL) else {
            return out;
        };
        for line in String::from_utf8_lossy(&list.stdout).lines() {
            let cells: Vec<&str> = line.split("\",\"").map(|c| c.trim_matches('"')).collect();
            if let [name, pid, ..] = cells[..]
                && named(name)
                && let Ok(pid) = pid.parse()
            {
                out.push(Running { pid, args: None });
            }
        }
    }
    let _ = &named;
    out
}

/// A line of `ps -o pid=,ucomm=,args=`: the process, its name and its
/// command line, the columns padded with spaces.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn ps_line(line: &str) -> Option<(u32, &str, &str)> {
    let word = |s: &str| -> (usize, usize) {
        let start = s.len() - s.trim_start().len();
        let end = s[start..].find(char::is_whitespace).map_or(s.len(), |e| start + e);
        (start, end)
    };
    let (a, b) = word(line);
    let pid = line[a..b].parse().ok()?;
    let rest = &line[b..];
    let (c, d) = word(rest);
    (c < d).then(|| (pid, &rest[c..d], rest[d..].trim()))
}

/// The game clients running that Moonglow did not start for a test (one
/// the user started, or one left by an earlier session of Moonglow).
pub(crate) fn other_games() -> Vec<Running> {
    let own = GAMES.lock().unwrap_or_else(|e| e.into_inner()).clone();
    running(&CLIENT_NAMES).into_iter().filter(|g| !own.contains(&g.pid)).collect()
}

/// The folder in Moonglow's cache that Test Module gives the game as its
/// user directory for a module whose haks come from NWSync
/// ([`content_user_dir`]).
pub const CONTENT_USER_DIR: &str = "test-user";

/// What the Status Bar calls the writing of a module's haks from its
/// NWSync content for Test Module.
pub const WRITE_TITLE: &str = "Write Haks from NWSync";

/// Whether there is anything at `path`, a link that leads nowhere
/// included.
fn is_there(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// What goes into the content user directory's `hak` and `tlk` folders:
/// file names (`pw_parts.hak`) and the files they are.
#[derive(Debug, Clone, Default)]
pub struct Content {
    pub haks: Vec<(std::ffi::OsString, PathBuf)>,
    pub tlks: Vec<(std::ffi::OsString, PathBuf)>,
}

/// Test Module's user directory for a module whose project names an
/// NWSync server: its haks (and talk table) written from that content
/// into Moonglow's cache ([`mg_module::nwsync_content::write_haks`]),
/// and `dir` made the player's folder `real` with them
/// ([`content_user_dir`]). What to say of the haks.
pub fn with_content(
    module: &mg_module::Module,
    install: &mg_resman::GameInstall,
    real: &Path,
    dir: &Path,
    o: &mg_module::nwsync_content::WriteOptions<'_>,
) -> Result<String, String> {
    let files = (module.write_nwsync_haks(install, o))
        .unwrap_or_else(|| Err("the project names no NWSync server".into()))?;
    let content = content_of(module, install, &files);
    content_user_dir(real, dir, &content)?;
    // (And the files on disk used over the manifest, by the rule.)
    Ok(std::iter::once(files.summary()).chain(files.notes()).collect::<Vec<_>>().join("\n"))
}

/// What the content user directory's `hak` and `tlk` hold for a module:
/// its haks from NWSync, and those of the player's `hak` folder it lists
/// besides; its talk table from NWSync, else the player's. (The game
/// finds what is in its own folders and the Workshop's itself.)
pub fn content_of(
    module: &mg_module::Module,
    install: &mg_resman::GameInstall,
    files: &mg_module::nwsync_content::HakFiles,
) -> Content {
    let mut content = Content::default();
    let user_haks = install.user_folder("hak");
    for hak in module.haks().unwrap_or_default() {
        let Some(file) = mg_resman::named_file(&hak, "hak") else { continue };
        if let Some(w) = files.hak(&hak) {
            content.haks.push((file, w.path.clone()));
        } else if let Some(found) = install.find_hak(&hak)
            && user_haks.as_ref().is_some_and(|u| found.starts_with(u))
        {
            content.haks.push((file, found));
        }
    }
    // (The feminine table from where the table comes from.)
    if let Some((name, path)) = &files.tlk {
        content.tlks.push((name.into(), path.clone()));
        if let Some((name, path)) = &files.tlk_f {
            content.tlks.push((name.into(), path.clone()));
        }
    } else if let Some(tlk) = module.custom_tlk().ok().flatten()
        && let Some(dir) = install.user_folder("tlk")
    {
        for name in [tlk.clone(), mg_module::talk::feminine(&tlk)] {
            if let Some(file) = mg_resman::named_file(&name, "tlk")
                && dir.join(&file).is_file()
            {
                content.tlks.push((file.clone(), dir.join(file)));
            }
        }
    }
    content
}

/// Makes `dir` a user directory for the game that is the player's own
/// (`real`) but for its `hak` and `tlk` folders, which hold `content`:
/// each thing of the player's folder is linked from it (so the game
/// reads and writes the player's characters, settings, modules and logs
/// as on any test), and `hak` and `tlk` are folders of `dir`'s own with
/// links to the content's files. `nwn.ini` is copied without its `HAK`
/// and `TLK` aliases (the game would look for haks where they lead).
/// Nothing of the player's folder is written. Each run makes again the
/// link (or, on Windows without one, the copy) of each of the player's
/// files: a copy kept would never follow the player's file again. A
/// folder's link made before is kept, and what the game made in `dir`
/// that the player's folder has no entry of stays.
///
/// The game can't read NWSync on a module of its own, and Moonglow
/// never writes into the player's `hak` folder.
pub fn content_user_dir(real: &Path, dir: &Path, content: &Content) -> Result<(), String> {
    let err = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    std::fs::create_dir_all(dir).map_err(|e| err(dir, e))?;
    let own = |name: &std::ffi::OsStr| {
        let n = name.to_string_lossy().to_ascii_lowercase();
        matches!(n.as_str(), "hak" | "tlk" | "nwn.ini")
    };
    for entry in std::fs::read_dir(real).map_err(|e| err(real, e))?.flatten() {
        let name = entry.file_name();
        let to = dir.join(&name);
        if own(&name) {
            continue;
        }
        let from = entry.path();
        if from.is_dir() {
            // (A folder's link, or a folder the game made before the
            // player had one, kept.)
            if !is_there(&to) {
                link_dir(&from, &to).map_err(|e| err(&to, e))?;
            }
            continue;
        }
        // (A file's link, hard link or copy, made by the run before: made
        // again. Only `dir`'s own entry is removed, never the player's
        // file; a folder there of the game's making is left alone.)
        if std::fs::symlink_metadata(&to).is_ok_and(|m| !m.is_dir()) {
            std::fs::remove_file(&to).map_err(|e| err(&to, e))?;
        }
        if !is_there(&to) {
            link_file(&from, &to).map_err(|e| err(&to, e))?;
        }
    }
    // nwn.ini, without the aliases of the folders that are dir's own.
    let ini = real.join("nwn.ini");
    if let Ok(text) = std::fs::read_to_string(&ini) {
        let mut section = String::new();
        let kept: Vec<&str> = text
            .lines()
            .filter(|line| {
                let t = line.trim();
                if t.starts_with('[') {
                    section = t.to_ascii_lowercase();
                    return true;
                }
                let key = t.split('=').next().unwrap_or("").trim().to_ascii_lowercase();
                !(section == "[alias]" && (key == "hak" || key == "tlk"))
            })
            .collect();
        let to = dir.join("nwn.ini");
        let _ = std::fs::remove_file(&to);
        std::fs::write(&to, kept.join("\n") + "\n").map_err(|e| err(&to, e))?;
    }
    for (sub, files) in [("hak", &content.haks), ("tlk", &content.tlks)] {
        let folder = dir.join(sub);
        // (A link left from before is taken away; a folder is made.)
        if std::fs::symlink_metadata(&folder).is_ok_and(|m| !m.is_dir()) {
            std::fs::remove_file(&folder).map_err(|e| err(&folder, e))?;
        }
        std::fs::create_dir_all(&folder).map_err(|e| err(&folder, e))?;
        // (What the last test linked: links and copies of Moonglow's, never
        // a folder.)
        for old in std::fs::read_dir(&folder).map_err(|e| err(&folder, e))?.flatten() {
            if old.file_type().is_ok_and(|t| !t.is_dir()) {
                let _ = std::fs::remove_file(old.path());
            }
        }
        for (name, from) in files {
            let to = folder.join(name);
            link_file(from, &to).map_err(|e| err(&to, e))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GitHub issue 52: the command's module filled in as it is, each time
    /// it is named.
    #[test]
    fn a_test_command_has_its_module_filled_in() {
        let path = Path::new("/home/b/My Modules/Ravenloft.mod");
        let line = "wsl.exe -- bash -lc \"~/start.sh '{module_path}' {module_name} {module_name}\"";
        assert_eq!(
            fill_in(line, path, "Ravenloft"),
            "wsl.exe -- bash -lc \"~/start.sh '/home/b/My Modules/Ravenloft.mod' Ravenloft \
             Ravenloft\""
        );
        assert_eq!(fill_in("run {other}", path, "R"), "run {other}", "only the two");
    }

    /// The quick start's characters: the localvault's `.bic`s by the names
    /// they carry, a file without one (or not a character at all) by its
    /// file's name, other files left out; none without a localvault.
    #[test]
    fn local_characters_are_listed_by_name() {
        use mg_core::lang::{Gender, Language};
        use mg_core::locstring::LocString;
        let dir = mg_testkit::scratch_dir("ui-local-characters");
        assert!(local_characters(&dir).is_empty());
        let vault = dir.join("localvault");
        std::fs::create_dir_all(&vault).unwrap();
        let bic = |first: &str, last: &str| {
            let mut g = mg_gff::Gff::new(*b"BIC ");
            let name = |t: &str| {
                mg_gff::Value::LocString(LocString::from_text(Language::ENGLISH, Gender::Male, t))
            };
            g.root.set("FirstName", name(first));
            g.root.set("LastName", name(last));
            g.to_bytes().unwrap()
        };
        std::fs::write(vault.join("zed.bic"), bic("Anya", "Vorn")).unwrap();
        std::fs::write(vault.join("bard.BIC"), bic("Mirela", "")).unwrap();
        std::fs::write(vault.join("broken.bic"), b"not a gff").unwrap();
        std::fs::write(vault.join("notes.txt"), b"x").unwrap();
        let names: Vec<_> = local_characters(&dir)
            .into_iter()
            .map(|(n, p)| (n, p.file_name().unwrap().to_string_lossy().into_owned()))
            .collect();
        assert_eq!(
            names,
            [
                ("Anya Vorn".into(), "zed.bic".into()),
                ("broken".into(), "broken.bic".into()),
                ("Mirela".into(), "bard.BIC".into()),
            ] as [(String, String); 3]
        );
    }

    /// The quick start's join: off, the list and nothing said; on, the
    /// character where its file is, else the list, said so.
    #[test]
    fn the_quick_start_joins_with_the_chosen_character() {
        use crate::Level;
        let dir = mg_testkit::scratch_dir("ui-quick-start-join");
        let bic = dir.join("hero.bic");
        std::fs::write(&bic, b"BIC V3.2").unwrap();
        assert_eq!(quick_start_join(false, Some(&bic)), (Join::CharacterList, None));
        let (join, said) = quick_start_join(true, Some(&bic));
        assert_eq!(join, Join::QuickStart(Character::Bic(bic.clone())));
        let (level, text) = said.unwrap();
        assert!(level == Level::Info && text.contains("confirm it once"), "{text}");
        let gone = dir.join("gone.bic");
        let (join, said) = quick_start_join(true, Some(&gone));
        assert_eq!(join, Join::CharacterList);
        assert_eq!(said.unwrap().0, Level::Warning);
        let (join, said) = quick_start_join(true, None);
        assert_eq!(join, Join::CharacterList);
        assert!(said.unwrap().1.contains("no character chosen"));
    }

    /// The game joining a test's server: its user directory, `+connect`,
    /// and `+password` only where there is one; no module; Steam told as
    /// for a test of its own.
    #[test]
    fn the_game_joins_a_server_with_connect() {
        let args = |c: &Command| {
            c.get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>()
        };
        let client = Path::new("/nwn/bin/linux-x86/nwmain-linux");
        let c = join_command(client, Path::new("/u"), "127.0.0.1:5121", "", false);
        assert_eq!(args(&c), ["-userdirectory", "/u", "+connect", "127.0.0.1:5121"]);
        assert_eq!(c.get_current_dir(), Some(Path::new("/nwn/bin/linux-x86")));
        let c = join_command(client, Path::new("/u"), "10.0.0.2:5122", "pw", false);
        assert_eq!(
            args(&c),
            ["-userdirectory", "/u", "+connect", "10.0.0.2:5122", "+password", "pw"]
        );
        // A Steam copy is told of Steam as for a test of its own.
        let steam =
            Path::new("/lib/steamapps/common/Neverwinter Nights/bin/linux-x86/nwmain-linux");
        let c = join_command(steam, Path::new("/u"), "127.0.0.1:5121", "pw", false);
        let removed = c.get_envs().filter(|(_, v)| v.is_none()).count();
        assert_eq!(removed, 2, "not started through Steam");
        assert_eq!(join_command(steam, Path::new("/u"), "a", "b", true).get_envs().count(), 2);
    }

    /// The content user directory: the player's folder linked thing by
    /// thing but for `hak` and `tlk`, which hold the content (and none of
    /// what was linked there before), `nwn.ini` without its hak and talk
    /// table aliases; the player's folder unchanged. On every system (CI
    /// runs it on Windows: junctions, hard links).
    #[test]
    fn a_content_user_directory() {
        let root = mg_testkit::scratch_dir("ui-content-user-dir");
        let real = root.join("real");
        for sub in ["localvault", "modules", "hak", "tlk"] {
            std::fs::create_dir_all(real.join(sub)).unwrap();
        }
        std::fs::write(real.join("localvault/me.bic"), b"me").unwrap();
        std::fs::write(real.join("hak/old.hak"), b"the player's").unwrap();
        std::fs::write(real.join("settings.tml"), b"x = 1").unwrap();
        std::fs::write(
            real.join("nwn.ini"),
            "[Alias]\nHAK=/elsewhere/hak\nMODULES=/m\ntlk = /t\n[Game Options]\nHak=keep\n",
        )
        .unwrap();
        let written = root.join("cache");
        std::fs::create_dir_all(&written).unwrap();
        std::fs::write(written.join("k1.hak"), b"from nwsync").unwrap();
        std::fs::write(written.join("t.tlk"), b"tlk").unwrap();
        let content = Content {
            haks: vec![("pw_parts.hak".into(), written.join("k1.hak"))],
            tlks: vec![("world.tlk".into(), written.join("t.tlk"))],
        };
        let dir = root.join("test-user");
        content_user_dir(&real, &dir, &content).unwrap();
        assert_eq!(std::fs::read(dir.join("localvault/me.bic")).unwrap(), b"me");
        // (A symbolic link; on Windows one or a junction, which Rust takes
        // for one too.)
        assert!(std::fs::symlink_metadata(dir.join("modules")).unwrap().is_symlink());
        assert_eq!(std::fs::read(dir.join("settings.tml")).unwrap(), b"x = 1");
        assert_eq!(std::fs::read(dir.join("hak/pw_parts.hak")).unwrap(), b"from nwsync");
        assert!(!dir.join("hak/old.hak").exists());
        assert_eq!(std::fs::read(dir.join("tlk/world.tlk")).unwrap(), b"tlk");
        let ini = std::fs::read_to_string(dir.join("nwn.ini")).unwrap();
        assert_eq!(ini, "[Alias]\nMODULES=/m\n[Game Options]\nHak=keep\n");
        // (What the game writes goes to the player's folder.)
        std::fs::write(dir.join("localvault/new.bic"), b"new").unwrap();
        assert!(real.join("localvault/new.bic").is_file());

        // Again, with other content: the last test's links gone.
        let content =
            Content { haks: vec![("other.hak".into(), written.join("k1.hak"))], tlks: vec![] };
        content_user_dir(&real, &dir, &content).unwrap();
        assert!(!is_there(&dir.join("hak/pw_parts.hak")));
        assert!(dir.join("hak/other.hak").is_file());
        assert!(!is_there(&dir.join("tlk/world.tlk")));
        // The player's folder as it was, the written files too.
        assert_eq!(std::fs::read(real.join("hak/old.hak")).unwrap(), b"the player's");
        assert!(written.join("k1.hak").is_file() && written.join("t.tlk").is_file());
        let mut names: Vec<_> =
            std::fs::read_dir(real.join("hak")).unwrap().flatten().map(|e| e.file_name()).collect();
        names.sort();
        assert_eq!(names, ["old.hak"]);
    }

    /// A file of the player's is linked again at every run: a copy of it
    /// (Windows, where a hard link fails across drives) or a link the
    /// game replaced follows the player's file, where it was kept frozen
    /// at the first test. `nwn.ini` is made again too. What the game made
    /// in the directory that the player has no entry of stays, and the
    /// player's folder is as it was.
    #[test]
    fn a_content_user_directory_follows_the_player_s_files() {
        let root = mg_testkit::scratch_dir("ui-content-user-dir-again");
        let real = root.join("real");
        std::fs::create_dir_all(real.join("localvault")).unwrap();
        std::fs::write(real.join("settings.tml"), b"x = 1").unwrap();
        std::fs::write(real.join("cdkey.ini"), b"key").unwrap();
        std::fs::write(real.join("nwn.ini"), "[Alias]\nHAK=/h\n[Game Options]\nA=1\n").unwrap();
        let dir = root.join("test-user");
        content_user_dir(&real, &dir, &Content::default()).unwrap();
        // (As a copy left by the run before: a file of the directory's own,
        // the player's as it was then.)
        std::fs::remove_file(dir.join("settings.tml")).unwrap();
        std::fs::write(dir.join("settings.tml"), b"x = 1").unwrap();
        // (What the game made of its own, and the options it saved.)
        std::fs::create_dir_all(dir.join("currentgame.0")).unwrap();
        std::fs::write(dir.join("currentgame.0/a.txt"), b"game").unwrap();
        std::fs::write(dir.join("game_made.txt"), b"game").unwrap();
        std::fs::write(dir.join("nwn.ini"), "[Game Options]\nA=2\n").unwrap();
        // The player changes their settings, and tests again.
        std::fs::write(real.join("settings.tml"), b"x = 2").unwrap();
        content_user_dir(&real, &dir, &Content::default()).unwrap();
        assert_eq!(std::fs::read(dir.join("settings.tml")).unwrap(), b"x = 2");
        assert_eq!(std::fs::read(dir.join("cdkey.ini")).unwrap(), b"key");
        let ini = std::fs::read_to_string(dir.join("nwn.ini")).unwrap();
        assert_eq!(ini, "[Alias]\n[Game Options]\nA=1\n", "made again from the player's");
        assert_eq!(std::fs::read(dir.join("currentgame.0/a.txt")).unwrap(), b"game");
        assert_eq!(std::fs::read(dir.join("game_made.txt")).unwrap(), b"game");
        // The player's folder: its files as the player left them, nothing
        // added.
        assert_eq!(std::fs::read(real.join("settings.tml")).unwrap(), b"x = 2");
        assert_eq!(std::fs::read(real.join("cdkey.ini")).unwrap(), b"key");
        let mut names: Vec<_> =
            std::fs::read_dir(&real).unwrap().flatten().map(|e| e.file_name()).collect();
        names.sort();
        assert_eq!(names, ["cdkey.ini", "localvault", "nwn.ini", "settings.tml"]);
    }

    /// A program running is found by its name, with its arguments where
    /// the system tells them, and is said to play the module its
    /// `+TestNewModule` names (GitHub issue 6: a game Moonglow did not
    /// start had the test module written under it).
    #[cfg(unix)]
    #[test]
    fn a_running_program_is_found_by_its_name() {
        // (A shell blocked in its built-in `read` so no child `sleep`
        // outlives `child.kill()` or inherits the test binary's stdout.)
        let mut child = Command::new("sh")
            .args(["-c", "read x", "sh", "+TestNewModule", "moonglow-test"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        // (macOS's `sh` runs as bash or another shell, by that name in
        // `ps`'s accounting.)
        let found = running(&["SH", "BASH", "DASH", "ZSH"]);
        let me = found.iter().find(|r| r.pid == child.id()).cloned();
        child.kill().unwrap();
        child.wait().unwrap();
        let me = me.unwrap_or_else(|| panic!("not found: {found:?}"));
        assert_eq!(me.plays("Moonglow-Test"), Some(true));
        assert_eq!(me.plays("other"), Some(false));
        assert!(running(&["no-such-program-of-moonglow"]).is_empty());
        let unknown = Running { pid: 1, args: None };
        assert_eq!(unknown.plays("moonglow-test"), None);
    }

    /// `ps`'s padded columns read (macOS), a path with spaces in the
    /// command line kept whole for the module's name to be found in it.
    #[test]
    fn a_line_of_ps_is_read() {
        let line = "  4242 nwmain           /Users/a/Neverwinter Nights/bin/macos/nwmain.app/Contents/\
                    MacOS/nwmain -userdirectory /Users/a/nwn +TestNewModule My Module";
        let (pid, name, args) = ps_line(line).unwrap();
        assert_eq!((pid, name), (4242, "nwmain"));
        let game = Running { pid, args: Some(vec![args.to_string()]) };
        assert_eq!(game.plays("my module"), Some(true));
        assert_eq!(game.plays("My"), Some(false));
        assert_eq!(ps_line("  17 "), None);
    }

    #[cfg(windows)]
    #[test]
    fn a_running_program_is_found_by_its_name() {
        let mut child = Command::new("ping").args(["-n", "30", "127.0.0.1"]).spawn().unwrap();
        let found = running(&["ping.exe"]);
        let me = found.iter().any(|r| r.pid == child.id());
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(me, "not found: {found:?}");
    }

    /// A program let run leaves nothing behind when it ends: no "defunct"
    /// entry waiting for Moonglow to collect it.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_program_let_run_is_forgotten_when_it_ends() {
        let child = Command::new("true").spawn().unwrap();
        let entry = std::path::PathBuf::from(format!("/proc/{}", child.id()));
        let_run(child);
        // (It ends at once; the thread that waits for it runs soon after.)
        for _ in 0..200 {
            if !entry.exists() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let state = std::fs::read_to_string(entry.join("stat")).unwrap_or_default();
        panic!("still listed: {state}");
    }

    #[test]
    fn the_module_is_named_from_the_modules_folder() {
        let dir = mg_testkit::scratch_dir("mg-test-module");
        let modules = dir.join("modules");
        std::fs::create_dir_all(modules.join("Folder Module")).unwrap();
        std::fs::write(modules.join("My Module.mod"), b"").unwrap();
        let named = |m: &Path| module_name(&modules, m);
        assert_eq!(named(&modules.join("My Module.mod")).as_deref(), Some("My Module"));
        assert_eq!(named(&modules.join("Folder Module")).as_deref(), Some("Folder Module"));
        let dotted = modules.join("Castle.mod");
        std::fs::create_dir(&dotted).unwrap();
        assert_eq!(named(&dotted).as_deref(), Some("Castle.mod"));
        assert_eq!(named(&modules.join("Castle.mod.mod")).as_deref(), Some("Castle.mod"));
        assert_eq!(named(&dir.join("elsewhere.mod")), None);
        let c =
            command(Path::new("/game/bin/linux-x86/nwmain-linux"), &dir, "My Module", false, true);
        let args: Vec<String> = c.get_args().map(|a| a.to_string_lossy().into_owned()).collect();
        assert_eq!(
            args,
            [
                "-userdirectory".to_string(),
                dir.display().to_string(),
                "+TestNewModule".into(),
                "My Module".into()
            ]
        );
        assert_eq!(c.get_current_dir(), Some(Path::new("/game/bin/linux-x86")));
        let c =
            command(Path::new("/game/bin/linux-x86/nwmain-linux"), &dir, "My Module", true, true);
        assert_eq!(c.get_args().nth(2).unwrap(), "+LoadNewModule");
        // A copy outside Steam is told nothing of Steam, either way.
        assert_eq!(c.get_envs().count(), 0);
        let other = Path::new("/game/bin/linux-x86/nwmain-linux");
        assert_eq!(command(other, &dir, "My Module", false, false).get_envs().count(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// What a test of a Steam copy is told: through Steam (Read Steam
    /// Workshop content on), the game's Steam number in both variables;
    /// without (off), both taken away, so that none of Moonglow's own
    /// reaches the game; a copy outside Steam is told nothing either way.
    /// The arguments are the same both ways.
    #[test]
    fn a_steam_copy_is_started_through_steam_only_when_asked() {
        let dir = Path::new("/home/me/nwn");
        let envs = |c: &Command| -> Vec<(String, Option<String>)> {
            let mut all: Vec<_> = (c.get_envs())
                .map(|(k, v)| {
                    (k.to_string_lossy().into_owned(), v.map(|v| v.to_string_lossy().into_owned()))
                })
                .collect();
            all.sort();
            all
        };
        let args = |c: &Command| -> Vec<String> {
            c.get_args().map(|a| a.to_string_lossy().into_owned()).collect()
        };
        for steam in [
            "/lib/steamapps/common/Neverwinter Nights/bin/linux-x86/nwmain-linux",
            r"C:\Program Files (x86)\Steam\SteamApps\common\Neverwinter Nights\bin\win32\nwmain.exe",
        ] {
            let steam = Path::new(steam);
            // (A Windows path is split at `\` on Windows alone.)
            if !cfg!(windows) && steam.to_string_lossy().contains('\\') {
                assert!(!steam_copy(steam), "one name on Linux");
                continue;
            }
            assert!(steam_copy(steam), "{}", steam.display());
            let through = command(steam, dir, "My Module", false, true);
            let app = Some("704450".to_string());
            assert_eq!(
                envs(&through),
                [("SteamAppId".into(), app.clone()), ("SteamGameId".into(), app)]
            );
            let bare = command(steam, dir, "My Module", false, false);
            assert_eq!(envs(&bare), [("SteamAppId".into(), None), ("SteamGameId".into(), None)]);
            assert_eq!(args(&through), args(&bare));
            assert_eq!(args(&bare)[2], "+TestNewModule");
        }
        assert!(steam_copy(Path::new("/x/SteamApps/common/nwn/bin/macos/nwmain")));
        assert!(!steam_copy(Path::new("/opt/gog/Neverwinter Nights/bin/linux-x86/nwmain-linux")));
    }

    /// The log says how a test of a Steam copy started, naming the option
    /// as Options shows it; of another copy it says nothing of Steam.
    #[test]
    fn the_log_says_how_a_steam_copy_was_started() {
        let steam =
            Path::new("/lib/steamapps/common/Neverwinter Nights/bin/linux-x86/nwmain-linux");
        let through = steam_line(steam, true).unwrap();
        let bare = steam_line(steam, false).unwrap();
        assert!(through.starts_with("Test Module: started through Steam"), "{through}");
        assert!(bare.starts_with("Test Module: started without Steam"), "{bare}");
        for line in [through, bare] {
            assert!(line.contains(", as Read Steam Workshop content is o"), "{line}");
        }
        assert!(through.ends_with("is on (Options › Folders)."), "{through}");
        assert!(bare.ends_with("is off (Options › Folders)."), "{bare}");
        let other = Path::new("/opt/gog/Neverwinter Nights/bin/linux-x86/nwmain-linux");
        assert_eq!(steam_line(other, true), None);
        assert_eq!(steam_line(other, false), None);
    }
}
