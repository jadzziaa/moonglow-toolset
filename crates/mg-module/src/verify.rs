//! Module verification (Aurora's Build › Verify passes that need no
//! compiler): references to resources that exist nowhere, and module
//! resources nothing references.

use std::collections::{BTreeSet, HashMap, HashSet};

use mg_core::ResType;
use mg_resman::{ResKey, ResMan, priority};
use mg_rules::ObjectKind;

use crate::Module;
use crate::refs::{Location, RefKind, Reference, references};

/// Which object type a finding belongs to, following Aurora's verify
/// filters (Creatures, Doors, Placeables, Items, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    Module,
    Areas,
    Creatures,
    Doors,
    Encounters,
    Items,
    Placeables,
    Sounds,
    Stores,
    Triggers,
    Waypoints,
    Conversations,
    Scripts,
    Other,
}

impl Category {
    pub const ALL: [Category; 14] = [
        Category::Module,
        Category::Areas,
        Category::Creatures,
        Category::Doors,
        Category::Encounters,
        Category::Items,
        Category::Placeables,
        Category::Sounds,
        Category::Stores,
        Category::Triggers,
        Category::Waypoints,
        Category::Conversations,
        Category::Scripts,
        Category::Other,
    ];

    /// Its id, as Verify leaves it out (`mg verify --skip
    /// references:creatures`, Options › Verify): its name in lower case.
    pub fn id(self) -> String {
        format!("{self:?}").to_ascii_lowercase()
    }

    pub fn from_id(id: &str) -> Option<Category> {
        Category::ALL.into_iter().find(|c| c.id().eq_ignore_ascii_case(id.trim()))
    }

    /// The category of a reference, from its source and path (area
    /// instances belong to their object type).
    pub fn of(r: &Reference) -> Category {
        let list = r.path.gff().and_then(mg_gff::GffPath::first).map_or("", mg_gff::Step::label);
        match r.from.restype {
            ResType::GIT => ObjectKind::from_list(list).map_or(Category::Areas, Category::from),
            t => Category::of_type(t),
        }
    }

    pub fn of_type(t: ResType) -> Category {
        match t {
            ResType::IFO => Category::Module,
            ResType::ARE | ResType::GIT | ResType::GIC => Category::Areas,
            ResType::DLG => Category::Conversations,
            ResType::NSS | ResType::NCS => Category::Scripts,
            t => ObjectKind::from_restype(t).map_or(Category::Other, Category::from),
        }
    }
}

impl From<ObjectKind> for Category {
    /// A type of placed object's or blueprint's category.
    fn from(kind: ObjectKind) -> Category {
        match kind {
            ObjectKind::Creature => Category::Creatures,
            ObjectKind::Door => Category::Doors,
            ObjectKind::Encounter => Category::Encounters,
            ObjectKind::Item => Category::Items,
            ObjectKind::Placeable => Category::Placeables,
            ObjectKind::Sound => Category::Sounds,
            ObjectKind::Store => Category::Stores,
            ObjectKind::Trigger => Category::Triggers,
            ObjectKind::Waypoint => Category::Waypoints,
        }
    }
}

/// A reference nothing satisfies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missing {
    pub reference: Reference,
    pub category: Category,
    /// For scripts: the source exists but not the compiled script, which the
    /// game needs.
    pub uncompiled: bool,
    /// It is there, but only in the player's own content ([`Local`]: the
    /// haks the user's `userpatch.ini` names, the user's `override/`, a
    /// Workshop item): a player without the same has nothing in its place.
    pub only_local: Option<Local>,
    /// For sounds: the type it is there as, which the game does not look
    /// for in the role (a sound kept only as `.bmu`, which Moonglow plays
    /// and the game does not: [`mg_audio::Role::looked_for`]).
    pub found_as: Option<ResType>,
}

/// Content of the user's own, which a module's players have only if they
/// put the same there themselves: what a module may not count on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Local {
    /// A hak the user's `userpatch.ini` names.
    Userpatch,
    /// The user's `override/` folder.
    Override,
    /// A Steam Workshop item the user subscribed to.
    Workshop,
}

impl Local {
    /// The player's own content a resource manager layer holds, by its
    /// priority. (The user's `development/` folder is not counted: it is
    /// where `mg watch` and the builder put the module's own work to try.)
    pub fn of_priority(p: u32) -> Option<Local> {
        match p {
            priority::USERPATCH => Some(Local::Userpatch),
            priority::OVERRIDE => Some(Local::Override),
            priority::WORKSHOP => Some(Local::Workshop),
            _ => None,
        }
    }

    /// Its name in JSON: `userpatch`, `override`, `workshop`.
    pub fn id(self) -> &'static str {
        match self {
            Local::Userpatch => "userpatch",
            Local::Override => "override",
            Local::Workshop => "workshop",
        }
    }

    /// Where it is, for people: "userpatch.ini's haks", "your override
    /// folder", "a Steam Workshop item".
    pub fn place(self) -> &'static str {
        match self {
            Local::Userpatch => "userpatch.ini's haks",
            Local::Override => "your override folder",
            Local::Workshop => "a Steam Workshop item",
        }
    }
}

/// Whether only the player's own content has `key` (not the module, its
/// haks or the game): the highest of it that has it. `None` when the
/// module or another layer has it too, or nothing has.
pub fn only_local(module: &Module, resman: &ResMan, key: &ResKey) -> Option<Local> {
    if module.contains(key) {
        return None;
    }
    let found = Local::of_priority(resman.layers()[resman.find(key)?].priority)?;
    let elsewhere = resman.find_where(key, |l| Local::of_priority(l.priority).is_none());
    elsewhere.is_none().then_some(found)
}

impl Missing {
    /// Whether it breaks the module as it plays: references to scripts,
    /// conversations, areas and the like from areas, placed objects, the
    /// module, conversations and scripts. A blueprint's
    /// matter only once something places it, and an object placed from a
    /// blueprint that is gone keeps working (it holds all it needs), so those
    /// are warnings.
    /// Whether it is an object placed in an area from a blueprint the
    /// module no longer has (nor its haks or the game): common, even in
    /// BioWare's modules, and harmless as it plays; only placing more and
    /// Update Instances need the blueprint.
    pub fn placed_from_gone_blueprint(&self) -> bool {
        let r = &self.reference;
        r.from.restype == ResType::GIT
            && r.path.field() == Some("TemplateResRef")
            && matches!(r.kind, RefKind::Blueprint(_))
    }

