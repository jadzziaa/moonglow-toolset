//! User themes: a TOML file that changes the [tokens](mod@crate::tokens) of
//! the dark or the light theme (the owner's ruling T4, "Themes: 1A 2A 3A
//! 4A 5A"; `docs/user-themes-proposal.md`).
//!
//! ```toml
//! name = "Moonlit"
//! base = "dark"          # the theme it changes: "dark" or "light"
//!
//! [colors]               # any of the 90 tokens, by the stylesheet's name
//! panel = "#1b1f2a"
//! accent-fill = "#2b4f8c"
//!
//! [script]               # the script editor's colors and background
//! comment = "#7fae6a"
//!
//! [conversation]         # the conversation editor's NPC and player text
//! npc = "#f08080"
//! ```
//!
//! A color is `"#rrggbb"` or `"#rrggbbaa"`. A token the file does not name
//! keeps its base's color; a name that is no token's is a warning, with
//! its line. A file that does not read (its TOML, a color, its base) is an
//! error with its line, and the window keeps the base theme.
//!
//! The application gives the folder ([`list`], [`Watch::follow`]): each
//! program keeps its own. [`crate::theme::apply_user`] applies a theme;
//! the colors reach the widgets through the context
//! ([`crate::theme::tokens`]), and the editors' colors through
//! [`crate::theme::editor_colors`].

use std::path::{Path, PathBuf};

use egui::Color32;

use crate::theme::Theme;
use crate::tokens::Tokens;

/// The script editor's colors, by the names a file's `[script]` gives
/// them, in the order of the editor's elements (text, comments,
/// directives, keywords, numbers, strings, constants, errors).
pub const SCRIPT_COLORS: [&str; 8] =
    ["text", "comment", "directive", "keyword", "number", "string", "constant", "error"];

/// The script and conversation editors' colors a theme sets (`[script]`,
/// `[conversation]`); `None` where it sets none. A color chosen in the
/// application's options wins over these.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditorColors {
    /// One for each of [`SCRIPT_COLORS`].
    pub script: [Option<Color32>; 8],
    /// The script editor's background.
    pub script_background: Option<Color32>,
    /// The conversation editor's NPC text.
    pub npc: Option<Color32>,
    /// The conversation editor's player text.
    pub pc: Option<Color32>,
}

impl EditorColors {
    /// Each color by its section and name, as a file writes them.
    fn named(&self) -> Vec<(&'static str, &'static str, Option<Color32>)> {
        let mut v: Vec<_> =
            SCRIPT_COLORS.iter().zip(self.script).map(|(n, c)| ("script", *n, c)).collect();
        v.push(("script", "background", self.script_background));
        v.push(("conversation", "npc", self.npc));
        v.push(("conversation", "pc", self.pc));
        v
    }

    /// The color of `name` in `section` to set; `None` where there is no
    /// such color.
    fn slot(&mut self, section: &str, name: &str) -> Option<&mut Option<Color32>> {
        match (section, name) {
            ("script", "background") => Some(&mut self.script_background),
            ("script", n) => {
                SCRIPT_COLORS.iter().position(|s| *s == n).map(|i| &mut self.script[i])
            }
            ("conversation", "npc") => Some(&mut self.npc),
            ("conversation", "pc") => Some(&mut self.pc),
            _ => None,
        }
    }
}

/// A theme: a name, the theme it changes, its tokens (the base's where
/// the file names none), and the editors' colors it sets.
#[derive(Clone, Debug, PartialEq)]
pub struct UserTheme {
    /// Its name, as a list shows it.
    pub name: String,
    /// The theme it changes (its lightness).
    pub base: Theme,
    /// Every token.
    pub tokens: Tokens,
    /// The editors' colors it sets.
    pub editors: EditorColors,
}

/// Something a theme file says wrong: its line (1 for the first; `None`
/// for the whole file) and what.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The line, counted from 1.
    pub line: Option<usize>,
    /// What is wrong.
    pub message: String,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {line}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

/// A file that does not read: the problem, and its base where the file
/// says one (the theme the window keeps).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeError {
    /// What is wrong, and where.
    pub problem: Problem,
    /// The file's base, where it reads.
    pub base: Option<Theme>,
}

