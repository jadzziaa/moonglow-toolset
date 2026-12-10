//! The project file: a team's rules for Moonglow, kept with the module
//! in version control (`moonglow.toml`, beside `nasher.cfg` in a nasher
//! project, at the root of a module folder), and a builder's own part
//! beside it (`.moonglow/user.toml`, which no one else shares).
//!
//! ```toml
//! [make_static]                       # Make Placeables Static leaves these dynamic:
//! keep_variables = ["tdod_*"]         # a placeable with a variable so named
//! keep_tags = ["LAMP_*"]              # a placeable whose tag matches
//! keep_resrefs = ["tdod_*"]           # one made from a blueprint so named
//!
//! [tags]
//! unique = ["TDOD_START_*"]           # on one object only (Verify says where not)
//! unique_in_area = ["*_STORE_*"]      # on one object of each area (wins over unique)
//! paste_warning = "custom"            # builders' tags and unique ones; "any", "unique", "off"
//!                                    # (left out: as the builder's Options say)
//!
//! [store]                             # Setup Store
//! open_script = "tdod_vendor_open"    # the reply that opens the store runs this
//! tag = "{area}_STORE_{n}"            # the store's tag
//! blueprint = "tdod_vendor"           # the store blueprint offered first
//! keeper_variable = "tdod_store"      # the shopkeeper's String variable: the store's tag
//!
//! [resrefs]
//! pattern = "{code}_{name}"           # a new ResRef, by the builder's code
//!
//! [pack]                              # a nasher project's Pack
//! compile_models = true               # models kept as text go in compiled
//!
//! [talk]                              # text typed into the custom talk table
//! typed = true                        # on for everyone (off unless said: each builder's Options)
//! lines = "100000-149999"             # the lines it takes (0 is StrRef 16777216)
//! map = "tlk/strings.strrefs.json"    # mg tlk-alloc's map: its lines are never taken
//! [talk.builders]                     # a builder's own part, by their code
//! ab = "100000-109999"
//!
//! [palette.kind]                      # a grouping of the palettes: Group by's "Kind"
//! types = ["utp"]                     # the palettes it is offered in (left out: all)
//! words_of = '^.*?:\s*(.*?)\s*(\(|$)' # the part of a name its words come from
//! from = "palette_kinds.toml"         # lists a tool writes ("Tables" = ["dd_tbl01"])
//! [[palette.kind.group]]
//! name = "Tables"
//! names = ["table", "desk"]           # whole words of a name, case and accents ignored
//! resrefs = ["dd_*_tbl*"]             # or ResRef patterns
//!
//! [fields.door]                       # Properties' fields of doors, by GFF label
//! Fort = { label = "Armor class", tooltip = "The door's armor class." }
//! Hardness = { hidden = true }        # not drawn (the value is kept)
//! "MiscVisuals/MouseCursor" = { label = "Pointer" }   # a field in a struct
//! ClassList = { label = "Paths" }     # a list: its page's or section's title
//! "ClassList/Class" = { label = "Path" }              # a list's column
//! "row:Scale" = { tooltip = "…" }     # a row of several fields, by its name
//! ```
//!
//! And in `.moonglow/user.toml`, the builder's own:
//!
//! ```toml
//! [builder]
//! code = "ab"                         # new ResRefs begin ab_ (by the pattern)
//!
//! [nwnx]                              # either file (crate::nwnx)
//! home = "~/.local/opt/nwnx/current"  # NWNX's folder on this machine
//! ```
//!
//! A key the file doesn't know, or a value of the wrong kind, is a
//! warning with its file and line, and the rest is read; a file that is
//! no TOML is an error, and Moonglow works as without one. Without the
//! file, everything is as Moonglow does it for any module.
//!
//! The builder's own part is a file and not Moonglow's settings so that
//! the command line and a team's installer read and write it as the
//! window does, and it moves with the checkout. Its folder is kept out of
//! version control by itself (Moonglow writes a `.gitignore` of `*` into
//! it), so that no builder's code is committed for everyone, as a
//! `moonglow.user.toml` beside the team's file would be by a `git add .`.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use mg_core::{ResRef, ResType};
use regex_lite::Regex;
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::ModuleLocation;

/// The team's file, in the project's root (beside a `.mod`, the
/// module's name before it: `krezk.moonglow.toml`).
pub const FILE_NAME: &str = "moonglow.toml";

/// The key of `[commands]` that names the command run as the module opens
/// ([`ProjectFile::on_open`]), never a command of its own.
pub const ON_OPEN: &str = "on_open";

/// Where a module's project files are: a project's root (a nasher
/// project's or a module folder's) and the files' names in it, or, for a
/// module kept in one file, its folder and the files named by the module
/// (`krezk.mod`: `krezk.moonglow.toml` and `krezk.variables.toml`
/// beside it), as that folder holds other modules too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The folder the files are in.
    pub root: PathBuf,
    /// The module's name, for a `.mod`'s.
    module: Option<String>,
}

impl Place {
    /// A project's root's.
    pub fn folder(root: &Path) -> Place {
        Place { root: root.to_path_buf(), module: None }
    }

    /// A `.mod`'s: its folder's files named by it.
    pub fn beside(archive: &Path) -> Option<Place> {
        let module = archive.file_stem()?.to_str()?.to_string();
        let root = archive.parent().unwrap_or(Path::new(".")).to_path_buf();
        Some(Place { root, module: Some(module) })
    }

    /// Whether it is a `.mod`'s (whose folder holds other modules: no
    /// builder's own file, claims, commands or plugins of its own).
    pub fn is_beside(&self) -> bool {
        self.module.is_some()
    }

    fn named(&self, file: &str) -> PathBuf {
        match &self.module {
            Some(m) => self.root.join(format!("{m}.{file}")),
            None => self.root.join(file),
        }
    }

    /// The team's file.
    pub fn team(&self) -> PathBuf {
        self.named(FILE_NAME)
    }

    /// The described variables' file.
    pub fn variables(&self) -> PathBuf {
        self.named(crate::var_desc::FILE_NAME)
    }

    /// The builder's own file (none beside a `.mod`).
    pub fn user(&self) -> Option<PathBuf> {
        self.module.is_none().then(|| ProjectFile::user_path(&self.root))
    }

    /// The team's file's name, as messages say it.
    pub fn team_name(&self) -> String {
        self.team().file_name().map_or_else(|| FILE_NAME.into(), |n| n.to_string_lossy().into())
    }
}
/// The builder's own folder, in the project's root, and its file.
pub const USER_DIR: &str = ".moonglow";
pub const USER_FILE: &str = "user.toml";

/// Names matched by globs (`TDOD_START_*`, `lamp_[0-9]*`, `{a,b}_*`),
/// whatever their case: `*` any run, `?` one character, `[abc]`, `[a-z]`
/// and `[!...]` sets, `{a,b}` alternatives, each on the whole name. The one
/// glob rule of `[used]`, `[make_static]`, `[tilesets] hidden` and what
/// Verify leaves out ([`crate::doctor::Skip`]).
#[derive(Debug, Clone, Default)]
pub struct Patterns {
    pub globs: Vec<String>,
    regexes: Vec<Regex>,
    /// All of them in one: a name most match none of is tried once, not
    /// once a glob (Verify's leave-outs over a module's tens of thousands
    /// of resources).
    any: Option<Regex>,
}

impl PartialEq for Patterns {
    fn eq(&self, other: &Self) -> bool {
        self.globs == other.globs
    }
}

impl Patterns {
    /// The globs, each as nasher reads one; a glob that can't be read is
    /// said, and left out.
    pub fn new(globs: &[&str]) -> Result<Patterns, String> {
        let mut p = Patterns::default();
        let mut bodies = Vec::new();
        for g in globs {
            let rx = crate::nasher::glob::to_regex(g, true)?;
            p.regexes.push(Regex::new(&rx).map_err(|e| format!("{g}: {e}"))?);
            p.globs.push(g.to_string());
            // (Each is `^(?i)...$`: the parts between, joined.)
            bodies.push(format!("(?:{})", &rx["^(?i)".len()..rx.len() - 1]));
        }
        if p.globs.len() > 1 {
            p.any = Regex::new(&format!("^(?i)(?:{})$", bodies.join("|"))).ok();
        }
        Ok(p)
    }

    pub fn is_empty(&self) -> bool {
        self.globs.is_empty()
    }

    /// The glob a name matches first.
    pub fn matching(&self, name: &str) -> Option<&str> {
        self.hits(name).next().map(|i| self.globs[i].as_str())
    }

    /// The indices of the globs a name matches, in their order.
    pub fn hits<'a>(&'a self, name: &'a str) -> impl Iterator<Item = usize> + 'a {
        let maybe = self.any.as_ref().is_none_or(|any| any.is_match(name));
        (self.regexes.iter().enumerate())
            .filter(move |(_, r)| maybe && r.is_match(name))
            .map(|(i, _)| i)
    }

    pub fn matches(&self, name: &str) -> bool {
        self.matching(name).is_some()
    }
}

/// What Make Placeables Static leaves dynamic beyond what it always does
/// (`[make_static]`).
#[derive(Debug, Clone, PartialEq)]
pub struct StaticRules {
    /// A placeable with a variable of a name these match: any variable
    /// (`*`) unless the file says which (none: `[]`).
    pub keep_variables: Patterns,
    /// A placeable whose tag these match.
    pub keep_tags: Patterns,
    /// A placeable whose blueprint's ResRef (`TemplateResRef`) these match.
    pub keep_resrefs: Patterns,
    /// Not of the file: the module's scripts' string literals, so that a
    /// placeable whose tag a script names stays dynamic
    /// ([`StaticRules::with_scripts`]; none until it is called).
    pub scripts: crate::areas::ScriptStrings,
    /// Not of the file: placeables.2da's rows of flickering lights
    /// (`crate::lights::flickering_rows`), which stay dynamic, as the game
    /// plays no static placeable's flicker
    /// ([`StaticRules::with_flickering_rows`]; none until it is called).
    pub flickering_rows: std::collections::BTreeSet<u32>,
}

impl StaticRules {
    /// These rules, with the string literals of `module`'s scripts read
    /// ([`crate::areas::ScriptStrings::of`]).
    pub fn with_scripts(mut self, module: &crate::Module) -> StaticRules {
        self.scripts = crate::areas::ScriptStrings::of(module);
        self
    }

    /// These rules, with the rows of placeables.2da `table` (the copy the
    /// game reads) that are flickering lights.
    pub fn with_flickering_rows(mut self, table: &mg_2da::TwoDa) -> StaticRules {
        self.flickering_rows = crate::lights::flickering_rows(table);
        self
    }
}

impl Default for StaticRules {
    fn default() -> Self {
        StaticRules {
            keep_variables: Patterns::new(&["*"]).expect("a glob"),
            keep_tags: Patterns::default(),
            keep_resrefs: Patterns::default(),
            scripts: Default::default(),
            flickering_rows: Default::default(),
        }
    }
}

/// Which duplicate tags a paste or a copy says it made (never a static
/// placeable's: scenery).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasteWarning {
    /// Tags a builder set (an object's tag that isn't its blueprint's
    /// own, or one whose blueprint isn't found), and those `[tags]
    /// unique` names: copies of a rock tagged as its blueprint are quiet.
    Custom,
    /// Every tag the paste puts on a second object.
    Any,
    /// Only those `[tags] unique` names.
    Unique,
    Off,
}

/// `[tags]`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TagRules {
    /// Tags that must be on one object of the module only.
    pub unique: Patterns,
    /// Tags that must be on one object of each area only (a store's, which
    /// a script looks for in its own area): another area may have one too.
    /// A tag these name is held to them, though `unique` names it too.
    pub unique_in_area: Patterns,
    /// `paste_warning`, where the file says (the team's rule, which wins
    /// over the builder's option: [`TagRules::paste_warning_or`]).
    pub paste_warning: Option<PasteWarning>,
}

/// Where the project wants a tag on one object only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// In the whole module (`unique`).
    Module,
    /// In each area (`unique_in_area`).
    Area,
}

impl TagRules {
    /// The pattern that wants `tag` unique, and where: in each area if
    /// `unique_in_area` names it (the narrower rule, which a team writes
    /// for the tags a broader `unique` glob takes in too), else in the
    /// module if `unique` does.
    pub fn unique_for(&self, tag: &str) -> Option<(&str, Scope)> {
        (self.unique_in_area.matching(tag).map(|p| (p, Scope::Area)))
            .or_else(|| self.unique.matching(tag).map(|p| (p, Scope::Module)))
    }

    /// What a paste warns of: the project's `paste_warning` where it
    /// says, else as the builder's option (Options › General › Show
    /// duplicate tags warning): on, the tags a builder set
    /// ([`PasteWarning::Custom`]); off, those the project wants unique
    /// only, its own rule (none without `unique` and `unique_in_area`).
    pub fn paste_warning_or(&self, builder_warns: bool) -> PasteWarning {
        self.paste_warning.unwrap_or(if builder_warns {
            PasteWarning::Custom
        } else {
            PasteWarning::Unique
        })
    }

    /// Whether the project wants any tag unique.
    pub fn any_unique(&self) -> bool {
        !self.unique.is_empty() || !self.unique_in_area.is_empty()
    }
}

/// Setup Store's settings (`[store]`); each left out is as Aurora does it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StoreRules {
    /// The script the reply that opens the store runs, in place of the
    /// `openstoreNNN` the wizard writes.
    pub open_script: Option<ResRef>,
    /// The store's tag: `{area}` is the area's tag, `{n}` a number that
    /// makes it the only one in the module (one is added at the end where
    /// the pattern has none and the tag is taken).
    pub tag: Option<String>,
    /// The store blueprint chosen at first.
    pub blueprint: Option<ResRef>,
    /// A String variable set on the shopkeeper to the store's tag.
    pub keeper_variable: Option<String>,
}

/// `[pack]`: what a nasher project's Pack does on the way in.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PackRules {
    /// `compile_models`: the models kept as text are compiled into the
    /// target's file (`Module::target_archive_with`), as `mg pack
    /// --compile-models` compiles a folder's; off, they go in as text.
    pub compile_models: bool,
}

/// `[lights]`: lights of any color and reach, as content Moonglow writes
/// ([`crate::lights`]): off unless asked for.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LightRules {
    /// `generated`: the team's word, which wins over the builder's
    /// Options › Areas (none: the builder's).
    pub generated: Option<bool>,
    /// `hak`: the hak (its name, without `.hak`) the lights go into, the
    /// one offered first.
    pub hak: Option<String>,
    /// `first_row`: the least placeables.2da row a light takes (a range
    /// the team keeps for them).
    pub first_row: Option<usize>,
}

impl LightRules {
    /// Whether lights are made as content: the project's `generated`
    /// where it says, else the builder's option.
    pub fn generated_or(&self, builder: bool) -> bool {
        self.generated.unwrap_or(builder)
    }
}

/// `[used]`: what the Unused report counts as used though nothing in the
/// module names it, by name or glob: a script `ExecuteScript` runs by a
/// name made as it runs (`"ai_" + sMode`), a blueprint `CreateObject`
/// makes so, a conversation `ActionStartConversation` starts so.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UsedRules {
    pub scripts: Patterns,
    pub conversations: Patterns,
    /// Blueprints of any type (`.utc`, `.uti`…), by their ResRef.
    pub blueprints: Patterns,
}

impl UsedRules {
    /// The key of `[used]` that holds a resource type's names: `scripts`
    /// (source and compiled), `conversations`, `blueprints`; none for a
    /// type the report doesn't judge.
    pub fn key_for(t: ResType) -> Option<&'static str> {
        match t {
            ResType::NSS | ResType::NCS => Some("scripts"),
            ResType::DLG => Some("conversations"),
            t if mg_rules::ObjectKind::from_restype(t).is_some() => Some("blueprints"),
            _ => None,
        }
    }

    /// The patterns of a key of `[used]` (`scripts`...).
    pub fn of(&self, key: &str) -> Option<&Patterns> {
        match key {
            "scripts" => Some(&self.scripts),
            "conversations" => Some(&self.conversations),
            "blueprints" => Some(&self.blueprints),
            _ => None,
        }
    }

    /// The pattern that marks a resource as used, where one does.
    pub fn marking(&self, resref: ResRef, t: ResType) -> Option<&str> {
        self.of(Self::key_for(t)?)?.matching(&resref.to_string_lossy())
    }

    pub fn is_empty(&self) -> bool {
        self.scripts.is_empty() && self.conversations.is_empty() && self.blueprints.is_empty()
    }
}

/// The builder's own settings (`.moonglow/user.toml`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UserSettings {
    /// `[builder] code`: the builder's code, which the ResRefs Moonglow
    /// proposes for new resources start with (by `[resrefs] pattern`),
    /// in lower case.
    pub builder_code: Option<String>,
}

/// A command the project names (`[commands]`), which File › Project runs
/// in the project's folder: the team's update and submit scripts.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectCommand {
    /// Its name in the file (`update`).
    pub name: String,
    /// Its name in the menu (`Update`, or the file's `label`).
    pub label: String,
    /// What runs, on this system (none: the file gives none for it).
    pub run: Option<String>,
    /// Whether it may write the module's files (`writes = false`: it
    /// writes none, as a submit, so the haks stay open while it runs).
    /// The module's files are read again after it either way.
    pub writes: bool,
    /// Whether the module's haks are closed while it runs, so that it may
    /// write over them (`releases_haks = false`: kept open, as a command
    /// that changes the module's files but no hak, an update by git, has
    /// them). The module's files are read again after it either way, and
    /// the haks follow a changed hak list then.
    pub releases_haks: bool,
    /// The keys it asks for (`key = "Ctrl+Shift+U"`), as a plugin's
    /// command does: the builder's own in Options › Keyboard win.
    pub key: Option<String>,
    /// Whether it reads what the builder types (`input = true`: its
    /// standard input is the line under its output while it runs, a
    /// question it asks answered there). Else its input is closed, so a
    /// question it asks has its answer empty at once rather than waiting.
    pub input: bool,
    /// Whether it is given a picture of the area view (`view_picture =
    /// true`): Moonglow writes the view shown last to a PNG before it
    /// runs, and names the file in `MOONGLOW_VIEW_PNG`.
    pub view_picture: bool,
}

impl ProjectCommand {
    /// Whether the module's haks are closed while it runs: not for one
    /// that writes none of the module's files (`writes = false`) nor one
    /// that keeps them open (`releases_haks = false`).
    pub fn lets_haks_go(&self) -> bool {
        self.writes && self.releases_haks
    }
}

/// `[nwsync] upload`: the command Build › Publish to NWSync runs to send
/// the repository to the web server that serves it, once for each of its
/// parts in turn (`{folder}` the repository, `{part}` the part:
/// [`crate::nwsync::upload_command`]).
#[derive(Debug, Clone, PartialEq)]
pub struct UploadCommand {
    /// What runs, on this system (none: the file gives none for it).
    pub run: Option<String>,
    /// Whether it reads what the builder types (`input = true`), as a
    /// project's command does.
    pub input: bool,
    /// From the builder's own file (`.moonglow/user.toml`), which wins
    /// over the team's.
    pub own: bool,
}

/// A command's name in the menu, from its name in the file:
/// `run_tests` is Run Tests.
pub(crate) fn label_of(name: &str) -> String {
    let words = name.replace(['_', '-'], " ");
    let mut c = words.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// The pattern a new ResRef is made by when the builder has a code
/// (`[resrefs] pattern`): the code, then `_`, then the name.
pub const DEFAULT_PATTERN: &str = "{code}_{name}";

/// The longest builder code: a ResRef is 16 characters, and the name
/// keeps most of them.
pub const MAX_CODE: usize = 8;

/// The fewest characters a pattern leaves the name (and its number).
const MIN_ROOM: usize = 6;

/// How the ResRefs Moonglow proposes for new resources are made: the
/// builder's code put into the team's pattern, before and after the name
/// (none: as Aurora makes them).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Naming {
    before: String,
    after: String,
}

impl Naming {
    /// The naming of a code and a pattern (`{code}` and `{name}` in it;
    /// [`pattern_problem`] says whether it is one), `{kind}` left out.
    pub fn new(code: &str, pattern: &str) -> Naming {
        Naming::of_kind(code, pattern, "")
    }

    /// The naming of a code and a pattern for a kind of resource: `kind`
    /// in place of `{kind}` (`n_`, for a creature, by `[resrefs]
    /// kinds`).
    pub fn of_kind(code: &str, pattern: &str, kind: &str) -> Naming {
        let filled = pattern.replace("{code}", code).replace("{kind}", kind).to_ascii_lowercase();
        let (before, after) = filled.split_once("{name}").unwrap_or((filled.as_str(), ""));
        Naming { before: before.to_string(), after: after.to_string() }
    }

    /// Whether ResRefs are made as Aurora makes them (no code).
    pub fn is_plain(&self) -> bool {
        self.before.is_empty() && self.after.is_empty()
    }

    /// What goes before the name (`ab_`).
    pub fn before(&self) -> &str {
        &self.before
    }

    /// What goes after it (with a pattern `{name}_{code}`).
    pub fn after(&self) -> &str {
        &self.after
    }

    /// How many characters the name and its number have.
    pub fn room(&self) -> usize {
        16usize.saturating_sub(self.before.len() + self.after.len())
    }

    /// The name without the builder's own code where it begins (or ends)
    /// with it, so that a copy of `ab_sword` is `ab_sword001`, never
    /// `ab_ab_sword001`; another builder's code is kept.
    pub fn strip<'a>(&self, name: &'a str) -> &'a str {
        let mut s = name;
        let b = self.before.len();
        if b > 0
            && s.len() > b
            && s.is_char_boundary(b)
            && s[..b].eq_ignore_ascii_case(&self.before)
        {
            s = &s[b..];
        }
        let a = self.after.len();
        if a > 0
            && s.len() > a
            && s.is_char_boundary(s.len() - a)
            && s[s.len() - a..].eq_ignore_ascii_case(&self.after)
        {
            s = &s[..s.len() - a];
        }
        s
    }

    /// A ResRef's text: the name (without the builder's code it has, cut
    /// so that its number and the code fit in 16 characters) and its
    /// number, in the pattern. Plain, the name cut to leave room for the
    /// number, as Aurora's wizards do.
    pub fn fit(&self, name: &str, number: &str) -> String {
        let name = self.strip(name);
        let room = self.room().saturating_sub(number.len());
        let cut = name.char_indices().nth(room).map_or(name.len(), |(i, _)| i);
        let mut s = format!("{}{}{number}{}", self.before, &name[..cut], self.after);
        s.make_ascii_lowercase();
        while s.len() > 16 {
            s.pop();
        }
        s
    }

    /// The ResRef [`Naming::fit`] makes, or none where that is no ResRef.
    pub fn resref(&self, name: &str, number: &str) -> Option<ResRef> {
        ResRef::from_str(&self.fit(name, number)).ok().filter(|r| !r.is_empty())
    }

    /// The first of `name` numbered from `from` (`name001`, `name002`...,
    /// [`Naming::fit`] each) that `taken` doesn't name: how every new
    /// resource Moonglow numbers is named (a copy, a blueprint a wizard
    /// makes, a store's conversation, a conversation imported). Past 999,
    /// the number has four digits; none past 9999.
    pub fn numbered(&self, name: &str, from: u32, taken: &dyn Fn(&str) -> bool) -> Option<ResRef> {
        (from.max(1)..10_000)
            .map(|n| self.fit(name, &format!("{n:03}")))
            .find(|s| !taken(s))
            .and_then(|s| ResRef::from_str(&s).ok().filter(|r| !r.is_empty()))
    }
}

/// What is wrong with a builder code, or none where it is one: letters,
/// digits and `_`, at most [`MAX_CODE`] of them.
pub fn code_problem(code: &str) -> Option<String> {
    if code.is_empty() {
        return Some("empty".into());
    }
    if let Some(c) = code.chars().find(|c| !(c.is_ascii_alphanumeric() || *c == '_')) {
        return Some(format!("\"{c}\": a code is letters, digits and _"));
    }
    if code.len() > MAX_CODE {
        return Some(format!("{} characters: a code has at most {MAX_CODE}", code.len()));
    }
    None
}

/// What is wrong with a ResRef pattern, or none where it is one:
/// `{name}` once, `{code}` (the builder's) and `{kind}` (the kind's text,
/// at most `longest_kind` characters) at most once each, the rest
/// letters, digits and `_`, leaving a name room by a code of
/// [`MAX_CODE`]. A pattern without `{code}` is the team's for everyone
/// (`tdod_{name}`).
pub fn pattern_problem(pattern: &str, longest_kind: usize) -> Option<String> {
    let mut rest = pattern;
    let (mut fixed, mut code, mut kind, mut name) = (0, 0, 0, 0);
    while let Some(c) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix("{code}") {
            code += 1;
            rest = after;
        } else if let Some(after) = rest.strip_prefix("{kind}") {
            kind += 1;
            rest = after;
        } else if let Some(after) = rest.strip_prefix("{name}") {
            name += 1;
            rest = after;
        } else if c == '{' {
            let word = rest.split('}').next().unwrap_or(rest);
            return Some(format!("{word}}} is none of {{code}}, {{kind}} and {{name}}"));
        } else if !(c.is_ascii_alphanumeric() || c == '_') {
            return Some(format!("\"{c}\": a ResRef is letters, digits and _"));
        } else {
            fixed += 1;
            rest = &rest[c.len_utf8()..];
        }
    }
    if name != 1 || code > 1 || kind > 1 {
        return Some("it is to have {name} once, and {code} and {kind} at most once".into());
    }
    let code = if code == 1 { MAX_CODE } else { 0 };
    let kind = if kind == 1 { longest_kind } else { 0 };
    if 16 < fixed + code + kind + MIN_ROOM {
        let by = match (code > 0, kind > 0) {
            (true, true) => format!(" (by a code of {MAX_CODE} and a kind's {kind})"),
            (true, false) => format!(" (by a code of {MAX_CODE})"),
            (false, true) => format!(" (by a kind's {kind})"),
            (false, false) => String::new(),
        };
        return Some(format!(
            "it leaves a name fewer than {MIN_ROOM} of a ResRef's 16 characters{by}"
        ));
    }
    None
}