    /// What is wrong with it, after its name: "missing", "not compiled",
    /// found only in the player's own content ("only in userpatch.ini's
    /// haks …", "only in your override folder …"), or there only under a
    /// type the game does not look for ("missing (only mg_snd.bmu is there,
    /// …)").
    pub fn what(&self) -> std::borrow::Cow<'static, str> {
        if let (None, Some(t)) = (self.only_local, self.found_as) {
            let name = format!("{}.{}", self.reference.target, t.extension().unwrap_or("?"));
            return format!("missing (only {name} is there, which the game does not look for)")
                .into();
        }
        match self.only_local {
            Some(Local::Userpatch) => {
                "only in userpatch.ini's haks (players without them won't have it)"
            }
            Some(Local::Override) => {
                "only in your override folder (players without the same won't have it)"
            }
            Some(Local::Workshop) => {
                "only in a Steam Workshop item (players not subscribed won't have it)"
            }
            None if self.uncompiled => "not compiled",
            None => "missing",
        }
        .into()
    }

    pub fn is_error(&self) -> bool {
        if self.only_local.is_some() {
            return false;
        }
        let r = &self.reference;
        // A missing sound, portrait or movie leaves silence or a blank.
        if matches!(r.kind, RefKind::Sound | RefKind::Portrait | RefKind::Movie) {
            return false;
        }
        match r.from.restype {
            ResType::GIT => r.path.field() != Some("TemplateResRef"),
            ResType::ARE | ResType::IFO | ResType::DLG | ResType::NSS => true,
            _ => false,
        }
    }
}

/// What Verify checks a module by: what [`run`] is given, by the window
/// (Build › Verify Module) and by `mg verify` alike.
pub struct Verify<'a> {
    /// The module the custom content's checks look at.
    pub module: &'a Module,
    /// The module its references are looked for in, where that is another:
    /// a copy with a project's scripts compiled
    /// ([`crate::build::compiled_for_checks`]: its compiled scripts are
    /// build output, and a source that compiles satisfies a reference).
    pub compiled: Option<&'a Module>,
    /// The game data, the module's haks and the module layered in.
    pub resman: &'a ResMan,
    /// How many strings the talk tables have.
    pub tlk: crate::doctor::TalkTables,
    /// The module's custom talk table, where it was found: the lines
    /// typed text takes are held to it.
    pub custom_tlk: Option<&'a mg_tlk::Tlk>,
    /// The game's codepage: the tables' text is read in it.
    pub codepage: mg_core::Codepage,
    /// A palette's name as the palette shows it (a talk-table string
    /// looked up).
    pub palette_name: &'a dyn Fn(&crate::palette::PaletteName) -> String,
    /// What is left out: not checked where that can be told beforehand.
    pub skip: &'a crate::doctor::Skip,
    /// Where the shader programs that compiled and what was found of the
    /// haks' models are kept between runs.
    pub cache: Option<&'a crate::doctor::Cache>,
    /// The references of the module they are looked for in, where the
    /// caller gathered them already (for the unused resources too:
    /// [`module_references`]); else they are gathered here.
    pub references: Option<Vec<Reference>>,
}

impl std::fmt::Debug for Verify<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Verify").field("tlk", &self.tlk).finish_non_exhaustive()
    }
}

/// Verify, put together once for every tool that runs it: the references
/// nothing satisfies ([`missing_of`]), then the custom content's problems
/// in the order they are reported in (the doctor's
/// [`crate::doctor::examine_groups`], the lines typed text takes, the
/// walkmesh bake's rules and rows, the palettes' groupings), each part
/// timed. A group left out is not run. What a caller adds of its own (the
/// plugins' findings) goes after these, and [`crate::doctor::Skip::leave_out`]
/// is its to call once it has: it takes out what could not be told
/// beforehand.
///
/// `step` is told each part as it starts ("Looking for what is missing",
/// "Checking the custom content") and says whether to go on: `None` where
/// it said no.
pub fn run(
    asked: Verify<'_>,
    timings: &mut crate::doctor::Timings,
    step: &mut dyn FnMut(&str) -> bool,
) -> Option<(Vec<Missing>, Vec<crate::doctor::Finding>)> {
    use crate::doctor::{self, Group};
    let Verify { module, resman, skip, .. } = asked;
    let missing = match skip.group(Group::References) {
        true => Vec::new(),
        false => {
            if !step("Looking for what is missing") {
                return None;
            }
            let of = asked.compiled.unwrap_or(module);
            let references = match asked.references {
                Some(references) => references,
                None => timings.time("the module's references", || module_references(of)),
            };
            timings.time("missing references", || missing_of(of, resman, references))
        }
    };
    if !step("Checking the custom content") {
        return None;
    }
    let mut findings =
        doctor::examine_groups(module, resman, asked.tlk, skip, timings, asked.cache);
    // (The lines typed text takes, held to the table.)
    findings.extend(doctor::talk_range(module, asked.custom_tlk, skip));
    // (The walkmesh bake's rules, rows and leftovers.)
    findings.extend(doctor::bake(module, resman, asked.codepage, skip));
    // (The objects placed from the game's blueprints, where the project
    // hides them.)
    findings.extend(
        timings.time("stock blueprints", || doctor::stock_blueprints(module, resman, skip)),
    );
    // (The palettes' groupings, held to the palettes.)
    findings.extend(timings.time("palette groupings", || {
        doctor::palette_groups(module, resman, asked.palette_name, skip)
    }));
    Some((missing, findings))
}

/// Every reference in the module, in its resources' order: each resource
/// read on a core of its own.
pub fn module_references(module: &Module) -> Vec<Reference> {
    use rayon::prelude::*;
    let keys: Vec<&ResKey> = module.keys().collect();
    let of_each: Vec<Vec<Reference>> =
        keys.par_iter().map(|k| references(**k, module.get(k).unwrap_or_default())).collect();
    of_each.into_iter().flatten().collect()
}

/// References that neither the module nor `resman` (the game, haks, and
/// usually the module layer too) can satisfy. Scripts need their compiled
/// form; one with only a source is reported as uncompiled. A reference
/// only the player's own content satisfies ([`Local`]: userpatch.ini's
/// haks, `override/`, a Workshop item) is reported too, as such (a
/// warning).
pub fn missing(module: &Module, resman: &ResMan) -> Vec<Missing> {
    missing_of(module, resman, module_references(module))
}

