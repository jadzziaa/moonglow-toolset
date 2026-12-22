//! An external NWScript compiler (Options › Script Editor) in place of the
//! built-in one: `nwn_script_comp`, `nwnsc` or another, run as a program.
//!
//! The scripts asked for and the module's scripts they include (however
//! indirectly, through the haks' and the game's includes too) are
//! written to a scratch folder, the compiler is run on those asked for
//! (stopped if it runs past two minutes), and what it made (`.ncs`,
//! `.ndb`) is read back, with what it said of each script that it made
//! nothing for.
//!
//! How it is run is a line of arguments with places for what Moonglow
//! knows ([`PLACES`]); the two compilers builders use have theirs built in
//! ([`ExternalCompiler::default_arguments`]).

use std::path::{Path, PathBuf};
use std::process::Command;

use mg_core::{ResRef, ResType};
use mg_resman::ResKey;

/// The places in a line of arguments, and what goes in each.
pub const PLACES: [(&str, &str); 7] = [
    ("{files}", "the full paths of the scripts to compile (one argument each)"),
    ("{relative_files}", "the same files relative to the source folder"),
    ("{src}", "the folder the module's scripts are written to"),
    ("{out}", "the folder the compiled scripts are read from"),
    ("{game}", "the game's folder"),
    ("{user}", "the NWN user folder"),
    ("{haks}", "the module's haks, comma-separated"),
];

/// The most characters of script paths given to one run of the compiler
/// (Windows takes about 32,000 in a command line).
const FILES_AT_ONCE: usize = 16_000;

/// How long one run of the compiler may take before it is stopped (one
/// that waits on something, as a prompt under Wine, never ends).
const TIME_LIMIT: std::time::Duration = std::time::Duration::from_secs(120);

/// An external compiler and what it is told.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExternalCompiler {
    pub program: PathBuf,
    /// The line of arguments; empty: the program's own
    /// ([`ExternalCompiler::default_arguments`]).
    pub arguments: String,
    pub game: Option<PathBuf>,
    pub user: Option<PathBuf>,
    /// The module's hak files, first listed first.
    pub haks: Vec<PathBuf>,
    /// Debug information (`.ndb`) is asked for (in the built-in lines).
    pub debug: bool,
}

/// What the compiler made of one script.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub ncs: Option<Vec<u8>>,
    pub ndb: Option<Vec<u8>>,
    /// What the compiler said of it, when it made no `.ncs`.
    pub message: String,
}

fn is_nwnsc(program: &Path) -> bool {
    program
        .file_stem()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.to_ascii_lowercase().contains("nwnsc"))
}

impl ExternalCompiler {
    /// The arguments for a compiler known by its file's name: `nwnsc`, else
    /// neverwinter.nim's `nwn_script_comp` (whose options other builds of
    /// the official compiler tend to follow).
    pub fn default_arguments(program: &Path, debug: bool) -> String {
        let line = if is_nwnsc(program) {
            // nwnsc 1.1.5 appends the entire input path to the output
            // directory. With -q it also omits the Compiling lines that
            // identify the caller of an include that failed.
            "-y -o -n {game} -i {src} -b {out} {relative_files}"
        } else {
            "-y --root {game} --userdirectory {user} --erfs {haks} --dirs {src} -d {out} -c {files}"
        };
        if debug { format!("-g {line}") } else { line.to_string() }
    }