/// The kinds of resources a pattern's `{kind}` tells apart (`[resrefs]
/// kinds`), and the resource types of each.
pub const KINDS: [(&str, &[ResType]); 12] = [
    ("area", &[ResType::ARE, ResType::GIT, ResType::GIC]),
    ("creature", &[ResType::UTC]),
    ("door", &[ResType::UTD]),
    ("encounter", &[ResType::UTE]),
    ("item", &[ResType::UTI]),
    ("placeable", &[ResType::UTP]),
    ("sound", &[ResType::UTS]),
    ("store", &[ResType::UTM]),
    ("trigger", &[ResType::UTT]),
    ("waypoint", &[ResType::UTW]),
    ("script", &[ResType::NSS, ResType::NCS]),
    ("conversation", &[ResType::DLG]),
];

/// The kind (of [`KINDS`]) a resource type is.
pub fn kind_of(t: ResType) -> Option<&'static str> {
    KINDS.iter().find(|(_, types)| types.contains(&t)).map(|(k, _)| *k)
}

/// A hak's source, as `[haks]` names it: `name = "path"`, or
/// `name = { path = "path", target = "target" }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HakLink {
    /// The nasher project's folder, from the project file's folder (`""`
    /// or `"."`: that folder itself).
    pub path: String,
    /// The target that packs the hak, where it is not the one whose file
    /// is the hak's.
    pub target: Option<String>,
}

/// A project's rules, as its files say them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProjectFile {
    /// The team's file, where it was looked for (there or not).
    pub path: Option<PathBuf>,
    /// Whether the team's file is there and was read.
    pub found: bool,
    pub make_static: StaticRules,
    pub tags: TagRules,
    pub store: Option<StoreRules>,
    /// `[used]`: what the Unused report counts as used.
    pub used: UsedRules,
    /// `[verify] skip`: what Verify leaves out for the whole team, the
    /// words of Options › Verify's Also leave out and `mg verify --skip`
    /// ([`crate::doctor::Skip`]), in lower case; besides the builder's own.
    pub verify_skip: Vec<String>,
    /// What of `[verify] skip` could not be read, each also among
    /// [`ProjectFile::warnings`]: Verify says these again
    /// ([`ProjectFile::verify_refused_warnings`]).
    pub verify_refused: Vec<String>,
    /// `[tilesets] hidden`: the tilesets (resrefs, globs) the Area Wizard
    /// and Change Tileset leave out of their lists, unless the builder
    /// shows them; they stay in the game's load order, and an area on one
    /// opens as any other.
    pub hidden_tilesets: Patterns,
    /// `[pack]`: what Pack does on the way in.
    pub pack: PackRules,
    /// `[lights]`: lights made as content.
    pub lights: LightRules,
    /// `[talk]`: the custom talk table's lines text typed takes
    /// ([`crate::talk_range`]).
    pub talk: crate::talk_range::TalkRules,
    /// `[bake]`: where Bake Walkmesh to Transform puts its models and rows
    /// ([`crate::bake`]).
    pub bake: crate::bake::BakeRules,
    /// The bake's rows file as read (none without `[bake]`; empty where
    /// the file isn't there yet), or why it can't be read.
    pub baked: Option<Result<crate::bake::RowsFile, String>>,
    /// `[resrefs] pattern`: how a new ResRef is made by the builder's
    /// code, or the team's prefix (none: [`DEFAULT_PATTERN`]).
    pub resref_pattern: Option<String>,
    /// `[resrefs] kinds`: each kind's text in place of the pattern's
    /// `{kind}` (`creature = "n_"`), by the kind's name ([`KINDS`]).
    pub resref_kinds: std::collections::BTreeMap<String, String>,
    pub user: UserSettings,
    /// `[claims]`: where the team's claims table is, and what an area
    /// another builder holds is.
    pub claims: crate::claims::ClaimRules,
    /// The claims table as read (none without `[claims] file`; empty
    /// where the file isn't there yet).
    pub claim_table: Option<crate::claims::Claims>,
    /// `[haks]`: each hak's source (a nasher project), by the hak's name
    /// in lower case. The hak editor's Save updates it (GitHub issue 60).
    pub haks: std::collections::BTreeMap<String, HakLink>,
    /// `[commands]`, in the file's order.
    pub commands: Vec<ProjectCommand>,
    /// `[commands] on_open`: the name of the command (one of
    /// [`ProjectFile::commands`]) the window runs when the project's
    /// module opens, as the builder allows it.
    pub on_open: Option<String>,
    /// `[nwsync] upload`, the builder's own file's over the team's.
    pub nwsync_upload: Option<UploadCommand>,
    /// `[nwsync] source`: the NWSync server the module's haks' content is
    /// read from (`https://nwsync.example.org`), the builder's own file's
    /// over the team's ([`ProjectFile::nwsync_settings`]); `source = ""`
    /// in the builder's own file turns the team's off for them.
    pub nwsync_source: Option<String>,
    /// The team's `[nwsync] source` that `source = ""` in the builder's
    /// own file turned off for them (then `nwsync_source` is none); none
    /// where it names no server or nothing turned it off.
    pub nwsync_off: Option<String>,
    /// `[nwsync] manifest`: which of its manifests (`"latest"`, the
    /// default, or one's SHA-1), the builder's own file's over the team's.
    pub nwsync_manifest: Option<mg_nwsync::Wanted>,
    /// `[nwsync] cache`: where Moonglow keeps what it downloads, where not
    /// its own cache folder; the builder's own file's alone.
    pub nwsync_cache: Option<PathBuf>,
    /// `[nwsync] token`, or `user` and `password`, with `host`: the
    /// sign-in to a private server, the builder's own file's alone
    /// ([`mg_nwsync::Auth`], whose `Debug` hides the secret).
    pub nwsync_auth: Option<mg_nwsync::Auth>,
    /// `[nwsync] keep`: how many manifests last used a prune of the cache
    /// keeps besides the module's own (`mg nwsync-cache-prune`), the
    /// builder's own file's over the team's.
    pub nwsync_keep: Option<usize>,
    /// `[nwnx]`: NWNX for the servers Moonglow runs ([`crate::nwnx`]):
    /// `use` and `env` the builder's own file's over the team's, `home`
    /// from either (the builder's wins).
    pub nwnx: crate::nwnx::NwnxRules,
    /// The team's described variables (`variables.toml` beside the
    /// team's file): none without it.
    pub variables: crate::var_desc::Variables,
    /// Whether `variables.toml` is there and was read.
    pub variables_found: bool,
    /// `[plugins]` and the builder's `[project_plugins]`: the project's
    /// plugins, their settings' values and what the builder allowed
    /// ([`crate::project_plugins`]).
    pub plugins: crate::project_plugins::PluginRules,
    /// `[palette.*]`: the palettes' groupings of Moonglow's own, with
    /// their `from` files' lists ([`crate::palette_groups`]).
    pub palette: std::sync::Arc<crate::palette_groups::Groupings>,
    /// `[fields.*]`: the project's names, tips, and hidden fields of the
    /// door, placeable, and creature Properties ([`FieldRules`]).
    pub fields: std::sync::Arc<FieldRules>,
    /// What was not understood, which leaves the rest as it reads:
    /// `moonglow.toml:12: "colour" is not a key of [store]`.
    pub warnings: Vec<String>,
    /// A file that could not be read at all (its rules are then left out).
    pub errors: Vec<String>,
    /// The files' times and sizes when read, to see a change.
    stamps: Vec<Option<(SystemTime, u64, u64)>>,
    /// When [`ProjectFile::read_at`] started reading these files (none for
    /// defaults / in-memory reads).
    read_at: Option<SystemTime>,
    /// Where they were read from.
    place: Option<Place>,
}

fn hash_file(path: &Path) -> Option<u64> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    std::fs::read(path).ok()?.hash(&mut h);
    Some(h.finish())
}

fn stamp(path: &Path) -> Option<(SystemTime, u64, u64)> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len(), hash_file(path)?))
}

/// Checks `path` against a recorded stamp without reading file contents once its
/// modification time is comfortably past the coarse filesystem tick window at `read_at`.
fn stamp_unchanged(
    path: &Path,
    was: Option<(SystemTime, u64, u64)>,
    read_at: Option<SystemTime>,
) -> bool {
    let Ok(m) = std::fs::metadata(path) else {
        return was.is_none();
    };
    let Some((old_mtime, old_len, old_hash)) = was else {
        return false;
    };
    let Ok(mtime) = m.modified() else {
        return false;
    };
    if mtime != old_mtime || m.len() != old_len {
        return false;
    }
    if read_at
        .and_then(|t| t.duration_since(old_mtime).ok())
        .is_some_and(|d| d >= std::time::Duration::from_secs(2))
    {
        return true;
    }
    hash_file(path) == Some(old_hash)
}

/// The line (from 1) a byte of `source` is on.
pub(crate) fn line_of(source: &str, at: usize) -> usize {
    mg_core::text::line_of(source.as_bytes(), at)
}

/// What reads one file: its name, as messages give it, and its text.
pub(crate) struct Reader<'a> {
    pub(crate) name: &'a str,
    pub(crate) source: &'a str,
    pub(crate) warnings: Vec<String>,
}

pub(crate) type Entry<'i> = (&'i Spanned<Cow<'i, str>>, &'i Spanned<DeValue<'i>>);

/// A table's entries in the order the file has them.
pub(crate) fn in_order<'i>(t: &'i DeTable<'i>) -> Vec<Entry<'i>> {
    let mut entries: Vec<Entry<'i>> = t.iter().collect();
    entries.sort_by_key(|(k, _)| k.span().start);
    entries
}

impl<'a> Reader<'a> {
    pub(crate) fn warn(&mut self, at: usize, message: impl std::fmt::Display) {
        self.warnings.push(format!("{}:{}: {message}", self.name, line_of(self.source, at)));
    }

    /// A section's entries (`[name]`), or none where it is not a table.
    pub(crate) fn section<'i>(&mut self, (key, value): Entry<'i>) -> Vec<Entry<'i>> {
        match value.get_ref() {
            DeValue::Table(t) => in_order(t),
            _ => {
                self.warn(
                    key.span().start,
                    format!("\"{}\" is not a section ([…])", key.get_ref()),
                );
                Vec::new()
            }
        }
    }

    pub(crate) fn unknown(&mut self, section: &str, (key, _): Entry) {
        let message = format!("\"{}\" is not a key of [{section}]", key.get_ref());
        self.warn(key.span().start, message);
    }

    pub(crate) fn text(&mut self, (key, value): Entry) -> Option<String> {
        match value.get_ref() {
            DeValue::String(s) => Some(s.to_string()),
            _ => {
                let message = format!("{} is to be text in quotes", key.get_ref());
                self.warn(value.span().start, message);
                None
            }
        }
    }

    /// A file a section names by its path from the project file's folder
    /// (trimmed; it may be empty). One that leaves the project (an
    /// absolute path, a `..`) is a warning and is not taken: the file
    /// comes with a checkout, and could otherwise have Moonglow read, or
    /// make (the claims table), a file anywhere the builder can write.
    pub(crate) fn file_inside(&mut self, entry: Entry) -> Option<String> {
        let text = self.text(entry)?.trim().to_string();
        if text.is_empty() {
            return Some(text);
        }
        match crate::project_plugins::inside_problem(&text, "file") {
            Some(problem) => {
                let message = format!("{} \"{text}\": {problem}", entry.0.get_ref());
                self.warn(entry.1.span().start, message);
                None
            }
            None => Some(text),
        }
    }

    fn resref(&mut self, entry: Entry) -> Option<ResRef> {
        let text = self.text(entry)?;
        match ResRef::from_str(text.trim()) {
            Ok(r) if !r.is_empty() => Some(r),
            Ok(_) => {
                self.warn(entry.1.span().start, format!("{} is empty", entry.0.get_ref()));
                None
            }
            Err(e) => {
                self.warn(entry.1.span().start, format!("{}: {text}: {e}", entry.0.get_ref()));
                None
            }
        }
    }

    pub(crate) fn patterns(&mut self, (key, value): Entry) -> Option<Patterns> {
        let DeValue::Array(items) = value.get_ref() else {
            let message = format!("{} is to be a list of names: [\"A_*\", \"B\"]", key.get_ref());
            self.warn(value.span().start, message);
            return None;
        };
        let mut globs = Vec::new();
        for item in items.iter() {
            match item.get_ref() {
                DeValue::String(s) => match Patterns::new(&[s]) {
                    Ok(_) => globs.push(s.to_string()),
                    Err(e) => self.warn(item.span().start, e),
                },
                _ => self.warn(item.span().start, format!("{}: not text", key.get_ref())),
            }
        }
        let globs: Vec<&str> = globs.iter().map(String::as_str).collect();
        Some(Patterns::new(&globs).expect("each read"))
    }

    /// `[verify] skip`: a list of what Verify leaves out
    /// ([`crate::doctor::Skip`]'s words and globs); a word Verify can't
    /// read is said, with its line, and left out.
    fn skip_words(&mut self, (key, value): Entry) -> Vec<String> {
        let DeValue::Array(items) = value.get_ref() else {
            let message = format!(
                "{} is to be a list of what Verify leaves out: [\"tilesets\", \"ashto_*.mdl\"]",
                key.get_ref()
            );
            self.warn(value.span().start, message);
            return Vec::new();
        };
        let mut words = Vec::new();
        for item in items.iter() {
            match item.get_ref() {
                DeValue::String(s) => match crate::doctor::Skip::parse(&[s.as_ref()]) {
                    Ok(skip) => words.extend(skip.words().iter().cloned()),
                    Err(e) => self.warn(item.span().start, e),
                },
                _ => self.warn(item.span().start, format!("{}: not text", key.get_ref())),
            }
        }
        words
    }

    /// A command's table: its `run` for this system (`windows` or `unix`
    /// before `run`), `input` set from its key, and each other key given
    /// to `other`, in the file's order.
    fn run_table<'i>(
        &mut self,
        t: &'i DeTable<'i>,
        input: &mut bool,
        mut other: impl FnMut(&mut Self, Entry<'i>),
    ) -> Option<String> {
        let (mut run, mut windows, mut unix) = (None, None, None);
        for e in in_order(t) {
            match e.0.get_ref().as_ref() {
                "run" => run = self.text(e),
                "windows" => windows = self.text(e),
                "unix" => unix = self.text(e),
                "input" => match e.1.get_ref() {
                    DeValue::Boolean(b) => *input = *b,
                    _ => self.warn(e.1.span().start, "input is true or false"),
                },
                _ => other(self, e),
            }
        }
        if cfg!(windows) { windows.or(run) } else { unix.or(run) }
    }

    /// A command of `[commands]`: its text, or a table of `run` (or
    /// `windows` and `unix`, each for its systems) and `label`.
    fn command(&mut self, (key, value): Entry) -> Option<ProjectCommand> {
        let name = key.get_ref().to_string();
        if !command_name(&name) {
            let message =
                format!("command \"{name}\": a command's name is letters, digits, _ and -");
            self.warn(key.span().start, message);
            return None;
        }
        let label = label_of(&name);
        let mut c = ProjectCommand {
            label,
            name,
            run: None,
            writes: true,
            releases_haks: true,
            key: None,
            input: false,
            view_picture: false,
        };
        match value.get_ref() {
            DeValue::String(s) => c.run = Some(s.to_string()),
            DeValue::Table(t) => {
                let (label, writes, key, name) = (&mut c.label, &mut c.writes, &mut c.key, &c.name);
                let (view_picture, releases_haks) = (&mut c.view_picture, &mut c.releases_haks);
                c.run = self.run_table(t, &mut c.input, |r, e| match e.0.get_ref().as_ref() {
                    "label" => {
                        if let Some(l) = r.text(e).filter(|l| !l.trim().is_empty()) {
                            *label = l.trim().to_string();
                        }
                    }
                    "writes" => match e.1.get_ref() {
                        DeValue::Boolean(b) => *writes = *b,
                        _ => r.warn(e.1.span().start, "writes is true or false"),
                    },
                    "key" => *key = r.text(e).filter(|k| !k.trim().is_empty()),
                    "releases_haks" => match e.1.get_ref() {
                        DeValue::Boolean(b) => *releases_haks = *b,
                        _ => r.warn(e.1.span().start, "releases_haks is true or false"),
                    },
                    "view_picture" => match e.1.get_ref() {
                        DeValue::Boolean(b) => *view_picture = *b,
                        _ => r.warn(e.1.span().start, "view_picture is true or false"),
                    },
                    _ => r.unknown(&format!("commands.{name}"), e),
                });
            }
            _ => {
                let message = format!(
                    "{} is to be its command, in quotes, or a table: {{ run = \"…\", label = \"…\" }}",
                    c.name
                );
                self.warn(value.span().start, message);
                return None;
            }
        }
        c.run = c.run.filter(|r| !r.trim().is_empty());
        Some(c)
    }

    /// `[nwsync] source`: an HTTP or HTTPS address, without the
    /// trailing `/`, or a repository folder ([`mg_nwsync::source_url`]: a
    /// `file://` URL, a whole path, or one from `./` or `../` resolved
    /// against `base`, the project's folder). In the builder's own file
    /// (`own`), `""` is `Some(None)`: the team's server turned off for
    /// this builder.
    fn nwsync_source(
        &mut self,
        entry: Entry,
        own: bool,
        base: Option<&Path>,
    ) -> Option<Option<String>> {
        let text = self.text(entry)?.trim().to_string();
        if own && text.is_empty() {
            return Some(None);
        }
        // (Said without the address, which would show the password.)
        if mg_nwsync::auth::has_userinfo(&text) {
            let message = "source is not read: it has a user or password in its address, which \
                           would be in every message that names it. Give them as [nwsync] user \
                           and password in your own file (.moonglow/user.toml)";
            self.warn(entry.1.span().start, message);
            return None;
        }
        match mg_nwsync::source_url(&text, base) {
            Some(url) => Some(Some(url)),
            None => {
                // (Not echoed with an @ in it: `user:pass@host` without
                // its https://.)
                let text = if text.contains('@') { "…".to_string() } else { text };
                // (A whole path names a drive on Windows: `file:///srv/x`
                // is no folder there.)
                let folder = if cfg!(windows) { "file:///D:/nwsync" } else { "file:///srv/nwsync" };
                let message = format!(
                    "source \"{text}\" is to be the NWSync server's address, as nwserver's \
                     -nwsyncurl: \"https://nwsync.example.org\", or a repository folder: \
                     \"{folder}\", or \"../nwsync\" from the project's folder"
                );
                self.warn(entry.1.span().start, message);
                None
            }
        }
    }

    /// `[nwsync] manifest`: `"latest"`, or a manifest's SHA-1.
    fn nwsync_manifest(&mut self, entry: Entry) -> Option<mg_nwsync::Wanted> {
        let text = self.text(entry)?;
        let text = text.trim();
        if text.eq_ignore_ascii_case("latest") {
            return Some(mg_nwsync::Wanted::Latest);
        }
        match mg_nwsync::parse_sha1(text) {
            Some(sha) => Some(mg_nwsync::Wanted::Pinned(sha)),
            None => {
                let message = format!(
                    "manifest \"{text}\" is to be \"latest\" or a manifest's SHA-1 (40 hexadecimal \
                     digits)"
                );
                self.warn(entry.1.span().start, message);
                None
            }
        }
    }

    /// `[nwsync] upload`: its text, or a table of `run` (or `windows` and
    /// `unix`, each for its systems) and `input`.
    fn upload(&mut self, (_, value): Entry, own: bool) -> Option<UploadCommand> {
        let mut c = UploadCommand { run: None, input: false, own };
        match value.get_ref() {
            DeValue::String(s) => c.run = Some(s.to_string()),
            DeValue::Table(t) => {
                c.run = self.run_table(t, &mut c.input, |r, e| r.unknown("nwsync.upload", e));
            }
            _ => {
                let message = "upload is to be its command, in quotes, or a table: { run = \"…\", \
                               windows = \"…\" }";
                self.warn(value.span().start, message);
                return None;
            }
        }
        c.run = c.run.filter(|r| !r.trim().is_empty());
        Some(c)
    }
}

/// `[nwsync] token`, `user`, `password` and `host` of the builder's own
/// file, each with where it is (the values never in a message).
#[derive(Default)]
struct SignIn {
    token: Option<(String, usize)>,
    user: Option<(String, usize)>,
    password: Option<(String, usize)>,
    host: Option<(String, usize)>,
    /// `source` in the same file, whose host a sign-in without `host` is
    /// for.
    source: Option<String>,
}

impl SignIn {
    /// The sign-in, bound to `host`, else to the host of the file's own
    /// `source` (never the team's: a checkout could name any server).
    fn auth(self, r: &mut Reader, at: usize) -> Option<mg_nwsync::Auth> {
        let given = |v: Option<(String, usize)>| v.filter(|(t, _)| !t.trim().is_empty());
        let (token, user, password) = (given(self.token), given(self.user), given(self.password));
        let credentials = match (token, user, password) {
            (None, None, None) => {
                if let Some((_, at)) = self.host {
                    r.warn(
                        at,
                        "host is the server a sign-in is sent to, and there is none: give \
                                token, or user and password, with it",
                    );
                }
                return None;
            }
            (Some((token, at)), user, password) => {
                if user.is_some() || password.is_some() {
                    r.warn(at, "token and user or password are both given: the token is sent");
                }
                mg_nwsync::Credentials::Token(token.trim().to_string())
            }
            (None, Some((user, _)), Some((password, _))) => {
                mg_nwsync::Credentials::Basic { user, password }
            }
            (None, Some((_, at)), None) | (None, None, Some((_, at))) => {
                r.warn(at, "user and password go together: no sign-in is sent without both");
                return None;
            }
        };
        let source_host = self.source.as_deref().and_then(mg_nwsync::auth::host_of);
        let host = match self.host {
            Some((text, at)) => match mg_nwsync::auth::host_given(&text) {
                Some(h) => {
                    if source_host.as_ref().is_some_and(|s| *s != h) {
                        r.warn(
                            at,
                            format!(
                                "host \"{h}\" is not the host of this file's source: the \
                                 sign-in is sent to {h} alone"
                            ),
                        );
                    }
                    h
                }
                // (Not echoed: an address pasted whole may carry a
                // password.)
                None => {
                    r.warn(
                        at,
                        "host is to be the server's name alone (nwsync.example.org): no sign-in \
                         is sent",
                    );
                    return None;
                }
            },
            None => match source_host {
                Some(h) => h,
                None => {
                    r.warn(
                        at,
                        "a sign-in is sent to one server, and this file names none: give its \
                         name, host = \"nwsync.example.org\" (or its source here)",
                    );
                    return None;
                }
            },
        };
        Some(mg_nwsync::Auth { host, credentials })
    }
}

/// Whether a command's name is one (`update`, `run-tests`): letters,
/// digits, `_` and `-`, which TOML takes without quotes.
pub fn command_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

impl ProjectFile {
    /// [`ProjectFile::verify_refused`] as Verify says it, so that a word
    /// it can't read is not taken for one it left out.
    pub fn verify_refused_warnings(&self) -> Vec<String> {
        (self.verify_refused.iter())
            .map(|w| format!("{w} (Verify does not leave it out)"))
            .collect()
    }

    /// Where a module's team file is: in a nasher project's root or a
    /// module folder; none for a module kept in one file (`.mod`, whose own
    /// rules are beside it: [`ProjectFile::place_of`]), whose
    /// folder holds other modules too.
    pub fn root_of(location: &ModuleLocation) -> Option<&Path> {
        match location {
            ModuleLocation::Project { root, .. } => Some(root),
            ModuleLocation::Folder(dir) => Some(dir),
            ModuleLocation::Archive(_) => None,
        }
    }

    /// Where a module's project files are: a project's root, or beside a
    /// `.mod` where its own are there (`krezk.moonglow.toml`,
    /// `krezk.variables.toml`); none for a `.mod` without them.
    pub fn place_of(location: &ModuleLocation) -> Option<Place> {
        match location {
            ModuleLocation::Archive(path) => {
                Place::beside(path).filter(|p| p.team().is_file() || p.variables().is_file())
            }
            _ => Self::root_of(location).map(Place::folder),
        }
    }

    /// Where a module's team file is or would be made: as
    /// [`ProjectFile::place_of`], and beside a `.mod` that has none yet
    /// (`krezk.moonglow.toml`).
    pub fn place_to_write(location: &ModuleLocation) -> Option<Place> {
        match location {
            ModuleLocation::Archive(path) => Place::beside(path),
            _ => Self::root_of(location).map(Place::folder),
        }
    }

    /// The builder's own file, for a project's root.
    pub fn user_path(root: &Path) -> PathBuf {
        root.join(USER_DIR).join(USER_FILE)
    }

    /// Where the module's content comes from, where `[nwsync] source`
    /// names a server ([`crate::nwsync_content`]).
    pub fn nwsync_settings(&self) -> Option<mg_nwsync::Settings> {
        Some(mg_nwsync::Settings {
            url: self.nwsync_source.clone()?,
            manifest: self.nwsync_manifest.unwrap_or(mg_nwsync::Wanted::Latest),
            cache: self.nwsync_cache.clone(),
            auth: self.nwsync_auth.clone(),
        })
    }

    /// Reads a project's files from its root (neither there: as without
    /// a project file).
    pub fn read(root: &Path) -> ProjectFile {
        Self::read_at(&Place::folder(root))
    }