/// [`missing`] among the module's references already gathered
/// ([`module_references`]: every GFF read; [`unused_of`] takes them too).
pub fn missing_of(module: &Module, resman: &ResMan, references: Vec<Reference>) -> Vec<Missing> {
    let has = |k: &ResKey| module.contains(k) || resman.contains(k);
    // Found, but only in the player's own content (userpatch.ini's haks,
    // override/, a Workshop item: not the module's): nothing else in the
    // stack has it.
    let local = resman.layers().iter().any(|l| Local::of_priority(l.priority).is_some());
    let only_local = |k: &ResKey| if local { only_local(module, resman, k) } else { None };
    // What is wrong with a name of a kind, if anything (whether it is not
    // compiled, and where alone it is found): the same for every reference
    // to it, so each is looked for in the layers once, however many
    // creatures name the script (a quarter of a million placed creatures
    // each name the same dozen default scripts, found under every hak).
    type Wrong = Option<(bool, Option<Local>, Option<ResType>)>;
    let verdict = |kind: RefKind, target: mg_core::ResRef| -> Wrong {
        let candidates = kind.candidates(target);
        // The game runs compiled scripts; a source alone does not satisfy a
        // script reference (but is reported as uncompiled, not missing).
        let satisfying: Vec<&ResKey> = match kind {
            RefKind::Script => {
                candidates.iter().filter(|k| k.restype == ResType::NCS && has(k)).collect()
            }
            _ => candidates.iter().filter(|k| has(k)).collect(),
        };
        // (Of several that would do, each only the player's own: the first's
        // place is said.)
        let locals: Vec<Option<Local>> = satisfying.iter().map(|k| only_local(k)).collect();
        let local_only =
            if !locals.is_empty() && locals.iter().all(Option::is_some) { locals[0] } else { None };
        if kind.types().is_empty() || (!satisfying.is_empty() && local_only.is_none()) {
            return None;
        }
        let uncompiled = local_only.is_none()
            && kind == RefKind::Script
            && candidates.iter().any(|k| k.restype == ResType::NSS && has(k));
        // A sound there only under a type the game doesn't look for in
        // its role, which Moonglow plays: said, as a sound kept only as
        // `.bmu` is no sound in the game.
        let found_as = match (kind, satisfying.is_empty()) {
            (RefKind::Sound, true) => (mg_audio::Role::Placed.lookup().into_iter())
                .filter(|t| !kind.types().contains(t))
                .find(|t| has(&ResKey::new(target, *t))),
            _ => None,
        };
        Some((uncompiled, local_only, found_as))
    };
    let mut verdicts: HashMap<(RefKind, mg_core::ResRef), Wrong> = HashMap::new();
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for r in references {
        let found = verdicts.entry((r.kind, r.target)).or_insert_with(|| verdict(r.kind, r.target));
        let Some((uncompiled, local_only, found_as)) = *found else { continue };
        // Each missing target once per referencing resource (a dialog may
        // use the same script on hundreds of nodes).
        if !seen.insert((r.from, r.kind, r.target)) {
            continue;
        }
        out.push(Missing {
            category: Category::of(&r),
            reference: r,
            uncompiled,
            only_local: local_only,
            found_as,
        });
    }
    out
}

/// Which of a script's two files the module has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ScriptFiles {
    /// Its source (`.nss`) and its compiled script (`.ncs`).
    Both,
    /// Its compiled script alone.
    CompiledOnly,
    /// Its source alone.
    SourceOnly,
}

impl ScriptFiles {
    /// What the report says of it.
    pub fn words(self) -> &'static str {
        match self {
            ScriptFiles::Both => "source and compiled",
            ScriptFiles::CompiledOnly => "compiled only (no source)",
            ScriptFiles::SourceOnly => "source only (not compiled)",
        }
    }

    /// Its name in `mg verify --json`: `both`, `compiled`, `source`.
    pub fn id(self) -> &'static str {
        match self {
            ScriptFiles::Both => "both",
            ScriptFiles::CompiledOnly => "compiled",
            ScriptFiles::SourceOnly => "source",
        }
    }
}

/// A resource of the module that nothing uses: a blueprint, a
/// conversation, or a script, once for its source and its compiled
/// script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Unused {
    /// The resource: of a script, its source where the module has it,
    /// else its compiled script.
    pub key: ResKey,
    /// Of a script, which of its files the module has.
    pub script: Option<ScriptFiles>,
}

impl Unused {
    /// The module's files of it (a script's source and compiled script).
    pub fn files(&self) -> Vec<ResKey> {
        let r = self.key.resref;
        match self.script {
            Some(ScriptFiles::Both) => {
                vec![ResKey::new(r, ResType::NSS), ResKey::new(r, ResType::NCS)]
            }
            _ => vec![self.key],
        }
    }
}

impl std::fmt::Display for Unused {
    /// `name.nss (source and compiled)`, `name.utc`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.script {
            Some(s) => write!(f, "{} ({})", self.key, s.words()),
            None => write!(f, "{}", self.key),
        }
    }
}

/// The scripts the game's tables name in the columns the engine runs a
/// script from ([`crate::doctor::SCRIPT_COLUMNS`]: a spell's impact
/// script, an area of effect's, a state's, a trap's, a disease's and a
/// poison's), each table as the module sees it (`table`: its own and its
/// haks' over the game's): references from the table (`spells.2da`) at
/// `row 12, ImpactScript`.
pub fn table_scripts(table: &crate::doctor::TableOf) -> Vec<Reference> {
    let mut out = Vec::new();
    let mut tables: Vec<&str> = crate::doctor::SCRIPT_COLUMNS.iter().map(|(t, _)| *t).collect();
    tables.dedup();
    for name in tables {
        let (Some(t), Some(from)) = (table(name), ResKey::parse(name, ResType::TWODA)) else {
            continue;
        };
        let columns = crate::doctor::SCRIPT_COLUMNS.iter().filter(|(n, _)| *n == name);
        for (_, column) in columns {
            for row in 0..t.len() {
                let Some(cell) = t.get(row, column) else { continue };
                let Ok(target) = mg_core::ResRef::from_str(cell.trim()) else { continue };
                if target.is_empty() {
                    continue;
                }
                let path = Location::Cell { row, column: column.to_string() };
                out.push(Reference { from, path, kind: RefKind::Script, target });
            }
        }
    }
    out
}

/// [`table_scripts`] of the tables `rm` finds (the game's, under the haks
/// and the module where those are stacked on it).
pub fn table_scripts_in(rm: &ResMan) -> Vec<Reference> {
    let read = |name: &str| {
        let data = rm.get(&ResKey::parse(name, ResType::TWODA)?).ok()?;
        mg_2da::TwoDa::parse(&data, mg_core::Codepage::default()).ok().map(std::sync::Arc::new)
    };
    table_scripts(&read)
}

/// The scripts the module's own 2DAs name in the columns their
/// descriptions say hold a script's name (`kind = "script"` in
/// `name.2da.toml`: a table of the module's that a script reads with
/// `Get2DAString` and runs with `ExecuteScript`). A description's lists
/// of a script's constants read the module's script, else the one `rm`
/// finds (the game's `nwscript`).
pub fn described_scripts(module: &Module, rm: Option<&ResMan>) -> Vec<Reference> {
    let mut out = Vec::new();
    let mut keys: Vec<ResKey> = module.keys_of(ResType::TWODA).copied().collect();
    keys.sort();
    for key in keys {
        let columns = described_script_columns(module, rm, &key, false);
        if columns.is_empty() {
            continue;
        }
        let data = module.get(&key).unwrap_or_default();
        let Ok(t) = mg_2da::TwoDa::parse(data, mg_core::Codepage::default()) else { continue };
        for column in &columns {
            for row in 0..t.len() {
                let Some(cell) = t.get(row, column) else { continue };
                let Ok(target) = mg_core::ResRef::from_str(cell.trim()) else { continue };
                if !target.is_empty() {
                    let path = Location::Cell { row, column: column.to_string() };
                    out.push(Reference { from: key, path, kind: RefKind::Script, target });
                }
            }
        }
    }
    out
}

