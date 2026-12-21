//! A plugin's manifest, `plugin.cfg`: who it is and what it adds, read
//! without running any of its code. It is written as `nasher.cfg` is
//! (sections, `key = "value"`), a `[command]` or `[check]` section for
//! each thing added.

use mg_module::doctor::Severity;
use mg_module::nasher::{Section, sections};
pub use mg_module::project_plugins::SettingValue;
use mg_rules::ObjectKind;

/// The plugin API this Moonglow serves (a manifest's `api`).
pub const API: &str = "0.18";
/// The APIs a plugin may be written for: each later one has all of the
/// ones before.
pub const APIS: [&str; 18] = [
    "0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8", "0.9", "0.10", "0.11", "0.12", "0.13",
    "0.14", "0.15", "0.16", "0.17", "0.18",
];

/// What runs a plugin's code (`[plugin]`'s `runtime`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Runtime {
    /// Moonglow's sandboxed Luau, running the `entry` script (the default).
    #[default]
    Luau,
    /// A program of the plugin's own (`runtime = "external"`, API 0.17),
    /// the `entry` file, which speaks to Moonglow over its standard input
    /// and output. Not sandboxed: it runs with the user's rights.
    External {
        /// The program that runs the file (`interpreter = "python3"`, a
        /// bare name found on the PATH); none: the file is itself an
        /// executable.
        interpreter: Option<String>,
    },
}

/// What a manifest says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    /// Its id, the same wherever it is installed (`author.plugin-name`).
    pub id: String,
    pub name: String,
    pub version: String,
    /// The plugin API it was written for.
    pub api: String,
    /// Its license (an SPDX name).
    pub license: String,
    pub description: String,
    pub authors: Vec<String>,
    /// The script that registers its commands and checks; for an external
    /// plugin (API 0.17), its `program`, the file that is run.
    pub entry: String,
    /// What runs it: Luau, unless `runtime = "external"` (API 0.17).
    pub runtime: Runtime,
    pub commands: Vec<CommandDecl>,
    pub checks: Vec<CheckDecl>,
    /// What it does by itself, when something happens.
    pub events: Vec<EventDecl>,
    /// The values it keeps (API 0.4), which the user can set in the
    /// Plugins tab and it reads as `ctx.settings`.
    pub settings: Vec<SettingDecl>,
    /// What it exports, imports, asks page by page and shows in a pane
    /// (API 0.6).
    pub exporters: Vec<ExporterDecl>,
    pub importers: Vec<ImporterDecl>,
    pub wizards: Vec<WizardDecl>,
    pub panels: Vec<PanelDecl>,
    /// What it adds to an area's view (API 0.12).
    pub layers: Vec<LayerDecl>,
    /// A read-only material value provider (API 0.18).
    pub preview: Option<PreviewDecl>,
}

/// One plugin can supply preview values for several kinds of objects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewDecl {
    pub id: String,
    pub kinds: Vec<ObjectKind>,
}

/// An exporter a plugin adds to File › Export (API 0.6): it writes a file
/// or a folder the user chooses, of the module or of what is selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExporterDecl {
    pub id: String,
    pub title: String,
    pub hint: String,
    /// It writes into a folder (`to = "folder"`), else one file.
    pub folder: bool,
    /// The file's extension, without the dot (the save dialog's filter
    /// and the name it suggests); empty for any.
    pub extension: String,
    /// What it exports (`for`): what is selected, of these kinds. None:
    /// the module.
    pub targets: Vec<Target>,
}

/// An importer a plugin adds to File › Import (API 0.6): it reads a file
/// or a folder the user chooses into the module, as one step of Undo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImporterDecl {
    pub id: String,
    pub title: String,
    pub hint: String,
    /// It reads a folder (`from = "folder"`), else one file.
    pub folder: bool,
    /// The extensions of the files it reads, without dots (none: any).
    pub extensions: Vec<String>,
}

/// A wizard a plugin adds to the Wizards menu (API 0.6): pages of a form,
/// its edits made at Finish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WizardDecl {
    pub id: String,
    pub title: String,
    pub hint: String,
}

/// A panel a plugin adds (API 0.6): a pane showing what its code returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelDecl {
    pub id: String,
    pub title: String,
    pub hint: String,
    /// Drawn again after each change of the module (`refresh = "edits"`).
    pub on_edits: bool,
    /// Drawn again when what is selected changes (`"selection"`).
    pub on_selection: bool,
    /// Where it is shown (`place`; API 0.15): a pane of its own, or a
    /// page of the Properties window.
    pub place: PanelPlace,
    /// The kinds of object whose Properties have it as a page (`for`;
    /// API 0.15): empty, every kind's.
    pub targets: Vec<Target>,
}

/// Where a plugin's panel is shown (its manifest's `place`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PanelPlace {
    /// A pane of its own, which Plugins › Panels opens (`"dock"`, the
    /// default).
    #[default]
    Dock,
    /// A page of the Properties window of the objects and blueprints its
    /// `for` names (`"properties"`).
    Properties,
}

impl PanelDecl {
    /// Whether it is a page of the Properties of `what` (a placed object
    /// is `Target::Placed`, a blueprint `Target::Blueprint`).
    pub fn page_of(&self, what: Target) -> bool {
        self.place == PanelPlace::Properties
            && (self.targets.is_empty() || self.targets.iter().any(|t| t.takes(what)))
    }
}

/// A layer a plugin adds to an area's view (API 0.12): models drawn there
/// and nowhere else ([`crate::run_layer`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerDecl {
    pub id: String,
    pub title: String,
    pub hint: String,
    /// Made again after each change of the module (`refresh = "edits"`).
    pub on_edits: bool,
}

impl Manifest {
    /// Whether its code is a program of its own, not a script of Moonglow's
    /// Luau (API 0.17).
    pub fn is_external(&self) -> bool {
        matches!(self.runtime, Runtime::External { .. })
    }

    /// The ids of what it declares of a kind (`command`, `check`, `event`,
    /// `exporter`, `importer`, `wizard`, `panel`, `layer`, `preview`), in its order.
    pub fn ids(&self, kind: &str) -> Vec<&str> {
        match kind {
            "command" => self.commands.iter().map(|c| c.id.as_str()).collect(),
            "check" => self.checks.iter().map(|c| c.id.as_str()).collect(),
            "event" => self.events.iter().map(|c| c.id.as_str()).collect(),
            "exporter" => self.exporters.iter().map(|c| c.id.as_str()).collect(),
            "importer" => self.importers.iter().map(|c| c.id.as_str()).collect(),
            "wizard" => self.wizards.iter().map(|c| c.id.as_str()).collect(),
            "panel" => self.panels.iter().map(|c| c.id.as_str()).collect(),
            "layer" => self.layers.iter().map(|c| c.id.as_str()).collect(),
            "preview" => self.preview.iter().map(|p| p.id.as_str()).collect(),
            _ => Vec::new(),
        }
    }
}

/// The kinds of thing a plugin's code registers: each kind's name, the
/// function of `mg` that registers one (`mg.command`), and where they are
/// kept.
pub(crate) const KINDS: [(&str, &str, &str); 9] = [
    ("command", "command", "mg.commands"),
    ("check", "check", "mg.checks"),
    ("event", "on", "mg.events"),
    ("exporter", "exporter", "mg.exporters"),
    ("importer", "importer", "mg.importers"),
    ("wizard", "wizard", "mg.wizards"),
    ("panel", "panel", "mg.panels"),
    ("layer", "layer", "mg.layers"),
    ("preview", "preview", "mg.previews"),
];

/// A list in a manifest's value (`"csv, txt"`), each part trimmed.
fn list_of(value: &str) -> Vec<String> {
    value.split(',').map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect()
}

/// An extension as a manifest gives it: letters and digits, no dot.
fn extension_of(s: &Section, value: &str) -> Result<String, String> {
    let e = value.trim().trim_start_matches('.').to_ascii_lowercase();
    if e.len() > 16 || !e.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(format!("line {}: {value:?} is no file's extension (csv, json…)", s.line));
    }
    Ok(e)
}

/// `to` or `from`: a file (the default) or a folder.
fn file_or_folder(s: &Section, key: &str, value: &str) -> Result<bool, String> {
    match value {
        "" | "file" => Ok(false),
        "folder" => Ok(true),
        other => Err(format!(
            "line {}: [{}]'s {key} is \"file\" or \"folder\", not {other:?}",
            s.line, s.name
        )),
    }
}

/// A `[layer]` section read.
fn layer(s: &Section, layers: &[LayerDecl]) -> Result<LayerDecl, String> {
    let get = keys(s, &["id", "title", "hint", "refresh"])?;
    let id = id_of(s, get("id"))?;
    if layers.iter().any(|l| l.id == id) {
        return Err(format!("line {}: a second layer {id:?}", s.line));
    }
    let on_edits = match list_of(get("refresh")).as_slice() {
        [] => false,
        [when] if when == "edits" => true,
        _ => return Err(format!("line {}: a layer's refresh is \"edits\"", s.line)),
    };
    let title = required(s, "title", get("title"))?.to_string();
    Ok(LayerDecl { id, title, hint: get("hint").to_string(), on_edits })
}