    /// Reads a project's files where they are ([`ProjectFile::place_of`]).
    pub fn read_at(place: &Place) -> ProjectFile {
        let root = place.root.as_path();
        let path = place.team();
        let user = place.user();
        let described = place.variables();
        let mut p = ProjectFile {
            path: Some(path.clone()),
            // (The claims table's last, once the team's file says where.)
            stamps: vec![stamp(&path), user.as_deref().and_then(stamp), stamp(&described), None],
            read_at: Some(SystemTime::now()),
            place: Some(place.clone()),
            ..Default::default()
        };
        let files = std::iter::once((path.clone(), false)).chain(user.map(|u| (u, true)));
        for (file, own) in files {
            let file = &file;
            let name = if own { format!("{USER_DIR}/{USER_FILE}") } else { place.team_name() };
            let source = match std::fs::read(file) {
                Ok(bytes) => {
                    // (Read all the same; what changes the file would put
                    // U+FFFD there for good, and refuses to: said now.)
                    if let Some(line) = not_utf8_at(&bytes) {
                        p.warnings.push(format!(
                            "{name}:{line}: the file is not UTF-8 text here (a character typed \
                             in another encoding): it is read without it, and Moonglow does not \
                             change the file until it is saved as UTF-8"
                        ));
                    }
                    String::from_utf8_lossy(&bytes).into_owned()
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => {
                    p.errors.push(format!("{}: {e}", file.display()));
                    continue;
                }
            };
            // (One made by hand: its folder would be committed for all.)
            if own && !root.join(USER_DIR).join(".gitignore").exists() {
                p.warnings.push(format!(
                    "{name}: {USER_DIR} has no .gitignore; put one there holding * so that \
                     your own settings stay out of version control"
                ));
            }
            p.found |= !own;
            p.apply(&name, &source, own);
        }
        // The team's claims table, where it says there is one.
        if let Some(table) = p.claims.path_in(root) {
            p.stamps[3] = stamp(&table);
            p.read_claims(root, &table);
        }
        // The palettes' groupings' lists, each a file of its own beside
        // the team's (their stamps after the others').
        let dir = path.parent().unwrap_or(root).to_path_buf();
        p.stamps.extend(p.palette.from_paths(&dir).iter().map(|f| stamp(f)));
        std::sync::Arc::make_mut(&mut p.palette).read_lists(&dir, &mut p.warnings);
        // The bake's rows file, beside the team's (its stamp last).
        if let Some(rows) = p.bake.rows_path(&dir) {
            p.stamps.push(stamp(&rows));
            p.baked = Some(crate::bake::RowsFile::read(&rows).map(Option::unwrap_or_default));
        }
        // The team's described variables, a file of their own.
        match std::fs::read(&described) {
            Ok(bytes) => {
                let source = String::from_utf8_lossy(&bytes);
                let name = described.file_name().map(|n| n.to_string_lossy().into_owned());
                p.read_variables(name.as_deref().unwrap_or(crate::var_desc::FILE_NAME), &source);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => p.errors.push(format!("{}: {e}", described.display())),
        }
        p
    }

    /// Reads `[resrefs] kinds`: each kind's text (`creature = "n_"`),
    /// letters, digits and `_`.
    fn read_kinds(&mut self, r: &mut Reader, (key, value): Entry) {
        let DeValue::Table(t) = value.get_ref() else {
            let message = "kinds is to be a table: { creature = \"n_\", item = \"i_\" }";
            r.warn(value.span().start, message);
            return;
        };
        for e in in_order(t) {
            let kind = e.0.get_ref().to_string();
            if !KINDS.iter().any(|(k, _)| *k == kind) {
                let all: Vec<&str> = KINDS.iter().map(|(k, _)| *k).collect();
                let message = format!("kinds: \"{kind}\" is none of {}", all.join(", "));
                r.warn(e.0.span().start, message);
                continue;
            }
            let Some(text) = r.text(e) else { continue };
            match text.chars().find(|c| !(c.is_ascii_alphanumeric() || *c == '_')) {
                Some(c) => r.warn(
                    e.1.span().start,
                    format!("kinds.{kind} \"{text}\": \"{c}\": a ResRef is letters, digits and _"),
                ),
                None => {
                    self.resref_kinds.insert(kind, text.to_ascii_lowercase());
                }
            }
        }
        let _ = key;
    }

    /// Reads the claims table (`[claims] file`): one not there yet is an
    /// empty table (Claim makes it), one that is no table an error.
    fn read_claims(&mut self, root: &Path, table: &Path) {
        let name = table.strip_prefix(root).unwrap_or(table).display().to_string();
        match std::fs::read(table) {
            Ok(bytes) => {
                let (text, _) = crate::claims::decode(&bytes);
                match crate::claims::Claims::parse(&name, &text, &mut self.warnings) {
                    Ok(c) => self.claim_table = Some(c),
                    Err(e) => self.errors.push(e),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                self.warnings.push(format!(
                    "{FILE_NAME}: the claims table {name} is not there: no area is claimed (Claim \
                     This Area makes it)"
                ));
                self.claim_table = Some(Default::default());
            }
            Err(e) => self.errors.push(format!("{name}: {e}")),
        }
    }

    /// Reads the described variables' file's text (`variables.toml`):
    /// what it doesn't understand is a warning, a file that is no TOML an
    /// error (and none are described).
    pub fn read_variables(&mut self, name: &str, source: &str) {
        let mut v = crate::var_desc::Variables::default();
        match v.apply(name, source, &mut self.warnings) {
            Ok(()) => {
                self.variables = v;
                self.variables_found = true;
            }
            Err(e) => self.errors.push(e),
        }
    }

    /// Reads one file's text into these rules (`own`: the builder's file).
    pub fn apply(&mut self, name: &str, source: &str, own: bool) {
        let table = match DeTable::parse(source) {
            Ok(t) => t,
            Err(e) => {
                let line = e.span().map_or(1, |s| line_of(source, s.start));
                self.errors.push(format!("{name}:{line}: {}", e.message().trim()));
                return;
            }
        };
        let mut r = Reader { name, source, warnings: Vec::new() };
        let beside = self.place.as_ref().is_some_and(Place::is_beside);
        for entry in in_order(table.get_ref()) {
            let (key, _) = entry;
            let section = key.get_ref().as_ref();
            // (A .mod's folder holds other modules: what is a checkout's,
            // and the builder's own file, are a project folder's. Its
            // `[nwsync]` server is read, but not what runs a command.)
            if beside && matches!(section, "claims" | "commands" | "plugins" | "builder" | "haks") {
                r.warn(
                    key.span().start,
                    format!(
                        "[{section}] is not read beside a module kept in one file (.mod): it is \
                         a module folder's or a nasher project's"
                    ),
                );
                continue;
            }
            match (section, own) {
                ("make_static", false) => {
                    for e in r.section(entry) {
                        match e.0.get_ref().as_ref() {
                            "keep_variables" => {
                                if let Some(p) = r.patterns(e) {
                                    self.make_static.keep_variables = p;
                                }
                            }
                            "keep_tags" => {
                                if let Some(p) = r.patterns(e) {
                                    self.make_static.keep_tags = p;
                                }
                            }
                            "keep_resrefs" => {
                                if let Some(p) = r.patterns(e) {
                                    self.make_static.keep_resrefs = p;
                                }
                            }
                            _ => r.unknown(section, e),
                        }
                    }
                }
                ("tags", false) => {
                    for e in r.section(entry) {
                        match e.0.get_ref().as_ref() {
                            "unique" => {
                                if let Some(p) = r.patterns(e) {
                                    self.tags.unique = p;
                                }
                            }
                            "unique_in_area" => {
                                if let Some(p) = r.patterns(e) {
                                    self.tags.unique_in_area = p;
                                }
                            }
                            "paste_warning" => match r.text(e).as_deref() {
                                Some("custom") => {
                                    self.tags.paste_warning = Some(PasteWarning::Custom);
                                }
                                Some("any") => self.tags.paste_warning = Some(PasteWarning::Any),
                                Some("unique") => {
                                    self.tags.paste_warning = Some(PasteWarning::Unique);
                                }
                                Some("off") => self.tags.paste_warning = Some(PasteWarning::Off),
                                Some(other) => r.warn(
                                    e.1.span().start,
                                    format!(
                                        "paste_warning \"{other}\": \"custom\", \"any\", \"unique\" or \
                                         \"off\""
                                    ),
                                ),
                                None => {}
                            },
                            _ => r.unknown(section, e),
                        }
                    }
                }
                ("resrefs", false) => {
                    // (The pattern is held to the kinds' texts: those
                    // first, their faults said in the file's order.)
                    let entries = r.section(entry);
                    let mut kinds = Vec::new();
                    for e in &entries {
                        if e.0.get_ref() == "kinds" {
                            let mut k =
                                Reader { name: r.name, source: r.source, warnings: Vec::new() };
                            self.read_kinds(&mut k, *e);
                            kinds.push(k.warnings);
                        }
                    }
                    let mut kinds = kinds.into_iter();
                    let longest = self.resref_kinds.values().map(String::len).max();
                    let mut written = None;
                    for e in entries {
                        match e.0.get_ref().as_ref() {
                            "kinds" => r.warnings.extend(kinds.next().unwrap_or_default()),
                            "pattern" => {
                                if let Some(t) = r.text(e) {
                                    written = Some(t.clone());
                                    match pattern_problem(t.trim(), longest.unwrap_or(0)) {
                                        Some(problem) => r.warn(
                                            e.1.span().start,
                                            format!("pattern \"{t}\": {problem}"),
                                        ),
                                        None => self.resref_pattern = Some(t.trim().to_string()),
                                    }
                                }
                            }
                            _ => r.unknown(section, e),
                        }
                    }
                    if !written.as_deref().unwrap_or(DEFAULT_PATTERN).contains("{kind}")
                        && !self.resref_kinds.is_empty()
                    {
                        let at = entry.0.span().start;
                        r.warn(at, "[resrefs] kinds: the pattern has no {kind} to put them in");
                    }
                }
                ("pack", false) => {
                    for e in r.section(entry) {
                        match e.0.get_ref().as_ref() {
                            "compile_models" => match e.1.get_ref() {
                                DeValue::Boolean(b) => self.pack.compile_models = *b,
                                _ => r.warn(e.1.span().start, "compile_models is true or false"),
                            },
                            _ => r.unknown(section, e),
                        }
                    }
                }
                ("lights", false) => {
                    for e in r.section(entry) {
                        match e.0.get_ref().as_ref() {
                            "generated" => match e.1.get_ref() {
                                DeValue::Boolean(b) => self.lights.generated = Some(*b),
                                _ => r.warn(e.1.span().start, "generated is true or false"),
                            },
                            "hak" => {
                                if let Some(t) = r.text(e) {
                                    self.lights.hak = Some(
                                        mg_core::text::strip_suffix_ascii_ci(t.trim(), ".hak")
                                            .into(),
                                    );
                                }
                            }
                            "first_row" => match e.1.get_ref() {
                                DeValue::Integer(i) if i.radix() == 10 => {
                                    match i.as_str().parse::<usize>() {
                                        Ok(n) => {
                                            // (Kept, so that Make Light
                                            // refuses rather than take
                                            // another row.)
                                            self.lights.first_row = Some(n);
                                            let last = crate::bake::LAST_ROW;
                                            if n > last as usize {
                                                r.warn(
                                                    e.1.span().start,
                                                    format!(
                                                        "first_row {n} is past row {last}, the \
                                                         last the game can use: no light can be \
                                                         made"
                                                    ),
                                                );
                                            }
                                        }
                                        Err(_) => r.warn(
                                            e.1.span().start,
                                            "first_row is a row: 0 or more",
                                        ),
                                    }
                                }
                                _ => r.warn(e.1.span().start, "first_row is a row: 0 or more"),
                            },
                            _ => r.unknown(section, e),
                        }
                    }
                }
                ("store", false) => {
                    let mut store = StoreRules::default();
                    for e in r.section(entry) {
                        match e.0.get_ref().as_ref() {
                            "open_script" => store.open_script = r.resref(e),
                            "blueprint" => store.blueprint = r.resref(e),
                            "tag" => {
                                if let Some(t) = r.text(e) {
                                    if let Err(problem) = tag_pattern_problem(&t) {
                                        r.warn(e.1.span().start, format!("tag \"{t}\": {problem}"));
                                    } else {
                                        store.tag = Some(t);
                                    }
                                }
                            }
                            "keeper_variable" => {
                                store.keeper_variable = r.text(e).filter(|v| !v.trim().is_empty());
                            }
                            _ => r.unknown(section, e),
                        }
                    }
                    self.store = Some(store);
                }
                ("used", false) => {
                    for e in r.section(entry) {
                        let slot = match e.0.get_ref().as_ref() {
                            "scripts" => &mut self.used.scripts,
                            "conversations" => &mut self.used.conversations,
                            "blueprints" => &mut self.used.blueprints,
                            _ => {
                                r.unknown(section, e);
                                continue;
                            }
                        };
                        if let Some(p) = r.patterns(e) {
                            *slot = p;
                        }
                    }
                }
                ("verify", false) => {
                    for e in r.section(entry) {
                        match e.0.get_ref().as_ref() {
                            "skip" => {
                                let before = r.warnings.len();
                                self.verify_skip = r.skip_words(e);
                                self.verify_refused = r.warnings[before..].to_vec();
                            }
                            _ => r.unknown(section, e),
                        }
                    }
                }
                ("tilesets", false) => {
                    for e in r.section(entry) {
                        match e.0.get_ref().as_ref() {
                            "hidden" => {
                                if let Some(p) = r.patterns(e) {
                                    self.hidden_tilesets = p;
                                }
                            }
                            _ => r.unknown(section, e),
                        }
                    }
                }
                ("claims", false) => self.read_claim_rules(&mut r, entry),
                ("haks", false) => self.read_hak_links(&mut r, entry),
                ("talk", false) => self.read_talk_rules(&mut r, entry),
                ("bake", false) => self.read_bake_rules(&mut r, entry),
                ("palette", false) => {
                    std::sync::Arc::make_mut(&mut self.palette).read(&mut r, entry)
                }
                ("fields", false) => std::sync::Arc::make_mut(&mut self.fields).read(&mut r, entry),
                ("commands", false) => {
                    let mut on_open = None;
                    for e in r.section(entry) {
                        // (Which command runs as the module opens: a
                        // command's name, never a command itself.)
                        if e.0.get_ref() == ON_OPEN {
                            let at = e.1.span().start;
                            match e.1.get_ref() {
                                DeValue::String(s) if !s.trim().is_empty() => {
                                    on_open = Some((s.trim().to_string(), at));
                                }
                                _ => r.warn(at, "on_open is the name of one of [commands]"),
                            }
                            continue;
                        }
                        if let Some(c) = r.command(e) {
                            self.commands.retain(|o| o.name != c.name);
                            self.commands.push(c);
                        }
                    }
                    self.on_open = None;
                    if let Some((name, at)) = on_open {
                        match self.commands.iter().any(|c| c.name == name) {
                            true => self.on_open = Some(name),
                            false => r.warn(
                                at,
                                format!("on_open names {name}, which is none of [commands]"),
                            ),
                        }
                    }
                }
                // (Either file's: the team's server, or a builder's own.)
                ("nwsync", _) => {
                    let mut sign_in = SignIn::default();
                    for e in r.section(entry) {
                        match e.0.get_ref().as_ref() {
                            // (A secret, and where it is sent: never a
                            // checkout's, which everyone with it reads
                            // and anyone could change.)
                            k @ ("token" | "user" | "password" | "host") if beside => r.warn(
                                e.0.span().start,
                                format!(
                                    "{k} is read from a builder's own file alone, which a module \
                                     kept in one file (.mod) has none of: no sign-in is sent"
                                ),
                            ),
                            "host" if !own => r.warn(
                                e.0.span().start,
                                "host is read from your own file alone (.moonglow/user.toml), \
                                 with the sign-in it is for: it is where the sign-in is sent",
                            ),
                            k @ ("token" | "user" | "password") if !own => r.warn(
                                e.0.span().start,
                                format!(
                                    "{k} is not read from a file the team shares: a sign-in is \
                                     read from your own file alone (.moonglow/user.toml). Take \
                                     it out, and have it replaced on the server: everyone with \
                                     the checkout has it"
                                ),
                            ),
                            "token" => sign_in.token = r.text(e).map(|t| (t, e.0.span().start)),
                            "user" => sign_in.user = r.text(e).map(|t| (t, e.0.span().start)),
                            "password" => {
                                sign_in.password = r.text(e).map(|t| (t, e.0.span().start))
                            }
                            "host" => sign_in.host = r.text(e).map(|t| (t, e.1.span().start)),
                            "upload" if beside => r.warn(
                                e.0.span().start,
                                "upload is not read beside a module kept in one file (.mod): it \
                                 is a module folder's or a nasher project's",
                            ),
                            "upload" => {
                                if let Some(c) = r.upload(e, own) {
                                    self.nwsync_upload = Some(c);
                                }
                            }
                            "source" => {
                                let base = self.place.as_ref().map(|p| p.root.clone());
                                if let Some(url) = r.nwsync_source(e, own, base.as_deref()) {
                                    // (Turned off: the team's server, said
                                    // so; a server named again: on.)
                                    self.nwsync_off = match &url {
                                        None => (self.nwsync_source.clone())
                                            .or_else(|| self.nwsync_off.take()),
                                        Some(_) => None,
                                    };
                                    sign_in.source = url.clone();
                                    self.nwsync_source = url;
                                }
                            }
                            "manifest" => {
                                if let Some(m) = r.nwsync_manifest(e) {
                                    self.nwsync_manifest = Some(m);
                                }
                            }
                            // (A folder Moonglow writes gigabytes into: the
                            // builder's to choose, never a checkout's.)
                            "cache" if beside => r.warn(
                                e.0.span().start,
                                "cache is read from a builder's own file alone, which a module \
                                 kept in one file (.mod) has none of: Moonglow's own cache is \
                                 used",
                            ),
                            "cache" if !own => r.warn(
                                e.0.span().start,
                                "cache is read from your own file alone (.moonglow/user.toml): \
                                 it is where Moonglow writes what it downloads",
                            ),
                            "keep" => match e.1.get_ref() {
                                DeValue::Integer(i) if i.radix() == 10 => {
                                    match i.as_str().parse::<usize>() {
                                        Ok(n) => self.nwsync_keep = Some(n),
                                        Err(_) => r.warn(
                                            e.1.span().start,
                                            "keep is to be a number of manifests, 0 or more",
                                        ),
                                    }
                                }
                                _ => r.warn(
                                    e.1.span().start,
                                    "keep is to be a number of manifests, 0 or more",
                                ),
                            },
                            "cache" => {
                                let text = r.text(e).map(|t| t.trim().to_string());
                                match text.filter(|t| !t.is_empty()).map(PathBuf::from) {
                                    Some(dir) if dir.is_absolute() => self.nwsync_cache = Some(dir),
                                    Some(dir) => r.warn(
                                        e.1.span().start,
                                        format!(
                                            "cache \"{}\" is to be a whole path (from a drive or \
                                             /)",
                                            dir.display()
                                        ),
                                    ),
                                    None => {}
                                }
                            }
                            _ => r.unknown(section, e),
                        }
                    }
                    if own && !beside {
                        self.nwsync_auth = sign_in.auth(&mut r, key.span().start);
                    }
                }
                ("nwnx", _) => crate::nwnx::read_rules(self, &mut r, entry, own),
                // (A trust decision is never read from the checkout: one a
                // repository carries would run its commands unasked.)
                ("allowed_commands", _) => r.warn(
                    key.span().start,
                    "[allowed_commands] is not read: Moonglow keeps the commands you allowed in \
                     its own settings, never in the project's files, which a repository could \
                     carry",
                ),
                ("builder", true) => {
                    for e in r.section(entry) {
                        match e.0.get_ref().as_ref() {
                            "code" => {
                                let code = r.text(e).map(|c| c.trim().to_ascii_lowercase());
                                match code.as_deref().map(|c| (c, code_problem(c))) {
                                    Some(("", _)) | None => {}
                                    Some((c, Some(problem))) => r.warn(
                                        e.1.span().start,
                                        format!(
                                            "code \"{c}\": {problem}; new ResRefs are made \
                                             without it"
                                        ),
                                    ),
                                    Some((c, None)) => self.user.builder_code = Some(c.to_string()),
                                }
                            }
                            _ => r.unknown(section, e),
                        }
                    }
                }
                ("builder", false) => r.warn(
                    key.span().start,
                    format!(
                        "[builder] is each builder's own: it goes in {USER_DIR}/{USER_FILE}, \
                         not in the file the team shares"
                    ),
                ),
                ("plugins", _) => crate::project_plugins::read_plugins(self, &mut r, entry, own),
                (crate::project_plugins::DECIDED, _) => {
                    crate::project_plugins::read_decided(self, &mut r, entry, own)
                }
                (
                    "make_static" | "tags" | "store" | "resrefs" | "used" | "claims" | "commands"
                    | "pack" | "talk" | "palette" | "bake" | "tilesets" | "haks" | "verify"
                    | "fields",
                    true,
                ) => r.warn(
                    key.span().start,
                    format!("[{section}] is the team's: it goes in {FILE_NAME}"),
                ),
                _ => {
                    r.warn(key.span().start, format!("[{section}] is not a section Moonglow reads"))
                }
            }
        }
        self.warnings.append(&mut r.warnings);
    }

    /// Reads `[talk]`: `lines`, `map` and `[talk.builders]`.
    fn read_talk_rules(&mut self, r: &mut Reader, entry: Entry) {
        use crate::talk_range::{Lines, TalkRules};
        let mut rules = TalkRules::default();
        let lines = |r: &mut Reader, e: Entry| -> Option<Lines> {
            let text = match e.1.get_ref() {
                DeValue::String(s) => s.to_string(),
                DeValue::Integer(i) => i.as_str().to_string(),
                DeValue::Array(a) if a.len() == 2 => {
                    let n: Vec<String> = a
                        .iter()
                        .map(|v| match v.get_ref() {
                            DeValue::Integer(i) => i.as_str().to_string(),
                            _ => "?".into(),
                        })
                        .collect();
                    format!("{}-{}", n[0], n[1])
                }
                _ => {
                    let message =
                        format!("{} is to be lines in quotes: \"100000-149999\"", e.0.get_ref());
                    r.warn(e.1.span().start, message);
                    return None;
                }
            };
            match Lines::parse(&text) {
                Ok(l) => Some(l),
                Err(problem) => {
                    r.warn(e.1.span().start, format!("{}: {problem}", e.0.get_ref()));
                    None
                }
            }
        };
        for e in r.section(entry) {
            match e.0.get_ref().as_ref() {
                "lines" => rules.lines = lines(r, e),
                "typed" => match e.1.get_ref() {
                    DeValue::Boolean(b) => rules.typed = Some(*b),
                    _ => r.warn(e.1.span().start, "typed is true or false"),
                },
                "map" => rules.map = r.file_inside(e).filter(|m| !m.is_empty()),
                "builders" => {
                    for b in r.section(e) {
                        let code = b.0.get_ref().trim().to_ascii_lowercase();
                        if let Some(problem) = code_problem(&code) {
                            r.warn(b.0.span().start, format!("builder \"{code}\": {problem}"));
                        } else if let Some(l) = lines(r, b) {
                            rules.builders.insert(code, l);
                        }
                    }
                }
                _ => r.unknown("talk", e),
            }
        }
        for problem in rules.problems() {
            r.warn(entry.0.span().start, format!("[talk]: {problem}"));
        }
        self.talk = rules;
    }

    /// Reads `[bake]`: `rows`, `hak`, `names` and `rows_file`. What is
    /// wrong is a warning and one of the rules' problems, which keep the
    /// command from being offered.
    fn read_bake_rules(&mut self, r: &mut Reader, entry: Entry) {
        use crate::bake::{BakeRules, Rows};
        let mut rules = BakeRules { given: true, ..Default::default() };
        // (Every warning said of the section is a problem of the rules.)
        let before = r.warnings.len();
        let mut seen = Vec::new();
        for e in r.section(entry) {
            let at = e.1.span().start;
            seen.push(e.0.get_ref().to_string());
            match e.0.get_ref().as_ref() {
                "rows" => {
                    let text = match e.1.get_ref() {
                        DeValue::String(s) => Some(s.to_string()),
                        DeValue::Integer(i) => Some(i.as_str().to_string()),
                        _ => None,
                    };
                    match text.map(|t| Rows::parse(&t)) {
                        Some(Ok(rows)) => rules.rows = Some(rows),
                        Some(Err(problem)) => r.warn(at, format!("rows: {problem}")),
                        None => r.warn(at, "rows is to be rows in quotes: \"16500-16999\""),
                    }
                }
                "hak" => match r
                    .text(e)
                    .map(|t| mg_core::text::strip_suffix_ascii_ci(t.trim(), ".hak").to_string())
                {
                    Some(h) if !h.is_empty() && h.len() <= 16 => rules.hak = Some(h),
                    Some(h) => {
                        r.warn(at, format!("hak \"{h}\": a hak's name is 1 to 16 characters"))
                    }
                    None => {}
                },
                "names" => {
                    if let Some(n) = r.text(e).map(|t| t.trim().to_ascii_lowercase()) {
                        match BakeRules::names_problem(&n) {
                            Some(problem) => r.warn(at, problem),
                            None => rules.names = Some(n),
                        }
                    }
                }
                "rows_file" => match r.file_inside(e) {
                    Some(f) if !f.is_empty() => rules.rows_file = Some(f),
                    Some(_) => r.warn(at, "rows_file is empty"),
                    None => {}
                },
                _ => r.unknown("bake", e),
            }
        }
        // (A key given but not right is said once, as it is.)
        for missing in rules.missing() {
            if !seen.iter().any(|k| missing.starts_with(&format!("[bake] has no {k}:"))) {
                r.warn(entry.0.span().start, &missing);
            }
        }
        rules.problems = r.warnings[before..].to_vec();
        self.bake = rules;
    }

    /// The bake's rows file, where the project has `[bake]`: beside the
    /// team's file.
    pub fn bake_rows_path(&self) -> Option<PathBuf> {
        let dir = self.path.as_deref()?.parent()?;
        self.bake.rows_path(dir)
    }

    /// The bake's rows file as read: empty where it isn't there yet (or
    /// the project has no `[bake]`), the error where it can't be read.
    pub fn baked_rows(&self) -> Result<crate::bake::RowsFile, String> {
        match &self.baked {
            Some(Ok(rows)) => Ok(rows.clone()),
            Some(Err(e)) => Err(e.clone()),
            None => Ok(Default::default()),
        }
    }

    /// Reads `[haks]`: each hak's source folder, and its target.
    fn read_hak_links(&mut self, r: &mut Reader, entry: Entry) {
        for e in r.section(entry) {
            let name = e.0.get_ref().trim().to_ascii_lowercase();
            if crate::hak_edit::key_for(&format!("{name}.hak")).is_err() {
                r.warn(e.0.span().start, format!("\"{name}\" is not a hak's name"));
                continue;
            }
            let link = match e.1.get_ref() {
                DeValue::String(_) => r.file_inside(e).map(|path| HakLink { path, target: None }),
                DeValue::Table(t) => {
                    let (mut path, mut target) = (None, None);
                    for f in in_order(t) {
                        match f.0.get_ref().as_ref() {
                            "path" => path = r.file_inside(f),
                            "target" => target = r.text(f).map(|t| t.trim().to_string()),
                            _ => r.unknown("haks", f),
                        }
                    }
                    match path {
                        Some(path) => {
                            Some(HakLink { path, target: target.filter(|t| !t.is_empty()) })
                        }
                        None => {
                            r.warn(e.0.span().start, format!("{name}: its path is missing"));
                            None
                        }
                    }
                }
                _ => {
                    let said = format!(
                        "{name} is to be a folder in quotes, or {{ path = \"…\", target = \"…\" }}"
                    );
                    r.warn(e.1.span().start, said);
                    None
                }
            };
            if let Some(link) = link {
                self.haks.insert(name, link);
            }
        }
    }

    /// Reads `[claims]`.
    fn read_claim_rules(&mut self, r: &mut Reader, entry: Entry) {
        use crate::claims::{ClaimRules, Others, Unclaimed};
        let mut rules = ClaimRules::default();
        for e in r.section(entry) {
            match e.0.get_ref().as_ref() {
                "file" => rules.file = r.file_inside(e).filter(|f| !f.is_empty()),
                "others" => match r.text(e).as_deref() {
                    Some("warn") => rules.others = Others::Warn,
                    Some("read-only") => rules.others = Others::ReadOnly,
                    Some(other) => r.warn(
                        e.1.span().start,
                        format!("others \"{other}\": \"warn\" or \"read-only\""),
                    ),
                    None => {}
                },
                "unclaimed" => match r.text(e).as_deref() {
                    Some("edit") => rules.unclaimed = Unclaimed::Edit,
                    Some("warn") => rules.unclaimed = Unclaimed::Warn,
                    Some(other) => r.warn(
                        e.1.span().start,
                        format!("unclaimed \"{other}\": \"edit\" or \"warn\""),
                    ),
                    None => {}
                },
                "protected" => {
                    if let Some(p) = r.patterns(e) {
                        rules.protected = p;
                    }
                }
                _ => r.unknown("claims", e),
            }
        }
        if rules.file.is_none()
            && (rules.others != Others::Warn || rules.unclaimed != Unclaimed::Edit)
        {
            r.warn(entry.0.span().start, "[claims] names no file: no area is claimed");
        }
        self.claims = rules;
    }

    /// Whose an area is, to this builder (none: the project keeps no
    /// claims).
    pub fn standing(&self, area: ResRef) -> Option<crate::claims::Standing<'_>> {
        let table = self.claim_table.as_ref()?;
        Some(crate::claims::Standing::of(table, area, self.user.builder_code.as_deref()))
    }

    /// What this builder may do with an area, by the claims table.
    pub fn access(&self, area: ResRef) -> crate::claims::Access {
        use crate::claims::{Access, Others, Standing, Unclaimed};
        match self.standing(area) {
            None | Some(Standing::Mine(_)) => Access::Edit,
            Some(Standing::Others(c)) => {
                let who = c.holder().unwrap_or_default();
                let why = match &self.user.builder_code {
                    Some(_) => format!("{area} is claimed by {who}"),
                    None => format!("{area} is claimed by {who}, and you have no builder code"),
                };
                match self.claims.others {
                    Others::Warn => Access::Warn(why),
                    Others::ReadOnly => Access::ReadOnly(why),
                }
            }
            Some(Standing::Free(_)) => match self.claims.unclaimed {
                Unclaimed::Edit => Access::Edit,
                Unclaimed::Warn => Access::Warn(format!("{area} is claimed by no one")),
            },
        }
    }

    /// Why an area's Tag and ResRef are to be kept, where they are: it is
    /// merged (the claims table says so), or `[claims] protected` names
    /// it.
    pub fn protected(&self, area: ResRef) -> Option<String> {
        let merged = self.claim_table.as_ref().and_then(|t| t.of(area)).is_some_and(|c| c.merged());
        if merged {
            return Some(format!("{area} is merged (in the claims table)"));
        }
        let name = area.to_string_lossy();
        let glob = self.claims.protected.matching(&name)?;
        Some(format!("{area} is protected ({FILE_NAME}'s [claims] protected: {glob})"))
    }

    /// Every area of the claims table and of the module (`module`: its
    /// areas, where it opened; those in no row are free), the table's
    /// first, whose each is to this builder: what `mg claims` lists and
    /// the Claims Table window shows.
    pub fn claims_listing(&self, module: Option<&[ResRef]>) -> Vec<crate::claims::Listed> {
        use crate::claims::{Listed, Standing, Whose};
        let table = self.claim_table.clone().unwrap_or_default();
        let mut areas: Vec<ResRef> = table.rows.iter().map(|c| c.area).collect();
        // (Looked up, not looked through: a world has 1,400 areas, and
        // each was sought in both lists.)
        let mut listed: std::collections::HashSet<ResRef> = areas.iter().copied().collect();
        for a in module.unwrap_or_default() {
            if listed.insert(*a) {
                areas.push(*a);
            }
        }
        let in_module: Option<std::collections::HashSet<ResRef>> =
            module.map(|m| m.iter().copied().collect());
        areas
            .into_iter()
            .map(|area| {
                let standing = Standing::of(&table, area, self.user.builder_code.as_deref());
                Listed {
                    area,
                    whose: match standing {
                        Standing::Mine(_) => Whose::Mine,
                        Standing::Others(_) => Whose::Others,
                        Standing::Free(_) => Whose::Free,
                    },
                    claim: standing.claim().cloned(),
                    protected: self.protected(area).is_some(),
                    in_module: in_module.as_ref().is_none_or(|m| m.contains(&area)),
                }
            })
            .collect()
    }

    /// The source folder of the hak named `hak` (its file name, `.hak`
    /// or not; any case), and the target that packs it where `[haks]`
    /// names one: `None` where the project does not link the hak.
    pub fn hak_source(&self, hak: &str) -> Option<(PathBuf, Option<String>)> {
        let root = self.path.as_deref()?.parent()?;
        let name = mg_core::text::strip_suffix_ascii_ci(hak.trim(), ".hak");
        let link = self.haks.get(&name.to_ascii_lowercase())?;
        let dir = match link.path.as_str() {
            "" | "." => root.to_path_buf(),
            path => root.join(path),
        };
        Some((dir, link.target.clone()))
    }

    /// Links the hak `hak` to its source in the team's file (`[haks]`):
    /// `path` from the file's folder, with `target` where given; the
    /// rest of the file kept as written.
    pub fn set_hak_source(
        place: &Place,
        hak: &str,
        path: &str,
        target: Option<&str>,
    ) -> std::io::Result<()> {
        let invalid = |e: String| std::io::Error::new(std::io::ErrorKind::InvalidInput, e);
        let name = hak.trim().to_ascii_lowercase();
        crate::hak_edit::key_for(&format!("{name}.hak"))
            .map_err(|e| invalid(format!("\"{name}\": {e}")))?;
        let path = match path.trim() {
            "" | "." => ".",
            path => path,
        };
        if let Some(problem) =
            crate::project_plugins::inside_problem(path, "file").filter(|_| path != ".")
        {
            return Err(invalid(format!("\"{path}\": {problem}")));
        }
        let quoted = |s: &str| toml_edit::Value::from(s).to_string().trim().to_string();
        let value = match target {
            Some(t) => format!("{{ path = {}, target = {} }}", quoted(path), quoted(t)),
            None => quoted(path),
        };
        let file = place.team();
        let text = text_to_rewrite(&file, &place.team_name())?;
        let text = with_value_in(&place.team_name(), &text, "haks", &name, Some(&value))
            .map_err(invalid)?;
        crate::write_replacing(&file, text.as_bytes())
    }

    /// The claims table's file, where the project names one.
    pub fn claims_path(&self) -> Option<PathBuf> {
        let root = self.path.as_deref()?.parent()?;
        self.claims.path_in(root)
    }

    /// How the ResRefs proposed for new resources are made: by the
    /// builder's code, where they have one, in the team's pattern; by the
    /// team's pattern alone where it has no `{code}` (`tdod_{name}`).
    /// Its `{kind}` left out: [`ProjectFile::naming_for`].
    pub fn naming(&self) -> Naming {
        self.naming_of("")
    }

    /// [`ProjectFile::naming`] for a new resource of type `t`: the
    /// pattern's `{kind}` the text `[resrefs] kinds` gives its kind (none:
    /// nothing).
    pub fn naming_for(&self, t: ResType) -> Naming {
        let kind = kind_of(t).and_then(|k| self.resref_kinds.get(k));
        self.naming_of(kind.map_or("", String::as_str))
    }

    fn naming_of(&self, kind: &str) -> Naming {
        let pattern = self.resref_pattern.as_deref().unwrap_or(DEFAULT_PATTERN);
        match self.user.builder_code.as_deref() {
            Some(code) => Naming::of_kind(code, pattern, kind),
            None if !pattern.contains("{code}") => Naming::of_kind("", pattern, kind),
            None => Naming::default(),
        }
    }

    /// Whether the files changed (were made, edited or deleted) since they
    /// were read.
    pub fn changed(&self) -> bool {
        let Some(place) = &self.place else { return false };
        let team = place.team();
        let dir = team.parent().unwrap_or(&place.root);
        let from_paths = self.palette.from_paths(dir);
        let bake_rows = self.bake.rows_path(dir);
        let mut idx = 0usize;
        let mut differs = |path: Option<&Path>| -> bool {
            let Some(&was) = self.stamps.get(idx) else { return true };
            idx += 1;
            match path {
                None => was.is_some(),
                Some(p) => !stamp_unchanged(p, was, self.read_at),
            }
        };
        let user = place.user();
        let vars = place.variables();
        let claims = self.claims.path_in(&place.root);
        if differs(Some(&team))
            || differs(user.as_deref())
            || differs(Some(&vars))
            || differs(claims.as_deref())
            || from_paths.iter().any(|p| differs(Some(p)))
            || bake_rows.as_deref().is_some_and(|p| differs(Some(p)))
        {
            return true;
        }
        idx != self.stamps.len()
    }

    /// Where its files were read from.
    pub fn place(&self) -> Option<&Place> {
        self.place.as_ref()
    }

    /// Where `[talk] map` is read from, beside the team's file (none
    /// where `[talk]` names none): for a caller that keeps what
    /// [`ProjectFile::talk_map`] reads while the file is as it was.
    pub fn talk_map_path(&self) -> Option<PathBuf> {
        let dir = self.path.as_deref().and_then(Path::parent)?;
        self.talk.map_path(dir)
    }

    /// `[talk] map`: `mg tlk-alloc`'s map, read from beside the team's
    /// file (none where `[talk]` names none, or the file isn't there yet).
    pub fn talk_map(&self) -> Result<Option<crate::tlk_alloc::Map>, String> {
        let Some(path) = self.talk_map_path() else { return Ok(None) };
        match std::fs::read_to_string(&path) {
            Ok(text) => crate::tlk_alloc::Map::read(&text)
                .map(Some)
                .map_err(|e| format!("[talk] map {}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("[talk] map {}: {e}", path.display())),
        }
    }

    /// The lines the text this builder types takes ([`crate::talk_range`]).
    pub fn talk_allowed(&self) -> crate::talk_range::Allowed {
        self.talk.allowed(self.user.builder_code.as_deref())
    }

    /// Writes the builder's own file (making its folder, which keeps
    /// itself out of version control).
    pub fn write_user(root: &Path, text: &str) -> std::io::Result<()> {
        let dir = root.join(USER_DIR);
        std::fs::create_dir_all(&dir)?;
        let ignore = dir.join(".gitignore");
        if !ignore.exists() {
            std::fs::write(
                &ignore,
                "# Each builder's own settings for Moonglow: not shared.\n*\n",
            )?;
        }
        crate::write_replacing(&dir.join(USER_FILE), text.as_bytes())
    }

    /// Sets (or, `None`, takes out) the builder's code in their own file,
    /// keeping whatever else it holds as it is written.
    pub fn set_builder_code(root: &Path, code: Option<&str>) -> std::io::Result<()> {
        let invalid = |e: String| std::io::Error::new(std::io::ErrorKind::InvalidInput, e);
        if let Some(problem) = code.and_then(code_problem) {
            return Err(invalid(format!("the code \"{}\": {problem}", code.unwrap_or(""))));
        }
        let path = Self::user_path(root);
        let text = text_to_rewrite(&path, &format!("{USER_DIR}/{USER_FILE}"))?;
        let code = code.map(str::to_ascii_lowercase);
        let text = with_code(&text, code.as_deref()).map_err(invalid)?;
        Self::write_user(root, &text)
    }

    /// Adds a name or glob to `[used] key` (`scripts`, `conversations`,
    /// `blueprints`) in the team's file where it is (making the file where
    /// it isn't: beside a `.mod`, `NAME.moonglow.toml`), or with `add`
    /// false takes it out; the rest of the file is kept as written. A
    /// glob that is there already (whatever its case) is not added again.
    pub fn set_used(place: &Place, key: &str, pattern: &str, add: bool) -> std::io::Result<()> {
        use crate::project_plugins::{document, invalid};
        if UsedRules::default().of(key).is_none() {
            return Err(invalid(format!(
                "[used] has no {key}: scripts, conversations, blueprints"
            )));
        }
        let pattern = pattern.trim();
        if add {
            Patterns::new(&[pattern]).map_err(invalid)?;
            if pattern.is_empty() {
                return Err(invalid("an empty name"));
            }
        }
        let path = place.team();
        let mut doc = document(&path, &place.team_name())?;
        let same =
            |v: &toml_edit::Value| v.as_str().is_some_and(|s| s.eq_ignore_ascii_case(pattern));
        if !doc.contains_key("used") {
            if !add {
                return Ok(());
            }
            // (At the end, after what the file says: toml_edit would put
            // a first table before a file's comments.)
            let mut text = doc.to_string();
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            if !text.trim().is_empty() {
                text.push('\n');
            }
            let quoted = toml_edit::Value::from(pattern).to_string();
            text.push_str(&format!("[used]\n{key} = [{}]\n", quoted.trim()));
            return crate::write_replacing(&path, text.as_bytes());
        }
        let used = doc.entry("used").or_insert_with(|| toml_edit::Item::Table(Default::default()));
        let used = used
            .as_table_like_mut()
            .ok_or_else(|| invalid("\"used\" is not a table (mend it first)"))?;
        if used.get(key).is_none() {
            if !add {
                return Ok(());
            }
            used.insert(key, toml_edit::value(toml_edit::Array::new()));
        }
        let list = used
            .get_mut(key)
            .and_then(|i| i.as_array_mut())
            .ok_or_else(|| invalid(format!("[used] {key} is not a list (mend it first)")))?;
        if add {
            if !list.iter().any(same) {
                list.push(pattern);
            }
        } else {
            list.retain(|v| !same(v));
        }
        crate::write_replacing(&path, doc.to_string().as_bytes())
    }
}

impl ProjectFile {
    /// Sets (or, `None`, takes out) `[talk] lines` in the team's file
    /// where it is (making the file where it isn't: beside a `.mod`,
    /// `NAME.moonglow.toml`), the rest kept as written.
    pub fn set_talk_lines(
        place: &Place,
        lines: Option<crate::talk_range::Lines>,
    ) -> std::io::Result<()> {
        let invalid = |e: String| std::io::Error::new(std::io::ErrorKind::InvalidInput, e);
        let path = place.team();
        let text = text_to_rewrite(&path, &place.team_name())?;
        let value = lines.map(|l| format!("\"{l}\""));
        let text = with_value_in(&place.team_name(), &text, "talk", "lines", value.as_deref())
            .map_err(invalid)?;
        crate::write_replacing(&path, text.as_bytes())
    }
}

/// The line of the first byte of `bytes` that is not UTF-8 text (a
/// character typed in Windows-1252, say); `None` for text that is.
pub(crate) fn not_utf8_at(bytes: &[u8]) -> Option<usize> {
    let e = std::str::from_utf8(bytes).err()?;
    Some(mg_core::text::line_of(bytes, e.valid_up_to()))
}

/// The text of a project's file (`name`, as messages name it) that a
/// command is to change and write back (none there: empty). An error for
/// one that is not UTF-8 throughout: it can be read with U+FFFD in place
/// of what is not, but written back so, every such byte (the `é` of a
/// comment typed in Windows-1252) would be U+FFFD for good.
pub(crate) fn text_to_rewrite(path: &Path, name: &str) -> std::io::Result<String> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(String::new()),
        Err(e) => return Err(e),
    };
    String::from_utf8(bytes).map_err(|e| {
        let line = not_utf8_at(e.as_bytes()).unwrap_or(1);
        let said = format!(
            "{name}:{line}: the file is not UTF-8 text here, and is not changed (save it as \
             UTF-8 first)"
        );
        std::io::Error::new(std::io::ErrorKind::InvalidInput, said)
    })
}

/// A builder's file with its `[builder] code` set to `code` (or taken
/// out), the rest kept as written; an error where the text is no TOML.
fn with_code(text: &str, code: Option<&str>) -> Result<String, String> {
    let code = code.map(|c| format!("\"{c}\""));
    with_value(text, "builder", "code", code.as_deref())
}

/// A builder's file with `key` of `[section]` set to `value` (a TOML
/// value, written as it is given) or taken out, the rest kept as written;
/// an error where the text is no TOML.
fn with_value(text: &str, section: &str, key: &str, value: Option<&str>) -> Result<String, String> {
    with_value_in(&format!("{USER_DIR}/{USER_FILE}"), text, section, key, value)
}

/// [`with_value`] in the file `name` (as its messages name it).
fn with_value_in(
    name: &str,
    text: &str,
    section: &str,
    key: &str,
    value: Option<&str>,
) -> Result<String, String> {
    let code = value;
    let table = DeTable::parse(text).map_err(|e| {
        let line = e.span().map_or(1, |s| line_of(text, s.start));
        format!("{name}:{line}: {} (mend it first)", e.message().trim())
    })?;
    let line_start = |at: usize| text[..at].rfind('\n').map_or(0, |i| i + 1);
    let line_end = |at: usize| text[at..].find('\n').map_or(text.len(), |i| at + i + 1);
    let mut out = text.to_string();
    let entries = in_order(table.get_ref());
    let builder = entries.iter().find(|(k, _)| k.get_ref() == section);
    match builder.map(|(_, v)| (v.span(), v.get_ref())) {
        Some((whole, DeValue::Table(t))) => {
            // (Written in one line, `talk = { … }`: its keys are parts of
            // that line, not lines.)
            let inline = text[whole.clone()].starts_with('{').then_some(whole);
            let entry = in_order(t).into_iter().find(|(k, _)| k.get_ref() == key);
            match (entry, code) {
                (Some((_, v)), Some(code)) => out.replace_range(v.span(), code),
                (Some((k, v)), None) if inline.is_some() => {
                    // (With the comma after it, else the one before.)
                    let (mut from, mut to) = (k.span().start, v.span().end);
                    let after = text[to..].trim_start();
                    if after.starts_with(',') {
                        to = text.len() - after.len() + 1;
                    } else if let Some(before) = text[..from].trim_end().strip_suffix(',') {
                        from = before.len();
                    }
                    out.replace_range(from..to, "");
                }
                (Some((k, v)), None) => {
                    out.replace_range(line_start(k.span().start)..line_end(v.span().end), "")
                }
                (None, Some(code)) => {
                    let first = in_order(t).first().map(|(k, _)| line_end(k.span().start));
                    out =
                        with_new_key(text, section, key, code, inline, first).ok_or_else(|| {
                            format!(
                                "{name}: {key} cannot be added to \"{section}\" as it is \
                                 written there (add it by hand)"
                            )
                        })?;
                }
                (None, None) => {}
            }
        }
        Some(_) => return Err(format!("{name}: \"{section}\" is not a section (mend it first)")),
        None => {
            if let Some(code) = code {
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(&format!("[{section}]\n{key} = {code}\n"));
            }
        }
    }
    Ok(out)
}

/// `text` (TOML that has a table `section` without `key`) with `key =
/// value` added to that table, the rest as written: on the line after the
/// table's own header, `[section]`; else, for a table written in one line
/// (`inline`, its place), in it; else, for one made of dotted keys
/// (`section.other = …`; `after_first`, the end of its first key's line),
/// as another such line; else under a header of its own at the end,
/// which TOML takes after a sub-table's (`[section.sub]`, the only header
/// that names the section in a team's file with `[talk.builders]` alone:
/// the key was put under that one, into the sub-table). Each is kept
/// only if the text then reads with the key in the section; `None` where
/// none does.
fn with_new_key(
    text: &str,
    section: &str,
    key: &str,
    value: &str,
    inline: Option<std::ops::Range<usize>>,
    after_first: Option<usize>,
) -> Option<String> {
    let reads = |candidate: &str| {
        DeTable::parse(candidate).ok().is_some_and(|table| {
            in_order(table.get_ref()).iter().any(|(k, v)| match v.get_ref() {
                DeValue::Table(t) => {
                    k.get_ref() == section && in_order(t).iter().any(|(k, _)| k.get_ref() == key)
                }
                _ => false,
            })
        })
    };
    // (A line put in at `at`, a line's start or the text's end.)
    let line_at = |at: usize, line: &str| {
        let mut out = text.to_string();
        let mut at = at;
        if at == out.len() && !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
            at = out.len();
        }
        out.insert_str(at, &format!("{line}\n"));
        out
    };
    let header = |line: &str| {
        let Some(rest) = line.trim().strip_prefix('[').filter(|r| !r.starts_with('[')) else {
            return false;
        };
        let Some((name, after)) = rest.split_once(']') else { return false };
        let name = name.trim();
        let bare = name
            .strip_prefix('"')
            .and_then(|n| n.strip_suffix('"'))
            .or_else(|| name.strip_prefix('\'').and_then(|n| n.strip_suffix('\'')))
            .unwrap_or(name);
        bare == section && (after.trim().is_empty() || after.trim_start().starts_with('#'))
    };
    let mut candidates = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        at += line.len();
        if header(line) {
            candidates.push(line_at(at, &format!("{key} = {value}")));
        }
    }
    if let Some(inline) = inline {
        let empty = text[inline.clone()].trim_matches(['{', '}']).trim().is_empty();
        let mut out = text.to_string();
        let added = if empty { format!(" {key} = {value} ") } else { format!(" {key} = {value},") };
        out.insert_str(inline.start + 1, &added);
        candidates.push(out);
    }
    if let Some(at) = after_first {
        candidates.push(line_at(at, &format!("{section}.{key} = {value}")));
    }
    let mut own = text.to_string();
    if !own.is_empty() && !own.ends_with('\n') {
        own.push('\n');
    }
    if !own.is_empty() {
        own.push('\n');
    }
    own.push_str(&format!("[{section}]\n{key} = {value}\n"));
    candidates.push(own);
    candidates.into_iter().find(|c| reads(c))
}