/// A file read: the theme, and the warnings (names that are no token's
/// or editor color's), each with its line.
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    /// The theme.
    pub theme: UserTheme,
    /// What the file names that nothing takes.
    pub warnings: Vec<Problem>,
}

/// The line (from 1) of the byte `at` in `text`.
fn line_of(text: &str, at: usize) -> usize {
    let at = at.min(text.len());
    // (`at` may fall inside a character: bytes counted, not characters.)
    text.as_bytes()[..at].iter().filter(|b| **b == b'\n').count() + 1
}

/// A color from `"#rrggbb"` or `"#rrggbbaa"` (alpha unmultiplied).
pub fn parse_color(text: &str) -> Option<Color32> {
    let hex = text.strip_prefix('#')?;
    if !(hex.len() == 6 || hex.len() == 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    let (r, g, b) = (byte(0)?, byte(2)?, byte(4)?);
    let a = if hex.len() == 8 { byte(6)? } else { 255 };
    Some(Color32::from_rgba_unmultiplied(r, g, b, a))
}

/// `color` as a file writes it: `"#rrggbb"`, or `"#rrggbbaa"` where it is
/// not opaque.
pub fn color_text(color: Color32) -> String {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    match a {
        255 => format!("#{r:02x}{g:02x}{b:02x}"),
        _ => format!("#{r:02x}{g:02x}{b:02x}{a:02x}"),
    }
}

impl UserTheme {
    /// A built-in theme as a user theme: its name, its tokens, no editors'
    /// colors.
    pub fn built_in(theme: Theme) -> UserTheme {
        UserTheme {
            name: theme.name().to_owned(),
            base: theme,
            tokens: theme.tokens(),
            editors: EditorColors::default(),
        }
    }

    /// Reads a theme file's text. Never panics: what does not read is an
    /// error with its line.
    pub fn parse(text: &str) -> Result<Parsed, ThemeError> {
        let doc = toml_edit::Document::parse(text).map_err(|e| ThemeError {
            problem: Problem {
                line: e.span().map(|s| line_of(text, s.start)),
                message: e.message().trim().to_owned(),
            },
            base: None,
        })?;
        let root = doc.as_table();
        let at = |span: Option<std::ops::Range<usize>>| span.map(|s| line_of(text, s.start));
        let key_line = |table: &toml_edit::Table, key: &str| {
            at(table.key(key).and_then(|k| k.span())).or_else(|| at(table.span()))
        };
        // The base first: the theme an error keeps.
        let base = match root.get("base") {
            None => {
                return Err(ThemeError {
                    problem: Problem {
                        line: None,
                        message: "no base: give base = \"dark\" or base = \"light\"".into(),
                    },
                    base: None,
                });
            }
            Some(item) => match item.as_str().map(str::to_ascii_lowercase).as_deref() {
                Some("dark") => Theme::Dark,
                Some("light") => Theme::Light,
                _ => {
                    return Err(ThemeError {
                        problem: Problem {
                            line: key_line(root, "base"),
                            message: "the base is not \"dark\" or \"light\"".into(),
                        },
                        base: None,
                    });
                }
            },
        };
        let fail = |line, message: String| ThemeError {
            problem: Problem { line, message },
            base: Some(base),
        };
        let name = match root.get("name") {
            None => String::new(),
            Some(item) => match item.as_str() {
                Some(n) => n.trim().to_owned(),
                None => return Err(fail(key_line(root, "name"), "the name is not text".into())),
            },
        };
        let mut theme =
            UserTheme { name, base, tokens: base.tokens(), editors: EditorColors::default() };
        let mut warnings = Vec::new();
        for (key, item) in root.iter() {
            match key {
                "name" | "base" => {}
                "colors" | "script" | "conversation" => {
                    let Some(table) = item.as_table() else {
                        return Err(fail(
                            key_line(root, key),
                            format!("[{key}] is not a table of colors"),
                        ));
                    };
                    for (name, value) in table.iter() {
                        let line = key_line(table, name);
                        let Some(color) = value.as_str().and_then(parse_color) else {
                            return Err(fail(
                                line,
                                format!("{name} is not a color: give \"#rrggbb\" or \"#rrggbbaa\""),
                            ));
                        };
                        let known = match key {
                            "colors" => theme.tokens.set(name, color),
                            section => match theme.editors.slot(section, name) {
                                Some(slot) => {
                                    *slot = Some(color);
                                    true
                                }
                                None => false,
                            },
                        };
                        if !known {
                            let what = match key {
                                "colors" => "token",
                                "script" => "script editor color",
                                _ => "conversation editor color",
                            };
                            warnings.push(Problem {
                                line,
                                message: format!("[{key}] {name} is no {what}: left out"),
                            });
                        }
                    }
                }
                other => warnings.push(Problem {
                    line: key_line(root, other),
                    message: format!("{other} is not part of a theme file: left out"),
                }),
            }
        }
        Ok(Parsed { theme, warnings })
    }

    /// The theme as a file: its name and base, every token (all 90, in the
    /// order of the stylesheet), and the editors' colors it sets (those it
    /// does not set are written as comments, to start from). What
    /// [`UserTheme::parse`] reads back equal.
    pub fn to_toml(&self) -> String {
        let quote = |s: &str| {
            let mut q = String::from("\"");
            for c in s.chars() {
                match c {
                    '"' => q.push_str("\\\""),
                    '\\' => q.push_str("\\\\"),
                    c if c.is_control() => q.push_str(&format!("\\u{:04x}", c as u32)),
                    c => q.push(c),
                }
            }
            q.push('"');
            q
        };
        let mut out = String::new();
        out.push_str("# A Moonglow theme. Every color is \"#rrggbb\" or \"#rrggbbaa\".\n");
        out.push_str("# A token that is left out keeps the color of the base theme.\n\n");
        out.push_str(&format!("name = {}\n", quote(&self.name)));
        let base = match self.base {
            Theme::Dark => "dark",
            Theme::Light => "light",
        };
        out.push_str(&format!("base = {}\n\n[colors]\n", quote(base)));
        for (name, color) in self.tokens.all() {
            out.push_str(&format!("{name} = \"{}\"\n", color_text(color)));
        }
        let mut section = "";
        for (s, name, color) in self.editors.named() {
            if s != section {
                section = s;
                out.push_str(&format!("\n[{s}]\n"));
                if s == "script" {
                    out.push_str("# The script editor: a color set in Options wins.\n");
                } else {
                    out.push_str("# The conversation editor: a color set in Options wins.\n");
                }
            }
            match color {
                Some(c) => out.push_str(&format!("{name} = \"{}\"\n", color_text(c))),
                None => out.push_str(&format!("# {name} = \"#rrggbb\"\n")),
            }
        }
        out
    }
}

/// A text token under 4.5:1 on a surface it is used on.
#[derive(Clone, Debug, PartialEq)]
pub struct LowContrast {
    /// The text token (`text-3`).
    pub text: &'static str,
    /// The surface (`bar`).
    pub surface: &'static str,
    /// Its contrast, under 4.5.
    pub ratio: f32,
}

/// The text tokens of `tokens` under 4.5:1 on the surfaces they are used
/// on ([`Tokens::text_pairs`], the pairs the built-in themes are tested
/// on: disabled text, `text-off`, is exempt). A color that is not opaque
/// is taken over what is under it: a surface over the panel, a text over
/// its surface. Nothing for either built-in theme.
pub fn low_contrast(tokens: &Tokens) -> Vec<LowContrast> {
    let flat = |c: Color32, under: Color32| {
        let [r, g, b, a] = c.to_srgba_unmultiplied();
        crate::tokens::over(Color32::from_rgb(r, g, b), f32::from(a) / 255.0, under)
    };
    let panel = flat(tokens.panel, tokens.base);
    tokens
        .text_pairs()
        .into_iter()
        .filter_map(|(text, a, surface, b)| {
            let b = flat(b, panel);
            let ratio = crate::tokens::contrast(flat(a, b), b);
            (ratio < 4.5).then_some(LowContrast { text, surface, ratio })
        })
        .collect()
}

/// A theme file in a folder, as a list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeEntry {
    /// Its file's name in the folder (`moonlit.toml`): what a setting
    /// keeps.
    pub file: String,
    /// Its name (the file's `name`; the file's stem where it gives none
    /// or does not read).
    pub name: String,
    /// Its base, where it reads.
    pub base: Option<Theme>,
}