/// An `[exporter]`, `[importer]`, `[wizard]` or `[panel]` section read.
fn kind_0_6(s: &Section, m: &mut Manifest) -> Result<(), String> {
    let seen = |ids: Vec<&str>, id: &str| {
        if ids.contains(&id) {
            Err(format!("line {}: a second {} {id:?}", s.line, s.name))
        } else {
            Ok(())
        }
    };
    match s.name.as_str() {
        "exporter" => {
            let get = keys(s, &["id", "title", "hint", "to", "extension", "for"])?;
            let id = id_of(s, get("id"))?;
            seen(m.ids("exporter"), &id)?;
            let folder = file_or_folder(s, "to", get("to"))?;
            let extension = extension_of(s, get("extension"))?;
            if folder && !extension.is_empty() {
                return Err(format!(
                    "line {}: an exporter to a folder has no extension (its code names its \
                     files)",
                    s.line
                ));
            }
            let targets = targets_of(s)?;
            if let Some(t) = targets.iter().find(|t| matches!(t, Target::Resource(_))) {
                return Err(format!(
                    "line {}: an exporter is for objects, areas or tiles selected, not {:?}",
                    s.line,
                    t.name()
                ));
            }
            m.exporters.push(ExporterDecl {
                id,
                title: required(s, "title", get("title"))?.to_string(),
                hint: get("hint").to_string(),
                folder,
                extension,
                targets,
            });
        }
        "importer" => {
            let get = keys(s, &["id", "title", "hint", "from", "extensions"])?;
            let id = id_of(s, get("id"))?;
            seen(m.ids("importer"), &id)?;
            let folder = file_or_folder(s, "from", get("from"))?;
            let extensions = (list_of(get("extensions")).iter())
                .map(|e| extension_of(s, e))
                .collect::<Result<Vec<_>, _>>()?;
            if folder && !extensions.is_empty() {
                return Err(format!(
                    "line {}: an importer from a folder has no extensions (it reads the \
                     folder's files)",
                    s.line
                ));
            }
            m.importers.push(ImporterDecl {
                id,
                title: required(s, "title", get("title"))?.to_string(),
                hint: get("hint").to_string(),
                folder,
                extensions,
            });
        }
        "wizard" => {
            let get = keys(s, &["id", "title", "hint"])?;
            let id = id_of(s, get("id"))?;
            seen(m.ids("wizard"), &id)?;
            m.wizards.push(WizardDecl {
                id,
                title: required(s, "title", get("title"))?.to_string(),
                hint: get("hint").to_string(),
            });
        }
        _ => {
            let get = keys(s, &["id", "title", "hint", "refresh", "place", "for"])?;
            let id = id_of(s, get("id"))?;
            seen(m.ids("panel"), &id)?;
            let place = match get("place") {
                "" | "dock" => PanelPlace::Dock,
                "properties" => PanelPlace::Properties,
                other => {
                    return Err(format!(
                        "line {}: a panel's place is \"dock\" or \"properties\", not {other:?}",
                        s.line
                    ));
                }
            };
            let targets = targets_of(s)?;
            if !targets.is_empty() && place != PanelPlace::Properties {
                return Err(format!(
                    "line {}: only a panel with place = \"properties\" is for kinds of object \
                     (`for`): a pane of its own shows whatever it shows",
                    s.line
                ));
            }
            if let Some(t) = targets.iter().find(|t| {
                !matches!(t, Target::Object(_) | Target::Placed(_) | Target::Blueprint(_))
            }) {
                return Err(format!(
                    "line {}: a Properties page is for kinds of object (each also as \
                     \"placed …\" or \"… blueprint\"), not {:?}",
                    s.line,
                    t.name()
                ));
            }
            let (mut on_edits, mut on_selection) = (false, false);
            for when in list_of(get("refresh")) {
                match when.as_str() {
                    "edits" => on_edits = true,
                    "selection" => on_selection = true,
                    other => {
                        return Err(format!(
                            "line {}: a panel's refresh is \"edits\", \"selection\" or both, \
                             not {other:?}",
                            s.line
                        ));
                    }
                }
            }
            m.panels.push(PanelDecl {
                id,
                title: required(s, "title", get("title"))?.to_string(),
                hint: get("hint").to_string(),
                on_edits,
                on_selection,
                place,
                targets,
            });
        }
    }
    Ok(())
}

/// A setting a plugin keeps: a value of one kind, kept where its scope
/// says, read by the plugin as `ctx.settings.<id>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingDecl {
    /// Its name, as the plugin reads it (`ctx.settings.code`): lower-case
    /// letters, digits and `_`, from a letter.
    pub id: String,
    pub kind: SettingKind,
    /// Its value until one is set.
    pub default: SettingValue,
    /// What the settings' form calls it (else its id).
    pub label: String,
    /// What the form's tip says of it.
    pub help: String,
    pub scope: Scope,
}

/// What a setting holds.
#[derive(Debug, Clone)]
pub enum SettingKind {
    /// Text.
    Text,
    /// Text whose whole matches a pattern, a regular expression (`type =
    /// "string"` with `pattern`; API 0.5).
    Pattern(String),
    /// A whole number, within its limits if it has them.
    Int { min: Option<i64>, max: Option<i64> },
    /// A number with a fraction, within its limits if it has them (API
    /// 0.5).
    Float { min: Option<f64>, max: Option<f64> },
    /// True or false.
    Bool,
    /// One of these texts.
    Choice(Vec<String>),
    /// Texts, in order; with choices, each one of them (API 0.5).
    List(Vec<String>),
    /// A color, as `#rrggbb` (API 0.5).
    Color,
    /// A file's or (`folder`, `pick = "folder"`; API 0.5) a folder's path,
    /// as text: the form has a button to choose it. The plugin reads no
    /// file by it (the sandbox).
    Path { folder: bool },
}

impl PartialEq for SettingKind {
    fn eq(&self, other: &SettingKind) -> bool {
        let bits = |b: &Option<f64>| b.map(f64::to_bits);
        match (self, other) {
            (SettingKind::Float { min: a, max: b }, SettingKind::Float { min: c, max: d }) => {
                bits(a) == bits(c) && bits(b) == bits(d)
            }
            (SettingKind::Text, SettingKind::Text)
            | (SettingKind::Bool, SettingKind::Bool)
            | (SettingKind::Color, SettingKind::Color) => true,
            (SettingKind::Pattern(a), SettingKind::Pattern(b)) => a == b,
            (SettingKind::Int { min: a, max: b }, SettingKind::Int { min: c, max: d }) => {
                a == c && b == d
            }
            (SettingKind::Choice(a), SettingKind::Choice(b))
            | (SettingKind::List(a), SettingKind::List(b)) => a == b,
            (SettingKind::Path { folder: a }, SettingKind::Path { folder: b }) => a == b,
            _ => false,
        }
    }
}

impl Eq for SettingKind {}

impl SettingKind {
    /// Its name in a manifest (`type = "int"`).
    pub fn name(&self) -> &'static str {
        match self {
            SettingKind::Text | SettingKind::Pattern(_) => "string",
            SettingKind::Int { .. } => "int",
            SettingKind::Float { .. } => "float",
            SettingKind::Bool => "bool",
            SettingKind::Choice(_) => "choice",
            SettingKind::List(_) => "list",
            SettingKind::Color => "color",
            SettingKind::Path { .. } => "path",
        }
    }

    /// Whether it is one plugin API 0.5 added.
    pub fn since_0_5(&self) -> bool {
        matches!(
            self,
            SettingKind::Pattern(_)
                | SettingKind::Float { .. }
                | SettingKind::List(_)
                | SettingKind::Color
                | SettingKind::Path { folder: true }
        )
    }
}

/// Whether text is a color as a setting keeps one: `#rrggbb`.
pub fn is_color(text: &str) -> bool {
    text.strip_prefix('#').and_then(mg_core::text::hex_bytes::<3>).is_some()
}

/// A pattern as a setting holds text to it: its whole.
fn whole(pattern: &str) -> Result<regex_lite::Regex, String> {
    regex_lite::Regex::new(&format!("^(?:{pattern})$")).map_err(|e| e.to_string())
}

/// Where a setting's value is kept, and who shares it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scope {
    /// The user's, for every module: in Moonglow's settings.
    User,
    /// The team's, for the project: in its `moonglow.toml`
    /// (`[plugins."<id>"]`), which is committed with it.
    Project,
    /// The user's own, for the project: in its `.moonglow/user.toml`
    /// (`[plugins."<id>"]`), which is never committed.
    UserProject,
}

impl Scope {
    pub const ALL: [Scope; 3] = [Scope::User, Scope::Project, Scope::UserProject];

    /// Its name in a manifest (`scope = "user-project"`).
    pub fn name(self) -> &'static str {
        match self {
            Scope::User => "user",
            Scope::Project => "project",
            Scope::UserProject => "user-project",
        }
    }

    pub fn named(name: &str) -> Option<Scope> {
        Scope::ALL.into_iter().find(|s| s.name() == name)
    }

    /// Whether its value is kept in the project's files.
    pub fn in_project(self) -> bool {
        self != Scope::User
    }
}

impl SettingDecl {
    /// What its form calls it.
    pub fn shown(&self) -> &str {
        if self.label.is_empty() { &self.id } else { &self.label }
    }

    /// A value as its kind takes it: a whole number, for one with a
    /// fraction, as that number (a file or a form may write `2` for `2.0`).
    pub fn coerce(&self, value: SettingValue) -> SettingValue {
        match (&self.kind, value) {
            (SettingKind::Float { .. }, SettingValue::Int(n)) => SettingValue::Float(n as f64),
            (_, v) => v,
        }
    }

    /// A value held to its kind: why it is not one, if it is not.
    pub fn check(&self, value: &SettingValue) -> Result<(), String> {
        match (&self.kind, value) {
            (SettingKind::Text | SettingKind::Path { .. }, SettingValue::Text(_)) => Ok(()),
            (SettingKind::Bool, SettingValue::Bool(_)) => Ok(()),
            (SettingKind::Pattern(p), SettingValue::Text(t)) => match whole(p) {
                Ok(re) if re.is_match(t) => Ok(()),
                Ok(_) => Err(format!("{t:?} does not match its pattern, {p}")),
                Err(e) => Err(format!("its pattern {p:?} does not read: {e}")),
            },
            (SettingKind::Float { min, max }, SettingValue::Float(x)) => {
                if !x.is_finite() {
                    return Err(format!("{x} is not a number it takes"));
                }
                if let Some(m) = min.filter(|m| x < m) {
                    return Err(format!("{x} is less than {m}, the least it takes"));
                }
                if let Some(m) = max.filter(|m| x > m) {
                    return Err(format!("{x} is more than {m}, the most it takes"));
                }
                Ok(())
            }
            (SettingKind::Float { .. }, SettingValue::Int(n)) => {
                self.check(&SettingValue::Float(*n as f64))
            }
            (SettingKind::List(choices), SettingValue::List(items)) => {
                if items.len() > 1000 {
                    return Err("a list of over 1000 texts".into());
                }
                match items.iter().find(|i| !choices.is_empty() && !choices.contains(i)) {
                    Some(i) => Err(format!("{i:?} is not one of {}", choices.join(", "))),
                    None => Ok(()),
                }
            }
            (SettingKind::Color, SettingValue::Text(t)) => {
                if is_color(t) {
                    Ok(())
                } else {
                    Err(format!("{t:?} is not a color (#rrggbb)"))
                }
            }
            (SettingKind::Int { min, max }, SettingValue::Int(n)) => {
                if let Some(m) = min.filter(|m| n < m) {
                    return Err(format!("{n} is less than {m}, the least it takes"));
                }
                if let Some(m) = max.filter(|m| n > m) {
                    return Err(format!("{n} is more than {m}, the most it takes"));
                }
                Ok(())
            }
            (SettingKind::Choice(choices), SettingValue::Text(t)) => {
                if choices.contains(t) {
                    Ok(())
                } else {
                    Err(format!("{t:?} is not one of {}", choices.join(", ")))
                }
            }
            (kind, v) => Err(format!("{v} is not {}", kind_words(kind))),
        }
    }
}

/// A kind as a value of it is said to be (`a whole number`).
fn kind_words(kind: &SettingKind) -> &'static str {
    match kind {
        SettingKind::Text => "text",
        SettingKind::Pattern(_) => "text that matches its pattern",
        SettingKind::Path { .. } => "a path (text)",
        SettingKind::Int { .. } => "a whole number",
        SettingKind::Float { .. } => "a number",
        SettingKind::Bool => "true or false",
        SettingKind::Choice(_) => "one of its choices (text)",
        SettingKind::List(_) => "a list of texts",
        SettingKind::Color => "a color (#rrggbb)",
    }
}