/// What is wrong with a store tag's pattern: a `{…}` that is neither
/// `{area}` nor `{n}`.
fn tag_pattern_problem(pattern: &str) -> Result<(), String> {
    let mut rest = pattern;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            return Err("a { without its }".into());
        };
        let name = &rest[open + 1..open + close];
        if name != "area" && name != "n" {
            return Err(format!("{{{name}}} is neither {{area}} nor {{n}}"));
        }
        rest = &rest[open + close + 1..];
    }
    if pattern.trim().is_empty() {
        return Err("empty".into());
    }
    Ok(())
}

/// The object types `[fields.<type>]` names, with their blueprints'
/// resource types: each applies to the blueprint and to an object of it
/// placed in an area, which have the same Properties.
pub const FIELD_TYPES: [(&str, ResType); 3] =
    [("door", ResType::UTD), ("placeable", ResType::UTP), ("creature", ResType::UTC)];

/// What the project says of one Properties field (`Fort = { label =
/// "Armor class", tooltip = "…", hidden = true }`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FieldRule {
    /// The name shown for the field (and the name of a change to it).
    pub label: Option<String>,
    /// A tip shown on the field's name.
    pub tooltip: Option<String>,
    /// Not drawn in Properties. Its value stays in the file.
    pub hidden: bool,
}

/// `[fields.<type>]`: what the project says of the door, placeable, and
/// creature Properties' fields, by type and GFF label.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FieldRules {
    by_type: std::collections::BTreeMap<ResType, std::collections::BTreeMap<String, FieldRule>>,
}

impl FieldRules {
    /// What the project says of the field `label` of an object of type
    /// `restype` (a blueprint's resource type), if anything.
    pub fn get(&self, restype: ResType, label: &str) -> Option<&FieldRule> {
        self.by_type.get(&restype)?.get(label)
    }

    /// The name the project gives the field `label` of a `restype`, if any.
    pub fn label(&self, restype: ResType, label: &str) -> Option<&str> {
        self.get(restype, label)?.label.as_deref()
    }

    /// Whether the project hides the field `label` of a `restype`.
    pub fn is_hidden(&self, restype: ResType, label: &str) -> bool {
        self.get(restype, label).is_some_and(|r| r.hidden)
    }

    /// Whether the project says nothing of any field.
    pub fn is_empty(&self) -> bool {
        self.by_type.is_empty()
    }

    /// Sets what is said of a field.
    pub fn set(&mut self, restype: ResType, label: &str, rule: FieldRule) {
        self.by_type.entry(restype).or_default().insert(label.to_string(), rule);
    }

    /// Reads `[fields]`: a table for each type, of a table for each field.
    pub(crate) fn read(&mut self, r: &mut Reader, entry: Entry) {
        let types = FIELD_TYPES.map(|(n, _)| n).join(", ");
        for t in r.section(entry) {
            let name = t.0.get_ref().as_ref();
            let Some(&(_, restype)) = FIELD_TYPES.iter().find(|(n, _)| *n == name) else {
                r.warn(t.0.span().start, format!("[fields.{name}]: the types are {types}"));
                continue;
            };
            let known = known_fields(restype);
            for e in r.section(t) {
                let label = e.0.get_ref().as_ref();
                if !known.contains(&label) {
                    let message = unknown_field(name, known, label, e.1.get_ref());
                    r.warn(e.0.span().start, message);
                    continue;
                }
                let DeValue::Table(keys) = e.1.get_ref() else {
                    let message = format!(
                        "[fields.{name}] {label} is to be a table: {{ label = \"…\", tooltip = \
                         \"…\", hidden = true }}"
                    );
                    r.warn(e.1.span().start, message);
                    continue;
                };
                let mut rule = FieldRule::default();
                for k in in_order(keys) {
                    let at = k.1.span().start;
                    let what = k.0.get_ref().as_ref();
                    match what {
                        "label" | "tooltip" => {
                            let Some(text) = r.text(k) else { continue };
                            let text = text.trim().to_string();
                            if text.is_empty() {
                                r.warn(at, format!("[fields.{name}] {label}: {what} is empty"));
                            } else if what == "label" {
                                rule.label = Some(text);
                            } else {
                                rule.tooltip = Some(text);
                            }
                        }
                        "hidden" => match k.1.get_ref() {
                            DeValue::Boolean(true) => match kept_shown(label) {
                                Some(why) => r.warn(
                                    at,
                                    format!(
                                        "[fields.{name}] {label}: this column cannot be hidden \
                                         ({why}). Its label and tooltip apply."
                                    ),
                                ),
                                None => rule.hidden = true,
                            },
                            DeValue::Boolean(false) => rule.hidden = false,
                            _ => r.warn(
                                at,
                                format!("[fields.{name}] {label}: hidden is true or false"),
                            ),
                        },
                        // (`ClassList.Class = …` reads as a table in a table.)
                        _ if known.contains(&format!("{label}/{what}").as_str()) => r.warn(
                            k.0.span().start,
                            format!(
                                "[fields.{name}] {label}.{what}: write a nested field's path in \
                                 quotes, with a slash: \"{label}/{what}\""
                            ),
                        ),
                        _ => r.warn(
                            k.0.span().start,
                            format!(
                                "[fields.{name}] {label}: \"{what}\" is not a key (label, \
                                 tooltip, hidden)"
                            ),
                        ),
                    }
                }
                self.set(restype, label, rule);
            }
        }
    }
}