    /// The arguments of one run: the line's words (double quotes keep
    /// spaces), each place filled in. A word whose place has nothing to
    /// give (no game folder, no haks) is left out, with the option before
    /// it. An error for a hak whose path has a comma, when the line lists
    /// the haks: the list is comma-separated, with no way to quote one
    /// (`nwn_script_comp --erfs`).
    fn arguments(&self, src: &Path, out: &Path, files: &[PathBuf]) -> Result<Vec<String>, String> {
        let line = if self.arguments.trim().is_empty() {
            Self::default_arguments(&self.program, self.debug)
        } else {
            self.arguments.clone()
        };
        let text = |p: &Path| p.display().to_string();
        if line.contains("{haks}")
            && let Some(hak) = self.haks.iter().find(|h| text(h).contains(','))
        {
            return Err(format!(
                "the hak {} has a comma in its path, which the compiler's comma-separated \
                 list of haks cannot hold: move or rename it, or leave {{haks}} out of the \
                 compiler's arguments",
                hak.display()
            ));
        }
        let haks = self.haks.iter().map(|h| text(h)).collect::<Vec<_>>().join(",");
        let values: [(&str, Option<String>); 5] = [
            ("{src}", Some(text(src))),
            ("{out}", Some(text(out))),
            ("{game}", self.game.as_deref().map(text)),
            ("{user}", self.user.as_deref().map(text)),
            ("{haks}", (!haks.is_empty()).then_some(haks)),
        ];
        let mut made: Vec<String> = Vec::new();
        for word in words(&line) {
            if word == "{files}" {
                made.extend(files.iter().map(|f| text(f)));
                continue;
            }
            if word == "{relative_files}" {
                // The compiler runs in src. A leading dash must not turn
                // a script name into a command-line option.
                for file in files {
                    let name = file
                        .file_name()
                        .ok_or_else(|| format!("No file name in {}", text(file)))?;
                    let name = name.to_string_lossy();
                    made.push(if name.starts_with(['-', '@']) {
                        text(&Path::new(".").join(name.as_ref()))
                    } else {
                        name.into_owned()
                    });
                }
                continue;
            }
            let mut filled = word.clone();
            let mut missing = false;
            for (place, value) in &values {
                if filled.contains(place) {
                    match value {
                        Some(v) => filled = filled.replace(place, v),
                        None => missing = true,
                    }
                }
            }
            if missing {
                // (`--root {game}` without a game folder: neither word.)
                if made.last().is_some_and(|w| w.starts_with('-')) && !word.starts_with('-') {
                    made.pop();
                }
                continue;
            }
            made.push(filled);
        }
        Ok(made)
    }

    /// Compiles `names` (resrefs, lower case) among `sources` (the scripts
    /// they read: name and text). What was made of each, in order; or
    /// why the compiler could not be run at all.
    pub fn compile(
        &self,
        sources: &[(String, &[u8])],
        names: &[String],
    ) -> Result<Vec<Outcome>, String> {
        self.compile_each(sources, names, &|_, _| true)
    }

    /// Check for cancellation while preparing sources, between batches,
    /// and while waiting for the compiler.
    pub(crate) fn compile_each(
        &self,
        sources: &[(String, &[u8])],
        names: &[String],
        each: &dyn Fn(usize, usize) -> bool,
    ) -> Result<Vec<Outcome>, String> {
        let dir = Scratch::new()?;
        let (src, out) = (dir.0.join("src"), dir.0.join("out"));
        let io = |what: &Path, e: std::io::Error| format!("{}: {e}", what.display());
        for d in [&src, &out] {
            std::fs::create_dir_all(d).map_err(|e| io(d, e))?;
        }
        let nwnsc = is_nwnsc(&self.program)
            && (self.arguments.trim().is_empty() || self.arguments.contains("{relative_files}"));
        // A script's file is named after it, and a name read from a module
        // may name a folder (`../../x`): such a script is not written, and
        // is said below to be one no external compiler can be given.
        for (name, text) in sources {
            if !each(0, names.len()) {
                return Err("canceled".into());
            }
            // On Windows these names cannot even be written to src. Report
            // them individually below so other scripts can still compile.
            if cfg!(windows) && nwnsc && name.contains(['*', '?']) {
                continue;
            }
            let Ok(path) = scratch_file(&src, name) else { continue };
            std::fs::write(&path, text).map_err(|e| io(&path, e))?;
        }
        // nwnsc 1.1.5 writes a.b.nss as a.ncs. In a batch with a.nss it
        // could even make a failed compile look successful. It also
        // expands * and ? against the contents of the source folder.
        let given: Vec<Result<PathBuf, String>> = names
            .iter()
            .map(|name| {
                let path = scratch_file(&src, name).map_err(|_| {
                    format!(
                        "{name}.nss: the script's name is not a file's (it names a folder), so \
                         an external compiler cannot be given it: rename the script"
                    )
                })?;
                if nwnsc && name.contains(['.', '*', '?']) {
                    return Err(format!(
                        "{name}.nss: nwnsc stops at the first dot and treats * and ? as wildcards. \
                         Rename the script or use the built-in compiler."
                    ));
                }
                Ok(path)
            })
            .collect();
        let files: Vec<PathBuf> = given.iter().flatten().cloned().collect();
        let mut messages = vec![String::new(); names.len()];
        let mut from = 0;
        while from < files.len() {
            // As many scripts a run as a command line takes.
            let mut to = from;
            let mut length = 0;
            while to < files.len() && (to == from || length < FILES_AT_ONCE) {
                length += files[to].as_os_str().len() + 1;
                to += 1;
            }
            let mut command = Command::new(&self.program);
            command.args(self.arguments(&src, &out, &files[from..to])?).current_dir(&src);
            quiet(&mut command);
            let run = mg_core::process::output_until(&mut command, TIME_LIMIT, &|| {
                !each(from, names.len())
            })
            .map_err(|e| {
                let program = self.program.display();
                match e.kind() {
                    std::io::ErrorKind::TimedOut => format!("{program} {e}"),
                    _ => format!("{program} could not be run: {e}"),
                }
            })?;
            // A heading in stdout tells us nothing about the order of
            // diagnostics in stderr or in the next batch.
            for stream in [&run.stdout, &run.stderr] {
                collect_messages(&String::from_utf8_lossy(stream), names, nwnsc, &mut messages);
            }
            from = to;
        }
        let made = made_files(&out);
        let read = |name: &str, extension: &str| {
            let file = made.iter().find(|(stem, e, _)| stem == name && e == extension)?;
            std::fs::read(&file.2).ok()
        };
        Ok(names
            .iter()
            .zip(messages)
            .zip(given)
            .map(|((name, message), given)| {
                if let Err(message) = given {
                    return Outcome { message, ..Default::default() };
                }
                let ncs = read(name, "ncs");
                let message = match (&ncs, message.is_empty()) {
                    (Some(_), _) => String::new(),
                    (None, false) => message,
                    (None, true) => format!(
                        "{name}.nss: {} made no compiled script of it",
                        self.program.file_name().unwrap_or_default().to_string_lossy()
                    ),
                };
                Outcome { ncs, ndb: read(name, "ndb"), message }
            })
            .collect())
    }
}