/// Whether text is a setting's id: what `ctx.settings.<id>` can name.
fn is_setting_id(text: &str) -> bool {
    (1..=64).contains(&text.len())
        && text.starts_with(|c: char| c.is_ascii_lowercase())
        && text.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// A `[setting]` section read.
fn setting_of(s: &Section) -> Result<SettingDecl, String> {
    let get = keys(
        s,
        &[
            "id", "type", "default", "label", "help", "scope", "choices", "min", "max", "pattern",
            "pick",
        ],
    )?;
    let id = required(s, "id", get("id"))?;
    if !is_setting_id(id) {
        return Err(format!(
            "line {}: a setting's id {id:?} is lower-case letters, digits and '_', from a letter \
             (the plugin reads it as ctx.settings.{id})",
            s.line
        ));
    }
    if id == "set" {
        return Err(format!(
            "line {}: a setting can't be called \"set\" (ctx.settings:set sets one)",
            s.line
        ));
    }
    let int = |key: &str| -> Result<Option<i64>, String> {
        match get(key) {
            "" => Ok(None),
            n => n.parse().map(Some).map_err(|_| {
                format!("line {}: the setting {id:?}: {key} is a whole number, not {n:?}", s.line)
            }),
        }
    };
    let float = |key: &str| -> Result<Option<f64>, String> {
        match get(key) {
            "" => Ok(None),
            n => n.parse().ok().filter(|x: &f64| x.is_finite()).map(Some).ok_or_else(|| {
                format!("line {}: the setting {id:?}: {key} is a number, not {n:?}", s.line)
            }),
        }
    };
    let listed = |key: &str| -> Vec<String> {
        (get(key).split(',')).map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect()
    };
    let kind = match get("type") {
        "" | "string" if !get("pattern").is_empty() => {
            let p = get("pattern");
            if let Err(e) = whole(p) {
                return Err(format!(
                    "line {}: the setting {id:?}: its pattern {p:?} does not read: {e}",
                    s.line
                ));
            }
            SettingKind::Pattern(p.to_string())
        }
        "" | "string" => SettingKind::Text,
        "int" => SettingKind::Int { min: int("min")?, max: int("max")? },
        "float" => SettingKind::Float { min: float("min")?, max: float("max")? },
        "bool" => SettingKind::Bool,
        "list" => SettingKind::List(listed("choices")),
        "color" => SettingKind::Color,
        "path" => SettingKind::Path {
            folder: match get("pick") {
                "" | "file" => false,
                "folder" => true,
                other => {
                    return Err(format!(
                        "line {}: the setting {id:?}: pick is \"file\" or \"folder\", not \
                         {other:?}",
                        s.line
                    ));
                }
            },
        },
        "choice" => {
            let choices: Vec<String> = (get("choices").split(','))
                .map(|c| c.trim().to_string())
                .filter(|c| !c.is_empty())
                .collect();
            if choices.is_empty() {
                return Err(format!(
                    "line {}: the setting {id:?} is a choice: it needs choices = \"a, b\"",
                    s.line
                ));
            }
            SettingKind::Choice(choices)
        }
        other => {
            return Err(format!(
                "line {}: the setting {id:?}: type is string, int, float, bool, choice, list, \
                 color or path, not {other:?}",
                s.line
            ));
        }
    };
    for key in ["choices", "min", "max", "pattern", "pick"] {
        let fits = match key {
            "choices" => matches!(kind, SettingKind::Choice(_) | SettingKind::List(_)),
            "pattern" => matches!(kind, SettingKind::Pattern(_)),
            "pick" => matches!(kind, SettingKind::Path { .. }),
            _ => matches!(kind, SettingKind::Int { .. } | SettingKind::Float { .. }),
        };
        if !get(key).is_empty() && !fits {
            return Err(format!(
                "line {}: the setting {id:?} is {}: it has no {key}",
                s.line,
                kind.name()
            ));
        }
    }
    let given = get("default");
    let default = match (&kind, given) {
        (SettingKind::Text | SettingKind::Path { .. } | SettingKind::Pattern(_), g) => {
            SettingValue::Text(g.to_string())
        }
        (SettingKind::Color, "") => SettingValue::Text("#000000".into()),
        (SettingKind::Color, g) => SettingValue::Text(g.to_ascii_lowercase()),
        (SettingKind::List(_), _) => SettingValue::List(listed("default")),
        (SettingKind::Float { min, .. }, "") => SettingValue::Float(min.unwrap_or(0.0).max(0.0)),
        (SettingKind::Float { .. }, n) => SettingValue::Float(
            n.parse().ok().filter(|x: &f64| x.is_finite()).ok_or_else(|| {
                format!("line {}: the setting {id:?}: its default is a number, not {n:?}", s.line)
            })?,
        ),
        (SettingKind::Bool, "" | "false") => SettingValue::Bool(false),
        (SettingKind::Bool, "true") => SettingValue::Bool(true),
        (SettingKind::Bool, other) => {
            return Err(format!(
                "line {}: the setting {id:?}: its default is true or false, not {other:?}",
                s.line
            ));
        }
        (SettingKind::Int { min, .. }, "") => SettingValue::Int(min.unwrap_or(0).max(0)),
        (SettingKind::Int { .. }, n) => SettingValue::Int(n.parse().map_err(|_| {
            format!("line {}: the setting {id:?}: its default is a whole number, not {n:?}", s.line)
        })?),
        (SettingKind::Choice(c), "") => SettingValue::Text(c[0].clone()),
        (SettingKind::Choice(_), g) => SettingValue::Text(g.to_string()),
    };
    let scope = match get("scope") {
        "" => Scope::User,
        name => Scope::named(name).ok_or_else(|| {
            format!(
                "line {}: the setting {id:?}: scope is \"user\", \"project\" or \
                 \"user-project\", not {name:?}",
                s.line
            )
        })?,
    };
    let decl = SettingDecl {
        id: id.to_string(),
        kind,
        default,
        label: get("label").to_string(),
        help: get("help").to_string(),
        scope,
    };
    if let Err(why) = decl.check(&decl.default) {
        return Err(format!("line {}: the setting {id:?}: its default: {why}", s.line));
    }
    Ok(decl)
}

/// A command a plugin adds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandDecl {
    pub id: String,
    /// Its name in the menu.
    pub title: String,
    /// What its tip says.
    pub hint: String,
    /// The key it has until the user chooses another (`Ctrl+Alt+T`).
    pub key: Option<String>,
    /// What it is for (`for = "placeable, creature"`): it is in the
    /// right-click menus of each, and gets what was clicked as its
    /// selection. None: the Plugins menu alone (API 0.4).
    pub targets: Vec<Target>,
    /// The submenu it is in, in every menu it is in (`menu = "Make ›
    /// Crafting"`: Crafting within Make), each name a level deeper; none:
    /// the menu itself (API 0.7).
    pub menu: Vec<String>,
}

impl CommandDecl {
    /// Its title with the submenus it is in before it (`Make › Crafting ›
    /// Workbench…`): how Quick Open and the keys name it.
    pub fn path_title(&self) -> String {
        path_title(&self.menu, &self.title)
    }
}

/// A title with the submenus it is in before it, `›` between them.
pub fn path_title(menu: &[String], title: &str) -> String {
    menu.iter().map(String::as_str).chain([title]).collect::<Vec<_>>().join(" › ")
}

/// A command's `menu` (`Make › Crafting`, or with `>`): its submenus'
/// names in order, none where it is empty.
fn menu_of(s: &Section, menu: &str) -> Result<Vec<String>, String> {
    if menu.trim().is_empty() {
        return Ok(Vec::new());
    }
    let names: Vec<String> = menu.split(['›', '>']).map(|n| n.trim().to_string()).collect();
    if names.iter().any(String::is_empty) {
        return Err(format!(
            "line {}: menu names its submenus, each with a name, between › (\"Make › \
             Crafting\"), not {menu:?}",
            s.line
        ));
    }
    Ok(names)
}

/// What a command can be for: a kind of object (placed in an area, or its
/// blueprint, or both), an area, an area's tiles, or (API 0.5) another
/// kind of resource by its type. Their right-click menus have the command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Target {
    /// Objects of this kind placed in an area, and their blueprints.
    Object(ObjectKind),
    Area,
    /// Objects of this kind placed in an area alone (`placed creature`;
    /// API 0.5).
    Placed(ObjectKind),
    /// Blueprints of this kind alone (`creature blueprint`; API 0.5).
    Blueprint(ObjectKind),
    /// An area's tiles, selected in its view (`tile`; API 0.5).
    Tile,
    /// Another resource, open in its editor, by its type (`nss`, `dlg`;
    /// API 0.5).
    Resource(mg_core::ResType),
}

/// The types of resource a command may be for by its type (`for =
/// "nss"`): those Moonglow has an editor of that is no object's or area's.
pub const RESOURCE_TARGETS: [mg_core::ResType; 8] = [
    mg_core::ResType::NSS,
    mg_core::ResType::DLG,
    mg_core::ResType::IFO,
    mg_core::ResType::FAC,
    mg_core::ResType::JRL,
    mg_core::ResType::TWODA,
    mg_core::ResType::GUI,
    mg_core::ResType::JUI,
];

impl Target {
    /// Every one of API 0.4, in the order the manual lists them.
    pub fn all() -> impl Iterator<Item = Target> {
        ObjectKind::ALL.into_iter().map(Target::Object).chain([Target::Area])
    }

    /// Every one, those API 0.5 added after.
    pub fn every() -> impl Iterator<Item = Target> {
        Target::all()
            .chain(ObjectKind::ALL.into_iter().map(Target::Placed))
            .chain(ObjectKind::ALL.into_iter().map(Target::Blueprint))
            .chain([Target::Tile])
            .chain(RESOURCE_TARGETS.into_iter().map(Target::Resource))
    }

    /// Its name in a manifest: `creature`, `placeable`, `area`, `placed
    /// creature`, `creature blueprint`, `tile`, `nss`.
    pub fn name(self) -> String {
        match self {
            Target::Object(kind) => kind.name().to_string(),
            Target::Area => "area".into(),
            Target::Placed(kind) => format!("placed {}", kind.name()),
            Target::Blueprint(kind) => format!("{} blueprint", kind.name()),
            Target::Tile => "tile".into(),
            Target::Resource(t) => t.extension().unwrap_or_default().to_string(),
        }
    }

    pub fn named(name: &str) -> Option<Target> {
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        Target::every().find(|t| t.name() == name)
    }

    /// Whether it is one plugin API 0.5 added.
    pub fn since_0_5(self) -> bool {
        !matches!(self, Target::Object(_) | Target::Area)
    }

    /// Whether a command for it is for `what`, which a menu is on (a
    /// placed object is `Placed`, a blueprint `Blueprint`): a kind of
    /// object takes both, placed and blueprint.
    pub fn takes(self, what: Target) -> bool {
        match (self, what) {
            (Target::Object(a), Target::Object(b) | Target::Placed(b) | Target::Blueprint(b)) => {
                a == b
            }
            (a, b) => a == b,
        }
    }
}

/// Whether `api` is a version before `than` (both among [`APIS`]).
fn api_before(api: &str, than: &str) -> bool {
    let at = |v: &str| APIS.iter().position(|a| *a == v);
    at(api) < at(than)
}