/// The theme files (`.toml`) in `folder`, by name; none where the folder
/// is not there.
pub fn list(folder: &Path) -> Vec<ThemeEntry> {
    let Ok(dir) = std::fs::read_dir(folder) else { return Vec::new() };
    let mut entries: Vec<ThemeEntry> = dir
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            let toml = path.extension().is_some_and(|x| x.eq_ignore_ascii_case("toml"));
            if !toml || !path.is_file() {
                return None;
            }
            let file = e.file_name().to_string_lossy().into_owned();
            let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned())?;
            let read = std::fs::read_to_string(&path).ok().map(|t| UserTheme::parse(&t));
            let (name, base) = match read {
                Some(Ok(p)) => (p.theme.name, Some(p.theme.base)),
                Some(Err(e)) => (String::new(), e.base),
                None => (String::new(), None),
            };
            let name = if name.is_empty() { stem } else { name };
            Some(ThemeEntry { file, name, base })
        })
        .collect();
    entries.sort_by(|a, b| {
        a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.file.cmp(&b.file))
    });
    entries
}

/// Reads the theme file `file` in `folder`; an error (with no line) where
/// it is not there or is not text.
pub fn read(folder: &Path, file: &str) -> Result<Parsed, ThemeError> {
    let path = folder.join(file);
    let text = std::fs::read_to_string(&path).map_err(|e| ThemeError {
        problem: Problem { line: None, message: format!("{}: {e}", path.display()) },
        base: None,
    })?;
    let mut parsed = UserTheme::parse(&text)?;
    if parsed.theme.name.is_empty() {
        parsed.theme.name = Path::new(file)
            .file_stem()
            .map_or_else(|| file.to_owned(), |s| s.to_string_lossy().into_owned());
    }
    Ok(parsed)
}