/// The file of script `name` (a resref's text, as [`ResRef`]'s `Display`
/// writes it: a character a byte) in the scratch folder `dir`; an error for
/// a name that is no file's there ([`ResKey::path_in`]).
fn scratch_file(dir: &Path, name: &str) -> std::io::Result<PathBuf> {
    let refused = |said: String| std::io::Error::new(std::io::ErrorKind::InvalidInput, said);
    let bytes: Result<Vec<u8>, _> = name.chars().map(|c| u8::try_from(u32::from(c))).collect();
    let bytes = bytes.map_err(|_| refused(format!("{name}: not a resref")))?;
    let resref = ResRef::from_bytes(&bytes).map_err(|e| refused(format!("{name}: {e}")))?;
    ResKey::new(resref, ResType::NSS).path_in(dir)
}

/// The files in `dir`: stem and extension (lower case), and path.
fn made_files(dir: &Path) -> Vec<(String, String, PathBuf)> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            let stem = path.file_stem()?.to_str()?.to_ascii_lowercase();
            let extension = path.extension()?.to_str()?.to_ascii_lowercase();
            Some((stem, extension, path))
        })
        .collect()
}

/// A line of arguments as words: split at spaces, double quotes keeping
/// what is between them together.
fn words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let (mut quoted, mut any) = (false, false);
    for c in line.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    out.push(std::mem::take(&mut word));
                    any = false;
                }
            }
            c => {
                word.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(word);
    }
    out
}