/// A command's `for`: kinds of object, or `area`, each named once, given
/// as a list (`"placeable, creature"`) or a key to each.
fn targets_of(s: &Section) -> Result<Vec<Target>, String> {
    let mut targets = Vec::new();
    let given = s.pairs.iter().filter(|(k, _)| k == "for");
    for name in given.flat_map(|(_, v)| v.split(',')).map(str::trim) {
        let Some(t) = Target::named(name) else {
            let names: Vec<String> = Target::all().map(Target::name).collect();
            return Err(format!(
                "line {}: {} is for {} (each also as \"placed …\" or \"… blueprint\"), tile, \
                 or a resource's type (nss, dlg…), not {name:?}",
                s.line,
                match s.name.as_str() {
                    "event" => "an event",
                    "panel" => "a panel",
                    "exporter" => "an exporter",
                    _ => "a command",
                },
                names.join(", ")
            ));
        };
        if targets.contains(&t) {
            return Err(format!("line {}: [{}] is for {name} twice", s.line, s.name));
        }
        targets.push(t);
    }
    Ok(targets)
}

/// An event's `types`: the types of resource it is for, by their
/// extensions (`"are, git"`), for a resource saving or saved.
fn types_of(s: &Section, on: EventKind) -> Result<Vec<mg_core::ResType>, String> {
    let mut types = Vec::new();
    let given = s.pairs.iter().filter(|(k, _)| k == "types");
    for name in given.flat_map(|(_, v)| v.split(',')).map(str::trim).filter(|n| !n.is_empty()) {
        if !on.takes_types() {
            return Err(format!(
                "line {}: {} is for no type of resource (`types` is for resource-saving and \
                 resource-saved)",
                s.line,
                on.name()
            ));
        }
        let Some(t) = mg_core::ResType::from_extension(&name.to_ascii_lowercase()) else {
            return Err(format!(
                "line {}: {name:?} is no type of resource (are, git, utc…)",
                s.line
            ));
        };
        if !types.contains(&t) {
            types.push(t);
        }
    }
    Ok(types)
}

/// A check a plugin adds to Verify Module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckDecl {
    pub id: String,
    /// What it holds to be true.
    pub title: String,
    /// How bad its findings are, unless one says otherwise.
    pub severity: Severity,
}

/// What a plugin can act on by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// A module was opened.
    ModuleOpened,
    /// The module was saved: with the resources that are not as they
    /// were when it was last saved, or opened.
    ModuleSaved,
    /// A resource is about to be written by a save (API 0.4): the handler,
    /// called for each, reads it as it was and as it will be, and may warn
    /// (the user is asked before the save goes on) or refuse (the save
    /// stops). It never edits.
    ResourceSaving,
    /// A resource was written by a save (API 0.4): called for each, after.
    ResourceSaved,
    /// Objects were placed in an area (API 0.4): from a palette, the
    /// Placeable Gallery, Setup Store. The handler's edits are part of the
    /// placing's step of Undo.
    ObjectPlaced,
    /// Objects were pasted into an area (API 0.4), a prefab's too; the
    /// handler's edits are part of the paste's step of Undo.
    ObjectPasted,
    /// A resource was made (API 0.4): by a wizard, Add to Palette, Setup
    /// Store or a copy. The handler, called for each, may edit it at once,
    /// as part of the same step of Undo.
    ResourceCreated,
}

impl EventKind {
    /// Every one, in the order the manual lists them.
    pub const ALL: [EventKind; 7] = [
        EventKind::ModuleOpened,
        EventKind::ModuleSaved,
        EventKind::ResourceSaving,
        EventKind::ResourceSaved,
        EventKind::ObjectPlaced,
        EventKind::ObjectPasted,
        EventKind::ResourceCreated,
    ];

    pub fn name(self) -> &'static str {
        match self {
            EventKind::ModuleOpened => "module-opened",
            EventKind::ModuleSaved => "module-saved",
            EventKind::ResourceSaving => "resource-saving",
            EventKind::ResourceSaved => "resource-saved",
            EventKind::ObjectPlaced => "object-placed",
            EventKind::ObjectPasted => "object-pasted",
            EventKind::ResourceCreated => "resource-created",
        }
    }

    pub fn named(name: &str) -> Option<EventKind> {
        EventKind::ALL.into_iter().find(|k| k.name() == name)
    }

    /// The plugin API that has it.
    pub fn api(self) -> &'static str {
        match self {
            EventKind::ModuleOpened | EventKind::ModuleSaved => "0.3",
            _ => "0.4",
        }
    }

    /// Whether its handler is called once for each resource (`ctx.event
    /// .resource`), rather than once.
    pub fn per_resource(self) -> bool {
        matches!(
            self,
            EventKind::ResourceSaving | EventKind::ResourceSaved | EventKind::ResourceCreated
        )
    }

    /// Whether it runs at once, within what the user is doing (a save
    /// waits for it, a paste's step of Undo takes its edits): with a time
    /// budget, and nobody to ask.
    pub fn at_once(self) -> bool {
        matches!(
            self,
            EventKind::ResourceSaving
                | EventKind::ObjectPlaced
                | EventKind::ObjectPasted
                | EventKind::ResourceCreated
        )
    }

    /// Whether its handler may edit the module: not around a save (the
    /// user saves what they see), which `module-saved` alone, from API
    /// 0.3, still may.
    pub fn edits(self) -> bool {
        !matches!(self, EventKind::ResourceSaving | EventKind::ResourceSaved)
    }

    /// Whether a manifest may narrow it to types of resource (`types`).
    pub fn takes_types(self) -> bool {
        matches!(self, EventKind::ResourceSaving | EventKind::ResourceSaved)
    }

    /// Whether a manifest may narrow it to kinds of object (`for`).
    pub fn takes_for(self) -> bool {
        matches!(
            self,
            EventKind::ObjectPlaced | EventKind::ObjectPasted | EventKind::ResourceCreated
        )
    }
}

/// Something a plugin does when an event happens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventDecl {
    pub id: String,
    pub on: EventKind,
    /// The types of resource it is for (`types = "are, git"`), for a
    /// resource saving or saved: none, every one.
    pub types: Vec<mg_core::ResType>,
    /// The kinds of object (or `area`) it is for (`for`), for objects
    /// placed or pasted and resources made: none, every one.
    pub targets: Vec<Target>,
}

impl EventDecl {
    /// Whether it is for this resource (its `types`, its `for`).
    pub fn is_for(&self, key: &mg_resman::ResKey) -> bool {
        let types = self.types.is_empty() || self.types.contains(&key.restype);
        let kind = match key.restype {
            mg_core::ResType::ARE => Some(Target::Area),
            t => ObjectKind::from_restype(t)
                .map(Target::Blueprint)
                .or_else(|| RESOURCE_TARGETS.contains(&t).then_some(Target::Resource(t))),
        };
        let targets = self.targets.is_empty()
            || kind.is_some_and(|k| self.targets.iter().any(|t| t.takes(k)));
        types && targets
    }

    /// Whether it is for an object of this kind (its `for`).
    pub fn is_for_kind(&self, kind: ObjectKind) -> bool {
        self.targets.is_empty() || self.targets.iter().any(|t| t.takes(Target::Placed(kind)))
    }

    /// When it acts, and what it may do, for people (the Plugins tab,
    /// `mg plugin list`): "before a save, reads each area it writes: may
    /// warn of it, or stop the save".
    pub fn said(&self) -> String {
        let types: Vec<&str> = self.types.iter().filter_map(|t| t.extension()).collect();
        let types = match types.as_slice() {
            [] => String::new(),
            t => format!(" ({})", t.join(", ")),
        };
        let what = |none: &str| match self.targets.as_slice() {
            [] => none.to_string(),
            t => t.iter().map(|t| t.name()).collect::<Vec<_>>().join(", "),
        };
        match self.on {
            EventKind::ModuleOpened => "when a module is opened".into(),
            EventKind::ModuleSaved => "when the module is saved".into(),
            EventKind::ResourceSaving => format!(
                "before a save, reads each resource it writes{types}: may warn of one, or stop \
                 the save"
            ),
            EventKind::ResourceSaved => {
                format!("after a save, reads each resource it wrote{types}")
            }
            EventKind::ObjectPlaced => format!(
                "when objects ({}) are placed: may change them, in the placing's Undo",
                what("any")
            ),
            EventKind::ObjectPasted => format!(
                "when objects ({}) are pasted: may change them, in the paste's Undo",
                what("any")
            ),
            EventKind::ResourceCreated => format!(
                "when a wizard, Add to Palette, Setup Store or a copy makes one ({}): may \
                 change it, in the same Undo",
                what("anything")
            ),
        }
    }
}

/// Whether text is an id: lower-case letters, digits, `.`, `-` and `_`,
/// starting with a letter or digit.
fn is_id(text: &str) -> bool {
    let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_');
    (1..=64).contains(&text.len())
        && text.chars().all(ok)
        && text.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// A section's keys read into named values; a key not expected is an
/// error (a misspelled one, most likely).
fn keys<'a>(s: &'a Section, known: &[&str]) -> Result<impl Fn(&str) -> &'a str, String> {
    if let Some((k, _)) = s.pairs.iter().find(|(k, _)| !known.contains(&k.as_str())) {
        return Err(format!(
            "line {}: [{}] has no key {k:?} (it has {})",
            s.line,
            s.name,
            known.join(", ")
        ));
    }
    Ok(move |key: &str| s.get(key).unwrap_or_default().trim())
}

fn required<'a>(s: &Section, key: &str, value: &'a str) -> Result<&'a str, String> {
    if value.is_empty() {
        return Err(format!("line {}: [{}] needs {key}", s.line, s.name));
    }
    Ok(value)
}

fn id_of(s: &Section, value: &str) -> Result<String, String> {
    let value = required(s, "id", value)?;
    if !is_id(value) {
        return Err(format!(
            "line {}: the id {value:?} must be lower-case letters, digits, '.', '-' or '_'",
            s.line
        ));
    }
    Ok(value.to_string())
}

/// Whether a file's name is one Windows keeps for a device (`con`,
/// `nul.txt`, `COM1`), with any extension.
fn is_device_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().to_ascii_lowercase();
    matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
        || (stem.len() == 4
            && (stem.starts_with("com") || stem.starts_with("lpt"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9'))
}

/// Whether a name's last extension is a Windows command batch's.
fn is_batch(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, e)| e.eq_ignore_ascii_case("bat") || e.eq_ignore_ascii_case("cmd"))
}