/// What [`Watch::follow`] says when it read the file: its name, and the
/// warnings or the error.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    /// The file's name in the folder.
    pub file: String,
    /// What the file names that nothing takes.
    pub warnings: Vec<Problem>,
    /// Why it does not read; the window keeps the base theme.
    pub error: Option<Problem>,
}

/// How often [`Watch::follow`] looks at the file's modified time, in
/// seconds.
pub const LOOK_EVERY: f64 = 1.0;

/// The theme file in use, read again when it changes on disk: its modified
/// time and size are looked at about once a second ([`LOOK_EVERY`]), and
/// only while a file is in use.
#[derive(Debug, Default)]
pub struct Watch {
    in_use: Option<InUse>,
}

#[derive(Debug)]
struct InUse {
    folder: PathBuf,
    file: String,
    stamp: Option<(std::time::SystemTime, u64)>,
    looked: f64,
    read: Result<UserTheme, Option<Theme>>,
}

fn stamp(path: &Path) -> Option<(std::time::SystemTime, u64)> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
}

impl Watch {
    /// Follows the theme file `file` in `folder` (`None`: a built-in theme,
    /// nothing followed) at `now` (seconds, a clock that moves on, egui's
    /// `input.time`). Reads it at once when the choice changed, and again
    /// when its modified time or size changed, looked at once each
    /// [`LOOK_EVERY`]. Returns what was read when it read.
    pub fn follow(
        &mut self,
        folder: Option<&Path>,
        file: Option<&str>,
        now: f64,
    ) -> Option<Report> {
        let (Some(folder), Some(file)) = (folder, file) else {
            self.in_use = None;
            return None;
        };
        // (Each frame: compared, nothing made, until the second is up.)
        if let Some(u) = self.in_use.as_mut().filter(|u| u.file == file && u.folder == folder) {
            if (now - u.looked).abs() < LOOK_EVERY {
                return None;
            }
            u.looked = now;
            if stamp(&folder.join(file)) == u.stamp {
                return None;
            }
        }
        let s = stamp(&folder.join(file));
        let read = read(folder, file);
        let report = Report {
            file: file.to_owned(),
            warnings: read.as_ref().map(|p| p.warnings.clone()).unwrap_or_default(),
            error: read.as_ref().err().map(|e| e.problem.clone()),
        };
        self.in_use = Some(InUse {
            folder: folder.to_owned(),
            file: file.to_owned(),
            stamp: s,
            looked: now,
            read: read.map(|p| p.theme).map_err(|e| e.base),
        });
        Some(report)
    }