/// What the compiler said of each of `names`, from all it wrote: the lines
/// that name the script's file and speak of an error, from the file's name
/// on (`broken.nss(4): ERROR: …`, which is how the built-in compiler says
/// it, too). An error in an include is its includer's: the line names both
/// (nwn_script_comp), or follows the line that names the script (nwnsc).
fn collect_messages(said: &str, names: &[String], nwnsc: bool, out: &mut [String]) {
    let mut current: Option<usize> = None;
    let mut compiling = false;
    for line in said.lines() {
        let lower = line.to_ascii_lowercase();
        // nwnsc names the caller once, then reports the error at its
        // source, which can itself be another input of the same batch.
        if nwnsc && let Some(file) = lower.strip_prefix("compiling:") {
            let name = file.trim().rsplit(['/', '\\']).next().and_then(|f| f.strip_suffix(".nss"));
            current = name.and_then(|s| names.iter().position(|n| n == s));
            compiling = current.is_some();
            continue;
        }
        if nwnsc && lower.trim_end().ends_with("error(s) processing input files.") {
            compiling = false;
            current = None;
            continue;
        }
        // Other compilers name the script in the diagnostic itself.
        if !compiling
            && let Some((_, i)) = names
                .iter()
                .enumerate()
                .filter_map(|(i, n)| find_file(&lower, n).map(|at| (at, i)))
                .min()
        {
            current = Some(i);
        }
        // ("error" as a word: not a summary's "2 errored".)
        let error = lower.match_indices("error").any(|(at, word)| {
            !lower[at + word.len()..].chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        });
        if !error {
            continue;
        }
        let Some(i) = current else { continue };
        // nwnsc names may contain spaces. Remove just the directory.
        let from = lower.find(".nss(").map_or(0, |dot| {
            let before = &lower[..dot];
            if compiling {
                before.rfind(['/', '\\']).map_or(0, |p| p + 1)
            } else {
                before
                    .char_indices()
                    .rev()
                    .find(|(_, c)| !(c.is_ascii_alphanumeric() || *c == '_'))
                    .map_or(0, |(p, c)| p + c.len_utf8())
            }
        });
        let text = line[from..].trim();
        if !out[i].is_empty() {
            out[i].push('\n');
        }
        out[i].push_str(text);
    }
}