/// Whether a name is made of the plain characters a program's or its
/// interpreter's name has: ASCII letters, digits, `.`, `_` and `-`.
fn is_plain_name(name: &str) -> bool {
    name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// An external plugin's `program`: why it is not a simple relative path
/// of the plugin's folder, if it is not. Hidden parts and `tests` (which
/// are not the plugin's code), traversal, absolute and drive paths,
/// backslashes, control characters, names Windows treats as others (a
/// trailing `.`, devices) are all refused; with no interpreter the file is
/// run itself, so not a batch file either.
fn check_program(path: &str, interpreted: bool) -> Result<(), &'static str> {
    if path.is_empty() {
        return Err("is empty");
    }
    if path.len() > 200 {
        return Err("is over 200 characters");
    }
    for part in path.split('/') {
        if part.is_empty() {
            return Err("has an empty part (no leading, trailing or doubled '/')");
        }
        if !is_plain_name(part) {
            return Err("has more than ASCII letters, digits, '.', '_' and '-' between '/'");
        }
        if part.starts_with('.') {
            return Err("has a hidden part (one that begins with '.', or is '..')");
        }
        if part.starts_with('-') {
            return Err("has a part that begins with '-'");
        }
        if part.ends_with('.') {
            return Err("has a part that ends with '.'");
        }
        if part.eq_ignore_ascii_case("tests") {
            return Err("has a tests part (the plugin's tests are not its code)");
        }
        if is_device_name(part) {
            return Err("has a part Windows keeps for a device (con, nul, com1…)");
        }
    }
    if !interpreted && path.rsplit('/').next().is_some_and(is_batch) {
        return Err("is a batch file (.bat, .cmd), which a program run itself can't be");
    }
    Ok(())
}

/// An external plugin's `interpreter`: why it is not a bare executable's
/// name (`python3`, `python3.14`), if it is not.
fn check_interpreter(name: &str) -> Result<(), &'static str> {
    if name.is_empty() {
        return Err("is empty (leave it out for a program that is run itself)");
    }
    let bare = name.len() <= 64
        && is_plain_name(name)
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && !name.ends_with('.');
    if !bare {
        return Err("must be a bare executable's name (python3), with no path or arguments");
    }
    let stem = name.split('.').next().unwrap_or_default().to_ascii_lowercase();
    if is_batch(name) || is_device_name(name) || matches!(stem.as_str(), "cmd" | "command") {
        return Err("is a command interpreter or a batch file, which it can't be");
    }
    Ok(())
}

fn once<'a>(s: &'a Section, key: &str) -> Result<Option<&'a str>, String> {
    let mut given = s.pairs.iter().filter(|(k, _)| k == key);
    let first = given.next().map(|(_, v)| v.trim());
    match given.next() {
        None => Ok(first),
        Some(_) => Err(format!("line {}: [{}] has {key} twice", s.line, s.name)),
    }
}

fn preview(s: &Section) -> Result<PreviewDecl, String> {
    use ObjectKind::{Creature, Door, Item, Placeable};
    let get = keys(s, &["id", "kinds"])?;
    once(s, "id")?;
    once(s, "kinds")?;
    let id = id_of(s, get("id"))?;
    let mut kinds = Vec::new();
    for name in required(s, "kinds", get("kinds"))?.split(',').map(str::trim) {
        let Some(kind) = [Creature, Door, Item, Placeable].into_iter().find(|k| k.name() == name)
        else {
            return Err(format!(
                "line {}: [preview] needs creature, door, item or placeable, got {name:?}",
                s.line
            ));
        };
        if kinds.contains(&kind) {
            return Err(format!("line {}: [preview] names {name} twice", s.line));
        }
        kinds.push(kind);
    }
    Ok(PreviewDecl { id, kinds })
}

/// A `[plugin]`'s `runtime`, `program` and `interpreter` (API 0.17), read:
/// what runs the plugin, and for an external one its program (the
/// manifest's `entry`). A key given but empty is a fault, not left out.
fn runtime_of(s: &Section, api: &str) -> Result<(Runtime, Option<String>), String> {
    let (runtime, program, interpreter) =
        (once(s, "runtime")?, once(s, "program")?, once(s, "interpreter")?);
    let Some(key) = [("runtime", runtime), ("program", program), ("interpreter", interpreter)]
        .into_iter()
        .find_map(|(k, v)| v.map(|_| k))
    else {
        return Ok((Runtime::Luau, None));
    };
    if api_before(api, "0.17") {
        return Err(format!(
            "line {}: {key} is plugin API 0.17; the manifest says api = {api:?}",
            s.line
        ));
    }
    match runtime {
        Some("luau") if program.is_none() && interpreter.is_none() => Ok((Runtime::Luau, None)),
        Some("luau") => Err(format!(
            "line {}: program and interpreter are for runtime = \"external\", not \"luau\"",
            s.line
        )),
        None => Err(format!(
            "line {}: {key} is for runtime = \"external\" ([plugin] has no runtime)",
            s.line
        )),
        Some("external") => {
            let line = s.line;
            if s.get("entry").is_some() {
                return Err(format!(
                    "line {line}: an external plugin has a program, not an entry (a script of \
                     Luau)"
                ));
            }
            let program = program.ok_or_else(|| format!("line {line}: [plugin] needs program"))?;
            check_program(program, interpreter.is_some()).map_err(|why| {
                format!(
                    "line {line}: program {why}, so {program:?} is no simple path of the folder"
                )
            })?;
            if let Some(i) = interpreter {
                check_interpreter(i)
                    .map_err(|why| format!("line {line}: interpreter {why}: {i:?}"))?;
            }
            let interpreter = interpreter.map(str::to_string);
            Ok((Runtime::External { interpreter }, Some(program.to_string())))
        }
        Some(other) => {
            Err(format!("line {}: runtime is \"luau\" or \"external\", not {other:?}", s.line))
        }
    }
}