/// The columns of one of the module's own tables that its description
/// says hold a script's name (`kind = "script"`), in the description's
/// order; none where it has no description that reads. With `lenient` (a
/// rename, which has the module alone) a column that can't be read, as
/// one whose list is the game's script's constants, is left out and the
/// rest are read.
fn described_script_columns(
    module: &Module,
    rm: Option<&ResMan>,
    key: &ResKey,
    lenient: bool,
) -> Vec<String> {
    use crate::table_desc::{Description, Kind, description_in_module};
    let Some(text) =
        description_in_module(module, key).and_then(|p| std::fs::read_to_string(p).ok())
    else {
        return Vec::new();
    };
    let script = |name: &str| {
        let k = ResKey::parse(name, ResType::NSS)?;
        module
            .get(&k)
            .map(<[u8]>::to_vec)
            .or_else(|| rm.and_then(|rm| rm.get(&k).ok()).map(|d| d.into_owned()))
    };
    let read = match lenient {
        false => Description::parse(&text, &script),
        true => Description::read(&text, &script),
    };
    let Ok(d) = read else { return Vec::new() };
    let named = d.columns.iter().filter(|(_, c)| c.kind == Kind::Script);
    named.map(|(column, _)| column.to_string()).collect()
}

/// The columns of one of the module's own tables whose cells name a
/// script: those the game runs one from where it is one of the game's
/// tables ([`crate::doctor::SCRIPT_COLUMNS`]), and those its description
/// says hold one ([`described_scripts`]). What Find References lists of
/// the table, and what a rename of a script rewrites in it.
pub fn script_columns(module: &Module, key: &ResKey) -> Vec<String> {
    let name = key.resref.to_string().to_ascii_lowercase();
    let game = crate::doctor::SCRIPT_COLUMNS.iter().filter(|(t, _)| *t == name);
    let mut out: Vec<String> = game.map(|(_, column)| column.to_string()).collect();
    for column in described_script_columns(module, None, key, true) {
        if !out.iter().any(|c| c.eq_ignore_ascii_case(&column)) {
            out.push(column);
        }
    }
    out
}

const STRING_REF_KINDS: [RefKind; 11] = {
    let mut kinds = [RefKind::Script; 11];
    kinds[1] = RefKind::Conversation;
    let mut i = 0;
    while i < 9 {
        kinds[i + 2] = RefKind::Blueprint(ObjectKind::ALL[i].restype());
        i += 1;
    }
    kinds
};

const STRING_REF_TYPES: [ResType; 11] = {
    let mut types = [ResType::NSS; 11];
    types[1] = ResType::DLG;
    let mut i = 0;
    while i < 9 {
        types[i + 2] = ObjectKind::ALL[i].restype();
        i += 1;
    }
    types
};

fn module_script_strings(module: &Module) -> Vec<(mg_core::ResRef, Vec<mg_core::ResRef>)> {
    use rayon::prelude::*;
    let keys: Vec<ResKey> = module.keys_of(ResType::NSS).copied().collect();
    keys.par_iter()
        .map(|k| (k.resref, crate::refs::script_strings(module.get(k).unwrap_or_default())))
        .collect()
}

/// What a script's strings may name, as references (`string`): a
/// script, a conversation, a blueprint of any type.
fn string_references(from: ResKey, source: &[u8]) -> Vec<Reference> {
    let strings = crate::refs::script_strings(source);
    let mut out = Vec::with_capacity(strings.len() * STRING_REF_KINDS.len());
    for target in strings {
        if target == from.resref {
            continue;
        }
        for kind in STRING_REF_KINDS {
            out.push(Reference { from, path: Location::String, kind, target });
        }
    }
    out
}

/// What the module reaches outside it names, however far: a conversation
/// of a hak that a placed creature has, or a hak's blueprint a string in
/// a script spells (`CreateObject`), and the scripts, conversations and
/// blueprints those name in turn (`rm`: the game, the haks and the module
/// stacked). Kingmaker keeps its conversations and blueprints in its hak,
/// and they run the module's scripts.
fn outside_references_with_strings(
    module: &Module,
    references: &[Reference],
    rm: &ResMan,
    script_strings: &[(mg_core::ResRef, Vec<mg_core::ResRef>)],
) -> Vec<Reference> {
    let mut seen: HashSet<ResKey> = HashSet::new();
    let mut queue: Vec<ResKey> = Vec::new();
    let reach = |refs: &[Reference], seen: &mut HashSet<ResKey>, queue: &mut Vec<ResKey>| {
        for r in refs {
            r.each_candidate(|k| {
                let followed = k.restype.is_gff() || k.restype == ResType::NSS;
                if followed && !module.contains(&k) && seen.insert(k) && rm.contains(&k) {
                    queue.push(k);
                }
            });
        }
    };
    reach(references, &mut seen, &mut queue);
    let mut unique_targets: HashSet<mg_core::ResRef> = HashSet::new();
    for (from, strings) in script_strings {
        for &target in strings {
            if target != *from {
                unique_targets.insert(target);
            }
        }
    }
    for target in unique_targets {
        for t in STRING_REF_TYPES {
            let k = ResKey::new(target, t);
            if !module.contains(&k) && seen.insert(k) && rm.contains(&k) {
                queue.push(k);
            }
        }
    }
    let mut out = Vec::new();
    while let Some(k) = queue.pop() {
        let Ok(data) = rm.get(&k) else { continue };
        let mut found = crate::refs::references(k, &data);
        if k.restype == ResType::NSS {
            found.extend(string_references(k, &data));
        }
        reach(&found, &mut seen, &mut queue);
        out.extend(found);
    }
    out
}

/// What counts as a use of the module's resources beside what the module
/// names ([`unused_of`]'s `also`): the scripts the game's tables run
/// ([`table_scripts_in`]), those the module's described tables name
/// ([`described_scripts`]) and what the module reaches outside it names
/// (`outside_references_with_strings`), by `rm` (the game, the haks and the module
/// stacked).
pub fn also_used(module: &Module, references: &[Reference], rm: &ResMan) -> Vec<Reference> {
    let script_strings = module_script_strings(module);
    also_used_with_strings(module, references, rm, &script_strings)
}