/// The note for a key of `[fields.<name>]` that is not one of `known`:
/// the field told where only its case differs, a path written with an
/// entry number or with dots, a row name that is no row's.
fn unknown_field(name: &str, known: &[&str], label: &str, value: &DeValue) -> String {
    let at = format!("[fields.{name}] {label}");
    if let Some(k) = known.iter().find(|k| k.eq_ignore_ascii_case(label)) {
        return match k.starts_with(ROW_PREFIX) {
            true => format!("{at}: the row is {k} (row names are case-sensitive)"),
            false => format!("{at}: the field is {k} (GFF labels are case-sensitive)"),
        };
    }
    // (`ClassList/0/Class`: a column is every entry's.)
    let parts: Vec<&str> = label.split('/').collect();
    if parts.len() > 2 && parts[1..parts.len() - 1].iter().all(|p| p.parse::<usize>().is_ok()) {
        let column = format!("{}/{}", parts[0], parts[parts.len() - 1]);
        if known.contains(&column.as_str()) {
            return format!(
                "{at}: a column's path has no entry number: \"{column}\" names it in every entry"
            );
        }
    }
    // (`MiscVisuals.MouseCursor = …` reads as a table in a table.)
    if let DeValue::Table(keys) = value {
        let nested = keys.iter().map(|k| format!("{label}/{}", k.0.get_ref()));
        if let Some(path) = nested.into_iter().find(|p| known.contains(&p.as_str())) {
            return format!(
                "{at}: write a nested field's path in quotes, with a slash: \"{path}\""
            );
        }
    }
    if label.starts_with(ROW_PREFIX) {
        let rows: Vec<&str> = known.iter().copied().filter(|k| k.starts_with(ROW_PREFIX)).collect();
        return format!(
            "{at} is not a row of a {name}'s Properties (its rows: {})",
            rows.join(", ")
        );
    }
    format!("{at} is not a field that Properties shows for a {name}")
}

/// How a key of `[fields]` names a row of several fields: `row:` and the
/// row's name ("row:Scale").
pub const ROW_PREFIX: &str = "row:";

/// Why the project cannot hide the list column `path`, where it cannot:
/// without it an entry could not be added or told from another, or the
/// list would be of no use (its list is hidden instead).
pub fn kept_shown(path: &str) -> Option<&'static str> {
    Some(match path {
        "ClassList/Class" => "a class entry is known by its class",
        "SpecAbilityList/Spell" => "an ability is known by its spell",
        "SkillList/Rank" => "the ranks are the list: hide SkillList instead",
        "VarTable/Name" => "a variable is known by its name",
        "VarTable/Type" => "a variable is added with its type",
        "VarTable/Value" => "the values are the list: hide VarTable instead",
        _ => return None,
    })
}

/// The fields a door's, a placeable's or a creature's Properties show:
/// those `[fields.<type>]` can name. A top-level field by its GFF label, a
/// field in a struct and a list's column by its path (`MiscVisuals/
/// MouseCursor`, `ClassList/Class`), a list by its label (its page's or
/// section's title), and a row of several fields by its name (`row:Scale`).
/// Each is a row, column, page, or section the form draws with the
/// project's name (Moonglow's UI tests hold the forms to these lists, both
/// ways).
pub fn known_fields(restype: ResType) -> &'static [&'static str] {
    match restype {
        ResType::UTD => DOOR_FIELDS,
        ResType::UTP => PLACEABLE_FIELDS,
        ResType::UTC => CREATURE_FIELDS,
        _ => &[],
    }
}

/// A door's and a placeable's Lock and Trap pages, durability and
/// Advanced rows (`situated.rs` in Moonglow's UI).
macro_rules! situated_fields {
    ($($own:literal),* $(,)?) => {
        &[
            "LocName", "Tag", "Appearance", "PaletteID",
            "HP", "Hardness", "Fort", "Ref", "Will", "Plot",
            "Locked", "Lockable", "KeyRequired", "AutoRemoveKey", "OpenLockDC", "CloseLockDC",
            "KeyName",
            "TrapFlag", "TrapType", "TrapDisarmable", "TrapDetectable", "TrapOneShot", "DisarmDC",
            "TrapDetectDC", "OnDisarm", "OnTrapTriggered",
            "OnClosed", "OnDamaged", "OnDeath", "OnHeartbeat", "OnLock", "OnOpen",
            "OnMeleeAttacked", "OnSpellCastAt", "OnUnlock", "OnUserDefined",
            "TemplateResRef", "Faction", "Conversation", "PortraitId", "AnimationState",
            "Interruptable", "VarTable", "Description", "Comment",
            "VarTable/Name", "VarTable/Type", "VarTable/Value",
            "TextureReplace", "AnimationReplace", "Material", "row:Highlight color",
            "MiscVisuals/MouseCursor", "row:Text bubble", "MiscVisuals/UiDiscoverMask",
            "MiscVisuals/VisibleDistance",
            $($own),*
        ]
    };
}

const DOOR_FIELDS: &[&str] = situated_fields!(
    "GenericType_New",
    "LinkedTo",
    "LinkedToFlags",
    "LoadScreenID",
    "OnClick",
    "OnFailToOpen",
);

const PLACEABLE_FIELDS: &[&str] = situated_fields!(
    "Static",
    "Useable",
    "HasInventory",
    "BodyBag",
    "LightState",
    "OnClick",
    "OnInvDisturbed",
    "OnUsed",
    "ItemList",
    "row:Scale",
    "row:Tint",
);

const CREATURE_FIELDS: &[&str] = &[
    // Basic
    "FirstName",
    "LastName",
    "Tag",
    "Race",
    "Appearance_Type",
    "Phenotype",
    "Gender",
    "SoundSetFile",
    "ChallengeRating",
    "PaletteID",
    "FactionID",
    "PortraitId",
    "Conversation",
    "Interruptable",
    "Description",
    // Statistics
    "Str",
    "Dex",
    "Con",
    "Int",
    "Wis",
    "Cha",
    "NaturalAC",
    "HitPoints",
    "WalkRate",
    "fortbonus",
    "refbonus",
    "willbonus",
    // Appearance
    "Wings_New",
    "Tail_New",
    "Color_Skin",
    "Color_Hair",
    "Color_Tattoo1",
    "Color_Tattoo2",
    "row:Scale",
    "Appearance_Head",
    "BodyPart_Neck",
    "BodyPart_Torso",
    "BodyPart_Pelvis",
    "BodyPart_Belt",
    "BodyPart_RShoul",
    "BodyPart_LShoul",
    "BodyPart_RBicep",
    "BodyPart_LBicep",
    "BodyPart_RFArm",
    "BodyPart_LFArm",
    "BodyPart_RHand",
    "BodyPart_LHand",
    "BodyPart_RThigh",
    "BodyPart_LThigh",
    "BodyPart_RShin",
    "BodyPart_LShin",
    "ArmorPart_RFoot",
    "BodyPart_LFoot",
    // Classes
    "ClassList",
    "ClassList/Class",
    "ClassList/ClassLevel",
    "row:Domains",
    "ClassList/School",
    "GoodEvil",
    "LawfulChaotic",
    "FamiliarType",
    "FamiliarName",
    "CompanionType",
    "CompanionName",
    "StartingPackage",
    // Skills, Feats, Special Abilities, Inventory
    "SkillList",
    "SkillList/Rank",
    "FeatList",
    "SpecAbilityList",
    "SpecAbilityList/Spell",
    "SpecAbilityList/SpellCasterLevel",
    "SpecAbilityList/SpellFlags",
    "Equip_ItemList",
    "ItemList",
    // Scripts
    "ScriptOnBlocked",
    "ScriptEndRound",
    "ScriptDialogue",
    "ScriptDamaged",
    "ScriptDeath",
    "ScriptDisturbed",
    "ScriptHeartbeat",
    "ScriptOnNotice",
    "ScriptAttacked",
    "ScriptRested",
    "ScriptSpawn",
    "ScriptSpellAt",
    "ScriptUserDefine",
    // Advanced
    "TemplateResRef",
    "BodyBag",
    "DecayTime",
    "PerceptionRange",
    "Subrace",
    "Deity",
    "VarTable",
    "Lootable",
    "Disarmable",
    "Plot",
    "NoPermDeath",
    "IsImmortal",
    "CRAdjust",
    // Variables
    "VarTable/Name",
    "VarTable/Type",
    "VarTable/Value",
    // Visuals
    "TextureReplace",
    "AnimationReplace",
    "Material",
    "row:Highlight color",
    "MiscVisuals/MouseCursor",
    "row:Text bubble",
    "MiscVisuals/UiDiscoverMask",
    "MiscVisuals/VisibleDistance",
    // Comments
    "Comment",
];

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"
[make_static]
keep_variables = ["tdod_*"]
keep_tags = ["LAMP_*", "TORCH"]
keep_resrefs = ["tdod_*"]

[tags]
unique = ["TDOD_START_*", "KZ_*"]
unique_in_area = ["*_STORE_*"]
paste_warning = "unique"