impl Manifest {
    /// Reads a manifest. Everything it needs must be there, and nothing it
    /// does not know: a fault names the line.
    pub fn parse(text: &str) -> Result<Manifest, String> {
        let all = sections(text)?;
        let mut plugin: Option<Manifest> = None;
        let (mut commands, mut checks) = (Vec::<CommandDecl>::new(), Vec::<CheckDecl>::new());
        let mut events = Vec::<EventDecl>::new();
        let mut settings = Vec::<SettingDecl>::new();
        // (What API 0.6 added, read into a manifest of its own, and the
        // first section of it, for the error of an earlier `api`.)
        let mut of_0_6 = Manifest::default();
        let mut since_0_6: Option<(usize, String)> = None;
        let mut layers = Vec::<LayerDecl>::new();
        let mut provider = None;
        for s in &all {
            match s.name.as_str() {
                "plugin" => {
                    if plugin.is_some() {
                        return Err(format!("line {}: a second [plugin] section", s.line));
                    }
                    let get = keys(
                        s,
                        &[
                            "id",
                            "name",
                            "version",
                            "api",
                            "license",
                            "description",
                            "author",
                            "entry",
                            "runtime",
                            "program",
                            "interpreter",
                        ],
                    )?;
                    let api = required(s, "api", get("api"))?;
                    if !APIS.contains(&api) {
                        return Err(format!(
                            "it was written for plugin API {api}; this Moonglow has {API}"
                        ));
                    }
                    let (runtime, program) = runtime_of(s, api)?;
                    let entry = match (program.as_deref(), get("entry")) {
                        (Some(program), _) => program,
                        (None, "") => "main.luau",
                        (None, e) => e,
                    };
                    let plain = !entry.starts_with('/')
                        && !entry.contains('\\')
                        && !entry.contains(':')
                        && entry.split('/').all(|p| !p.is_empty() && p != ".." && p != ".");
                    if !plain {
                        return Err(format!(
                            "line {}: entry must be a file of the plugin's folder, not {entry:?}",
                            s.line
                        ));
                    }
                    plugin = Some(Manifest {
                        id: id_of(s, get("id"))?,
                        name: required(s, "name", get("name"))?.to_string(),
                        version: required(s, "version", get("version"))?.to_string(),
                        api: api.to_string(),
                        license: required(s, "license", get("license"))?.to_string(),
                        description: get("description").to_string(),
                        authors: s
                            .pairs
                            .iter()
                            .filter(|(k, _)| k == "author")
                            .map(|(_, v)| v.trim().to_string())
                            .collect(),
                        entry: entry.to_string(),
                        runtime,
                        commands: Vec::new(),
                        checks: Vec::new(),
                        events: Vec::new(),
                        settings: Vec::new(),
                        exporters: Vec::new(),
                        importers: Vec::new(),
                        wizards: Vec::new(),
                        panels: Vec::new(),
                        layers: Vec::new(),
                        preview: None,
                    });
                }
                "command" => {
                    let get = keys(s, &["id", "title", "hint", "key", "for", "menu"])?;
                    let id = id_of(s, get("id"))?;
                    if commands.iter().any(|c| c.id == id) {
                        return Err(format!("line {}: a second command {id:?}", s.line));
                    }
                    let targets = targets_of(s)?;
                    commands.push(CommandDecl {
                        id,
                        title: required(s, "title", get("title"))?.to_string(),
                        hint: get("hint").to_string(),
                        key: Some(get("key")).filter(|k| !k.is_empty()).map(str::to_string),
                        targets,
                        menu: menu_of(s, get("menu"))?,
                    });
                }
                "check" => {
                    let get = keys(s, &["id", "title", "severity"])?;
                    let id = id_of(s, get("id"))?;
                    if checks.iter().any(|c| c.id == id) {
                        return Err(format!("line {}: a second check {id:?}", s.line));
                    }
                    let severity = match get("severity") {
                        "" | "warning" => Severity::Warning,
                        "error" => Severity::Error,
                        other => {
                            return Err(format!(
                                "line {}: severity is \"warning\" or \"error\", not {other:?}",
                                s.line
                            ));
                        }
                    };
                    checks.push(CheckDecl {
                        id,
                        title: required(s, "title", get("title"))?.to_string(),
                        severity,
                    });
                }
                "event" => {
                    let get = keys(s, &["id", "on", "types", "for"])?;
                    let id = id_of(s, get("id"))?;
                    if events.iter().any(|e: &EventDecl| e.id == id) {
                        return Err(format!("line {}: a second event {id:?}", s.line));
                    }
                    let Some(on) = EventKind::named(required(s, "on", get("on"))?) else {
                        let names: Vec<String> =
                            EventKind::ALL.iter().map(|k| format!("{:?}", k.name())).collect();
                        return Err(format!(
                            "line {}: on is one of {}, not {:?}",
                            s.line,
                            names.join(", "),
                            get("on")
                        ));
                    };
                    let types = types_of(s, on)?;
                    let targets = targets_of(s)?;
                    if !targets.is_empty() && !on.takes_for() {
                        return Err(format!(
                            "line {}: {} is for no kind of object (`for` is for object-placed, \
                             object-pasted and resource-created)",
                            s.line,
                            on.name()
                        ));
                    }
                    // (Objects placed or pasted are placed objects; what
                    // is made, blueprints, areas and other resources.)
                    let fits = |t: &Target| match on {
                        EventKind::ObjectPlaced | EventKind::ObjectPasted => {
                            matches!(t, Target::Object(_) | Target::Placed(_))
                        }
                        _ => !matches!(t, Target::Placed(_) | Target::Tile),
                    };
                    if let Some(t) = targets.iter().find(|t| !fits(t)) {
                        return Err(format!(
                            "line {}: an event is for what it makes or places: {} is not \
                             {:?}",
                            s.line,
                            on.name(),
                            t.name()
                        ));
                    }
                    events.push(EventDecl { id, on, types, targets });
                }
                "setting" => {
                    let decl = setting_of(s)?;
                    if settings.iter().any(|d| d.id == decl.id) {
                        return Err(format!("line {}: a second setting {:?}", s.line, decl.id));
                    }
                    settings.push(decl);
                }
                "exporter" | "importer" | "wizard" | "panel" => {
                    since_0_6.get_or_insert((s.line, s.name.clone()));
                    kind_0_6(s, &mut of_0_6)?;
                }
                "layer" => layers.push(layer(s, &layers)?),
                "preview" => {
                    if provider.is_some() {
                        return Err(format!("line {}: a second [preview] section", s.line));
                    }
                    provider = Some(preview(s)?);
                }
                other => {
                    return Err(format!(
                        "line {}: no section [{other}] (there are [plugin], [command], [check], \
                         [event], [setting], [exporter], [importer], [wizard], [panel], [layer] and [preview])",
                        s.line
                    ));
                }
            }
        }
        let mut plugin = plugin.ok_or("it has no [plugin] section")?;
        // (A program of its own speaks the commands, checks, events and
        // settings of a script; what its code would have to draw or write
        // by its own hand is for Luau alone.)
        if plugin.is_external() {
            let first = since_0_6
                .as_ref()
                .map(|(line, name)| format!("line {line}: [{name}]"))
                .or_else(|| layers.first().map(|l| format!("the layer {:?}: [layer]", l.id)))
                .or_else(|| provider.as_ref().map(|_| "[preview]".to_string()));
            if let Some(what) = first {
                return Err(format!(
                    "{what} is not for a plugin with runtime = \"external\" (a program has \
                     [command], [check], [event] and [setting])"
                ));
            }
        }
        // (What a later API added, in a manifest that names an earlier
        // one: said plainly, as a Moonglow without it would refuse it.)
        let newer = |t: &Vec<Target>| t.iter().find(|t| t.since_0_5()).copied();
        let later = (commands.iter().filter_map(|c| newer(&c.targets).map(|t| (&c.id, t))))
            .chain(events.iter().filter_map(|e| newer(&e.targets).map(|t| (&e.id, t))))
            .next();
        if let Some((id, t)) = later
            && api_before(&plugin.api, "0.5")
        {
            return Err(format!(
                "{id:?} is for {:?}, which is plugin API 0.5; the manifest says api = {:?}",
                t.name(),
                plugin.api
            ));
        }
        if let Some(c) = commands.iter().find(|c| !c.targets.is_empty())
            && api_before(&plugin.api, "0.4")
        {
            return Err(format!(
                "the command {:?} says what it is for (`for`), which is plugin API 0.4; \
                 the manifest says api = {:?}",
                c.id, plugin.api
            ));
        }
        // (Only what 0.4 added: the events of 0.3 were never held to the
        // API a manifest names.)
        let added = |e: &&EventDecl| e.on.api() == "0.4" && api_before(&plugin.api, "0.4");
        if let Some(e) = events.iter().find(added) {
            return Err(format!(
                "the event {:?} is on {}, which is plugin API {}; the manifest says api = {:?}",
                e.id,
                e.on.name(),
                e.on.api(),
                plugin.api
            ));
        }
        if let Some(d) = settings.first()
            && api_before(&plugin.api, "0.4")
        {
            return Err(format!(
                "the setting {:?} ([setting]) is plugin API 0.4; the manifest says api = {:?}",
                d.id, plugin.api
            ));
        }
        if let Some(d) = settings.iter().find(|d| d.kind.since_0_5())
            && api_before(&plugin.api, "0.5")
        {
            let what = match &d.kind {
                SettingKind::Pattern(_) => "a pattern".to_string(),
                SettingKind::Path { .. } => "pick = \"folder\"".to_string(),
                k => format!("type = {:?}", k.name()),
            };
            return Err(format!(
                "the setting {:?} has {what}, which is plugin API 0.5; the manifest says api = {:?}",
                d.id, plugin.api
            ));
        }
        if let Some(c) = commands.iter().find(|c| !c.menu.is_empty())
            && api_before(&plugin.api, "0.7")
        {
            return Err(format!(
                "the command {:?} is in a submenu (`menu`), which is plugin API 0.7; the \
                 manifest says api = {:?}",
                c.id, plugin.api
            ));
        }
        if let Some((line, name)) = since_0_6
            && api_before(&plugin.api, "0.6")
        {
            return Err(format!(
                "line {line}: [{name}] is plugin API 0.6; the manifest says api = {:?}",
                plugin.api
            ));
        }
        plugin.exporters = of_0_6.exporters;
        plugin.importers = of_0_6.importers;
        plugin.wizards = of_0_6.wizards;
        if let Some(p) = of_0_6.panels.iter().find(|p| p.place != PanelPlace::Dock)
            && api_before(&plugin.api, "0.15")
        {
            return Err(format!(
                "the panel {:?} is a page of Properties (place = \"properties\"), which is plugin \
                 API 0.15; the manifest says api = {:?}",
                p.id, plugin.api
            ));
        }
        plugin.panels = of_0_6.panels;
        if let Some(l) = layers.first()
            && api_before(&plugin.api, "0.12")
        {
            return Err(format!(
                "the layer {:?}: [layer] is plugin API 0.12; the manifest says api = {:?}",
                l.id, plugin.api
            ));
        }
        if provider.is_some() && api_before(&plugin.api, "0.18") {
            return Err(format!(
                "[preview] is plugin API 0.18, the manifest says api = {:?}",
                plugin.api
            ));
        }
        plugin.preview = provider;
        plugin.layers = layers;
        plugin.commands = commands;
        plugin.checks = checks;
        plugin.events = events;
        plugin.settings = settings;
        Ok(plugin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
; A sample.
[plugin]
id = "example.tag-conventions"
name = "Tag conventions"
version = "1.0.0"
api = "0.1"
license = "GPL-3.0-or-later"
description = "Checks tags against the server's rules, and fixes them."
author = "A. Builder"
author = "B. Builder"

[command]
id = "fix-tags"
title = "Fix Creature Tags"
hint = "Upper-case every creature's tag"
key = "Ctrl+Alt+T"

[check]
id = "tag-case"
title = "Creature tags are upper case"

[check]
id = "tag-length"
title = "Tags are at most 32 characters"
severity = "error"
"#;

    #[test]
    fn a_manifest_says_what_a_plugin_adds() {
        let m = Manifest::parse(SAMPLE).unwrap();
        assert_eq!((m.id.as_str(), m.entry.as_str()), ("example.tag-conventions", "main.luau"));
        assert_eq!(m.authors, ["A. Builder", "B. Builder"]);
        assert_eq!(m.commands.len(), 1);
        assert_eq!(m.commands[0].key.as_deref(), Some("Ctrl+Alt+T"));
        assert_eq!(m.commands[0].hint, "Upper-case every creature's tag");
        let severities: Vec<Severity> = m.checks.iter().map(|c| c.severity).collect();
        assert_eq!(severities, [Severity::Warning, Severity::Error]);
    }

    /// API 0.4: a command says what it is for, as a list or a key to
    /// each; a command without says nothing, as before.
    #[test]
    fn a_command_says_what_it_is_for() {
        let text = SAMPLE.replace("api = \"0.1\"", "api = \"0.4\"").replace(
            "key = \"Ctrl+Alt+T\"",
            "key = \"Ctrl+Alt+T\"\nfor = \"placeable, creature\"\nfor = \"area\"",
        );
        let m = Manifest::parse(&text).unwrap();
        assert_eq!(
            m.commands[0].targets,
            [
                Target::Object(ObjectKind::Placeable),
                Target::Object(ObjectKind::Creature),
                Target::Area
            ]
        );
        assert!(Manifest::parse(SAMPLE).unwrap().commands[0].targets.is_empty());
        let names: Vec<String> = Target::all().map(Target::name).collect();
        assert_eq!(
            names,
            [
                "creature",
                "door",
                "encounter",
                "item",
                "placeable",
                "sound",
                "store",
                "trigger",
                "waypoint",
                "area"
            ]
        );
        // Faults: a kind there is none of, one named twice, and `for` in
        // a manifest written for an API before it.
        let with = |to: &str| Manifest::parse(&text.replace("for = \"area\"", to)).unwrap_err();
        let e = with("for = \"chest\"");
        assert!(e.contains("is for creature, door,") && e.contains("not \"chest\""), "{e}");
        assert!(with("for = \"creature\"").contains("for creature twice"));
        let e = Manifest::parse(&text.replace("api = \"0.4\"", "api = \"0.3\"")).unwrap_err();
        assert!(e.contains("plugin API 0.4") && e.contains("\"fix-tags\""), "{e}");
    }

    /// API 0.7: a command in a submenu, `menu`, nested at each › (or >),
    /// in every menu it is in; Quick Open names it by the whole
    /// path. A name left empty is refused, and so is `menu` in a manifest
    /// written for an earlier API.
    #[test]
    fn a_command_is_put_in_a_submenu() {
        let text = SAMPLE
            .replace("api = \"0.1\"", "api = \"0.7\"")
            .replace("key = \"Ctrl+Alt+T\"", "key = \"Ctrl+Alt+T\"\nmenu = \" Make ›Crafting \"");
        let m = Manifest::parse(&text).unwrap();
        assert_eq!(m.commands[0].menu, ["Make", "Crafting"]);
        assert_eq!(m.commands[0].path_title(), "Make › Crafting › Fix Creature Tags");
        let plain = Manifest::parse(&text.replace("\nmenu = \" Make ›Crafting \"", "")).unwrap();
        assert!(plain.commands[0].menu.is_empty());
        assert_eq!(plain.commands[0].path_title(), "Fix Creature Tags");
        let ascii = Manifest::parse(&text.replace("Make ›Crafting", "Make > Crafting")).unwrap();
        assert_eq!(ascii.commands[0].menu, ["Make", "Crafting"]);
        for bad in ["Make ›", "› Make", "Make ›› Crafting"] {
            let e = Manifest::parse(&text.replace("Make ›Crafting", bad)).unwrap_err();
            assert!(e.contains("menu names its submenus"), "{bad}: {e}");
        }
        let e = Manifest::parse(&text.replace("api = \"0.7\"", "api = \"0.6\"")).unwrap_err();
        assert!(e.contains("plugin API 0.7") && e.contains("\"fix-tags\""), "{e}");
        let later = Manifest::parse(&text.replace("api = \"0.7\"", "api = \"999.0\"")).unwrap_err();
        assert!(later.contains("999.0"), "{later}");
    }

    /// API 0.5: a command for placed objects alone or blueprints alone,
    /// for tiles, or for a resource of another editor by its type; a kind
    /// of object takes both placed and blueprint.
    #[test]
    fn a_command_is_for_placed_objects_blueprints_tiles_or_a_type() {
        let text = SAMPLE.replace("api = \"0.1\"", "api = \"0.5\"").replace(
            "key = \"Ctrl+Alt+T\"",
            "key = \"Ctrl+Alt+T\"\nfor = \"placed  creature, door blueprint, tile, nss\"",
        );
        let m = Manifest::parse(&text).unwrap();
        let (creature, door) = (ObjectKind::Creature, ObjectKind::Door);
        assert_eq!(
            m.commands[0].targets,
            [
                Target::Placed(creature),
                Target::Blueprint(door),
                Target::Tile,
                Target::Resource(mg_core::ResType::NSS)
            ]
        );
        let names: Vec<String> = m.commands[0].targets.iter().map(|t| t.name()).collect();
        assert_eq!(names, ["placed creature", "door blueprint", "tile", "nss"]);
        // What takes what.
        assert!(Target::Object(creature).takes(Target::Placed(creature)));
        assert!(Target::Object(creature).takes(Target::Blueprint(creature)));
        assert!(Target::Placed(creature).takes(Target::Placed(creature)));
        assert!(!Target::Placed(creature).takes(Target::Blueprint(creature)));
        assert!(!Target::Blueprint(door).takes(Target::Placed(door)));
        assert!(!Target::Object(door).takes(Target::Placed(creature)));
        // Under an earlier API, refused; a store's blueprint is no type's.
        let e = Manifest::parse(&text.replace("api = \"0.5\"", "api = \"0.4\"")).unwrap_err();
        assert!(e.contains("\"placed creature\", which is plugin API 0.5"), "{e}");
        let e = Manifest::parse(&text.replace(", nss", ", utm")).unwrap_err();
        assert!(e.contains("not \"utm\""), "{e}");
    }

    /// API 0.4: settings, each of a kind, with a default and a scope.
    #[test]
    fn a_plugin_declares_its_settings() {
        let text = SAMPLE.replace("api = \"0.1\"", "api = \"0.4\"")
            + r#"
[setting]
id = "prefix"
label = "Team prefix"
scope = "project"
default = "TDOD_"
help = "What tags begin with"

[setting]
id = "max_length"
type = "int"
min = 1
max = 32
default = 32

[setting]
id = "strict"
type = "bool"

[setting]
id = "kinds"
type = "choice"
choices = "both, creatures , placeables"
scope = "user-project"

[setting]
id = "claims"
type = "path"
"#;
        let m = Manifest::parse(&text).unwrap();
        let s = &m.settings;
        assert_eq!(s.len(), 5);
        assert_eq!(
            s[0],
            SettingDecl {
                id: "prefix".into(),
                kind: SettingKind::Text,
                default: SettingValue::Text("TDOD_".into()),
                label: "Team prefix".into(),
                help: "What tags begin with".into(),
                scope: Scope::Project,
            }
        );
        assert_eq!(s[1].kind, SettingKind::Int { min: Some(1), max: Some(32) });
        assert_eq!(
            (&s[1].default, s[1].scope, s[1].shown()),
            (&SettingValue::Int(32), Scope::User, "max_length")
        );
        assert_eq!(s[2].default, SettingValue::Bool(false));
        let choices = vec!["both".to_string(), "creatures".into(), "placeables".into()];
        assert_eq!(s[3].kind, SettingKind::Choice(choices));
        assert_eq!(
            (&s[3].default, s[3].scope),
            (&SettingValue::Text("both".into()), Scope::UserProject)
        );
        assert_eq!((s[4].kind.name(), &s[4].default), ("path", &SettingValue::Text(String::new())));
        // Values held to their kinds.
        assert!(s[1].check(&SettingValue::Int(33)).unwrap_err().contains("most it takes"));
        assert!(s[1].check(&SettingValue::Int(0)).unwrap_err().contains("least it takes"));
        assert_eq!(
            s[1].check(&SettingValue::Text("3".into())).unwrap_err(),
            "\"3\" is not a whole number"
        );
        assert!(
            s[3].check(&SettingValue::Text("doors".into()))
                .unwrap_err()
                .contains("not one of both,")
        );
        assert!(s[2].check(&SettingValue::Bool(true)).is_ok());
        // Faults, each by its line.
        let with = |from: &str, to: &str| Manifest::parse(&text.replace(from, to)).unwrap_err();
        assert!(with("id = \"strict\"", "id = \"Strict\"").contains("lower-case letters"));
        assert!(with("id = \"strict\"", "id = \"set\"").contains("can't be called \"set\""));
        assert!(with("id = \"strict\"", "id = \"prefix\"").contains("a second setting \"prefix\""));
        assert!(with("type = \"bool\"", "type = \"real\"").contains("not \"real\""));
        assert!(with("default = 32", "default = 40").contains("its default: 40 is more"));
        assert!(with("default = 32", "default = many").contains("a whole number, not \"many\""));
        assert!(
            with("type = \"bool\"", "type = \"bool\"\nmin = 1").contains("is bool: it has no min")
        );
        assert!(with("choices = \"both, creatures , placeables\"\n", "").contains("needs choices"));
        assert!(with("scope = \"project\"", "scope = \"team\"").contains("not \"team\""));
        assert!(
            with("type = \"bool\"", "type = \"bool\"\ncolour = 1").contains("no key \"colour\"")
        );
        let e = Manifest::parse(&text.replace("api = \"0.4\"", "api = \"0.3\"")).unwrap_err();
        assert!(e.contains("plugin API 0.4") && e.contains("\"prefix\""), "{e}");
    }

    /// API 0.5: a number with a fraction, a list, a color, text held to a
    /// pattern, and a path that is a folder's.
    #[test]
    fn a_plugin_declares_settings_of_the_kinds_0_5_added() {
        let text = SAMPLE.replace("api = \"0.1\"", "api = \"0.5\"")
            + r##"
[setting]
id = "scale"
type = "float"
min = 0.5
max = 2
default = 1.25

[setting]
id = "kinds"
type = "list"
choices = "creature, placeable, door"
default = "creature, door"

[setting]
id = "words"
type = "list"

[setting]
id = "tint"
type = "color"
default = "#FF8000"

[setting]
id = "prefix"
pattern = "[A-Z]{2,4}_"
default = "KRZ_"

[setting]
id = "out"
type = "path"
pick = "folder"
"##;
        let m = Manifest::parse(&text).unwrap();
        let s = &m.settings;
        assert_eq!(s[0].kind, SettingKind::Float { min: Some(0.5), max: Some(2.0) });
        assert_eq!(s[0].default, SettingValue::Float(1.25));
        assert!(s[0].check(&SettingValue::Float(2.5)).unwrap_err().contains("most it takes"));
        assert_eq!(s[0].coerce(SettingValue::Int(1)), SettingValue::Float(1.0));
        assert!(s[0].check(&SettingValue::Int(1)).is_ok(), "a whole number is a number");
        let kinds = |l: &[&str]| SettingValue::List(l.iter().map(|t| t.to_string()).collect());
        assert_eq!(s[1].default, kinds(&["creature", "door"]));
        assert!(s[1].check(&kinds(&["item"])).unwrap_err().contains("\"item\" is not one of"));
        assert_eq!((s[2].kind.name(), &s[2].default), ("list", &kinds(&[])));
        assert!(s[2].check(&kinds(&["anything", "at all"])).is_ok());
        assert_eq!(s[3].default, SettingValue::Text("#ff8000".into()));
        assert!(s[3].check(&SettingValue::Text("orange".into())).unwrap_err().contains("#rrggbb"));
        assert_eq!(s[4].kind.name(), "string");
        assert!(s[4].check(&SettingValue::Text("AB_".into())).is_ok());
        let e = s[4].check(&SettingValue::Text("xAB_".into())).unwrap_err();
        assert_eq!(e, "\"xAB_\" does not match its pattern, [A-Z]{2,4}_", "the whole of it");
        assert_eq!(s[5].kind, SettingKind::Path { folder: true });
        // Faults.
        let with = |from: &str, to: &str| Manifest::parse(&text.replace(from, to)).unwrap_err();
        assert!(with("default = 1.25", "default = 3").contains("its default: 3 is more"));
        assert!(with("min = 0.5", "min = half").contains("min is a number, not \"half\""));
        assert!(with("default = \"KRZ_\"", "default = \"krz\"").contains("does not match"));
        assert!(with("[A-Z]{2,4}_", "[A-Z").contains("its pattern \"[A-Z\" does not read"));
        assert!(with("default = \"#FF8000\"", "default = \"#FF80\"").contains("not a color"));
        assert!(with("pick = \"folder\"", "pick = \"dir\"").contains("not \"dir\""));
        assert!(with("type = \"color\"", "type = \"color\"\nmin = 1").contains("has no min"));
        // Under an earlier API: refused, with the reason.
        for (kept, what) in
            [("scale", "type = \"float\""), ("prefix", "a pattern"), ("out", "pick = \"folder\"")]
        {
            let only = format!(
                "{}\n[setting]\nid = \"{kept}\"\n{}",
                SAMPLE.replace("api = \"0.1\"", "api = \"0.4\""),
                match kept {
                    "scale" => "type = \"float\"",
                    "prefix" => "pattern = \"[A-Z]+_\"\ndefault = \"A_\"",
                    _ => "type = \"path\"\npick = \"folder\"",
                }
            );
            let e = Manifest::parse(&only).unwrap_err();
            assert!(e.contains(what) && e.contains("plugin API 0.5"), "{e}");
        }
    }

    #[test]
    fn faults_name_the_line() {
        let with = |from: &str, to: &str| Manifest::parse(&SAMPLE.replace(from, to)).unwrap_err();
        assert_eq!(Manifest::parse("").unwrap_err(), "it has no [plugin] section");
        assert!(with("api = \"0.1\"", "api = \"7.0\"").contains("written for plugin API 7.0"));
        assert!(with("license = \"GPL-3.0-or-later\"\n", "").contains("[plugin] needs license"));
        assert!(with("example.tag-conventions", "Example Tags").contains("lower-case letters"));
        assert!(with("hint =", "hnit =").contains("[command] has no key \"hnit\""));
        assert!(
            with("[check]\nid = \"tag-length\"", "[check]\nid = \"tag-case\"")
                .contains("a second check \"tag-case\"")
        );
        assert!(with("severity = \"error\"", "severity = \"fatal\"").contains("not \"fatal\""));
        assert!(with("[command]", "[pane]").contains("no section [pane]"));
        for entry in ["../other.luau", "/etc/passwd", "a\\b.luau", "c:x.luau", "./main.luau"] {
            let text =
                SAMPLE.replace("api = \"0.1\"", &format!("api = \"0.1\"\nentry = {entry:?}"));
            assert!(Manifest::parse(&text).unwrap_err().contains("entry must be"), "{entry}");
        }
    }

    #[test]
    fn one_preview_per_luau_plugin_since_0_18() {
        use ObjectKind::{Creature, Door, Item, Placeable};
        assert_eq!(API, "0.18");
        let base = with_keys("").replace("0.17", "0.18");
        let section = "\n[preview]\nid = \"shape\"\nkinds = \"creature, door,item, placeable\"\n";
        let m = Manifest::parse(&format!("{section}{base}")).unwrap();
        assert_eq!(m.ids("preview"), ["shape"]);
        assert_eq!(m.preview.unwrap().kinds, [Creature, Door, Item, Placeable]);
        assert!(Manifest::parse(SAMPLE).unwrap().preview.is_none());
        for bad in [
            format!("{base}{section}{section}"),
            format!("{base}{section}id = \"other\""),
            format!("{base}{section}kinds = \"door\""),
            format!("{base}{section}refresh = \"edits\""),
            format!("{base}\n[preview]\nid = \"shape\""),
            format!("{base}\n[preview]\nkinds = \"creature\""),
            format!("{base}{section}").replace("shape", "Shape"),
        ] {
            assert!(Manifest::parse(&bad).is_err(), "{bad}");
        }
        for bad in ["", "door, door", "item,", "store", "placed item", "area", "Creature"] {
            let text = format!("{base}{section}").replace("creature, door,item, placeable", bad);
            assert!(Manifest::parse(&text).is_err(), "{bad}");
        }
        let old = format!("{}{section}", with_keys(""));
        assert!(Manifest::parse(&old).unwrap_err().contains("0.18"));
        let program =
            with_keys("runtime = \"external\"\nprogram = \"tool\"").replace("0.17", "0.18");
        assert!(Manifest::parse(&format!("{program}{section}")).unwrap_err().contains("external"));
    }

    /// A plugin of API 0.17 with these keys in its `[plugin]` section.
    fn with_keys(keys: &str) -> String {
        SAMPLE.replace("api = \"0.1\"", &format!("api = \"0.17\"\n{keys}"))
    }

    /// API 0.17: a plugin's code may be a program of its own. Commands,
    /// checks, events and settings are as a script's; `entry` holds the
    /// program, and a plugin without `runtime`, or with "luau", is as before.
    #[test]
    fn a_plugin_runs_a_program_of_its_own() {
        assert!(APIS.contains(&"0.17"));
        assert_eq!(APIS.last(), Some(&API));
        let luau = Manifest::parse(SAMPLE).unwrap();
        assert_eq!((luau.runtime.clone(), luau.is_external()), (Runtime::Luau, false));
        assert_eq!(Runtime::default(), Runtime::Luau);
        for keys in ["", "runtime = \"luau\"", "runtime = \"luau\"\nentry = \"x/main.luau\""] {
            let m = Manifest::parse(&with_keys(keys)).unwrap();
            assert_eq!(m.runtime, Runtime::Luau, "{keys}");
            assert!(!m.is_external());
        }
        let entry = Manifest::parse(&with_keys("entry = \"x/main.luau\"")).unwrap();
        assert_eq!(entry.entry, "x/main.luau");
        // (An empty `entry` is a script plugin's as it always was.)
        assert_eq!(Manifest::parse(&with_keys("entry = \"\"")).unwrap().entry, "main.luau");

        let text = with_keys(
            "runtime = \"external\"\nprogram = \"bin/tool.py\"\ninterpreter = \"python3\"",
        ) + "\n[event]\nid = \"on-open\"\non = \"module-opened\"\n\n[setting]\nid = \"prefix\"\n";
        let m = Manifest::parse(&text).unwrap();
        let python = Some("python3".to_string());
        assert_eq!(m.runtime, Runtime::External { interpreter: python });
        assert!(m.is_external());
        assert_eq!(m.entry, "bin/tool.py");
        assert_eq!((m.commands.len(), m.checks.len()), (1, 2));
        assert_eq!((m.events.len(), m.settings.len()), (1, 1));
        // A program run itself; each name an interpreter may have.
        for program in ["tool", "tool.exe", "a/b/tool-1_2", "x.py", "Tool.PY", "tests.py"] {
            let m = Manifest::parse(&with_keys(&format!(
                "runtime = \"external\"\nprogram = \"{program}\""
            )))
            .unwrap();
            assert_eq!(m.runtime, Runtime::External { interpreter: None }, "{program}");
            assert_eq!(m.entry, program);
        }
        for name in ["python3", "python3.14", "python3.14.2", "node", "sh", "bash", "ruby-3_3.exe"]
        {
            let m = Manifest::parse(&with_keys(&format!(
                "runtime = \"external\"\nprogram = \"t.py\"\ninterpreter = \"{name}\""
            )))
            .unwrap();
            assert_eq!(m.runtime, Runtime::External { interpreter: Some(name.to_string()) });
        }
        // Batch files run with an interpreter that is not one.
        let bat = "runtime = \"external\"\nprogram = \"t.bat\"\ninterpreter = \"python3\"";
        assert_eq!(Manifest::parse(&with_keys(bat)).unwrap().entry, "t.bat");
    }

    #[test]
    fn a_program_plugin_is_refused_where_it_is_unsound() {
        let ext = "runtime = \"external\"";
        let refused = |keys: &str, said: &str| {
            let e = Manifest::parse(&with_keys(keys)).unwrap_err();
            assert!(e.contains(said), "{keys:?}: {e}");
        };
        // Before the API, however it is written.
        for keys in [
            "runtime = \"external\"\nprogram = \"t\"",
            "runtime = \"luau\"",
            "runtime = \"\"",
            "program = \"t.py\"",
            "interpreter = \"python3\"",
        ] {
            let e = Manifest::parse(&with_keys(keys).replace("0.17", "0.16")).unwrap_err();
            assert!(e.contains("plugin API 0.17") && e.contains("\"0.16\""), "{keys}: {e}");
        }
        // The keys that go together, and an empty one is not a missing one.
        refused(ext, "[plugin] needs program");
        refused(&format!("{ext}\nprogram = \"\""), "program is empty");
        refused(&format!("{ext}\nprogram = \"  \""), "program is empty");
        refused(&format!("{ext}\nprogram = \"t\"\ninterpreter = \"\""), "interpreter is empty");
        refused(&format!("{ext}\nprogram = \"t\"\nentry = \"main.luau\""), "not an entry");
        refused(&format!("{ext}\nprogram = \"t\"\nentry = \"\""), "not an entry");
        refused("runtime = \"\"", "not \"\"");
        refused("runtime = \"python\"", "not \"python\"");
        refused("runtime = \"External\"", "not \"External\"");
        refused("runtime = \"luau\"\nprogram = \"t\"", "for runtime = \"external\"");
        refused("runtime = \"luau\"\ninterpreter = \"python3\"", "for runtime = \"external\"");
        refused("runtime = \"luau\"\nprogram = \"\"", "for runtime = \"external\"");
        refused("program = \"t.py\"", "program is for runtime = \"external\"");
        refused("interpreter = \"python3\"", "interpreter is for runtime = \"external\"");
        refused(&format!("{ext}\nruntime = \"luau\"\nprogram = \"t\""), "runtime twice");
        refused(&format!("{ext}\nprogram = \"a\"\nprogram = \"b\""), "program twice");
        refused(
            &format!("{ext}\nprogram = \"a\"\ninterpreter = \"x\"\ninterpreter = \"y\""),
            "twice",
        );
        // Programs.
        let plain = "/bin/tool ../tool a/../tool ./tool a/./tool a//tool a/ tool/ .tool \
            a/.hidden/tool . .. tests/tool.py a/Tests/tool.py a/TESTS c:tool c:/tool a:b \
            //host/share/tool tool. a./b tool.. con a/NUL.txt Aux.py com1 lpt9.exe tool;ls \
            tool$x tool|x tool* a/b? ~tool TOOL~1 -tool a/-b tool.cmd TOOL.BAT a/b.Cmd";
        let tricky = [
            "",
            "\\tool",
            "a\\tool",
            "tool name",
            "caf\u{e9}",
            "t\u{202e}xt",
            "t\u{0}",
            "t\ttab",
            "t\n",
        ];
        for bad in plain.split(' ').chain(tricky) {
            assert!(check_program(bad, false).is_err(), "{bad:?}");
        }
        assert_eq!(check_program(&"a".repeat(201), true), Err("is over 200 characters"));
        assert!(check_interpreter(&"p".repeat(65)).is_err());
        assert_eq!(check_interpreter(&"p".repeat(64)), Ok(()));
        assert_eq!(check_program("tool.py", true), Ok(()));
        assert_eq!(check_program("run.bat", true), Ok(()), "an interpreter may read it");
        for bad in ["a/../tool", "tests/t", "con.txt"] {
            assert!(check_program(bad, true).is_err(), "{bad}");
            refused(
                &format!("{ext}\nprogram = {bad:?}\ninterpreter = \"python3\""),
                "no simple path",
            );
        }
        refused(&format!("{ext}\nprogram = \"t.cmd\""), "a batch file");
        refused(&format!("{ext}\nprogram = \"hid/.t\""), "hidden part");
        // Interpreters: a bare name and nothing more.
        let plain = "/usr/bin/python3 bin/python3 ./python3 .. -python3 -c --version .python3 \
            python3. py;ls py|x py&x py$x py`x` c:py run.bat RUN.CMD cmd CMD.exe \
            command.com con nul.exe com3";
        let tricky = ["", "python3 -u", "python3 x", "py\\x", "py\u{0}", "py\n", "caf\u{e9}"];
        for bad in plain.split(' ').chain(tricky) {
            assert!(check_interpreter(bad).is_err(), "{bad:?}");
        }
        for ok in ["python3", "python3.14", "py", "python.exe", "pypy3_11", "Rscript", "dotnet-4"] {
            assert_eq!(check_interpreter(ok), Ok(()), "{ok}");
        }
        refused(&format!("{ext}\nprogram = \"t.py\"\ninterpreter = \"/usr/bin/python3\""), "bare");
        refused(&format!("{ext}\nprogram = \"t.py\"\ninterpreter = \"python3 -u\""), "bare");
        refused(&format!("{ext}\nprogram = \"t.py\"\ninterpreter = \"run.bat\""), "can't be");
        refused(&format!("{ext}\nprogram = \"t.py\"\ninterpreter = \"cmd\""), "can't be");
        // Only what a script's commands, checks, events and settings are.
        let sections = [
            ("[exporter]\nid = \"x\"\ntitle = \"X\"", "[exporter]"),
            ("[importer]\nid = \"x\"\ntitle = \"X\"", "[importer]"),
            ("[wizard]\nid = \"x\"\ntitle = \"X\"", "[wizard]"),
            ("[panel]\nid = \"x\"\ntitle = \"X\"", "[panel]"),
            ("[layer]\nid = \"x\"\ntitle = \"X\"", "[layer]"),
        ];
        let program = with_keys(&format!("{ext}\nprogram = \"t\""));
        for (section, name) in sections {
            let e = Manifest::parse(&format!("{program}\n{section}\n")).unwrap_err();
            assert!(e.contains(name) && e.contains("runtime = \"external\""), "{name}: {e}");
            // (The same section, in a script plugin of 0.17, is fine.)
            assert!(Manifest::parse(&format!("{}\n{section}\n", with_keys(""))).is_ok(), "{name}");
        }
    }
}