fn also_used_with_strings(
    module: &Module,
    references: &[Reference],
    rm: &ResMan,
    script_strings: &[(mg_core::ResRef, Vec<mg_core::ResRef>)],
) -> Vec<Reference> {
    let mut also = table_scripts_in(rm);
    also.extend(described_scripts(module, Some(rm)));
    // (From the scripts the tables run too: the game's Dirge, x0_s0_dirge,
    // names its area of effect's scripts, x0_s0_dirgeen...)
    let from: Vec<Reference> = references.iter().chain(&also).cloned().collect();
    also.extend(outside_references_with_strings(module, &from, rm, script_strings));
    also
}

/// Computes `also_used` and `unused_of` in a single pass, scanning `.nss`
/// string literals once in parallel across cores.
pub fn unused_in(module: &Module, references: &[Reference], rm: &ResMan) -> Vec<Unused> {
    let script_strings = module_script_strings(module);
    let also = also_used_with_strings(module, references, rm, &script_strings);
    unused_of_with_strings(module, references, &also, &script_strings)
}

/// Module resources of the given kinds that nothing in the module
/// references: blueprints, conversations and scripts (a compiled script
/// and its source are one script). One is used when a field names it, a
/// script `#include`s it, a string in a script spells its name (whatever
/// the string is passed to: `ExecuteScript("x")`, `SetEventScript`,
/// `CreateObject`...; a script's own name in it doesn't count) or the
/// module's project file counts it as used (`[used]`). A name made as the
/// script runs (`"ai_" + sMode`) is not seen. (Without the game's tables:
/// [`unused_of`] takes the scripts they run.)
pub fn unused(module: &Module) -> Vec<Unused> {
    unused_of(module, &module_references(module), &[])
}

/// [`unused`] by the module's references already gathered, and with the
/// scripts the game's tables run as the module sees them
/// ([`table_scripts`]) counted as used.
pub fn unused_of(module: &Module, references: &[Reference], tables: &[Reference]) -> Vec<Unused> {
    let script_strings = module_script_strings(module);
    unused_of_with_strings(module, references, tables, &script_strings)
}