    /// The theme read, where a file is followed and reads.
    pub fn theme(&self) -> Option<&UserTheme> {
        self.in_use.as_ref()?.read.as_ref().ok()
    }

    /// The file followed (its name in the folder).
    pub fn file(&self) -> Option<&str> {
        self.in_use.as_ref().map(|u| u.file.as_str())
    }

    /// The base of the file followed: its theme's, or what the file says
    /// where it does not read; `None` where nothing tells.
    pub fn base(&self) -> Option<Theme> {
        let u = self.in_use.as_ref()?;
        match &u.read {
            Ok(t) => Some(t.base),
            Err(base) => *base,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_token_file(base: &str) -> (String, Tokens) {
        // Each token a color of its own: its index in the red channel.
        let mut text = format!("name = \"All\"\nbase = \"{base}\"\n[colors]\n");
        let mut want = Tokens::DARK;
        for (i, name) in Tokens::NAMES.iter().enumerate() {
            let c = Color32::from_rgb(i as u8, 7, 9);
            text.push_str(&format!("{name} = \"{}\"\n", color_text(c)));
            assert!(want.set(name, c));
        }
        (text, want)
    }

    #[test]
    fn there_are_90_tokens_and_each_is_set_and_read_by_name() {
        assert_eq!(Tokens::NAMES.len(), 90);
        assert_eq!(Tokens::DARK.all().len(), 90);
        let mut t = Tokens::DARK;
        for name in Tokens::NAMES {
            assert_eq!(t.get(name), Tokens::DARK.all().iter().find(|a| a.0 == *name).map(|a| a.1));
            assert!(t.set(name, Color32::from_rgb(1, 2, 3)));
            assert_eq!(t.get(name), Some(Color32::from_rgb(1, 2, 3)), "{name}");
        }
        assert!(!t.set("no-such-token", Color32::RED));
        assert_eq!(t.get("no-such-token"), None);
    }

    #[test]
    fn a_file_sets_every_token_by_name_on_either_base() {
        for (word, base) in [("dark", Theme::Dark), ("light", Theme::Light)] {
            let (text, want) = every_token_file(word);
            let p = UserTheme::parse(&text).unwrap();
            assert_eq!(p.warnings, vec![]);
            assert_eq!(p.theme.base, base);
            assert_eq!(p.theme.name, "All");
            assert_eq!(p.theme.tokens, want, "{word}");
        }
        // The base's word in any case.
        let p = UserTheme::parse("base = \"Light\"").unwrap();
        assert_eq!(p.theme.base, Theme::Light);
    }

    #[test]
    fn a_token_left_out_keeps_its_base_s_color() {
        for (word, base) in [("dark", Theme::Dark), ("light", Theme::Light)] {
            let text = format!("base = \"{word}\"\n[colors]\npanel = \"#102030\"\n");
            let t = UserTheme::parse(&text).unwrap().theme.tokens;
            assert_eq!(t.panel, Color32::from_rgb(0x10, 0x20, 0x30));
            assert_eq!(Tokens { panel: base.tokens().panel, ..t }, base.tokens(), "{word}");
        }
        // With alpha, unmultiplied.
        let t = UserTheme::parse("base = \"dark\"\n[colors]\nshadow = \"#00000080\"\n").unwrap();
        assert_eq!(t.theme.tokens.shadow, Color32::from_rgba_unmultiplied(0, 0, 0, 0x80));
    }

    #[test]
    fn an_unknown_name_is_a_warning_with_its_line() {
        let text = "name = \"X\"\nbase = \"dark\"\n\n[colors]\npanel = \"#000000\"\n\
                    panle = \"#111111\"\n[script]\ncomment = \"#00ff00\"\ncoment = \"#00ff00\"\n\
                    [conversation]\nnpc = \"#ff0000\"\nplayer = \"#0000ff\"\n\
                    [extra]\nx = 1\n";
        let p = UserTheme::parse(text).unwrap();
        let lines: Vec<_> = p.warnings.iter().map(|w| w.line).collect();
        assert_eq!(lines, vec![Some(6), Some(9), Some(12), Some(13)], "{:?}", p.warnings);
        assert!(p.warnings[0].message.contains("panle"), "{}", p.warnings[0]);
        assert_eq!(p.warnings[0].to_string(), "line 6: [colors] panle is no token: left out");
        // What was known is taken.
        assert_eq!(p.theme.tokens.panel, Color32::BLACK);
        assert_eq!(p.theme.editors.script[1], Some(Color32::from_rgb(0, 255, 0)));
        assert_eq!(p.theme.editors.npc, Some(Color32::from_rgb(255, 0, 0)));
        assert_eq!(p.theme.editors.pc, None);
    }

    #[test]
    fn the_editors_colors_are_read() {
        let mut text = String::from("base = \"light\"\n[script]\n");
        for (i, name) in SCRIPT_COLORS.iter().enumerate() {
            text.push_str(&format!("{name} = \"#0{i}0{i}0{i}\"\n"));
        }
        text.push_str(
            "background = \"#fafaf0\"\n[conversation]\nnpc = \"#aa0000\"\npc = \"#0000aa\"\n",
        );
        let p = UserTheme::parse(&text).unwrap();
        assert_eq!(p.warnings, vec![]);
        let e = p.theme.editors;
        for (i, c) in e.script.iter().enumerate() {
            let v = i as u8;
            assert_eq!(*c, Some(Color32::from_rgb(v, v, v)));
        }
        assert_eq!(e.script_background, Some(Color32::from_rgb(0xfa, 0xfa, 0xf0)));
        assert_eq!(
            (e.npc, e.pc),
            (Some(Color32::from_rgb(0xaa, 0, 0)), Some(Color32::from_rgb(0, 0, 0xaa)))
        );
        // The tokens are the base's.
        assert_eq!(p.theme.tokens, Tokens::LIGHT);
    }

    #[test]
    fn a_bad_color_is_an_error_with_its_line_and_keeps_the_base() {
        for bad in ["\"#12345\"", "\"123456\"", "\"#gg0000\"", "12", "\"#1234567\"", "\"#ééé\""]
        {
            let text = format!("base = \"light\"\n[colors]\npanel = \"#000000\"\ntext = {bad}\n");
            let e = UserTheme::parse(&text).unwrap_err();
            assert_eq!(e.problem.line, Some(4), "{bad}: {e:?}");
            assert!(e.problem.message.starts_with("text is not a color"), "{bad}: {e:?}");
            assert_eq!(e.base, Some(Theme::Light), "{bad}");
        }
        let e = UserTheme::parse("base = \"dark\"\n\n[script]\n\ncomment = \"red\"").unwrap_err();
        assert_eq!((e.problem.line, e.base), (Some(5), Some(Theme::Dark)));
    }

    #[test]
    fn a_bad_base_is_an_error_with_its_line() {
        let e = UserTheme::parse("name = \"X\"\nbase = \"grey\"\n").unwrap_err();
        assert_eq!((e.problem.line, e.base), (Some(2), None));
        let e = UserTheme::parse("name = \"X\"\n\nbase = 1\n").unwrap_err();
        assert_eq!(e.problem.line, Some(3));
        let e = UserTheme::parse("name = \"X\"\n").unwrap_err();
        assert_eq!((e.problem.line, e.base), (None, None));
        assert!(e.problem.message.contains("no base"));
    }

    #[test]
    fn bad_toml_is_an_error_with_its_line() {
        for (text, line) in [
            ("base = \"dark\"\n[colors]\npanel = \"#000000\n", 3),
            ("base = \"dark\"\n\n\n[colors\n", 4),
            ("base = \"dark\"\nbase = \"light\"\n", 2),
            ("\u{feff}base = \"dark\"\n= 3\n", 2),
        ] {
            let e = UserTheme::parse(text).unwrap_err();
            assert_eq!(e.problem.line, Some(line), "{text:?}: {e:?}");
            assert!(!e.problem.message.is_empty());
        }
        // A table where colors are, a name that is not text.
        let e = UserTheme::parse("base = \"dark\"\ncolors = 3\n").unwrap_err();
        assert_eq!(e.problem.line, Some(2));
        let e = UserTheme::parse("name = 3\nbase = \"dark\"\n").unwrap_err();
        assert_eq!((e.problem.line, e.base), (Some(1), Some(Theme::Dark)));
    }

    /// Never panics on what it is given: every prefix of a good file, and
    /// bytes that are not text.
    #[test]
    fn truncated_files_never_panic() {
        let (text, _) = every_token_file("dark");
        let text = format!("{text}[script]\ncomment = \"#00ff00\"\n# é ü\n");
        for end in 0..=text.len() {
            if text.is_char_boundary(end) {
                let _ = UserTheme::parse(&text[..end]);
            }
        }
        assert_eq!(line_of("a\nb", 99), 2);
        assert_eq!(line_of("é\n", 1), 1);
    }

    #[test]
    fn save_theme_as_writes_all_90_tokens_and_reads_back_equal() {
        for base in Theme::ALL {
            let mut theme = UserTheme::built_in(base);
            theme.name = "Mine \"quoted\" \\ é".into();
            theme.tokens.panel = Color32::from_rgb(1, 2, 3);
            theme.tokens.cell_range = Color32::from_rgba_unmultiplied(39, 101, 161, 56);
            theme.editors.script[3] = Some(Color32::from_rgb(9, 8, 7));
            theme.editors.npc = Some(Color32::from_rgb(200, 0, 0));
            let text = theme.to_toml();
            let colors = text.split("[colors]").nth(1).unwrap().split("\n[").next().unwrap();
            let set = colors.lines().filter(|l| l.contains(" = \"#")).count();
            assert_eq!(set, 90, "{text}");
            let back = UserTheme::parse(&text).unwrap();
            assert_eq!(back.warnings, vec![]);
            assert_eq!(back.theme, theme, "{text}");
            // The built-in themes themselves.
            let plain = UserTheme::built_in(base);
            assert_eq!(UserTheme::parse(&plain.to_toml()).unwrap().theme, plain);
        }
    }

    #[test]
    fn colors_are_written_as_they_are_read() {
        for text in ["#000000", "#ffffff", "#1d5488", "#00000000", "#ffffff2e", "#0000008c"] {
            assert_eq!(color_text(parse_color(text).unwrap()), text);
        }
        // A color that is not opaque is kept premultiplied (egui's
        // `Color32`), so a written color reads back the same color, though
        // the text of a faint one may come back a step off (`#1c222c38`
        // as `#1b202e38`).
        for a in 1..=255u8 {
            for (r, g, b) in [(28, 34, 44), (255, 255, 255), (39, 101, 161), (1, 2, 3)] {
                let c = Color32::from_rgba_unmultiplied(r, g, b, a);
                assert_eq!(parse_color(&color_text(c)), Some(c), "{c:?}");
            }
        }
        assert_eq!(parse_color("#ABCDEF"), Some(Color32::from_rgb(0xab, 0xcd, 0xef)));
        for bad in ["", "#", "abcdef", "#abcde", "#abcdefa", "#abcdefabc", "#+bcdef"] {
            assert_eq!(parse_color(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_contrast_report_names_text_under_four_and_a_half_to_one() {
        assert_eq!(low_contrast(&Tokens::DARK), vec![]);
        assert_eq!(low_contrast(&Tokens::LIGHT), vec![]);
        let mut t = Tokens::DARK;
        t.text_3 = Color32::from_rgb(0x50, 0x50, 0x50);
        // (Disabled text is exempt: never named.)
        t.text_off = t.panel;
        let low = low_contrast(&t);
        let named: Vec<_> = low.iter().map(|l| (l.text, l.surface)).collect();
        assert_eq!(
            named,
            vec![("text-3", "panel"), ("text-3", "bar"), ("text-3", "base"), ("text-3", "inset")]
        );
        assert!(low.iter().all(|l| l.ratio < 4.5 && l.ratio >= 1.0));
        // A surface that is not opaque is taken over the panel.
        let mut t = Tokens::LIGHT;
        t.inset = Color32::from_rgba_unmultiplied(0, 0, 0, 0);
        assert_eq!(low_contrast(&t), vec![], "an inset that is see-through is the panel");
    }

    #[test]
    fn the_folder_lists_its_theme_files_by_name() {
        let dir = mg_testkit::test_output().join("uikit-theme-list");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("b.toml"), "name = \"Alpha\"\nbase = \"light\"\n").unwrap();
        std::fs::write(dir.join("a.toml"), "name = \"Beta\"\nbase = \"dark\"\n").unwrap();
        std::fs::write(dir.join("broken.toml"), "base = \"dark\"\n[colors\n").unwrap();
        std::fs::write(dir.join("notes.txt"), "not a theme").unwrap();
        let names: Vec<_> = list(&dir).into_iter().map(|e| (e.name, e.file, e.base)).collect();
        assert_eq!(
            names,
            vec![
                ("Alpha".into(), "b.toml".into(), Some(Theme::Light)),
                ("Beta".into(), "a.toml".into(), Some(Theme::Dark)),
                ("broken".into(), "broken.toml".into(), None),
            ]
        );
        assert_eq!(list(&dir.join("not-there")), vec![]);
    }

    #[test]
    fn the_watch_reads_the_file_again_when_it_changes() {
        let dir = mg_testkit::test_output().join("uikit-theme-watch");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("w.toml");
        std::fs::write(&file, "base = \"dark\"\n[colors]\npanel = \"#010101\"\n").unwrap();
        let mut w = Watch::default();
        let r = w.follow(Some(&dir), Some("w.toml"), 0.0).expect("read at once");
        assert_eq!((r.error, r.warnings), (None, vec![]));
        assert_eq!(w.theme().unwrap().tokens.panel, Color32::from_rgb(1, 1, 1));
        assert_eq!(w.theme().unwrap().name, "w", "named after its file where it gives none");
        // Not looked at again within the second.
        assert_eq!(w.follow(Some(&dir), Some("w.toml"), 0.5), None);
        // Changed (a later modified time): read again at the next look.
        std::fs::write(&file, "base = \"light\"\n[colors]\npanel = \"#020202\"\n").unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
        std::fs::File::options().write(true).open(&file).unwrap().set_modified(later).unwrap();
        assert_eq!(w.follow(Some(&dir), Some("w.toml"), 0.9), None);
        assert!(w.follow(Some(&dir), Some("w.toml"), 1.2).is_some());
        assert_eq!(w.theme().unwrap().tokens.panel, Color32::from_rgb(2, 2, 2));
        assert_eq!(w.base(), Some(Theme::Light));
        // Unchanged: looked at, not read.
        assert_eq!(w.follow(Some(&dir), Some("w.toml"), 3.0), None);
        // Broken: an error with its line, and the base kept.
        std::fs::write(&file, "base = \"dark\"\n[colors]\npanel = \"#0\"\n").unwrap();
        let later = later + std::time::Duration::from_secs(5);
        std::fs::File::options().write(true).open(&file).unwrap().set_modified(later).unwrap();
        let r = w.follow(Some(&dir), Some("w.toml"), 4.5).unwrap();
        assert_eq!(r.error.unwrap().line, Some(3));
        assert_eq!((w.theme(), w.base()), (None, Some(Theme::Dark)));
        // A built-in theme chosen: nothing followed.
        assert_eq!(w.follow(Some(&dir), None, 5.0), None);
        assert_eq!((w.file(), w.base()), (None, None));
        // A file that is not there.
        let r = w.follow(Some(&dir), Some("gone.toml"), 6.0).unwrap();
        assert_eq!(r.error.unwrap().line, None);
    }

    /// The sample themes in the manual (`docs/themes`) read without a
    /// warning, and meet 4.5:1.
    #[test]
    fn the_sample_themes_read_cleanly() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/themes");
        let found = list(&dir);
        assert!(found.len() >= 2, "{found:?}");
        let mut bases = Vec::new();
        for e in found {
            let p = read(&dir, &e.file).unwrap_or_else(|err| panic!("{}: {err:?}", e.file));
            assert_eq!(p.warnings, vec![], "{}", e.file);
            assert_eq!(low_contrast(&p.theme.tokens), vec![], "{}", e.file);
            bases.push(p.theme.base);
        }
        assert!(bases.contains(&Theme::Dark) && bases.contains(&Theme::Light));
    }
}