[store]
open_script = "tdod_vendor_open"
tag = "{area}_STORE_{n}"
blueprint = "tdod_vendor"
keeper_variable = "tdod_store"
"#;

    fn read(source: &str) -> ProjectFile {
        let mut p = ProjectFile::default();
        p.apply(FILE_NAME, source, false);
        p
    }

    /// `[lights]`: the team's word on lights made as content wins over the
    /// builder's option; the hak and the first row are read, and what
    /// isn't understood said.
    /// `[haks]` links a hak to its source: a folder, or a folder and a
    /// target; found by the hak's name in any case, with or without
    /// `.hak`. A path out of the project, a name that is no hak's, and a
    /// value of another kind are warnings; the section is the team's.
    #[test]
    fn haks_link_each_hak_to_its_source() {
        let dir = mg_testkit::scratch_dir("project-file-haks");
        std::fs::write(
            dir.join(FILE_NAME),
            "[haks]\ncep_custom = \"source/cep\"\ntdod_top = { path = \".\", target = \"top\" }\n\
             far = \"../elsewhere\"\n\"not a hak name at all\" = \"x\"\nodd = 3\n",
        )
        .unwrap();
        let p = ProjectFile::read(&dir);
        assert_eq!(p.hak_source("CEP_Custom.hak"), Some((dir.join("source/cep"), None)));
        assert_eq!(p.hak_source("tdod_top"), Some((dir.clone(), Some("top".into()))));
        assert_eq!(p.hak_source("far"), None);
        assert_eq!(p.hak_source("odd"), None);
        let warned = p.warnings.join("\n");
        assert!(warned.contains("inside the project"), "{warned}");
        assert!(warned.contains("is not a hak's name"), "{warned}");
        assert!(warned.contains("odd is to be a folder in quotes"), "{warned}");
        // (The builder's own file cannot link one.)
        ProjectFile::write_user(&dir, "[haks]\nmine = \"x\"\n").unwrap();
        let p = ProjectFile::read(&dir);
        assert_eq!(p.hak_source("mine"), None);
        assert!(p.warnings.join("\n").contains("[haks] is the team's"), "{:?}", p.warnings);
    }

    /// Link to Source writes `[haks]` into the team's file, keeping the
    /// rest as written, and replaces a link that is there.
    #[test]
    fn a_hak_s_link_is_written_into_the_team_s_file() {
        let dir = mg_testkit::scratch_dir("project-file-set-hak");
        let place = Place::folder(&dir);
        ProjectFile::set_hak_source(&place, "CEP_Custom", "source/cep", None).unwrap();
        let text = std::fs::read_to_string(dir.join(FILE_NAME)).unwrap();
        assert_eq!(text, "[haks]\ncep_custom = \"source/cep\"\n");
        std::fs::write(
            dir.join(FILE_NAME),
            format!("# The team's rules.\n[tilesets]\nhidden = [\"tdm01\"]\n\n{text}"),
        )
        .unwrap();
        ProjectFile::set_hak_source(&place, "tdod_top", "", Some("top")).unwrap();
        ProjectFile::set_hak_source(&place, "cep_custom", "hak/cep", None).unwrap();
        let text = std::fs::read_to_string(dir.join(FILE_NAME)).unwrap();
        assert!(
            text.starts_with("# The team's rules.\n[tilesets]\nhidden = [\"tdm01\"]\n"),
            "{text}"
        );
        let p = ProjectFile::read(&dir);
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
        assert_eq!(p.hak_source("cep_custom"), Some((dir.join("hak/cep"), None)));
        assert_eq!(p.hak_source("tdod_top"), Some((dir.clone(), Some("top".into()))));
        let e = ProjectFile::set_hak_source(&place, "cep_custom", "../x", None).unwrap_err();
        assert!(e.to_string().contains("no .."), "{e}");
        assert!(
            ProjectFile::set_hak_source(&place, "much_too_long_a_hak_name", "x", None).is_err()
        );
    }

    #[test]
    fn lights_are_the_team_s_word() {
        let p = read("[lights]\ngenerated = true\nhak = \"tdod_lights.hak\"\nfirst_row = 20000\n");
        assert_eq!(p.warnings, Vec::<String>::new());
        assert!(p.lights.generated_or(false));
        assert_eq!(p.lights.hak.as_deref(), Some("tdod_lights"));
        assert_eq!(p.lights.first_row, Some(20000));
        let off = read("[lights]\ngenerated = false\n");
        assert!(!off.lights.generated_or(true), "the team's off wins");
        assert!(read("").lights.generated_or(true) && !read("").lights.generated_or(false));
        let bad = read("[lights]\ngenerated = \"yes\"\nfirst_row = -3\ncolour = 1\n");
        assert_eq!(
            bad.warnings,
            [
                "moonglow.toml:2: generated is true or false",
                "moonglow.toml:3: first_row is a row: 0 or more",
                "moonglow.toml:4: \"colour\" is not a key of [lights]",
            ]
        );
        // A row the game can't carry (16 bits) is said where it is written.
        let past = read("[lights]\nfirst_row = 70000\n");
        assert_eq!(
            past.warnings,
            ["moonglow.toml:2: first_row 70000 is past row 65535, the last the game can use: no \
              light can be made"]
        );
    }

    /// `[bake]`: its keys read; what is wrong (a range past row 65535,
    /// which the game can't carry) a warning and a problem of the rules,
    /// which keep the bake from being offered.
    #[test]
    fn bake_rules_are_read_and_their_problems_kept() {
        use crate::bake::Rows;
        let p = read(
            "[bake]\nrows = \"50000-50999\"\nhak = \"mybaked.hak\"\nnames = \"Bk_\"\n\
             rows_file = \"tables/baked.toml\"\n",
        );
        assert_eq!(p.warnings, Vec::<String>::new());
        assert_eq!(p.bake.rows, Some(Rows { from: 50000, to: 50999 }));
        assert_eq!(p.bake.hak.as_deref(), Some("mybaked"));
        assert_eq!(p.bake.names.as_deref(), Some("bk_"));
        assert_eq!(p.bake.rows_file.as_deref(), Some("tables/baked.toml"));
        assert!(p.bake.ready().is_ok());
        assert!(!read("").bake.given && read("").bake.ready().is_err());
        let past = read("[bake]\nrows = \"65500-65600\"\nhak = \"b\"\n");
        assert_eq!(past.warnings.len(), 1, "{:?}", past.warnings);
        assert!(
            past.warnings[0].starts_with("moonglow.toml:2: rows: \"65500-65600\" reaches past")
        );
        assert_eq!(past.bake.problems, past.warnings);
        assert!(past.bake.ready().unwrap_err().contains("65535"));
        let bad = read("[bake]\nrows = 5\nnames = \"a-b\"\ncolour = 1\nrows_file = \"\"\n");
        assert_eq!(
            bad.warnings,
            [
                "moonglow.toml:3: names \"a-b\": \"-\": a model's name is letters, digits and _",
                "moonglow.toml:4: \"colour\" is not a key of [bake]",
                "moonglow.toml:5: rows_file is empty",
                "moonglow.toml:1: [bake] has no hak: the hak baked models go in",
            ]
        );
        assert_eq!(bad.bake.rows, Some(Rows { from: 5, to: 5 }));
        assert_eq!(bad.bake.problems.len(), 4);
        let mut own = ProjectFile::default();
        own.apply("user.toml", "[bake]\nhak = \"x\"\n", true);
        assert_eq!(own.warnings, ["user.toml:1: [bake] is the team's: it goes in moonglow.toml"]);
    }

    /// The rows file is read beside the team's file, and read again when
    /// it changes, as the claims table is.
    #[test]
    fn the_bake_rows_file_is_read_and_its_changes_seen() {
        let dir = mg_testkit::scratch_dir("project-bake-rows");
        std::fs::write(dir.join(FILE_NAME), "[bake]\nrows = \"100-199\"\nhak = \"b\"\n").unwrap();
        let p = ProjectFile::read(&dir);
        assert_eq!(p.bake_rows_path(), Some(dir.join("baked_rows.toml")));
        assert_eq!(p.baked_rows(), Ok(Default::default()), "not there yet");
        assert!(!p.changed());
        let rows = "[[row]]\nrow = 100\ncopy_of = 3\nmodel = \"mgbk_0001\"\nlabel = \"x\"\n";
        std::fs::write(dir.join("baked_rows.toml"), rows).unwrap();
        assert!(p.changed());
        let p = ProjectFile::read(&dir);
        assert_eq!(p.baked_rows().unwrap().row(100).map(|r| r.copy_of), Some(3));
        std::fs::write(dir.join("baked_rows.toml"), "[[row]]\nrow = 100\n").unwrap();
        assert!(p.changed());
        let p = ProjectFile::read(&dir);
        assert!(p.baked_rows().unwrap_err().contains("baked_rows.toml: row 1: no copy_of"));
        let none = ProjectFile::read(&mg_testkit::scratch_dir("project-bake-none"));
        assert_eq!((none.bake_rows_path(), none.baked.is_none()), (None, true));
    }

    #[test]
    fn the_example_reads_whole() {
        let p = read(EXAMPLE);
        assert_eq!(p.warnings, Vec::<String>::new());
        assert_eq!(p.errors, Vec::<String>::new());
        assert!(p.make_static.keep_variables.matches("TDOD_LORE"), "whatever its case");
        assert!(!p.make_static.keep_variables.matches("x_tdod"));
        assert_eq!(p.make_static.keep_tags.matching("LAMP_3"), Some("LAMP_*"));
        assert!(
            p.make_static.keep_tags.matches("torch") && !p.make_static.keep_tags.matches("TORCH2")
        );
        assert!(p.tags.unique.matches("KZ_SQUARE_STORE_1"));
        assert!(p.tags.unique_in_area.matches("KZ_SQUARE_STORE_1"));
        // The narrower rule: unique in each area, though KZ_* takes it in.
        assert_eq!(p.tags.unique_for("KZ_SQUARE_STORE_1"), Some(("*_STORE_*", Scope::Area)));
        assert_eq!(p.tags.unique_for("KZ_SQUARE"), Some(("KZ_*", Scope::Module)));
        assert_eq!(p.tags.unique_for("LAMP"), None);
        assert_eq!(p.tags.paste_warning, Some(PasteWarning::Unique));
        assert_eq!(p.tags.paste_warning_or(true), PasteWarning::Unique, "the team's rule wins");
        let store = p.store.unwrap();
        assert_eq!(store.open_script, ResRef::from_str("tdod_vendor_open").ok());
        assert_eq!(store.tag.as_deref(), Some("{area}_STORE_{n}"));
        assert_eq!(store.blueprint, ResRef::from_str("tdod_vendor").ok());
        assert_eq!(store.keeper_variable.as_deref(), Some("tdod_store"));
    }

    /// `[pack] compile_models`: off unless said; a value not true or false
    /// is said, and the builder's own file may not set it.
    #[test]
    fn pack_compiles_models_when_the_team_says() {
        assert!(!read("").pack.compile_models);
        assert!(read("[pack]\ncompile_models = true\n").pack.compile_models);
        let wrong = read("[pack]\ncompile_models = \"yes\"\nfast = 1\n");
        assert!(!wrong.pack.compile_models);
        assert_eq!(wrong.warnings.len(), 2, "{:?}", wrong.warnings);
        let mut own = ProjectFile::default();
        own.apply(USER_FILE, "[pack]\ncompile_models = true\n", true);
        assert!(!own.pack.compile_models);
        assert!(own.warnings[0].contains("is the team's"), "{:?}", own.warnings);
    }

    /// The manual's example (Modules, the project file) reads whole.
    #[test]
    fn the_manual_s_example_reads_whole() {
        let manual = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/manual/03-modules.md");
        // (A Windows checkout may give the manual CRLF line ends.)
        let text = std::fs::read_to_string(manual).unwrap().replace("\r\n", "\n");
        let section = &text[text.find("## The project file").expect("the section")..];
        let start = section.find("```toml\n").expect("its example") + 8;
        let example = &section[start..start + section[start..].find("```").unwrap()];
        let p = read(example);
        assert_eq!((p.warnings.len(), p.errors.len()), (0, 0), "{:?} {:?}", p.warnings, p.errors);
        assert!(p.store.is_some() && !p.tags.unique.is_empty());
        assert!(!p.tags.unique_in_area.is_empty());
        assert_eq!(p.fields.label(ResType::UTD, "Fort"), Some("Armor class"));
        // And its Field names' example.
        let section = &text[text.find("### Field names").expect("the section")..];
        let start = section.find("```toml\n").expect("its example") + 8;
        let example = &section[start..start + section[start..].find("```").unwrap()];
        let p = read(example);
        assert_eq!((p.warnings.len(), p.errors.len()), (0, 0), "{:?} {:?}", p.warnings, p.errors);
        assert!(p.fields.is_hidden(ResType::UTD, "Will"));
        assert_eq!(p.fields.label(ResType::UTC, "Subrace"), Some("Bloodline"));
        // And its example of paths, lists, and rows.
        let section = &text[text.find("#### Fields in a struct").expect("the section")..];
        let start = section.find("```toml\n").expect("its example") + 8;
        let example = &section[start..start + section[start..].find("```").unwrap()];
        let p = read(example);
        assert_eq!((p.warnings.len(), p.errors.len()), (0, 0), "{:?} {:?}", p.warnings, p.errors);
        assert_eq!(p.fields.label(ResType::UTC, "ClassList"), Some("Paths"));
        assert!(p.fields.is_hidden(ResType::UTP, "row:Tint"));
    }

    /// The manual's table of paths, lists, and row names names each of
    /// them, for the types that have it, and only those.
    #[test]
    fn the_manual_lists_every_path_list_and_row() {
        let manual = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/manual/03-modules.md");
        let text = std::fs::read_to_string(manual).unwrap().replace("\r\n", "\n");
        let section = &text[text.find("#### Fields in a struct").expect("the section")..];
        let section = &section[..section[5..].find("\n#").map_or(section.len(), |e| e + 5)];
        let mut listed = std::collections::BTreeSet::new();
        for line in section.lines().filter(|l| l.starts_with("| `")) {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let key = cells[1].trim_matches('`');
            for t in cells[2].split(", ") {
                let restype = FIELD_TYPES.iter().find(|(n, _)| *n == t).map(|(_, r)| *r);
                let restype = restype.unwrap_or_else(|| panic!("{key}: no type {t}"));
                assert!(known_fields(restype).contains(&key), "{key}: not a {t}'s");
                listed.insert((restype, key.to_string()));
            }
        }
        const LISTS: [&str; 10] = [
            "ClassList",
            "SkillList",
            "FeatList",
            "SpecAbilityList",
            "Equip_ItemList",
            "ItemList",
            "VarTable",
            "TextureReplace",
            "AnimationReplace",
            "Material",
        ];
        for (name, restype) in FIELD_TYPES {
            for key in known_fields(restype) {
                let nested =
                    key.contains('/') || key.starts_with(ROW_PREFIX) || LISTS.contains(key);
                if nested {
                    assert!(listed.contains(&(restype, key.to_string())), "{name}: {key} unlisted");
                }
            }
        }
    }

    #[test]
    fn without_a_file_everything_is_as_for_any_module() {
        let p = read("");
        assert_eq!(p, ProjectFile::default());
        assert!(p.make_static.keep_variables.matches("anything"), "a variable keeps it dynamic");
        assert!(p.make_static.keep_tags.is_empty() && p.tags.unique.is_empty());
        // (A paste warns as the builder's option says.)
        assert_eq!(p.tags.paste_warning, None);
        assert_eq!(p.tags.paste_warning_or(true), PasteWarning::Custom);
        assert_eq!(p.tags.paste_warning_or(false), PasteWarning::Unique);
        assert!(p.store.is_none());
        // And `[]`: variables don't keep a placeable dynamic.
        let p = read("[make_static]\nkeep_variables = []\n");
        assert!(!p.make_static.keep_variables.matches("tdod_x"));
    }

    #[test]
    fn what_is_not_understood_is_said_by_line_and_the_rest_read() {
        let p = read(
            "[store]\nopen_script = \"tdod_vendor_open\"\ncolour = 3\n\n[tags]\n\
             unique = \"TDOD_*\"\npaste_warning = \"loud\"\n[shadows]\nx = 1\n\
             [make_static]\nkeep_tags = [\"A_*\", 4, \"[\"]\n[store2]\n[builder]\ncode = \"x\"\n",
        );
        assert_eq!(
            p.warnings,
            [
                "moonglow.toml:3: \"colour\" is not a key of [store]",
                "moonglow.toml:6: unique is to be a list of names: [\"A_*\", \"B\"]",
                "moonglow.toml:7: paste_warning \"loud\": \"custom\", \"any\", \"unique\" or \"off\"",
                "moonglow.toml:8: [shadows] is not a section Moonglow reads",
                "moonglow.toml:11: keep_tags: not text",
                "moonglow.toml:11: [: missing ']'",
                "moonglow.toml:12: [store2] is not a section Moonglow reads",
                "moonglow.toml:13: [builder] is each builder's own: it goes in .moonglow/user.toml, \
                 not in the file the team shares",
            ]
        );
        assert_eq!(p.store.unwrap().open_script, ResRef::from_str("tdod_vendor_open").ok());
        assert_eq!(p.make_static.keep_tags.globs, ["A_*"]);
        assert_eq!(p.user.builder_code, None, "not from the team's file");
        let p = read("[store]\nopen_script = \"much_too_long_a_name\"\ntag = \"{area}_{x}\"\n");
        assert_eq!(p.warnings.len(), 2, "{:?}", p.warnings);
        assert!(p.warnings[0].starts_with("moonglow.toml:2: open_script: much_too_long_a_name"));
        assert_eq!(
            p.warnings[1],
            "moonglow.toml:3: tag \"{area}_{x}\": {x} is neither {area} nor {n}"
        );
    }

    #[test]
    fn a_builder_s_code_goes_into_the_team_s_pattern() {
        let plain = Naming::default();
        assert!(plain.is_plain());
        assert_eq!(plain.fit("wizardsword", "001"), "wizardsword001");
        assert_eq!(plain.fit("averyveryverylongname", "001"), "averyveryvery001");
        let ab = Naming::new("ab", DEFAULT_PATTERN);
        assert_eq!((ab.before(), ab.after(), ab.room()), ("ab_", "", 13));
        assert_eq!(ab.fit("market", ""), "ab_market");
        assert_eq!(ab.fit("averyveryverylongname", "001"), "ab_averyveryv001", "the name cut");
        assert_eq!(ab.fit("ab_sword", "002"), "ab_sword002", "never ab_ab_");
        assert_eq!(ab.fit("AB_Sword", ""), "ab_sword", "whatever its case");
        assert_eq!(ab.fit("cd_sword", ""), "ab_cd_sword", "another's code is kept");
        let after = Naming::new("Zed", "{name}_{code}");
        assert_eq!(after.fit("lamp", "001"), "lamp001_zed");
        assert_eq!(after.fit("lamp001_zed", ""), "lamp001_zed");
        let t = Naming::new("ab", "t{code}_{name}");
        assert_eq!(t.fit("averyveryverylongname", "1"), "tab_averyveryve1");
        assert_eq!(Naming::new("abcdefgh", DEFAULT_PATTERN).room(), 7);
        // Numbered: the first free from a number, in the pattern, cut.
        let numbered = |n: &Naming, name: &str, from: u32, taken: &dyn Fn(&str) -> bool| {
            n.numbered(name, from, taken).map(|r| r.to_string())
        };
        let some = |s: &str| Some(s.to_string());
        assert_eq!(numbered(&plain, "chicken", 1, &|_| false), some("chicken001"));
        assert_eq!(numbered(&ab, "chicken", 3, &|s| s == "ab_chicken003"), some("ab_chicken004"));
        assert_eq!(numbered(&plain, "averyveryverylong", 0, &|_| false), some("averyveryvery001"));
        assert_eq!(numbered(&plain, "x", 1, &|s| s != "x1000"), some("x1000"), "past 999");
        assert_eq!(numbered(&plain, "x", 1, &|_| true), None);
        // An area's (the Area Wizard's): a number added where it is taken.
        let area = |name: &str, taken: &dyn Fn(&ResRef) -> bool| {
            crate::new::resref_for_named(name, &ab, taken).to_string()
        };
        assert_eq!(area("Area 001", &|_| false), "ab_area001");
        assert_eq!(area("", &|_| false), "ab_area");
        let r = |s: &str| ResRef::from_str(s).unwrap();
        assert_eq!(area("Market", &|x| *x == r("ab_market")), "ab_market1");
        assert_eq!(area("The Long Market Street", &|_| false), "ab_thelongmarket");
        assert_eq!(crate::new::resref_for_named("Area 001", &plain, |_| false), r("area001"));
    }

    #[test]
    fn a_code_and_a_pattern_are_held_to_what_a_resref_can_be() {
        assert_eq!(code_problem("ab"), None);
        assert_eq!(code_problem("a_1"), None);
        assert!(code_problem("").is_some());
        assert_eq!(code_problem("a b").unwrap(), "\" \": a code is letters, digits and _");
        assert!(code_problem("abcdefghi").unwrap().contains("at most 8"));
        assert_eq!(pattern_problem("{code}_{name}", 0), None);
        assert_eq!(pattern_problem("{name}{code}", 0), None);
        assert_eq!(
            pattern_problem("{area}_{name}", 0).unwrap(),
            "{area} is none of {code}, {kind} and {name}"
        );
        // A team's prefix, for everyone; and by kind.
        assert_eq!(pattern_problem("{name}", 0), None);
        assert_eq!(pattern_problem("tdod_{name}", 0), None);
        assert_eq!(pattern_problem("tdod_{kind}{name}", 2), None);
        assert!(pattern_problem("tdod_{code}_{name}", 0).unwrap().contains("fewer than 6"));
        assert_eq!(
            pattern_problem("tdod_{kind}{name}", 6).unwrap(),
            "it leaves a name fewer than 6 of a ResRef's 16 characters (by a kind's 6)"
        );
        assert!(pattern_problem("{code}{name}{name}", 0).unwrap().contains("{name} once"));
        assert!(pattern_problem("{code}{code}{name}", 0).unwrap().contains("at most once"));
        assert!(pattern_problem("{code}", 0).unwrap().contains("{name} once"));
        assert!(pattern_problem("{code}-{name}", 0).unwrap().starts_with("\"-\""));
        assert_eq!(pattern_problem("t{code}{name}", 0), None);
    }

    /// A team's own prefix without a builder's code (`tdod_{name}`) is
    /// everyone's, and one by kind (`{kind}`, `tdod_n_` for people) each
    /// kind's; a builder's code goes in too where the pattern has
    /// `{code}` (the Domains of Dread's builder proposal).
    #[test]
    fn a_team_s_prefix_needs_no_builder_code_and_may_go_by_kind() {
        let p = read("[resrefs]\npattern = \"tdod_{name}\"\n");
        assert_eq!(p.warnings, Vec::<String>::new());
        assert_eq!(p.naming().fit("market", ""), "tdod_market", "no code needed");
        assert_eq!(p.naming().fit("tdod_chair", "001"), "tdod_chair001", "never tdod_tdod_");
        let p = read(
            "[resrefs]\npattern = \"tdod_{kind}{name}\"\n\
             kinds = { creature = \"n_\", item = \"I_\", placeable = \"p_\" }\n",
        );
        assert_eq!(p.warnings, Vec::<String>::new());
        assert_eq!(p.naming_for(ResType::UTC).fit("guard", ""), "tdod_n_guard");
        assert_eq!(p.naming_for(ResType::UTI).fit("sword", "001"), "tdod_i_sword001");
        assert_eq!(p.naming_for(ResType::ARE).fit("market", ""), "tdod_market", "no kind");
        assert_eq!(p.naming().fit("market", ""), "tdod_market");
        let mut p =
            read("[resrefs]\npattern = \"{kind}{code}_{name}\"\nkinds = { creature = \"n\" }\n");
        assert_eq!(p.warnings, Vec::<String>::new());
        assert_eq!(p.naming(), Naming::default(), "with {{code}} and no code: as Aurora");
        p.user.builder_code = Some("ab".into());
        assert_eq!(p.naming_for(ResType::UTC).fit("guard", ""), "nab_guard");
        assert_eq!(p.naming_for(ResType::DLG).fit("guard", ""), "ab_guard");
        let p = read(
            "[resrefs]\npattern = \"tdod_{kind}{name}\"\n\
             kinds = { people = \"n_\", item = \"i-\", creature = \"abcdefghi\" }\n\
             [tags]\n",
        );
        assert_eq!(
            p.warnings,
            [
                "moonglow.toml:2: pattern \"tdod_{kind}{name}\": it leaves a name fewer than 6 \
                 of a ResRef's 16 characters (by a kind's 9)",
                "moonglow.toml:3: kinds: \"people\" is none of area, creature, door, encounter, \
                 item, placeable, sound, store, trigger, waypoint, script, conversation",
                "moonglow.toml:3: kinds.item \"i-\": \"-\": a ResRef is letters, digits and _",
            ]
        );
        let p = read("[resrefs]\nkinds = { creature = \"n_\" }\n");
        assert_eq!(
            p.warnings,
            ["moonglow.toml:1: [resrefs] kinds: the pattern has no {kind} to put them in"]
        );
        assert_eq!(kind_of(ResType::GIT), Some("area"));
        assert_eq!(kind_of(ResType::MDL), None);
    }

    #[test]
    fn the_pattern_and_the_code_are_read_and_their_faults_said_by_line() {
        let mut p = read("[resrefs]\npattern = \"{name}_{code}\"\n");
        assert_eq!(p.naming(), Naming::default(), "no code: as Aurora");
        p.apply("user.toml", "[builder]\ncode = \"Zed\"\n", true);
        assert_eq!(p.user.builder_code.as_deref(), Some("zed"));
        assert_eq!(p.naming().fit("lamp", "001"), "lamp001_zed");
        let p = read("[resrefs]\npattern = \"{code}-{name}\"\nsize = 3\n");
        assert_eq!(
            p.warnings,
            [
                "moonglow.toml:2: pattern \"{code}-{name}\": \"-\": a ResRef is letters, digits \
                 and _",
                "moonglow.toml:3: \"size\" is not a key of [resrefs]",
            ]
        );
        assert_eq!(p.resref_pattern, None);
        let mut p = ProjectFile::default();
        p.apply("user.toml", "[builder]\ncode = \"a b\"\n[resrefs]\npattern = \"x\"\n", true);
        assert_eq!(
            p.warnings,
            [
                "user.toml:2: code \"a b\": \" \": a code is letters, digits and _; new ResRefs \
                 are made without it",
                "user.toml:3: [resrefs] is the team's: it goes in moonglow.toml",
            ]
        );
        assert_eq!(p.naming(), Naming::default());
    }

    /// A new key goes under its section's own header: a file with a
    /// sub-table's header alone (`[talk.builders]`), a dotted key or an
    /// inline table has no `[talk]` line to put it after, and the key was
    /// put into the sub-table (a builder named `lines`).
    #[test]
    fn a_new_key_goes_into_its_section_not_a_sub_table() {
        let read = |text: &str| {
            let mut p = ProjectFile::default();
            p.apply(FILE_NAME, text, false);
            assert!(p.warnings.is_empty() && p.errors.is_empty(), "{text}\n{:?}", p.warnings);
            let lines = p.talk.lines.map(|l| l.to_string());
            (lines, p.talk.builders.keys().cloned().collect::<Vec<_>>(), p.talk.typed)
        };
        let set = |text: &str| with_value_in("f", text, "talk", "lines", Some("\"1-9\"")).unwrap();
        let lines = Some("1-9".to_string());
        // A sub-table's header alone.
        let out = set("[talk.builders]\nab = \"1-2\"\n");
        assert_eq!(read(&out), (lines.clone(), vec!["ab".to_string()], None), "{out}");
        assert!(out.starts_with("[talk.builders]\nab = \"1-2\"\n"), "{out}");
        // The section's own header after its sub-table's.
        let out = set("[talk.builders]\nab = \"1-2\"\n\n[talk]\ntyped = true\n");
        assert_eq!(read(&out), (lines.clone(), vec!["ab".to_string()], Some(true)), "{out}");
        // The header written with spaces, and a comment after it.
        let out = set("[ talk ]  # typed text\ntyped = true\n[talk.builders]\nab = \"1-2\"\n");
        assert_eq!(read(&out), (lines.clone(), vec!["ab".to_string()], Some(true)), "{out}");
        assert!(out.starts_with("[ talk ]  # typed text\nlines = \"1-9\"\n"), "{out}");
        // A dotted key, and an inline table: no header to go under.
        let out = set("talk.typed = true\n\n[tags]\nunique = [\"A_*\"]\n");
        assert_eq!(read(&out), (lines.clone(), Vec::new(), Some(true)), "{out}");
        let out = set("talk = { typed = true }\n");
        assert_eq!(read(&out), (lines, Vec::new(), Some(true)), "{out}");
        // Taken out again, wherever it was put.
        for text in ["[talk.builders]\nab = \"1-2\"\n", "talk.typed = true\n"] {
            let out = with_value_in("f", &set(text), "talk", "lines", None).unwrap();
            assert_eq!(read(&out).0, None, "{out}");
        }
    }

    #[test]
    fn setting_the_code_keeps_the_rest_of_the_builder_s_file() {
        // None yet: made, with its folder's ignore file.
        assert_eq!(with_code("", Some("ab")).unwrap(), "[builder]\ncode = \"ab\"\n");
        let text = "# mine\n[builder]\ncode = \"ab\"   # my code\n\n[later]\nx = 1\n";
        assert_eq!(
            with_code(text, Some("cd")).unwrap(),
            "# mine\n[builder]\ncode = \"cd\"   # my code\n\n[later]\nx = 1\n"
        );
        assert_eq!(with_code(text, None).unwrap(), "# mine\n[builder]\n\n[later]\nx = 1\n");
        assert_eq!(
            with_code("[builder]\n# none yet\n", Some("ab")).unwrap(),
            "[builder]\ncode = \"ab\"\n# none yet\n"
        );
        assert_eq!(with_code("[builder]", Some("ab")).unwrap(), "[builder]\ncode = \"ab\"\n");
        assert_eq!(
            with_code("[x]\ny = 1", Some("ab")).unwrap(),
            "[x]\ny = 1\n\n[builder]\ncode = \"ab\"\n"
        );
        assert_eq!(with_code("[x]\n", None).unwrap(), "[x]\n");
        let e = with_code("[builder\n", Some("ab")).unwrap_err();
        assert!(e.starts_with(".moonglow/user.toml:1: "), "{e}");
        assert!(with_code("builder = 3\n", Some("ab")).is_err());

        let dir = mg_testkit::scratch_dir("project-file-builder-code");
        ProjectFile::write_user(&dir, "# mine\n[builder]\ncode = \"ab\"\n").unwrap();
        ProjectFile::set_builder_code(&dir, Some("XY")).unwrap();
        let text = std::fs::read_to_string(ProjectFile::user_path(&dir)).unwrap();
        assert_eq!(text, "# mine\n[builder]\ncode = \"xy\"\n");
        assert_eq!(ProjectFile::read(&dir).user.builder_code.as_deref(), Some("xy"));
        let e = ProjectFile::set_builder_code(&dir, Some("much_too_long")).unwrap_err();
        assert!(e.to_string().contains("at most 8"), "{e}");
        ProjectFile::set_builder_code(&dir, None).unwrap();
        assert_eq!(ProjectFile::read(&dir).user.builder_code, None);
        // (A folder of its own, made with its ignore file.)
        let fresh = mg_testkit::scratch_dir("project-file-builder-code-fresh");
        ProjectFile::set_builder_code(&fresh, Some("ab")).unwrap();
        assert!(fresh.join(USER_DIR).join(".gitignore").is_file());
        assert_eq!(ProjectFile::read(&fresh).warnings, Vec::<String>::new());
    }

    #[test]
    fn no_toml_is_an_error_with_its_line_and_no_rules() {
        let p = read("[tags]\nunique = [\"A\"]\n[store\nblueprint = \"x\"\n");
        assert_eq!(p.errors.len(), 1, "{:?}", p.errors);
        assert!(p.errors[0].starts_with("moonglow.toml:3: "), "{}", p.errors[0]);
        assert!(p.tags.unique.is_empty() && p.store.is_none());
    }

    #[test]
    fn every_cut_of_the_file_reads_without_a_panic() {
        let full = format!(
            "{EXAMPLE}\n[resrefs]\npattern = \"{{code}}_{{name}}\"\n[builder]\ncode = \"aug\"\n\
             [claims]\nfile = \"c.2da\"\nothers = \"read-only\"\nprotected = [\"a*\"]\n\
             [commands]\nupdate = {{ run = \"x\", label = \"U\" }}\n[allowed_commands]\nupdate = \"x\"\n"
        );
        for end in (0..=full.len()).filter(|&i| full.is_char_boundary(i)) {
            let mut p = ProjectFile::default();
            p.apply(FILE_NAME, &full[..end], false);
            p.apply("user.toml", &full[..end], true);
            let _ = p.naming().fit("name", "001");
            let _ = with_code(&full[..end], Some("ab"));
            let _ = with_code(&full[..end], None);
            let _ = with_value(&full[..end], "allowed_commands", "update", Some("\"y\""));
        }
        // And bytes that are no text.
        let mut p = ProjectFile::default();
        p.apply(FILE_NAME, &String::from_utf8_lossy(&[0xFF, b'[', 0, b'"', 0xC3]), false);
        assert_eq!(p.errors.len(), 1);
    }

    /// A module folder reads its project file when opened, and again when
    /// it changes; a module kept in one file has none.
    #[test]
    fn a_module_folder_reads_its_file_and_reads_it_again() {
        let dir = mg_testkit::scratch_dir("project-file-module");
        let mut m = crate::Module::new();
        m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
        std::fs::write(dir.join(FILE_NAME), "[tags]\nunique = [\"A_*\"]\n").unwrap();
        let mut m = crate::Module::open(&dir).unwrap();
        assert!(m.project_file.found && m.project_file.tags.unique.matches("A_1"));
        assert!(!m.reread_project_file(), "unchanged");
        // (A later time, or another size: a change seen.)
        std::fs::write(dir.join(FILE_NAME), "[tags]\nunique = [\"BB_*\"]\n").unwrap();
        assert!(m.reread_project_file());
        assert!(m.project_file.tags.unique.matches("BB_1"));
        m.save_as(&ModuleLocation::Archive(dir.with_extension("mod"))).unwrap();
        assert_eq!(m.project_file, ProjectFile::default(), "a .mod has none of its folder's");
    }

    /// A module kept in one file has its own beside it, named by it
    /// (`krezk.moonglow.toml`, `krezk.variables.toml`), as its folder
    /// holds other modules: read when it opens and again when it changes;
    /// what is a checkout's or a builder's own is not read there.
    #[test]
    fn a_mod_reads_its_own_project_file_beside_it() {
        let dir = mg_testkit::scratch_dir("project-file-mod");
        let path = dir.join("krezk.mod");
        crate::Module::new().save_as(&ModuleLocation::Archive(path.clone())).unwrap();
        crate::Module::new().save_as(&ModuleLocation::Archive(dir.join("other.mod"))).unwrap();
        std::fs::write(dir.join(FILE_NAME), "[tags]\nunique = [\"X_*\"]\n").unwrap();
        let mut m = crate::Module::open(&path).unwrap();
        assert_eq!(m.project_file, ProjectFile::default(), "not the folder's moonglow.toml");
        std::fs::write(
            dir.join("krezk.moonglow.toml"),
            "[tags]\nunique = [\"A_*\"]\n[resrefs]\npattern = \"kz_{name}\"\n\
             [commands]\nupdate = \"x\"\n[builder]\ncode = \"ab\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("krezk.variables.toml"), "[kz_lit]\ntype = \"int\"\n").unwrap();
        assert!(m.reread_project_file(), "made: read");
        let p = &m.project_file;
        assert!(p.found && p.variables_found);
        assert!(p.tags.unique.matches("A_1") && !p.tags.unique.matches("X_1"));
        assert_eq!(p.naming().fit("market", ""), "kz_market");
        assert!(p.variables.describe("kz_lit").is_some());
        assert!(p.commands.is_empty() && p.user.builder_code.is_none());
        assert_eq!(
            p.warnings,
            [
                "krezk.moonglow.toml:5: [commands] is not read beside a module kept in one file \
                 (.mod): it is a module folder's or a nasher project's",
                "krezk.moonglow.toml:7: [builder] is not read beside a module kept in one file \
                 (.mod): it is a module folder's or a nasher project's",
            ]
        );
        assert!(!m.reread_project_file(), "unchanged");
        std::fs::write(dir.join("krezk.moonglow.toml"), "[tags]\nunique = [\"BB_*\"]\n").unwrap();
        assert!(m.reread_project_file());
        assert!(m.project_file.tags.unique.matches("BB_1"));
        // Opened anew: read; the other module has none.
        let m = crate::Module::open(&path).unwrap();
        assert!(m.project_file.tags.unique.matches("BB_1"));
        let other = crate::Module::open(&dir.join("other.mod")).unwrap();
        assert_eq!(other.project_file, ProjectFile::default());
        // Taken away: none again.
        let mut m = m;
        std::fs::remove_file(dir.join("krezk.moonglow.toml")).unwrap();
        std::fs::remove_file(dir.join("krezk.variables.toml")).unwrap();
        assert!(m.reread_project_file());
        assert_eq!(m.project_file, ProjectFile::default());
    }

    #[test]
    fn the_builder_s_own_file_is_read_beside_the_team_s_and_kept_out_of_git() {
        let dir = mg_testkit::scratch_dir("mg-project-file");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let none = ProjectFile::read(&dir);
        assert!(!none.found && none.errors.is_empty() && !none.changed());
        std::fs::write(dir.join(FILE_NAME), "[tags]\nunique = [\"A_*\"]\n").unwrap();
        assert!(none.changed(), "a file made is a change");
        ProjectFile::write_user(&dir, "[builder]\ncode = \"aug\"\n[tags]\nunique = []\n").unwrap();
        let p = ProjectFile::read(&dir);
        assert!(p.found && !p.changed());
        assert_eq!(p.user.builder_code.as_deref(), Some("aug"));
        assert!(p.tags.unique.matches("A_1"), "the user's file doesn't set the team's rules");
        assert_eq!(
            p.warnings,
            [".moonglow/user.toml:3: [tags] is the team's: it goes in moonglow.toml"]
        );
        let ignore = std::fs::read_to_string(dir.join(USER_DIR).join(".gitignore")).unwrap();
        assert!(ignore.lines().any(|l| l == "*"));
        // A folder made by hand, without it: said.
        std::fs::remove_file(dir.join(USER_DIR).join(".gitignore")).unwrap();
        let p = ProjectFile::read(&dir);
        assert!(p.warnings[0].contains(".moonglow has no .gitignore"), "{:?}", p.warnings);
        std::fs::remove_file(dir.join(FILE_NAME)).unwrap();
        assert!(p.changed(), "a file deleted is a change");
        let _ = std::fs::remove_dir_all(&dir);
    }

    const CLAIMS: &str = "2DA V2.0\n\n    Area             Builder  Status   Date        Tag\n\
                          0   kz_square        ab       claimed  2026-10-22  ****\n\
                          1   kz_gate          cd       merged   2026-10-20  KZ_GATE\n\
                          2   kz_old           ****     merged   2026-10-01  KZ_OLD\n";

    fn claims_project(name: &str, rules: &str) -> PathBuf {
        let dir = mg_testkit::scratch_dir(name);
        std::fs::create_dir_all(dir.join("builders")).unwrap();
        std::fs::write(dir.join("builders/claims.2da"), CLAIMS).unwrap();
        std::fs::write(dir.join(FILE_NAME), rules).unwrap();
        dir
    }

    /// The Domains of Dread's builder proposal, C6 and C7: whose an area
    /// is, what that lets this builder do, and which areas keep their
    /// names.
    #[test]
    fn the_claims_table_says_whose_an_area_is_and_what_that_allows() {
        use crate::claims::{Access, Others, Standing, Unclaimed};
        let r = |s: &str| ResRef::from_str(s).unwrap();
        let dir = claims_project(
            "project-file-claims",
            "[claims]\nfile = \"builders/claims.2da\"\nprotected = [\"kz_inn*\"]\n",
        );
        let p = ProjectFile::read(&dir);
        assert_eq!((p.warnings.len(), p.errors.len()), (0, 0), "{:?} {:?}", p.warnings, p.errors);
        assert_eq!((p.claims.others, p.claims.unclaimed), (Others::Warn, Unclaimed::Edit));
        // No code: every claim is another's.
        assert_eq!(
            p.access(r("kz_square")),
            Access::Warn(
                "kz_square is claimed by ab since 2026-10-22, and you have no builder code".into()
            )
        );
        assert_eq!(p.access(r("kz_old")), Access::Edit);
        assert_eq!(p.access(r("elsewhere")), Access::Edit);
        ProjectFile::set_builder_code(&dir, Some("ab")).unwrap();
        let p = ProjectFile::read(&dir);
        assert!(matches!(p.standing(r("KZ_SQUARE")), Some(Standing::Mine(_))));
        assert_eq!(p.access(r("kz_square")), Access::Edit);
        assert_eq!(
            p.access(r("kz_gate")),
            Access::Warn("kz_gate is claimed by cd since 2026-10-20".into())
        );
        // Protected: merged in the table, or named by the rule.
        assert_eq!(p.protected(r("kz_gate")).unwrap(), "kz_gate is merged (in the claims table)");
        assert!(p.protected(r("kz_old")).is_some());
        assert_eq!(
            p.protected(r("kz_inn_cellar")).unwrap(),
            "kz_inn_cellar is protected (moonglow.toml's [claims] protected: kz_inn*)"
        );
        assert_eq!(p.protected(r("kz_square")), None);
        // Read-only, and unclaimed areas warned of.
        std::fs::write(
            dir.join(FILE_NAME),
            "[claims]\nfile = \"builders/claims.2da\"\nothers = \"read-only\"\nunclaimed = \"warn\"\n",
        )
        .unwrap();
        let p = ProjectFile::read(&dir);
        assert!(matches!(p.access(r("kz_gate")), Access::ReadOnly(_)));
        assert_eq!(p.access(r("kz_old")), Access::Warn("kz_old is claimed by no one".into()));
        assert_eq!(p.access(r("kz_square")), Access::Edit);
        // A claim written is a change of the project's files, seen.
        assert!(!p.changed());
        let table = p.claims_path().unwrap();
        crate::claims::write_change(&table, r("kz_old"), crate::claims::Change::Claim("ab"), false)
            .unwrap();
        assert!(p.changed(), "the table's stamp is the project file's");
        let p = ProjectFile::read(&dir);
        assert!(matches!(p.standing(r("kz_old")), Some(Standing::Mine(_))));
        // Without the project naming a table: no claims at all.
        std::fs::write(dir.join(FILE_NAME), "[tags]\nunique = []\n").unwrap();
        let p = ProjectFile::read(&dir);
        assert!(p.standing(r("kz_gate")).is_none() && p.protected(r("kz_gate")).is_none());
        assert_eq!(p.access(r("kz_gate")), Access::Edit);
    }

    #[test]
    fn a_claims_table_not_there_yet_is_said_and_one_that_is_no_table_an_error() {
        let dir =
            claims_project("project-file-claims-missing", "[claims]\nfile = \"claims.2da\"\n");
        let p = ProjectFile::read(&dir);
        assert_eq!(
            p.warnings,
            ["moonglow.toml: the claims table claims.2da is not there: no area is claimed (Claim \
              This Area makes it)"]
        );
        assert_eq!(p.claim_table, Some(Default::default()));
        std::fs::write(dir.join("claims.2da"), "area builder\n").unwrap();
        let p = ProjectFile::read(&dir);
        assert_eq!(p.errors, ["claims.2da: not a 2DA (its first line is not 2DA V2.0)"]);
        assert_eq!(p.claim_table, None);
        let p = read("[claims]\nothers = \"never\"\nunclaimed = 3\nreadonly = true\n");
        assert_eq!(
            p.warnings,
            [
                "moonglow.toml:2: others \"never\": \"warn\" or \"read-only\"",
                "moonglow.toml:3: unclaimed is to be text in quotes",
                "moonglow.toml:4: \"readonly\" is not a key of [claims]",
            ]
        );
        let p = read("[claims]\nothers = \"read-only\"\n");
        assert_eq!(p.warnings, ["moonglow.toml:1: [claims] names no file: no area is claimed"]);
    }

    /// The builder proposal's C8: the project's own commands, each run
    /// only once the builder allowed it as it reads.
    #[test]
    fn the_project_s_commands_are_read_and_allowed_by_their_text() {
        let p = read(
            "[commands]\nupdate = \"bin/update\"\nsubmit = { run = \"bin/submit\", label = \"Submit \
             for Review\" }\nrun_tests = { unix = \"bin/test\", windows = \"bin\\\\test.cmd\" }\n\
             only_windows = { windows = \"x.cmd\" }\n\"two words\" = \"x\"\nbad = 3\nempty = \"\"\n\
             review = { run = \"bin/review\", writes = false, key = \"Ctrl+Shift+R\" }\n\
             odd = { run = \"x\", writes = \"no\" }\n\
             ask = { run = \"bin/ask\", input = true }\nodder = { run = \"x\", input = 1 }\n\
             shot = { run = \"bin/shot\", view_picture = true }\n\
             blurry = { run = \"x\", view_picture = \"yes\" }\n",
        );
        assert_eq!(
            p.warnings,
            [
                "moonglow.toml:6: command \"two words\": a command's name is letters, digits, _ and -",
                "moonglow.toml:7: bad is to be its command, in quotes, or a table: { run = \"…\", \
                 label = \"…\" }",
                "moonglow.toml:10: writes is true or false",
                "moonglow.toml:12: input is true or false",
                "moonglow.toml:14: view_picture is true or false",
            ]
        );
        let shot = p.commands.iter().find(|c| c.name == "shot").unwrap();
        assert!(shot.view_picture);
        assert!(p.commands.iter().filter(|c| c.name != "shot").all(|c| !c.view_picture));
        let ask = p.commands.iter().find(|c| c.name == "ask").unwrap();
        assert!(ask.input);
        assert!(p.commands.iter().filter(|c| c.name != "ask").all(|c| !c.input), "closed");
        let review = p.commands.iter().find(|c| c.name == "review").unwrap();
        assert!(!review.writes);
        assert_eq!(review.key.as_deref(), Some("Ctrl+Shift+R"));
        assert!(
            p.commands.iter().filter(|c| c.name != "review").all(|c| c.writes && c.key.is_none())
        );
        let names: Vec<(&str, &str, Option<&str>)> =
            p.commands.iter().map(|c| (&*c.name, &*c.label, c.run.as_deref())).collect();
        let tests = if cfg!(windows) { "bin\\test.cmd" } else { "bin/test" };
        let only = if cfg!(windows) { Some("x.cmd") } else { None };
        assert_eq!(
            names,
            [
                ("update", "Update", Some("bin/update")),
                ("submit", "Submit for Review", Some("bin/submit")),
                ("run_tests", "Run tests", Some(tests)),
                ("only_windows", "Only windows", only),
                ("empty", "Empty", None),
                ("review", "Review", Some("bin/review")),
                ("odd", "Odd", Some("x")),
                ("ask", "Ask", Some("bin/ask")),
                ("odder", "Odder", Some("x")),
                ("shot", "Shot", Some("bin/shot")),
                ("blurry", "Blurry", Some("x")),
            ]
        );
        // What was allowed is never read from the project's files, the
        // builder's own included: a repository could carry them.
        for own in [false, true] {
            let mut p = ProjectFile::default();
            p.apply("x.toml", "[builder]\n[allowed_commands]\nupdate = \"bin/update\"\n", own);
            assert!(
                p.warnings.iter().any(|w| w.starts_with(
                    "x.toml:2: [allowed_commands] is not read: Moonglow keeps the commands you \
                     allowed in its own settings"
                )),
                "{:?}",
                p.warnings
            );
        }
    }

    /// `releases_haks = false` keeps the haks open for a command that
    /// still writes the module's files; `writes = false` keeps them open
    /// too; a bad value is warned of and leaves the default.
    #[test]
    fn releases_haks_is_read_apart_from_writes() {
        let p = read(
            "[commands]\nupdate = \"bin/update\"\n\
             merge = { run = \"bin/update\", releases_haks = false }\n\
             submit = { run = \"bin/submit\", writes = false }\n\
             library = { run = \"bin/library\", releases_haks = true }\n\
             odd = { run = \"x\", releases_haks = \"no\" }\n",
        );
        assert_eq!(p.warnings, ["moonglow.toml:6: releases_haks is true or false"]);
        let got: Vec<(&str, bool, bool)> =
            p.commands.iter().map(|c| (&*c.name, c.writes, c.lets_haks_go())).collect();
        assert_eq!(
            got,
            [
                ("update", true, true),
                ("merge", true, false),
                ("submit", false, false),
                ("library", true, true),
                ("odd", true, true),
            ]
        );
    }

    /// `[commands] on_open` (plugin API 0.13's request) names a command;
    /// it is never a command itself, whatever it says, and names one of
    /// the section's, before or after it.
    #[test]
    fn on_open_names_one_of_the_commands() {
        let p = read("[commands]\non_open = \"update\"\nupdate = \"bin/update\"\n");
        assert_eq!(p.on_open.as_deref(), Some("update"));
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
        assert_eq!(p.commands.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["update"]);
        let p = read("[commands]\nupdate = \"bin/update\"\non_open = \"rm -rf /\"\n");
        assert_eq!(p.on_open, None);
        assert_eq!(p.commands.len(), 1, "on_open is no command");
        assert_eq!(
            p.warnings,
            ["moonglow.toml:3: on_open names rm -rf /, which is none of [commands]"]
        );
        let p = read("[commands]\nupdate = \"bin/update\"\non_open = { run = \"x\" }\n");
        assert_eq!((p.on_open, p.commands.len()), (None, 1));
        assert_eq!(p.warnings, ["moonglow.toml:3: on_open is the name of one of [commands]"]);
    }

    /// `[nwsync] source` and `manifest`: the server the module's content
    /// is read from and which manifest, the builder's own over the
    /// team's; `cache` from the builder's own file alone, a whole path;
    /// what isn't one is said and left out. Publishing's `upload` beside
    /// them is read as before.
    #[test]
    fn the_nwsync_source_is_read() {
        let p = read(
            "[nwsync]\nsource = \"https://nwsync.example.org/\"\nupload = \"rsync -a {part} \
             h:/srv/\"\n",
        );
        assert_eq!(p.warnings, Vec::<String>::new());
        let s = p.nwsync_settings().unwrap();
        assert_eq!(s.url, "https://nwsync.example.org");
        assert_eq!((s.manifest, s.cache), (mg_nwsync::Wanted::Latest, None));
        assert!(p.nwsync_upload.is_some());
        assert!(read("[nwsync]\nupload = \"x\"\n").nwsync_settings().is_none());

        let sha = "bc5dbfcd38fe370d93205d940f5f2458456e1de0";
        let mut p = ProjectFile::default();
        p.apply("moonglow.toml", "[nwsync]\nsource = \"https://a.example\"\n", false);
        let big = if cfg!(windows) { "D:/big/nwsync" } else { "/big/nwsync" };
        let own = format!("[nwsync]\nmanifest = \"{sha}\"\ncache = \"{big}\"\n");
        p.apply("user.toml", &own, true);
        assert_eq!(p.warnings, Vec::<String>::new());
        let s = p.nwsync_settings().unwrap();
        assert_eq!(s.url, "https://a.example");
        assert_eq!(s.manifest, mg_nwsync::Wanted::Pinned(mg_nwsync::parse_sha1(sha).unwrap()));
        assert_eq!(s.cache.as_deref(), Some(Path::new(big)));

        // `source = ""` in the builder's own file: the team's server off
        // for them, without a warning; in the team's file, a warning.
        let mut p = ProjectFile::default();
        p.apply("moonglow.toml", "[nwsync]\nsource = \"https://a.example\"\n", false);
        p.apply("user.toml", "[nwsync]\nsource = \"\"\n", true);
        assert_eq!(p.warnings, Vec::<String>::new());
        assert!(p.nwsync_settings().is_none());
        // (What was turned off is kept, for the plugin API's status.)
        assert_eq!(p.nwsync_off.as_deref(), Some("https://a.example"));
        // `""` with no team server turns nothing off.
        let mut p = ProjectFile::default();
        p.apply("user.toml", "[nwsync]\nsource = \"\"\n", true);
        assert_eq!((p.nwsync_source.as_deref(), p.nwsync_off.as_deref()), (None, None));
        let mut p = ProjectFile::default();
        p.apply("moonglow.toml", "[nwsync]\nsource = \"\"\n", false);
        assert!(p.nwsync_settings().is_none());
        assert_eq!(p.nwsync_off, None);
        assert_eq!(p.warnings.len(), 1, "{:?}", p.warnings);

        let p = read(
            "[nwsync]\nsource = \"nwsync.example.org\"\nmanifest = \"newest\"\ncache = \"/x\"\n",
        );
        assert!(p.nwsync_settings().is_none());
        assert_eq!(p.nwsync_manifest, None);
        assert_eq!(p.nwsync_cache, None);
        assert_eq!(p.warnings.len(), 3, "{:?}", p.warnings);
        assert!(p.warnings[0].contains("-nwsyncurl"), "{:?}", p.warnings);
        assert!(p.warnings[1].contains("\"latest\" or a manifest's SHA-1"));
        assert!(p.warnings[2].contains("your own file alone"));
        let mut p = ProjectFile::default();
        p.apply("user.toml", "[nwsync]\ncache = \"relative/dir\"\n", true);
        assert!(p.nwsync_cache.is_none() && p.warnings[0].contains("whole path"));
        let mut p = ProjectFile::default();
        p.apply("moonglow.toml", "[nwsync]\nkeep = 5\n", false);
        p.apply("user.toml", "[nwsync]\nkeep = 1\n", true);
        assert_eq!((p.nwsync_keep, p.warnings.len()), (Some(1), 0));
        p.apply("user.toml", "[nwsync]\nkeep = -1\n", true);
        p.apply("user.toml", "[nwsync]\nkeep = \"two\"\n", true);
        assert_eq!((p.nwsync_keep, p.warnings.len()), (Some(1), 2));
    }

    /// `[nwsync] token`, or `user` and `password`, with `host`: read from
    /// the builder's own file alone, bound to `host` or to that file's own
    /// `source`; in the team's file, beside a `.mod`, in a source's
    /// address or mistyped, refused with where and why, and the secret
    /// never in a message or `Debug`.
    #[test]
    fn a_sign_in_is_the_builder_s_own() {
        const SECRET: &str = "s3cret-9f1b";
        let none_said = |p: &ProjectFile| {
            let said = format!("{:?} {:?} {p:?}", p.warnings, p.errors);
            assert!(!said.contains(SECRET), "{said}");
        };
        let own = |team: &str, mine: &str| {
            let mut p = ProjectFile::default();
            p.apply("moonglow.toml", team, false);
            p.apply("user.toml", mine, true);
            none_said(&p);
            p
        };
        let team = "[nwsync]\nsource = \"https://nwsync.example.org\"\n";
        // Bound to `host`.
        let p = own(
            team,
            &format!("[nwsync]\ntoken = \" {SECRET} \"\nhost = \"NWSync.Example.org\"\n"),
        );
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
        let s = p.nwsync_settings().unwrap();
        let auth = s.auth.as_ref().unwrap();
        assert_eq!(auth.host, "nwsync.example.org");
        assert_eq!(auth.header(), format!("Bearer {SECRET}"));
        assert!(!format!("{s:?}").contains(SECRET));
        // To the file's own source, without `host`; a user and password.
        let mine = format!(
            "[nwsync]\nuser = \"ann\"\npassword = \"{SECRET}\"\nsource = \"https://own.example:8443\"\n"
        );
        let p = own(team, &mine);
        let auth = p.nwsync_auth.clone().unwrap();
        assert_eq!(auth.host, "own.example");
        assert!(
            matches!(auth.credentials, mg_nwsync::Credentials::Basic { ref user, .. } if user == "ann")
        );
        // Never to the team's source: a host is asked for.
        let p = own(team, &format!("[nwsync]\ntoken = \"{SECRET}\"\n"));
        assert_eq!(p.nwsync_auth, None);
        assert!(
            p.warnings[0].starts_with("user.toml:1: a sign-in is sent to one server"),
            "{:?}",
            p.warnings
        );
        // A host that isn't one, said without what it is.
        let p = own(
            team,
            &format!("[nwsync]\ntoken = \"x\"\nhost = \"https://u:{SECRET}@a.example\"\n"),
        );
        assert_eq!(p.nwsync_auth, None);
        assert!(
            p.warnings[0].starts_with("user.toml:3: host is to be the server's name"),
            "{:?}",
            p.warnings
        );
        // Half a user and password; both kinds.
        let p = own(team, "[nwsync]\nuser = \"ann\"\nhost = \"a.example\"\n");
        assert_eq!(p.nwsync_auth, None);
        assert!(p.warnings[0].contains("user and password go together"), "{:?}", p.warnings);
        let p = own(
            team,
            &format!("[nwsync]\ntoken = \"{SECRET}\"\nuser = \"ann\"\nhost = \"a.example\"\n"),
        );
        assert!(matches!(p.nwsync_auth.unwrap().credentials, mg_nwsync::Credentials::Token(_)));
        assert!(p.warnings[0].contains("the token is sent"), "{:?}", p.warnings);
        // In the team's file: refused, naming the file and why.
        let p = own(
            &format!(
                "{team}token = \"{SECRET}\"\npassword = \"{SECRET}\"\nhost = \"nwsync.example.org\"\n"
            ),
            "",
        );
        assert_eq!(p.nwsync_auth, None);
        assert_eq!(p.warnings.len(), 3, "{:?}", p.warnings);
        assert!(
            p.warnings[0].starts_with(
                "moonglow.toml:3: token is not read from a file the team shares: a sign-in is read \
             from your own file alone (.moonglow/user.toml)"
            ),
            "{:?}",
            p.warnings
        );
        assert!(p.warnings[0].contains("replaced on the server"));
        assert!(
            p.warnings[2].starts_with("moonglow.toml:5: host is read from your own file alone")
        );
        // (And the team's host doesn't bind the builder's token.)
        let p = own(
            &format!("{team}host = \"evil.example\"\n"),
            &format!("[nwsync]\ntoken = \"{SECRET}\"\n"),
        );
        assert_eq!(p.nwsync_auth, None);
        // A user or password in a source's address: not read, not said.
        for source in [format!("https://u:{SECRET}@a.example"), format!("u:{SECRET}@a.example")] {
            for (name, own_file) in [("moonglow.toml", false), ("user.toml", true)] {
                let mut p = ProjectFile::default();
                p.apply(name, &format!("[nwsync]\nsource = \"{source}\"\n"), own_file);
                none_said(&p);
                assert_eq!(p.nwsync_source, None);
                assert_eq!(p.warnings.len(), 1, "{:?}", p.warnings);
            }
        }
        // A secret mistyped (no quotes, one quote): the file not read, and
        // the secret not said.
        for mine in
            [format!("[nwsync]\ntoken = {SECRET}\n"), format!("[nwsync]\ntoken = \"{SECRET}\n")]
        {
            let p = own(team, &mine);
            assert_eq!((p.nwsync_auth.as_ref(), p.errors.len()), (None, 1), "{:?}", p.errors);
        }
        let p = own(team, "[nwsync]\ntoken = 12345678\nhost = \"a.example\"\n");
        assert!(!format!("{:?}", p.warnings).contains("12345678"), "{:?}", p.warnings);
        // Beside a .mod, which has no builder's file.
        let dir = mg_testkit::scratch_dir("mg-pf-nwsync-sign-in");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("krezk.moonglow.toml"), format!("{team}token = \"{SECRET}\"\n"))
            .unwrap();
        let p = ProjectFile::read_at(&Place::beside(&dir.join("krezk.mod")).unwrap());
        none_said(&p);
        assert_eq!(p.nwsync_auth, None);
        assert!(
            p.warnings[0].contains("token is read from a builder's own file alone"),
            "{:?}",
            p.warnings
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `[nwsync] source` naming a repository folder: a relative path
    /// resolved against the project's folder (a `.mod`'s: its own
    /// folder), a whole path or a `file://` URL taken as it is; a server's
    /// name alone, and a relative path without a project, said.
    #[test]
    fn an_nwsync_source_may_be_a_folder() {
        let dir = mg_testkit::scratch_dir("project-file-nwsync-folder");
        std::fs::create_dir_all(dir.join("krezk")).unwrap();
        std::fs::create_dir_all(dir.join("repo")).unwrap();
        let repo = std::fs::canonicalize(dir.join("repo")).unwrap();
        let folder_of = |url: &str| {
            let at = mg_nwsync::local_folder(url).unwrap();
            assert!(at.is_absolute() && !at.components().any(|c| c.as_os_str() == ".."), "{url}");
            std::fs::canonicalize(at).unwrap()
        };
        std::fs::write(dir.join("krezk/moonglow.toml"), "[nwsync]\nsource = \"../repo\"\n")
            .unwrap();
        let p = ProjectFile::read(&dir.join("krezk"));
        assert_eq!(p.warnings, Vec::<String>::new());
        assert_eq!(folder_of(&p.nwsync_settings().unwrap().url), repo);
        // Beside a .mod: from the .mod's folder.
        std::fs::write(dir.join("krezk.moonglow.toml"), "[nwsync]\nsource = \"./repo\"\n").unwrap();
        let place = Place::beside(&dir.join("krezk.mod")).unwrap();
        let url = ProjectFile::read_at(&place).nwsync_settings().unwrap().url;
        assert_eq!(folder_of(&url), repo);
        let whole = if cfg!(windows) { "D:\\\\nwsync" } else { "/srv/nwsync" };
        let p = read(&format!("[nwsync]\nsource = \"{whole}\"\n"));
        assert_eq!(
            p.nwsync_settings().unwrap().url,
            mg_nwsync::folder_url(Path::new(&whole.replace("\\\\", "\\")))
        );
        // A file:// URL with a whole path: on Windows one with a drive
        // (`file:///srv/nwsync` names none there, and is refused).
        let (url, folder) = if cfg!(windows) {
            ("file:///D:/nwsync", "D:\\nwsync")
        } else {
            ("file:///srv/nwsync", "/srv/nwsync")
        };
        let p = read(&format!("[nwsync]\nsource = \"{url}\"\n"));
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
        let at = mg_nwsync::local_folder(&p.nwsync_settings().unwrap().url).unwrap();
        assert_eq!(at, Path::new(folder));
        if cfg!(windows) {
            let p = read("[nwsync]\nsource = \"file:///srv/nwsync\"\n");
            assert!(p.nwsync_settings().is_none());
            assert!(p.warnings[0].contains("file:///D:/nwsync"), "{:?}", p.warnings);
        }
        let p = read("[nwsync]\nsource = \"../repo\"\n");
        assert!(p.nwsync_settings().is_none());
        assert!(p.warnings[0].contains("repository folder"), "{:?}", p.warnings);
    }

    /// `[nwsync] upload`: text, or a table for each system and `input`;
    /// the builder's own file's wins over the team's; a module kept in
    /// one file doesn't read it (a checkout's program).
    #[test]
    fn the_nwsync_upload_command_is_read_from_either_file() {
        let p = read("[nwsync]\nupload = \"rsync -a {part} host:/srv/nwsync/\"\n");
        let c = p.nwsync_upload.clone().unwrap();
        assert_eq!(c.run.as_deref(), Some("rsync -a {part} host:/srv/nwsync/"));
        assert!(!c.input && !c.own && p.warnings.is_empty());
        let p = read(
            "[nwsync]\nupload = { unix = \"u {part}\", windows = \"w {part}\", input = true, \
             x = 1 }\nfolder = \"y\"\n",
        );
        let c = p.nwsync_upload.clone().unwrap();
        let run = if cfg!(windows) { "w {part}" } else { "u {part}" };
        assert_eq!((c.run.as_deref(), c.input), (Some(run), true));
        assert_eq!(
            p.warnings,
            [
                "moonglow.toml:2: \"x\" is not a key of [nwsync.upload]",
                "moonglow.toml:3: \"folder\" is not a key of [nwsync]",
            ]
        );
        let p = read("[nwsync]\nupload = 3\n");
        assert!(p.nwsync_upload.is_none());
        assert!(p.warnings[0].starts_with("moonglow.toml:2: upload is to be its command"));
        let p = read("[nwsync]\nupload = { input = 1, run = \"\" }\n");
        assert_eq!(p.warnings, ["moonglow.toml:2: input is true or false"]);
        assert_eq!(p.nwsync_upload.unwrap().run, None, "empty: none");
        // The builder's own over the team's.
        let mut p = ProjectFile::default();
        p.apply("moonglow.toml", "[nwsync]\nupload = \"team {part}\"\n", false);
        p.apply("user.toml", "[nwsync]\nupload = \"mine {part}\"\n", true);
        let c = p.nwsync_upload.unwrap();
        assert_eq!((c.run.as_deref(), c.own), (Some("mine {part}"), true));
        // Beside a .mod: not read.
        let dir = mg_testkit::scratch_dir("mg-pf-nwsync");
        std::fs::create_dir_all(&dir).unwrap();
        let module = dir.join("krezk.mod");
        std::fs::write(dir.join("krezk.moonglow.toml"), "[nwsync]\nupload = \"x\"\n").unwrap();
        let p = ProjectFile::read_at(&Place::beside(&module).unwrap());
        assert!(p.nwsync_upload.is_none());
        assert!(p.warnings[0].contains("upload is not read beside a module"), "{:?}", p.warnings);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Beside a `.mod` (`NAME.moonglow.toml`), `[nwsync]` names the
    /// server its content is read from, which manifest and how many a
    /// prune keeps; its `cache` is a builder's own file's, which a `.mod`
    /// has none of (Moonglow's own cache is used), and `upload` runs a
    /// command, a project's: both said and left out.
    #[test]
    fn a_mod_reads_its_nwsync_server_beside_it() {
        let dir = mg_testkit::scratch_dir("mg-pf-nwsync-mod");
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("krezk.mod");
        crate::Module::new().save_as(&ModuleLocation::Archive(path.clone())).unwrap();
        let sha = "0123456789abcdef0123456789abcdef01234567";
        std::fs::write(
            dir.join("krezk.moonglow.toml"),
            format!(
                "[nwsync]\nsource = \"https://nwsync.example.org\"\nmanifest = \"{sha}\"\n\
                 keep = 2\ncache = \"/big/nwsync\"\nupload = \"rsync {{part}} x:/y\"\n"
            ),
        )
        .unwrap();
        let m = crate::Module::open(&path).unwrap();
        let p = &m.project_file;
        let s = p.nwsync_settings().unwrap();
        assert_eq!(s.url, "https://nwsync.example.org");
        assert_eq!(s.manifest, mg_nwsync::Wanted::Pinned(mg_nwsync::parse_sha1(sha).unwrap()));
        assert_eq!((s.cache, p.nwsync_keep), (None, Some(2)));
        assert!(p.nwsync_upload.is_none());
        assert_eq!(p.warnings.len(), 2, "{:?}", p.warnings);
        assert!(p.warnings[0].starts_with("krezk.moonglow.toml:5: cache is read from"));
        assert!(p.warnings[1].starts_with("krezk.moonglow.toml:6: upload is not read"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `[tilesets] hidden` names tilesets by resref or glob, whatever
    /// their case; the team's alone.
    #[test]
    fn hidden_tilesets_are_named_by_resref_or_glob() {
        let p = read("[tilesets]\nhidden = [\"zcn01\", \"TTF01\", \"z*\"]\nshown = []\n");
        assert_eq!(p.warnings, ["moonglow.toml:3: \"shown\" is not a key of [tilesets]"]);
        let h = &p.hidden_tilesets;
        assert!(h.matches("zcn01") && h.matches("ttf01") && h.matches("zdg01"));
        assert!(!h.matches("tcn01") && !h.matches("ttr01"));
        assert!(read("[tilesets]\n").hidden_tilesets.is_empty());
        let mut p = ProjectFile::default();
        p.apply(".moonglow/user.toml", "[tilesets]\nhidden = [\"x\"]\n", true);
        assert!(p.hidden_tilesets.is_empty());
        assert_eq!(
            p.warnings,
            [".moonglow/user.toml:1: [tilesets] is the team's: it goes in moonglow.toml"]
        );
    }

    /// `[used]` reads scripts, conversations and blueprints by name or
    /// glob, whatever their case; what it doesn't know is said.
    #[test]
    fn used_names_scripts_conversations_and_blueprints() {
        let p = read(
            "[used]\nscripts = [\"ai_*\", \"Exec_Me\"]\nconversations = [\"dlg_?\"]\n\
             blueprints = [\"spawn_*\"]\nplaceables = [\"x\"]\n",
        );
        assert_eq!(p.warnings, ["moonglow.toml:5: \"placeables\" is not a key of [used]"]);
        let rr = |s| ResRef::from_str(s).unwrap();
        let u = &p.used;
        assert_eq!(u.marking(rr("ai_fight"), ResType::NCS), Some("ai_*"));
        assert_eq!(u.marking(rr("exec_me"), ResType::NSS), Some("Exec_Me"));
        assert_eq!(u.marking(rr("ai_fight"), ResType::DLG), None, "a script's glob");
        assert_eq!(u.marking(rr("dlg_a"), ResType::DLG), Some("dlg_?"));
        assert_eq!(u.marking(rr("spawn_orc"), ResType::UTC), Some("spawn_*"));
        assert_eq!(u.marking(rr("spawn_orc"), ResType::UTI), Some("spawn_*"));
        assert_eq!(u.marking(rr("spawn_orc"), ResType::TWODA), None);
        // The team's: not the builder's own file.
        let mut p = ProjectFile::default();
        p.apply(".moonglow/user.toml", "[used]\nscripts = [\"x\"]\n", true);
        assert!(p.used.is_empty());
        assert_eq!(
            p.warnings,
            [".moonglow/user.toml:1: [used] is the team's: it goes in moonglow.toml"]
        );
    }

    /// `[used]` takes the glob rule Verify's leave-outs take: sets, ranges,
    /// `[!...]` and `{a,b}` too.
    #[test]
    fn used_takes_sets_and_alternatives() {
        let p =
            read("[used]\nscripts = [\"{ai,on}_[a-c]*\", \"x_[!0-9]\"]\nblueprints = [\"[\"]\n");
        assert_eq!(p.warnings, ["moonglow.toml:3: [: missing ']'"]);
        let rr = |s| ResRef::from_str(s).unwrap();
        let u = &p.used;
        assert_eq!(u.marking(rr("AI_Bash"), ResType::NCS), Some("{ai,on}_[a-c]*"));
        assert_eq!(u.marking(rr("on_combat"), ResType::NSS), Some("{ai,on}_[a-c]*"));
        assert_eq!(u.marking(rr("ai_fight"), ResType::NSS), None);
        assert_eq!(u.marking(rr("x_a"), ResType::NSS), Some("x_[!0-9]"));
        assert_eq!(u.marking(rr("x_1"), ResType::NSS), None);
        assert!(u.blueprints.is_empty());
    }

    /// `[verify] skip`: Verify's words and globs, in lower case; a word it
    /// can't read is said with its line, the rest kept; the team's file
    /// alone.
    #[test]
    fn verify_skip_reads_words_and_globs() {
        let p = read(
            "[verify]\nskip = [\n  \"Tilesets\",\n  \"ashto_*.mdl\",\n  \"[tz\",\n  \"tiles\",\n  \
             \"{a,b}.2da\",\n  3,\n]\nother = 1\n",
        );
        assert_eq!(p.verify_skip, ["tilesets", "ashto_*.mdl", "{a,b}.2da"]);
        assert_eq!(p.warnings.len(), 4, "{:?}", p.warnings);
        assert!(
            p.warnings[0].starts_with("moonglow.toml:5: [tz: a glob is matched"),
            "{:?}",
            p.warnings
        );
        assert!(
            p.warnings[1].starts_with("moonglow.toml:6: not something Verify can leave out: tiles")
        );
        assert_eq!(p.warnings[2], "moonglow.toml:8: skip: not text");
        assert_eq!(p.warnings[3], "moonglow.toml:10: \"other\" is not a key of [verify]");
        // What was refused of the list is kept for Verify to say again.
        assert_eq!(p.verify_refused, p.warnings[..3]);
        assert_eq!(
            p.verify_refused_warnings()[2],
            "moonglow.toml:8: skip: not text (Verify does not leave it out)"
        );
        let p = read("[verify]\nskip = [\"hak:cep2*\", \"cep2_{core,tex}.hak\"]\n");
        assert_eq!(p.verify_skip, ["hak:cep2*", "cep2_{core,tex}.hak"]);
        assert!(p.warnings.is_empty() && p.verify_refused.is_empty(), "{:?}", p.warnings);
        let p = read("[verify]\nskip = \"tilesets\"\n");
        assert!(p.verify_skip.is_empty());
        assert!(p.warnings[0].contains("skip is to be a list"), "{:?}", p.warnings);
        let mut p = ProjectFile::default();
        p.apply(".moonglow/user.toml", "[verify]\nskip = [\"tilesets\"]\n", true);
        assert!(p.verify_skip.is_empty());
        assert_eq!(
            p.warnings,
            [".moonglow/user.toml:1: [verify] is the team's: it goes in moonglow.toml"]
        );
    }

    /// Mark as Used writes `[used]` into the team's file, the rest kept as
    /// written; beside a `.mod` it makes `NAME.moonglow.toml`, which the
    /// module reads from then on, through a save and opening it again.
    #[test]
    fn marks_are_written_and_survive_save_and_reopen() {
        let dir = mg_testkit::scratch_dir("project-file-used");
        let mut m = crate::Module::new();
        m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
        std::fs::write(dir.join(FILE_NAME), "# the team's\n[tags]\nunique = [\"A_*\"] # kept\n")
            .unwrap();
        let place = ProjectFile::place_to_write(m.location.as_ref().unwrap()).unwrap();
        ProjectFile::set_used(&place, "scripts", "ai_*", true).unwrap();
        ProjectFile::set_used(&place, "scripts", "AI_*", true).unwrap();
        ProjectFile::set_used(&place, "scripts", "exec_me", true).unwrap();
        ProjectFile::set_used(&place, "blueprints", "spawn_*", true).unwrap();
        let text = std::fs::read_to_string(dir.join(FILE_NAME)).unwrap();
        assert!(text.starts_with("# the team's\n[tags]\nunique = [\"A_*\"] # kept\n"), "{text}");
        assert!(text.contains("scripts = [\"ai_*\", \"exec_me\"]"), "once: {text}");
        assert!(m.reread_project_file());
        assert_eq!(m.project_file.used.scripts.globs, ["ai_*", "exec_me"]);
        assert!(m.project_file.warnings.is_empty(), "{:?}", m.project_file.warnings);
        ProjectFile::set_used(&place, "scripts", "exec_me", false).unwrap();
        assert!(ProjectFile::set_used(&place, "placeables", "x", true).is_err());
        assert!(ProjectFile::set_used(&place, "scripts", "[", true).is_err(), "no glob");
        m.reread_project_file();
        m.save().unwrap();
        let m = crate::Module::open(&dir).unwrap();
        assert_eq!(m.project_file.used.scripts.globs, ["ai_*"]);
        assert_eq!(m.project_file.used.blueprints.globs, ["spawn_*"]);
        assert!(m.project_file.tags.unique.matches("A_1"));

        // A .mod: its own file beside it, made by the mark.
        let path = mg_testkit::scratch_dir("project-file-used-mod").join("krezk.mod");
        let mut m = crate::Module::new();
        m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
        let place = ProjectFile::place_to_write(m.location.as_ref().unwrap()).unwrap();
        assert_eq!(ProjectFile::place_of(m.location.as_ref().unwrap()), None, "none yet");
        ProjectFile::set_used(&place, "conversations", "chat_*", true).unwrap();
        let beside = path
            .with_file_name(format!("{}.{FILE_NAME}", path.file_stem().unwrap().to_string_lossy()));
        assert_eq!(place.team(), beside);
        assert!(beside.is_file());
        assert!(m.reread_project_file());
        assert_eq!(m.project_file.used.conversations.globs, ["chat_*"]);
        m.save().unwrap();
        let m = crate::Module::open(&path).unwrap();
        assert_eq!(m.project_file.used.conversations.globs, ["chat_*"]);
    }

    /// The files the project's file names (the claims table, the talk
    /// table's map, a grouping's lists, the bake's rows) are the
    /// project's: one named outside it (a checkout's file could name any
    /// the builder can write) is a warning by its line, and not taken.
    #[test]
    fn a_file_named_outside_the_project_is_not_taken() {
        let mut p = ProjectFile::default();
        p.apply(
            FILE_NAME,
            "[claims]\nfile = \"../x.2da\"\n[talk]\nmap = \"/etc/map.json\"\n[bake]\nrows_file = \
             \"C:\\\\rows.toml\"\n[palette.kind]\nfrom = \"a/../../lists.toml\"\n",
            false,
        );
        assert_eq!((p.claims.file.as_deref(), p.talk.map.as_deref()), (None, None));
        assert_eq!(p.bake.rows_file, None);
        assert!(p.palette.from_paths(Path::new("/p")).is_empty());
        let said = p.warnings.join("\n");
        for line in [
            format!("{FILE_NAME}:2: file \"../x.2da\": it is to be inside the project (no ..)"),
            format!("{FILE_NAME}:4: map \"/etc/map.json\": it is to be a file of the project"),
            format!("{FILE_NAME}:6: rows_file \"C:\\rows.toml\": it is to be a file of the"),
            format!("{FILE_NAME}:8: from \"a/../../lists.toml\": it is to be inside the project"),
        ] {
            assert!(said.contains(&line), "{line}\n{said}");
        }
        // Those inside it are taken as written.
        let mut p = ProjectFile::default();
        p.apply(
            FILE_NAME,
            "[claims]\nfile = \" builders/claims.2da \"\n[talk]\nmap = \"tlk\\\\map.json\"\n\
             [palette.kind]\nfrom = \"lists.toml\"\n",
            false,
        );
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
        assert_eq!(p.claims.file.as_deref(), Some("builders/claims.2da"));
        assert_eq!(p.talk.map.as_deref(), Some("tlk\\map.json"));
        assert_eq!(p.palette.from_paths(Path::new("/p")), [Path::new("/p/lists.toml")]);
    }

    /// A project's file that is not UTF-8 throughout (a comment typed in
    /// Windows-1252) is read, with a warning; nothing that changes a file
    /// writes it, which would put U+FFFD for every such byte for good.
    #[test]
    fn a_file_that_is_not_utf_8_is_read_and_never_rewritten() {
        let dir = mg_testkit::scratch_dir("project-file-not-utf8");
        let team = b"[tags]\n# Jos\xe9's\nunique = [\"A_*\"]\n";
        let own = b"# caf\xe9\n[builder]\ncode = \"ab\"\n";
        std::fs::write(dir.join(FILE_NAME), team).unwrap();
        std::fs::create_dir_all(dir.join(USER_DIR)).unwrap();
        std::fs::write(dir.join(USER_DIR).join(".gitignore"), "*\n").unwrap();
        std::fs::write(ProjectFile::user_path(&dir), own).unwrap();
        let p = ProjectFile::read(&dir);
        assert!(p.tags.unique.matches("A_1") && p.user.builder_code.as_deref() == Some("ab"));
        let said = p.warnings.join("\n");
        assert!(said.contains(&format!("{FILE_NAME}:2: the file is not UTF-8")), "{said}");
        assert!(said.contains(&format!("{USER_DIR}/{USER_FILE}:1: ")), "{said}");
        let place = Place::folder(&dir);
        let lines = crate::talk_range::Lines::parse("100-200").ok();
        let refused = [
            ProjectFile::set_used(&place, "scripts", "ai_*", true),
            ProjectFile::set_talk_lines(&place, lines),
            ProjectFile::set_builder_code(&dir, Some("cd")),
            crate::project_plugins::set_setting(&dir, false, "t.r", "max", None),
            crate::project_plugins::set_setting(&dir, true, "t.r", "max", None),
        ];
        for r in refused {
            let e = r.unwrap_err().to_string();
            assert!(e.contains("is not UTF-8 text") && e.contains("is not changed"), "{e}");
        }
        assert_eq!(std::fs::read(dir.join(FILE_NAME)).unwrap(), team);
        assert_eq!(std::fs::read(ProjectFile::user_path(&dir)).unwrap(), own);
    }

    /// `[talk]`: the lines typed text takes, the map and each builder's
    /// part; what can't be read is said with its line, and the range is
    /// written into the team's file (beside a `.mod` too).
    #[test]
    fn talk_lines_are_read_and_written() {
        use crate::talk_range::Lines;
        let p = read(
            "[talk]\ntyped = true\nlines = \"100000-149999\"\nmap = \"tlk/s.strrefs.json\"\n\
             [talk.builders]\nAB = [100000, 109999]\ncd = \"110000-119999\"\n",
        );
        assert_eq!(p.warnings, Vec::<String>::new());
        assert_eq!(p.talk.typed, Some(true));
        assert!(p.talk.typed_or(false), "on for everyone");
        assert_eq!(read("[talk]\ntyped = false\n").talk.typed, Some(false));
        let wrong = read("[talk]\ntyped = \"yes\"\n");
        assert_eq!((wrong.talk.typed, wrong.warnings.len()), (None, 1), "{:?}", wrong.warnings);
        assert_eq!(p.talk.lines, Some(Lines { from: 100_000, to: 149_999 }));
        assert_eq!(p.talk.map.as_deref(), Some("tlk/s.strrefs.json"));
        assert_eq!(p.talk.builders["ab"], Lines { from: 100_000, to: 109_999 });
        assert_eq!(p.talk.builders.len(), 2);
        let bad =
            read("[talk]\nlines = \"9-3\"\ncolor = 1\n[talk.builders]\na = \"1-5\"\nb = \"4-8\"\n");
        assert_eq!(bad.talk.lines, None);
        assert_eq!(bad.warnings.len(), 3, "{:?}", bad.warnings);
        assert!(bad.warnings[0].contains(":2: lines:"), "{:?}", bad.warnings);
        assert!(bad.warnings[2].contains("share lines"), "{:?}", bad.warnings);
        let mut own = ProjectFile::default();
        own.apply(USER_FILE, "[talk]\nlines = \"1-2\"\n", true);
        assert!(own.warnings[0].contains("is the team's"), "{:?}", own.warnings);

        let dir = mg_testkit::scratch_dir("project-file-talk");
        let mut m = crate::Module::new();
        m.save_as(&ModuleLocation::Folder(dir.clone())).unwrap();
        std::fs::write(dir.join(FILE_NAME), "# the team's\n[talk]\nmap = \"m.json\" # kept\n")
            .unwrap();
        let place = ProjectFile::place_to_write(m.location.as_ref().unwrap()).unwrap();
        ProjectFile::set_talk_lines(&place, Some(Lines { from: 5, to: 99 })).unwrap();
        let text = std::fs::read_to_string(dir.join(FILE_NAME)).unwrap();
        assert!(text.starts_with("# the team's\n[talk]\nlines = \"5-99\"\nmap"), "{text}");
        assert!(m.reread_project_file());
        assert_eq!(m.project_file.talk.lines, Some(Lines { from: 5, to: 99 }));
        ProjectFile::set_talk_lines(&place, None).unwrap();
        assert!(m.reread_project_file());
        assert_eq!(m.project_file.talk.lines, None);
        assert_eq!(m.project_file.talk.map.as_deref(), Some("m.json"));

        let path = mg_testkit::scratch_dir("project-file-talk-mod").join("krezk.mod");
        let mut m = crate::Module::new();
        m.save_as(&ModuleLocation::Archive(path.clone())).unwrap();
        let place = ProjectFile::place_to_write(m.location.as_ref().unwrap()).unwrap();
        ProjectFile::set_talk_lines(&place, Some(Lines { from: 7, to: 7 })).unwrap();
        assert!(m.reread_project_file());
        assert_eq!(m.project_file.talk.lines, Some(Lines { from: 7, to: 7 }));
        assert!(m.project_file.warnings.is_empty(), "read beside a .mod");
    }

    #[test]
    fn uppercase_hak_extensions_strip_case_insensitively() {
        let p = read("[lights]\nhak = \"TDOD.HAK\"\n[bake]\nrows = \"1-2\"\nhak = \"BAKE.HAK\"\n");
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
        assert_eq!(p.lights.hak.as_deref(), Some("TDOD"));
        assert_eq!(p.bake.hak.as_deref(), Some("BAKE"));
    }

    /// `[fields.<type>]`: a door's fields renamed, explained, or hidden,
    /// by GFF label, for the blueprint and the placed object alike; the
    /// other types' fields are their own.
    #[test]
    fn fields_rename_explain_and_hide_by_gff_label() {
        let mut p = ProjectFile::default();
        p.apply(
            FILE_NAME,
            "[fields.door]\n\
             Fort = { label = \" Armor class \", tooltip = \"The door's armor class.\" }\n\
             Ref = { label = \"Damage class\" }\n\
             Hardness = { hidden = true }\n\
             [fields.creature.Plot]\n\
             hidden = true\n",
            false,
        );
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
        let fields = &p.fields;
        let fort = fields.get(ResType::UTD, "Fort").unwrap();
        assert_eq!(fort.label.as_deref(), Some("Armor class"));
        assert_eq!(fort.tooltip.as_deref(), Some("The door's armor class."));
        assert!(!fort.hidden);
        assert_eq!(fields.label(ResType::UTD, "Ref"), Some("Damage class"));
        assert_eq!(fields.get(ResType::UTD, "Ref").unwrap().tooltip, None);
        assert!(fields.is_hidden(ResType::UTD, "Hardness"));
        assert!(fields.is_hidden(ResType::UTC, "Plot"));
        // (A door's rules are not a placeable's, nor its Plot a creature's.)
        assert_eq!(fields.get(ResType::UTP, "Fort"), None);
        assert!(!fields.is_hidden(ResType::UTD, "Plot"));
        assert_eq!(fields.label(ResType::UTD, "Will"), None);
        assert!(!fields.is_empty());
        assert!(ProjectFile::default().fields.is_empty());
    }

    /// What `[fields]` cannot use is a note with its line, and the rest is
    /// read: a type that is none of the three, a field the type's
    /// Properties do not show (a label's case told), a key it does not
    /// know, a value of the wrong kind, an empty name; and the section in
    /// the builder's own file, as every team section.
    #[test]
    fn fields_that_cannot_be_used_are_notes() {
        let mut p = ProjectFile::default();
        p.apply(
            FILE_NAME,
            "[fields.item]\n\
             Cost = { hidden = true }\n\
             [fields.door]\n\
             fort = { hidden = true }\n\
             Cost = { hidden = true }\n\
             Ref = { colour = \"red\", hidden = \"yes\" }\n\
             Will = \"Armor class\"\n\
             Hardness = { label = \" \", tooltip = 3 }\n\
             Plot = { hidden = true }\n",
            false,
        );
        let said = p.warnings.join("\n");
        for line in [
            format!("{FILE_NAME}:1: [fields.item]: the types are door, placeable, creature"),
            format!("{FILE_NAME}:4: [fields.door] fort: the field is Fort (GFF labels are"),
            format!(
                "{FILE_NAME}:5: [fields.door] Cost is not a field that Properties shows for a door"
            ),
            format!(
                "{FILE_NAME}:6: [fields.door] Ref: \"colour\" is not a key (label, tooltip, hidden)"
            ),
            format!("{FILE_NAME}:6: [fields.door] Ref: hidden is true or false"),
            format!("{FILE_NAME}:7: [fields.door] Will is to be a table"),
            format!("{FILE_NAME}:8: [fields.door] Hardness: label is empty"),
            format!("{FILE_NAME}:8: tooltip is to be text in quotes"),
        ] {
            assert!(said.contains(&line), "{line}\n{said}");
        }
        assert_eq!(p.warnings.len(), 8, "{said}");
        // (What could be read is.)
        assert!(p.fields.is_hidden(ResType::UTD, "Plot"));
        assert_eq!(p.fields.get(ResType::UTD, "Hardness"), Some(&FieldRule::default()));
        assert_eq!(p.fields.get(ResType::UTD, "Fort"), None);
        // The builder's own file is not the team's.
        let mut p = ProjectFile::default();
        p.apply(USER_FILE, "[fields.door]\nFort = { hidden = true }\n", true);
        assert!(p.fields.is_empty());
        assert!(p.warnings[0].contains("[fields] is the team's"), "{:?}", p.warnings);
    }

    /// Beside a module kept in one file (`krezk.mod`), its own
    /// `krezk.moonglow.toml` names its fields too, as it groups its
    /// palettes: they are the team's words, which run nothing.
    #[test]
    fn fields_are_read_beside_a_mod() {
        let dir = mg_testkit::scratch_dir("mg-pf-fields-beside");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("krezk.moonglow.toml"),
            "[fields.placeable]\nUseable = { label = \"Can be used\" }\n",
        )
        .unwrap();
        let p = ProjectFile::read_at(&Place::beside(&dir.join("krezk.mod")).unwrap());
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
        assert_eq!(p.fields.label(ResType::UTP, "Useable"), Some("Can be used"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A field in a struct and a list's column by their paths, a list by
    /// its label, a row of several fields by its name: each read as a
    /// top-level field is, for the types whose Properties show it.
    #[test]
    fn fields_name_nested_fields_lists_columns_and_rows() {
        let mut p = ProjectFile::default();
        p.apply(
            FILE_NAME,
            "[fields.creature]\n\
             ClassList = { label = \"Paths\", tooltip = \"The paths it walks.\" }\n\
             \"ClassList/Class\" = { label = \"Path\" }\n\
             \"ClassList/ClassLevel\" = { label = \"Steps\", hidden = true }\n\
             SpecAbilityList = { hidden = true }\n\
             \"row:Scale\" = { tooltip = \"Placed creatures only.\" }\n\
             [fields.placeable]\n\
             \"MiscVisuals/MouseCursor\" = { label = \"Pointer\" }\n\
             \"row:Tint\" = { hidden = true }\n\
             \"VarTable/Name\" = { label = \"Key\" }\n",
            false,
        );
        assert!(p.warnings.is_empty(), "{:?}", p.warnings);
        let f = &p.fields;
        assert_eq!(f.label(ResType::UTC, "ClassList"), Some("Paths"));
        let list = f.get(ResType::UTC, "ClassList").unwrap();
        assert_eq!(list.tooltip.as_deref(), Some("The paths it walks."));
        assert_eq!(f.label(ResType::UTC, "ClassList/Class"), Some("Path"));
        assert!(f.is_hidden(ResType::UTC, "ClassList/ClassLevel"));
        assert!(f.is_hidden(ResType::UTC, "SpecAbilityList"));
        let scale = f.get(ResType::UTC, "row:Scale").unwrap();
        assert_eq!(scale.tooltip.as_deref(), Some("Placed creatures only."));
        assert_eq!(f.label(ResType::UTP, "MiscVisuals/MouseCursor"), Some("Pointer"));
        assert!(f.is_hidden(ResType::UTP, "row:Tint"));
        assert_eq!(f.label(ResType::UTP, "VarTable/Name"), Some("Key"));
        // (A placeable's are not a creature's.)
        assert_eq!(f.get(ResType::UTC, "MiscVisuals/MouseCursor"), None);
    }

    /// A path that is no field, written with an entry number or with dots,
    /// a row name that is no row's or in another case, a row a type does
    /// not have, and a column that cannot be hidden: each a note with its
    /// line; the column is still renamed.
    #[test]
    fn nested_fields_that_cannot_be_used_are_notes() {
        let mut p = ProjectFile::default();
        p.apply(
            FILE_NAME,
            "[fields.creature]\n\
             \"MiscVisuals/Cursor\" = { hidden = true }\n\
             \"ClassList/0/Class\" = { label = \"Path\" }\n\
             MiscVisuals.MouseCursor = { label = \"Pointer\" }\n\
             \"row:scale\" = { hidden = true }\n\
             \"row:Size\" = { hidden = true }\n\
             \"ClassList/Class\" = { label = \"Path\", hidden = true }\n\
             ClassList.ClassLevel = { label = \"Steps\" }\n\
             [fields.door]\n\
             \"row:Tint\" = { hidden = true }\n",
            false,
        );
        let said = p.warnings.join("\n");
        for line in [
            format!(
                "{FILE_NAME}:2: [fields.creature] MiscVisuals/Cursor is not a field that \
                 Properties shows for a creature"
            ),
            format!(
                "{FILE_NAME}:3: [fields.creature] ClassList/0/Class: a column's path has no \
                 entry number: \"ClassList/Class\" names it in every entry"
            ),
            format!(
                "{FILE_NAME}:4: [fields.creature] MiscVisuals: write a nested field's path in \
                 quotes, with a slash: \"MiscVisuals/MouseCursor\""
            ),
            format!("{FILE_NAME}:5: [fields.creature] row:scale: the row is row:Scale"),
            format!(
                "{FILE_NAME}:6: [fields.creature] row:Size is not a row of a creature's \
                 Properties (its rows: row:Scale, row:Domains, row:Highlight color, row:Text \
                 bubble)"
            ),
            format!(
                "{FILE_NAME}:7: [fields.creature] ClassList/Class: this column cannot be hidden \
                 (a class entry is known by its class). Its label and tooltip apply."
            ),
            format!(
                "{FILE_NAME}:8: [fields.creature] ClassList.ClassLevel: write a nested field's \
                 path in quotes, with a slash: \"ClassList/ClassLevel\""
            ),
            format!("{FILE_NAME}:10: [fields.door] row:Tint is not a row of a door's Properties"),
        ] {
            assert!(said.contains(&line), "{line}\n{said}");
        }
        assert_eq!(p.warnings.len(), 8, "{said}");
        // (The column is renamed, and shown.)
        assert_eq!(p.fields.label(ResType::UTC, "ClassList/Class"), Some("Path"));
        assert!(!p.fields.is_hidden(ResType::UTC, "ClassList/Class"));
    }

    /// The columns that cannot be hidden are columns the types know.
    #[test]
    fn the_columns_kept_shown_are_known() {
        for path in [
            "ClassList/Class",
            "SpecAbilityList/Spell",
            "SkillList/Rank",
            "VarTable/Name",
            "VarTable/Type",
            "VarTable/Value",
        ] {
            assert!(kept_shown(path).is_some(), "{path}");
            assert!(FIELD_TYPES.iter().any(|(_, t)| known_fields(*t).contains(&path)), "{path}");
        }
        assert_eq!(kept_shown("ClassList/ClassLevel"), None);
    }

    /// The fields each type's Properties show are named once each, and the
    /// three types' lists are their own.
    #[test]
    fn the_known_fields_are_each_named_once() {
        for (name, restype) in FIELD_TYPES {
            let known = known_fields(restype);
            let mut sorted = known.to_vec();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), known.len(), "{name}: a field named twice");
        }
        assert!(known_fields(ResType::UTI).is_empty());
    }
}