fn unused_of_with_strings(
    module: &Module,
    references: &[Reference],
    tables: &[Reference],
    script_strings: &[(mg_core::ResRef, Vec<mg_core::ResRef>)],
) -> Vec<Unused> {
    let mut used: HashSet<(mg_core::ResRef, ResType)> = HashSet::new();
    for r in references.iter().chain(tables) {
        r.each_candidate(|k| {
            used.insert((k.resref, k.restype));
        });
    }
    let checked = [
        ResType::UTC,
        ResType::UTD,
        ResType::UTE,
        ResType::UTI,
        ResType::UTM,
        ResType::UTP,
        ResType::UTS,
        ResType::UTT,
        ResType::UTW,
        ResType::DLG,
        ResType::NSS,
        ResType::NCS,
    ];
    // A script's strings that spell a name: another script's
    // (`ExecuteScript("x")`; not its own, as a script naming itself runs
    // only once something else runs it), a blueprint's (`CreateObject`), a
    // conversation's.
    let names: HashSet<mg_core::ResRef> =
        module.keys().filter(|k| checked.contains(&k.restype)).map(|k| k.resref).collect();
    for (from, strings) in script_strings {
        for &name in strings {
            if !names.contains(&name) {
                continue;
            }
            for t in checked {
                if name != *from || !matches!(t, ResType::NSS | ResType::NCS) {
                    used.insert((name, t));
                }
            }
        }
    }
    let marked = &module.project_file.used;
    let mut out = BTreeSet::new();
    for k in module.keys().filter(|k| checked.contains(&k.restype)) {
        let script = matches!(k.restype, ResType::NSS | ResType::NCS);
        let is_used = if script {
            used.contains(&(k.resref, ResType::NCS)) || used.contains(&(k.resref, ResType::NSS))
        } else {
            used.contains(&(k.resref, k.restype))
        };
        if is_used || marked.marking(k.resref, k.restype).is_some() {
            continue;
        }
        if !script {
            out.insert(Unused { key: *k, script: None });
            continue;
        }
        // A script once: by its source where there is one.
        let source = ResKey::new(k.resref, ResType::NSS);
        let compiled = ResKey::new(k.resref, ResType::NCS);
        let files = match (module.contains(&source), module.contains(&compiled)) {
            (true, true) => ScriptFiles::Both,
            (true, false) => ScriptFiles::SourceOnly,
            _ => ScriptFiles::CompiledOnly,
        };
        let key = if files == ScriptFiles::CompiledOnly { compiled } else { source };
        out.insert(Unused { key, script: Some(files) });
    }
    out.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use mg_core::ResRef;
    use mg_gff::Gff;
    use mg_resman::{LayerClass, MemContainer, priority};
    use mg_schema::{StructExt, git, ifo};

    use super::*;

    #[test]
    fn a_placed_object_is_in_its_blueprints_category() {
        for k in ObjectKind::ALL {
            let r = Reference {
                from: ResKey::parse("area1", ResType::GIT).unwrap(),
                path: Location::Gff(mg_gff::GffPath::root().item(k.list(), 2).field("OnClick")),
                kind: RefKind::Script,
                target: rr("x"),
            };
            assert_eq!(Category::of(&r), Category::of_type(k.restype()), "{k:?}");
            assert_eq!(format!("{:?}", Category::from(k)), k.label(), "as Aurora's filters");
        }
        let area = Reference {
            from: ResKey::parse("area1", ResType::GIT).unwrap(),
            path: Location::Gff(mg_gff::GffPath::root().field("AreaProperties").field("MusicDay")),
            kind: RefKind::Script,
            target: rr("x"),
        };
        assert_eq!(Category::of(&area), Category::Areas);
        assert_eq!(Category::of_type(ResType::NCS), Category::Scripts);
        assert_eq!(Category::of_type(ResType::TWODA), Category::Other);
    }

    fn rr(s: &str) -> ResRef {
        ResRef::from_str(s).unwrap()
    }

    fn key(s: &str, t: ResType) -> ResKey {
        ResKey::new(rr(s), t)
    }

    #[test]
    fn missing_and_unused() {
        let mut m = Module::new();
        let mut ifo = Gff::new(*b"IFO ");
        ifo.root.write(&ifo::MOD_ON_MOD_LOAD, rr("base_script"));
        ifo.root.write(&ifo::MOD_ON_HEARTBEAT, rr("nowhere"));
        ifo.root.write(&ifo::MOD_ON_CLIENT_ENTR, rr("src_only"));
        m.set_info(&ifo).unwrap();
        let mut g = Gff::new(*b"GIT ");
        let mut c = git::CREATURE_LIST.new_item();
        c.write(&git::creature_list::TEMPLATE_RES_REF, rr("used_bp"));
        c.write(&git::creature_list::CONVERSATION, rr("gone_dlg"));
        g.root.items_mut(&git::CREATURE_LIST).push(c);
        m.set_gff(key("area1", ResType::GIT), &g).unwrap();
        for (n, t) in [
            ("used_bp", ResType::UTC),
            ("spare_bp", ResType::UTC),
            ("src_only", ResType::NSS),
            ("lonely", ResType::NCS),
        ] {
            m.set(key(n, t), Vec::new());
        }
        let mut base = MemContainer::new();
        base.insert(key("base_script", ResType::NCS), Vec::new());
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, base);

        let miss = missing(&m, &rm);
        let got: Vec<(String, Category, bool)> = miss
            .iter()
            .map(|m| (m.reference.target.to_string(), m.category, m.uncompiled))
            .collect();
        assert_eq!(
            got,
            [
                ("nowhere".into(), Category::Module, false),
                ("src_only".into(), Category::Module, true),
                ("gone_dlg".into(), Category::Creatures, false),
            ]
        );
        let unused: Vec<String> = unused(&m).iter().map(|k| k.to_string()).collect();
        assert_eq!(unused, ["lonely.ncs (compiled only (no source))", "spare_bp.utc"]);
    }

    /// A name many references share is looked for once and said for each
    /// resource that names it, once: missing, not compiled, found only in
    /// the player's own content, or fine (the review's V12: each of a
    /// world's millions of references walked every layer again).
    #[test]
    fn a_name_many_references_share_is_said_once_a_resource() {
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        for area in ["area1", "area2"] {
            let mut g = Gff::new(*b"GIT ");
            for _ in 0..3 {
                let mut c = git::CREATURE_LIST.new_item();
                c.write(&git::creature_list::SCRIPT_SPAWN, rr("nowhere"));
                c.write(&git::creature_list::SCRIPT_HEARTBEAT, rr("src_only"));
                c.write(&git::creature_list::SCRIPT_DEATH, rr("base_script"));
                c.write(&git::creature_list::SCRIPT_ATTACKED, rr("mine_only"));
                g.root.items_mut(&git::CREATURE_LIST).push(c);
            }
            m.set_gff(key(area, ResType::GIT), &g).unwrap();
        }
        m.set(key("src_only", ResType::NSS), Vec::new());
        let (mut base, mut mine) = (MemContainer::new(), MemContainer::new());
        base.insert(key("base_script", ResType::NCS), Vec::new());
        mine.insert(key("mine_only", ResType::NCS), Vec::new());
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, base);
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, mine);
        let refs = module_references(&m);
        assert_eq!(refs.len(), 24);
        let mut got: Vec<(String, String, bool, Option<Local>)> = missing_of(&m, &rm, refs)
            .iter()
            .map(|x| {
                let r = &x.reference;
                (r.from.to_string(), r.target.to_string(), x.uncompiled, x.only_local)
            })
            .collect();
        got.sort();
        let of = |area: &str| {
            [
                (format!("{area}.git"), "mine_only".to_string(), false, Some(Local::Override)),
                (format!("{area}.git"), "nowhere".to_string(), false, None),
                (format!("{area}.git"), "src_only".to_string(), true, None),
            ]
        };
        assert_eq!(got, [of("area1"), of("area2")].concat());
    }

    /// A script is said once, with the files the module has of it.
    #[test]
    fn a_script_is_one_line_with_its_files() {
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        for (n, t) in [
            ("both", ResType::NSS),
            ("both", ResType::NCS),
            ("compiled", ResType::NCS),
            ("source", ResType::NSS),
        ] {
            m.set(key(n, t), b"void main() {}".to_vec());
        }
        let got: Vec<(String, Option<ScriptFiles>)> =
            unused(&m).iter().map(|u| (u.key.to_string(), u.script)).collect();
        assert_eq!(
            got,
            [
                ("both.nss".into(), Some(ScriptFiles::Both)),
                ("compiled.ncs".into(), Some(ScriptFiles::CompiledOnly)),
                ("source.nss".into(), Some(ScriptFiles::SourceOnly)),
            ]
        );
        let u = unused(&m);
        assert_eq!(u[0].to_string(), "both.nss (source and compiled)");
        assert_eq!(u[0].files(), [key("both", ResType::NSS), key("both", ResType::NCS)]);
        assert_eq!(u[1].to_string(), "compiled.ncs (compiled only (no source))");
        assert_eq!(u[2].to_string(), "source.nss (source only (not compiled))");
    }

    fn table(text: &str) -> Vec<u8> {
        text.replace('\n', "\r\n").into_bytes()
    }

    /// A script the game runs from a table (a spell's, an area of
    /// effect's, a state's...) is used, by the table the module sees: the
    /// module's own over its haks' over the game's.
    #[test]
    fn a_script_a_table_runs_is_used_by_the_table_the_module_sees() {
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        for n in ["sp_fire", "sp_old", "sp_new", "aoe_in", "aoe_hb", "st_fear", "lonely"] {
            m.set(key(n, ResType::NCS), Vec::new());
        }
        // The game's: two spells and a state.
        let mut base = MemContainer::new();
        base.insert(
            key("spells", ResType::TWODA),
            table(
                "2DA V2.0\n\n   Label   ImpactScript\n0  Fire  sp_fire\n1  Old   sp_old\n2  None  ****\n",
            ),
        );
        base.insert(
            key("statescripts", ResType::TWODA),
            table("2DA V2.0\n\n   STATENAME  SCRIPTNAME\n0  Normal  ****\n1  Fear  ST_FEAR\n"),
        );
        // A hak's areas of effect.
        let mut hak = MemContainer::new();
        hak.insert(
            key("vfx_persistent", ResType::TWODA),
            table(
                "2DA V2.0\n\n   LABEL  ONENTER  ONEXIT  HEARTBEAT\n0  Cloud  aoe_in  ****  aoe_hb\n",
            ),
        );
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, base);
        rm.add(priority::HAK, "hak:x", LayerClass::Erf, hak);
        let names = |rm: &ResMan, m: &Module| -> Vec<String> {
            let refs = module_references(m);
            let tables = table_scripts_in(rm);
            unused_of(m, &refs, &tables).iter().map(|u| u.key.resref.to_string()).collect()
        };
        assert_eq!(names(&rm, &m), ["lonely", "sp_new"]);
        // The module's own spells.2da, which the game reads in place of
        // its own: sp_old is no spell's now.
        m.set(
            key("spells", ResType::TWODA),
            table("2DA V2.0\n\n   Label   ImpactScript\n0  Fire  sp_fire\n1  New   sp_new\n"),
        );
        rm.add(priority::MODULE, "module", LayerClass::Erf, m.container());
        assert_eq!(names(&rm, &m), ["lonely", "sp_old"]);
        // Where: the table and its cell.
        let fear = table_scripts_in(&rm).into_iter().find(|r| r.target == rr("st_fear")).unwrap();
        assert_eq!(
            (fear.from, fear.path.to_string().as_str()),
            (key("statescripts", ResType::TWODA), "row 1, SCRIPTNAME")
        );
        // Without the tables, they are unused.
        assert_eq!(unused(&m).len(), 7);
    }

    /// A string in a script that spells another script's name uses it,
    /// whatever it is passed to; one naming itself doesn't, nor a comment.
    #[test]
    fn a_script_s_string_naming_a_script_uses_it() {
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        let src =
            b"// \"in_comment\"\nvoid main() {\n  ExecuteScript(\"Run_Me\", OBJECT_SELF);\n  \
                    SetLocalString(OBJECT_SELF, \"next\", \"later\");\n  \
                    DelayCommand(1.0, ExecuteScript(\"caller\", OBJECT_SELF));\n  \
                    ExecuteScript(\"ai_\" + \"x\", OBJECT_SELF);\n  \
                    CreateObject(OBJECT_TYPE_CREATURE, \"orc_b\", GetLocation(OBJECT_SELF));\n  \
                    ExecuteScriptChunk(\"ExecuteScript(\\\"in_chunk\\\", OBJECT_SELF);\");\n}\n";
        m.set(key("caller", ResType::NSS), src.to_vec());
        for n in ["run_me", "later", "in_comment", "ai_x", "in_chunk"] {
            m.set(key(n, ResType::NCS), Vec::new());
        }
        m.set(key("orc_b", ResType::UTC), Vec::new());
        m.set(key("orc_c", ResType::UTC), Vec::new());
        let names: Vec<String> = unused(&m).iter().map(|u| u.key.resref.to_string()).collect();
        // (caller names itself; a name made as it runs isn't seen.)
        assert_eq!(names, ["ai_x", "caller", "in_comment", "orc_c"]);
    }

    /// What the module reaches in its haks names is used: a hak's
    /// conversation a placed creature has, and a hak's blueprint a string
    /// creates, and their scripts (Kingmaker keeps its conversations and
    /// blueprints in its hak).
    #[test]
    fn what_the_module_reaches_in_its_haks_names_is_used() {
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        let mut g = Gff::new(*b"GIT ");
        let mut c = git::CREATURE_LIST.new_item();
        c.write(&git::creature_list::CONVERSATION, rr("hak_talk"));
        g.root.items_mut(&git::CREATURE_LIST).push(c);
        m.set_gff(key("area1", ResType::GIT), &g).unwrap();
        m.set(
            key("spawner", ResType::NSS),
            b"void main() { CreateObject(OBJECT_TYPE_CREATURE, \"hak_kai\", GetLocation(OBJECT_SELF)); }"
                .to_vec(),
        );
        for n in ["talk_action", "kai_spawn", "kai_talk_action", "lonely"] {
            m.set(key(n, ResType::NCS), Vec::new());
        }
        let mut dlg = Gff::new(*b"DLG ");
        let mut entry = mg_gff::Struct::new(0);
        entry.set("Script", mg_gff::Value::resref(rr("talk_action")));
        dlg.root.set("EntryList", mg_gff::Value::List(vec![entry]));
        let mut utc = Gff::new(*b"UTC ");
        utc.root.set("ScriptSpawn", mg_gff::Value::resref(rr("kai_spawn")));
        utc.root.set("Conversation", mg_gff::Value::resref(rr("hak_kai")));
        let mut kai = Gff::new(*b"DLG ");
        let mut entry = mg_gff::Struct::new(0);
        entry.set("Script", mg_gff::Value::resref(rr("kai_talk_action")));
        kai.root.set("EntryList", mg_gff::Value::List(vec![entry]));
        let mut hak = MemContainer::new();
        hak.insert(key("hak_talk", ResType::DLG), dlg.to_bytes().unwrap());
        hak.insert(key("hak_kai", ResType::UTC), utc.to_bytes().unwrap());
        hak.insert(key("hak_kai", ResType::DLG), kai.to_bytes().unwrap());
        let mut rm = ResMan::new();
        rm.add(priority::HAK, "hak:x", LayerClass::Erf, hak);
        rm.add(priority::MODULE, "module", LayerClass::Erf, m.container());
        let refs = module_references(&m);
        let also = also_used(&m, &refs, &rm);
        let names: Vec<String> =
            unused_of(&m, &refs, &also).iter().map(|u| u.key.resref.to_string()).collect();
        assert_eq!(names, ["lonely", "spawner"]);
        let alone: Vec<String> =
            unused_of(&m, &refs, &[]).iter().map(|u| u.key.resref.to_string()).collect();
        assert_eq!(alone.len(), 5, "{alone:?}");
    }

    /// A script the module's own table names, in a column its description
    /// says holds a script (`kind = "script"`), is used.
    #[test]
    fn a_script_a_described_table_names_is_used() {
        let dir = mg_testkit::scratch_dir("verify-described-scripts");
        let mut game = MemContainer::new();
        game.insert(key("nwscript", ResType::NSS), b"int J_ONE = 1;\n".to_vec());
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, game);
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        m.set(
            key("j_modes", ResType::TWODA),
            table("2DA V2.0\n\n   Label  Script   Other\n0  Fight  j_fight  j_not\n1  None  ****  ****\n"),
        );
        for n in ["j_fight", "j_not"] {
            m.set(key(n, ResType::NCS), Vec::new());
        }
        m.save_as(&crate::ModuleLocation::Folder(dir.clone())).unwrap();
        let names = |m: &Module| -> Vec<String> {
            let also = described_scripts(m, Some(&rm));
            let refs = module_references(m);
            unused_of(m, &refs, &also).iter().map(|u| u.key.resref.to_string()).collect()
        };
        assert_eq!(names(&m), ["j_fight", "j_not"], "undescribed");
        // (Its other column a list of the game's constants, read from
        // the game's nwscript.)
        std::fs::write(
            dir.join("j_modes.2da.toml"),
            "[columns.Script]\nkind = \"script\"\n[columns.Other]\nkind = \"list\"\n\
             constants = \"nwscript\"\nprefix = \"J_\"\nother = true\n",
        )
        .unwrap();
        let m = Module::open(&dir).unwrap();
        assert_eq!(names(&m), ["j_not"]);
        let r = &described_scripts(&m, Some(&rm))[0];
        assert!(described_scripts(&m, None).is_empty(), "the game's list not found");
        assert_eq!(
            (r.from, r.path.to_string().as_str()),
            (key("j_modes", ResType::TWODA), "row 0, Script")
        );
    }

    /// The project file's `[used]` counts what it names as used.
    #[test]
    fn what_the_project_file_marks_is_used() {
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        for (n, t) in [
            ("ai_fight", ResType::NSS),
            ("ai_flee", ResType::NCS),
            ("other", ResType::NCS),
            ("spawn_orc", ResType::UTC),
            ("chat_1", ResType::DLG),
        ] {
            m.set(key(n, t), Vec::new());
        }
        m.project_file.apply(
            "moonglow.toml",
            "[used]\nscripts = [\"AI_*\"]\nblueprints = [\"spawn_*\"]\nconversations = [\"chat_?\"]\n",
            false,
        );
        let names: Vec<String> = unused(&m).iter().map(|u| u.key.to_string()).collect();
        assert_eq!(names, ["other.ncs"]);
    }

    #[test]
    fn a_local_copy_depends_on_the_copies_below_it() {
        let m = Module::new();
        let k = key("just_here", ResType::NCS);
        let mut rm = ResMan::new();
        let mut over = MemContainer::new();
        over.insert(k, vec![1]);
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, over);
        let read = |rm: &ResMan, expected| {
            let r = rm.record();
            assert_eq!(only_local(&m, rm, &k), expected);
            r.finish()
        };
        let alone = read(&rm, Some(Local::Override));
        let mut base = MemContainer::new();
        base.insert(k, vec![2]);
        rm.add(priority::KEY, "base", LayerClass::Key, base);
        assert_ne!(alone, read(&rm, None));
    }

    /// What only the player's own content has (userpatch.ini's haks, the
    /// user's override, a Workshop item) is said, as a warning: a player
    /// without the same has nothing there. What the game or the module has
    /// too is not.
    #[test]
    fn a_reference_only_the_player_s_own_content_has_is_a_warning() {
        let mut m = Module::new();
        let mut ifo = Gff::new(*b"IFO ");
        ifo.root.write(&ifo::MOD_ON_MOD_LOAD, rr("patch_only"));
        ifo.root.write(&ifo::MOD_ON_HEARTBEAT, rr("both"));
        ifo.root.write(&ifo::MOD_ON_CLIENT_ENTR, rr("override_only"));
        ifo.root.write(&ifo::MOD_ON_CLIENT_LEAV, rr("workshop_only"));
        ifo.root.write(&ifo::MOD_ON_PLR_DEATH, rr("in_module"));
        m.set_info(&ifo).unwrap();
        m.set(key("in_module", ResType::NCS), Vec::new());
        let mut patch = MemContainer::new();
        let mut base = MemContainer::new();
        let mut over = MemContainer::new();
        let mut workshop = MemContainer::new();
        for n in ["patch_only", "both"] {
            patch.insert(key(n, ResType::NCS), Vec::new());
        }
        base.insert(key("both", ResType::NCS), Vec::new());
        for n in ["override_only", "in_module", "workshop_only"] {
            over.insert(key(n, ResType::NCS), Vec::new());
        }
        workshop.insert(key("workshop_only", ResType::NCS), Vec::new());
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, base);
        rm.add(priority::WORKSHOP, "workshop:1", LayerClass::Directory, workshop);
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, over);
        rm.add(priority::USERPATCH, "userpatch:hd", LayerClass::Erf, patch);
        let miss = missing(&m, &rm);
        let what: Vec<String> = miss.iter().map(|x| x.what().into_owned()).collect();
        let mut said: Vec<(String, Option<Local>, &str)> = (miss.iter().zip(&what))
            .map(|(x, w)| (x.reference.target.to_string(), x.only_local, w.as_str()))
            .collect();
        said.sort_by(|a, b| a.0.cmp(&b.0));
        let override_ = "only in your override folder (players without the same won't have it)";
        assert_eq!(
            said,
            [
                ("override_only".to_string(), Some(Local::Override), override_),
                (
                    "patch_only".to_string(),
                    Some(Local::Userpatch),
                    "only in userpatch.ini's haks (players without them won't have it)"
                ),
                // (Its highest: the override over the Workshop.)
                ("workshop_only".to_string(), Some(Local::Override), override_),
            ],
            "{miss:?}"
        );
        assert!(miss.iter().all(|x| !x.is_error()));
        // A Workshop item alone.
        let mut alone = MemContainer::new();
        alone.insert(key("workshop_only", ResType::NCS), Vec::new());
        let mut rm = ResMan::new();
        rm.add(priority::WORKSHOP, "workshop:1", LayerClass::Directory, alone);
        let k = key("workshop_only", ResType::NCS);
        assert_eq!(only_local(&m, &rm, &k), Some(Local::Workshop));
        assert!(
            Missing { only_local: Some(Local::Workshop), ..miss[0].clone() }
                .what()
                .starts_with("only in a Steam Workshop item")
        );
    }

    #[test]
    fn an_item_blueprint_only_lying_in_an_area_is_used() {
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        let mut g = Gff::new(*b"GIT ");
        let on_the_ground = |name: &str| {
            let mut item = mg_gff::Struct::new(0);
            item.set("TemplateResRef", mg_gff::Value::resref(rr(name)));
            item
        };
        g.root.set(
            "List",
            mg_gff::Value::List(vec![on_the_ground("floor_sword"), on_the_ground("gone_sword")]),
        );
        m.set_gff(key("area1", ResType::GIT), &g).unwrap();
        m.set(key("floor_sword", ResType::UTI), Vec::new());
        m.set(key("spare_sword", ResType::UTI), Vec::new());

        let unused: Vec<String> = unused(&m).iter().map(|k| k.to_string()).collect();
        assert_eq!(unused, ["spare_sword.uti"]);
        let miss = missing(&m, &ResMan::new());
        let got: Vec<(String, Category)> =
            miss.iter().map(|m| (m.reference.target.to_string(), m.category)).collect();
        assert_eq!(got, [("gone_sword".into(), Category::Items)]);
    }

    #[test]
    fn sixteen_char_portrait_resref_is_flagged_missing_while_movies_remain_skipped() {
        let mut m = Module::new();
        m.set_info(&Gff::new(*b"IFO ")).unwrap();
        let mut cr = mg_gff::Struct::new(0);
        // 16 chars leaves no room for the 'm' medium portrait suffix.
        cr.set("Portrait", mg_gff::Value::resref(rr("abcdefghijklmnop")));
        let mut utc = Gff::new(*b"UTC ");
        utc.root = cr;
        m.set_gff(key("guard", ResType::UTC), &utc).unwrap();

        let mut git = Gff::new(*b"GIT ");
        git.root.set("Creature List", mg_gff::Value::List(vec![utc.root.clone()]));
        m.set_gff(key("area1", ResType::GIT), &git).unwrap();

        let miss = missing(&m, &ResMan::new());
        assert!(
            miss.iter().any(|x| x.reference.kind == RefKind::Portrait
                && x.reference.target.to_string() == "abcdefghijklmnop"),
            "{miss:#?}"
        );
        // Movies stay skipped.
        let mut are = Gff::new(*b"ARE ");
        are.root.set("Mod_StartMovie", mg_gff::Value::resref(rr("intro_movie")));
        let mut m2 = Module::new();
        m2.set_info(&are).unwrap();
        assert!(missing(&m2, &ResMan::new()).is_empty());
    }
}