/// Where `line` (lower case) names the file of script `name`: `name.nss`
/// as a whole word.
fn find_file(line: &str, name: &str) -> Option<usize> {
    let file = format!("{name}.nss");
    line.match_indices(&file).map(|(at, _)| at).find(|&at| {
        !line[..at].chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// No console window for the compiler, on Windows; and nothing to read
/// (a compiler that asks for input, as one under Wine may, ends at once
/// rather than waiting on Moonglow's own input for ever).
fn quiet(command: &mut Command) {
    command.stdin(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
}

/// A scratch folder of this run's own, removed when done.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Scratch, String> {
        let base = crate::build::own_scratch_dir().map_err(|e| e.to_string())?;
        let dir =
            crate::build::new_private_dir(&base).map_err(|e| format!("{}: {e}", base.display()))?;
        Ok(Scratch(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_arguments_is_filled_in() {
        let c = ExternalCompiler {
            program: "/opt/nwn_script_comp".into(),
            game: Some("/games/Neverwinter Nights".into()),
            haks: vec!["/haks/a.hak".into(), "/haks/b.hak".into()],
            ..Default::default()
        };
        let files = [PathBuf::from("/s/one.nss"), PathBuf::from("/s/two.nss")];
        let args = c.arguments(Path::new("/s"), Path::new("/o"), &files).unwrap();
        assert_eq!(
            args,
            [
                "-y",
                "--root",
                "/games/Neverwinter Nights",
                // (No user folder: `--userdirectory {user}` is left out.)
                "--erfs",
                "/haks/a.hak,/haks/b.hak",
                "--dirs",
                "/s",
                "-d",
                "/o",
                "-c",
                "/s/one.nss",
                "/s/two.nss"
            ]
        );
        // nwnsc by its name; a line of one's own, with a quoted word.
        let nwnsc = ExternalCompiler { program: "C:/tools/NWNSC.exe".into(), ..c.clone() };
        assert_eq!(
            nwnsc.arguments(Path::new("/s"), Path::new("/o"), &files).unwrap(),
            [
                "-y",
                "-o",
                "-n",
                "/games/Neverwinter Nights",
                "-i",
                "/s",
                "-b",
                "/o",
                "one.nss",
                "two.nss"
            ]
        );
        let own =
            ExternalCompiler { arguments: "--x \"a b\" -o={out} {files}".into(), ..c.clone() };
        assert_eq!(
            own.arguments(Path::new("/s"), Path::new("/o"), &files[..1]).unwrap(),
            ["--x", "a b", "-o=/o", "/s/one.nss"]
        );
        // A hak with a comma in its path cannot be listed: said, where the
        // line lists the haks.
        let comma = ExternalCompiler { haks: vec!["/haks/a,b.hak".into()], ..c };
        let e = comma.arguments(Path::new("/s"), Path::new("/o"), &files).unwrap_err();
        assert!(e.contains("/haks/a,b.hak") && e.contains("comma"), "{e}");
        let own = ExternalCompiler { arguments: "{files}".into(), ..comma };
        assert!(own.arguments(Path::new("/s"), Path::new("/o"), &files).is_ok());
    }

    #[test]
    fn nwnsc_takes_relative_inputs_but_custom_lines_can_still_ask_for_full_paths() {
        let mut c = ExternalCompiler { program: "nwnsc".into(), debug: true, ..Default::default() };
        let src = Path::new("module source");
        let out = Path::new("compiled");
        let files = [src.join("-one.nss"), src.join("two words.nss")];
        let args = c.arguments(src, out, &files).unwrap();
        assert_eq!(&args[..7], ["-g", "-y", "-o", "-i", "module source", "-b", "compiled"]);
        assert_eq!(args[7], Path::new(".").join("-one.nss").display().to_string());
        assert_eq!(args[8], "two words.nss");
        assert_eq!(args.len(), 9);
        c.arguments = "{files}".into();
        assert_eq!(c.arguments(src, out, &files).unwrap(), files.map(|f| f.display().to_string()));
    }

    #[test]
    fn nwnsc_does_not_compile_one_script_under_another_name() {
        let c = ExternalCompiler { program: "nwnsc".into(), ..Default::default() };
        // None can be safely compiled, so the test needs no compiler.
        let names = ["test.dots", "a*b", "x?"].map(str::to_owned);
        let sources = names.clone().map(|name| (name, &b"void main() {}"[..]));
        let result = c.compile(&sources, &names).unwrap();
        for r in result {
            assert!(r.ncs.is_none() && r.message.contains("Rename the script"));
        }
    }

    fn messages(said: &str, names: &[String], nwnsc: bool) -> Vec<String> {
        let mut out = vec![String::new(); names.len()];
        collect_messages(said, names, nwnsc, &mut out);
        out
    }

    #[test]
    fn headings_do_not_cross_output_streams_or_batches() {
        let names = ["first".into(), "second".into()];
        let mut out = messages("Compiling: first.nss\nCompiling: second.nss\n", &names, true);
        collect_messages("first.nss(2): ERROR: BAD NAME", &names, true, &mut out);
        assert_eq!(out, ["first.nss(2): ERROR: BAD NAME", ""]);
        let other = messages("Compiling: second.nss\nfirst.nss(2): ERROR: BAD NAME", &names, false);
        assert_eq!(other, out);
    }

    #[test]
    fn nwnsc_reports_an_include_error_against_its_caller_in_a_batch() {
        let names = ["bad_inc".into(), "caller".into(), "bad script".into()];
        let said = "Compiling: bad_inc.nss\nbad_inc.nss is an include file, ignored.\n\
                    Compiling: caller.nss\nbad_inc.nss(2): Error: NSC1020: Undeclared identifier\n\
                    Compiling: bad script.nss\n/tmp/src/bad script.nss(4): Error: NSC1040: Syntax error\n\
                    2 error(s) processing input files.\n";
        let got = messages(said, &names, true);
        assert_eq!(got[0], "");
        assert_eq!(got[1], "bad_inc.nss(2): Error: NSC1020: Undeclared identifier");
        assert_eq!(got[2], "bad script.nss(4): Error: NSC1040: Syntax error");
    }

    #[test]
    fn messages_go_to_the_script_they_are_about() {
        let names = ["broken".to_string(), "user".to_string(), "fine".to_string()];
        // nwn_script_comp's lines.
        let said = "E [2026-10-06T14:59:33] [1/3] src/broken.nss: broken.nss(1): ERROR: UNDEFINED \
                    IDENTIFIER (Nope) [<0ms]\nE [x] [2/3] src/user.nss: inc.nss(3): ERROR: PARSING \
                    VARIABLE LIST\nI [x] 1 successful, 0 skipped, 2 errored\n";
        let m = messages(said, &names, false);
        assert_eq!(m[0], "broken.nss(1): ERROR: UNDEFINED IDENTIFIER (Nope) [<0ms]");
        assert_eq!(m[1], "inc.nss(3): ERROR: PARSING VARIABLE LIST");
        assert_eq!(m[2], "");
        // nwnsc's: the script named, then its errors.
        let said = "Compiling: user.nss\ninc.nss(3): Error: NSC1040: Syntax error\nCompiling: \
                    fine.nss\n";
        let m = messages(said, &names, true);
        assert_eq!(m[1], "inc.nss(3): Error: NSC1040: Syntax error");
        assert_eq!((m[0].as_str(), m[2].as_str()), ("", ""));
        // The character before the file's name may be longer than a byte
        // (a resref's byte above 0x7F, a typographic quote): the line is
        // cut after it, not inside it.
        let m = messages("src/\u{bf}aba.nss(4): ERROR: x\n", &["\u{bf}aba".to_string()], false);
        assert_eq!(m[0], "aba.nss(4): ERROR: x");
        let m = messages("\u{201c}user.nss(4)\u{201d}: ERROR: x\n", &names, false);
        assert_eq!(m[1], "user.nss(4)\u{201d}: ERROR: x");
    }

    /// A script whose name names a folder (a crafted module's `../../x`)
    /// is not written anywhere, and is said to be one that cannot be
    /// compiled; the others are compiled.
    #[cfg(unix)]
    #[test]
    fn a_script_named_as_a_folder_is_written_nowhere() {
        let evil = format!("../../moonglow-extcomp-evil-{}", std::process::id());
        let outside = std::env::temp_dir().join(format!("{}.nss", &evil[6..]));
        let _ = std::fs::remove_file(&outside);
        let c = ExternalCompiler {
            program: "true".into(),
            arguments: "{files}".into(),
            ..Default::default()
        };
        let sources: [(String, &[u8]); 3] =
            [(evil.clone(), b"x"), ("a\\b".into(), b"x"), ("fine".into(), b"x")];
        let made = c.compile(&sources, &[evil.clone(), "fine".into()]).unwrap();
        assert!(!outside.exists(), "{} was written", outside.display());
        assert!(made[0].ncs.is_none() && made[0].message.contains("not a file's"), "{made:?}");
        assert!(made[0].message.starts_with(&format!("{evil}.nss: ")), "{made:?}");
        // (The other script was given to the compiler, which made nothing.)
        assert!(made[1].message.contains("made no compiled script"), "{made:?}");
        for name in ["../x", "a/b", "a\\b", "c:x", "x\u{1}", "\u{201c}x"] {
            assert!(scratch_file(Path::new("/s"), name).is_err(), "{name:?}");
        }
        assert_eq!(
            scratch_file(Path::new("/s"), "\u{e9}t\u{e9}").unwrap(),
            Path::new("/s/été.nss")
        );
    }

    /// A stand-in compiler (a shell script): it "compiles" a script with
    /// `main` in it by copying it, and complains of the others.
    #[cfg(unix)]
    #[test]
    fn a_compiler_is_run_and_what_it_made_read_back() {
        use std::os::unix::fs::PermissionsExt;
        let dir = mg_testkit::scratch_dir("moonglow-extcomp-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("fakecomp");
        std::fs::write(
            &program,
            "#!/bin/sh\nout=$1; shift\nfor f in \"$@\"; do b=$(basename \"$f\" .nss)\n  if grep -q \
             main \"$f\"; then cp \"$f\" \"$out/$b.ncs\"\n  else echo \"$b.nss(1): ERROR: NO \
             MAIN\" >&2; fi\ndone\nexit 1\n",
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let c =
            ExternalCompiler { program, arguments: "{out} {files}".into(), ..Default::default() };
        let sources: [(String, &[u8]); 2] =
            [("good".into(), b"void main() {}"), ("bad".into(), b"int x;")];
        let made = c.compile(&sources, &["good".into(), "bad".into()]).unwrap();
        assert_eq!(made[0].ncs.as_deref(), Some(&b"void main() {}"[..]));
        assert_eq!(
            (made[1].ncs.as_ref(), made[1].message.as_str()),
            (None, "bad.nss(1): ERROR: NO MAIN")
        );
        // One that isn't there says so, once.
        let missing = ExternalCompiler { program: dir.join("nothing"), ..Default::default() };
        assert!(
            missing.compile(&sources, &["good".into()]).unwrap_err().contains("could not be run")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scratch_uses_unique_private_directory_and_cleans_up_on_drop() {
        let first = Scratch::new().unwrap();
        let second = Scratch::new().unwrap();
        let p1 = first.0.clone();
        let p2 = second.0.clone();
        assert_ne!(p1, p2);
        assert!(p1.is_dir() && p2.is_dir());
        assert_eq!(p1.parent(), Some(crate::build::own_scratch_dir().unwrap().as_path()));
        // (Under the tests' own folder, not the user's cache.)
        assert!(p1.starts_with(mg_testkit::test_output()), "{}", p1.display());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&p1).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700);
        }
        drop(first);
        drop(second);
        assert!(!p1.exists() && !p2.exists());
    }
}
