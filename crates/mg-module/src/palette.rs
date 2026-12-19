//! Blueprint palettes (ITP): trees of categories with blueprints in them.
//! The game ships a skeleton (`<type>pal.itp`, the categories) and a
//! standard palette (`<type>palstd.itp`) per blueprint type; a module keeps a
//! custom one (`<type>palcus.itp`): each blueprint in the category its
//! `PaletteID` (stores: `ID`) names, under its name, creatures with their
//! challenge rating and faction.
//!
//! Aurora's custom palette is that file as the module has it (the Aurora
//! captures in `captures/palettes/`, `aurora_palettes.rs`): it lists the
//! entries of the module's blueprints, its haks', the override folder's and
//! of blueprints there are no more, and a save writes them back. Editing,
//! copying or deleting a blueprint changes its entry alone; only Build's
//! Palettes and Refresh Palette make the palette anew, from the module's and
//! its haks' blueprints. Moonglow does the same: a save brings the palette
//! up to date with the blueprints changed since the module was opened or
//! saved ([`update_custom_palette`]), Build makes it anew
//! ([`rebuild_custom_palette`]).

use mg_core::{Codepage, ResRef, ResType, StrRef};
use mg_gff::{Gff, Struct, Value};
use mg_rules::GameData;

use crate::new::word_sort_key;
use crate::{Module, resource_differs};

/// A blueprint type with a palette: the nine types of placed object
/// ([`mg_rules::ObjectKind`]), under the palettes' name.
pub use mg_rules::ObjectKind as BlueprintKind;

/// The palette skeleton of `kind` the module's blueprints are sorted by:
/// the module's own if it has one, else the one the game's load order has
/// (a hak's, or the game's).
pub fn skeleton(module: &Module, game: &GameData, kind: BlueprintKind) -> Result<Gff, String> {
    let key = kind.skeleton_key();
    if let Some(own) = module.gff(&key) {
        return own.map_err(|e| format!("{key}: {e}"));
    }
    let data = game.resman.get(&key).map_err(|e| e.to_string())?;
    Gff::read(&data).map_err(|e| e.to_string())
}

/// A place in a skeleton: the node's position at each level, from `MAIN`
/// down through the `LIST`s.
pub type NodePath = Vec<usize>;

/// The most categories a skeleton has: a blueprint's category is a byte,
/// and 255 hides it.
pub const CATEGORIES_MAX: u32 = 255;

/// The skeleton's "assign to new category" placeholder (`TYPE` 0), which
/// is no category.
pub fn is_placeholder(node: &Struct) -> bool {
    node.integer("TYPE") == Some(0) && node.integer("ID").is_none()
}

fn skeleton_node<'a>(skeleton: &'a mut Gff, path: &[usize]) -> Option<&'a mut Struct> {
    let (first, rest) = path.split_first()?;
    let mut node = skeleton.root.list_mut("MAIN")?.get_mut(*first)?;
    for i in rest {
        node = node.list_mut("LIST")?.get_mut(*i)?;
    }
    Some(node)
}

/// The list a new node goes in: `MAIN`, or the `LIST` of the node at
/// `parent` (made if it has none).
fn skeleton_list<'a>(skeleton: &'a mut Gff, parent: &[usize]) -> Option<&'a mut Vec<Struct>> {
    if parent.is_empty() {
        if skeleton.root.list("MAIN").is_none() {
            skeleton.root.set("MAIN", Value::List(Vec::new()));
        }
        return skeleton.root.list_mut("MAIN");
    }
    let node = skeleton_node(skeleton, parent)?;
    if node.list("LIST").is_none() {
        node.set("LIST", Value::List(Vec::new()));
    }
    node.list_mut("LIST")
}

/// A name written out: `NAME` (what EE reads), and `DELETE_ME`, BioWare's
/// older field of the same use, in the game's bytes for the text
/// (`codepage`: the game's DM client reads a palette's names as it reads
/// all its text, so UTF-8 here shows there as "HipÃ³lito"). A talk-table
/// name goes.
fn set_name(node: &mut Struct, name: &str, codepage: Codepage) -> Result<(), String> {
    let bytes = codepage.encode(name).ok_or_else(|| {
        format!("the game's text ({codepage:?}) has no way to write some of \"{name}\"")
    })?;
    node.remove("STRREF");
    node.set("NAME", Value::String(bytes.to_vec()));
    node.set("DELETE_ME", Value::String(bytes.into_owned()));
    Ok(())
}

fn checked_name(name: &str) -> Result<&str, String> {
    let name = name.trim();
    if name.is_empty() { Err("a category needs a name".into()) } else { Ok(name) }
}

/// Adds a category named `name` to the skeleton, in the group at `parent`
/// (empty: at the top), with the next id the skeleton has free. Returns
/// where it is and its id.
pub fn add_category(
    skeleton: &mut Gff,
    parent: &[usize],
    name: &str,
    codepage: Codepage,
) -> Result<(NodePath, u8), String> {
    let name = checked_name(name)?;
    // The first id free from the skeleton's own count on, so that a removed
    // category's id (which blueprints may still name) is not given again
    // while there is room; then the first free below it. The base creature
    // palette keeps 253 and 254 with its count at 51 (GitHub issue 55).
    let used = Palette::read(skeleton).ids();
    let next = skeleton.root.integer("NEXT_USEABLE_ID").unwrap_or(0).clamp(0, 255) as u32;
    let free = |id: &u32| !used.contains(&(*id as u8));
    let Some(id) = (next..CATEGORIES_MAX).find(free).or_else(|| (0..next).find(free)) else {
        return Err(format!("a palette has at most {CATEGORIES_MAX} categories"));
    };
    let mut node = Struct::new(1);
    set_name(&mut node, name, codepage)?;
    let list = skeleton_list(skeleton, parent).ok_or("there is no such group")?;
    node.set("ID", Value::Byte(id as u8));
    list.push(node);
    let mut path = parent.to_vec();
    path.push(list.len() - 1);
    skeleton.root.set("NEXT_USEABLE_ID", Value::Byte((id + 1) as u8));
    Ok((path, id as u8))
}

/// Adds a group (a branch that holds categories, and is none itself) named
/// `name`, in the group at `parent` (empty: at the top).
pub fn add_group(
    skeleton: &mut Gff,
    parent: &[usize],
    name: &str,
    codepage: Codepage,
) -> Result<NodePath, String> {
    let name = checked_name(name)?;
    let mut node = Struct::new(1);
    set_name(&mut node, name, codepage)?;
    let list = skeleton_list(skeleton, parent).ok_or("there is no such group")?;
    node.set("LIST", Value::List(Vec::new()));
    list.push(node);
    let mut path = parent.to_vec();
    path.push(list.len() - 1);
    Ok(path)
}

/// Names the group or category at `path` by a talk-table string
/// (`STRREF`, as the game's own categories are named), in place of a name
/// written out: shown in each player's language, as the talk table has it
/// (a module's own table's line, 16777216 and up, from its `.tlk` in that
/// language).
pub fn name_by_strref(skeleton: &mut Gff, path: &[usize], strref: u32) -> Result<(), String> {
    if strref == u32::MAX {
        return Err("a category needs a name: that is no talk-table string".into());
    }
    let node = skeleton_node(skeleton, path).ok_or("there is no such category")?;
    node.remove("NAME");
    node.remove("DELETE_ME");
    node.set("STRREF", Value::Dword(strref));
    Ok(())
}

/// Renames the group or category at `path`.
pub fn rename_category(
    skeleton: &mut Gff,
    path: &[usize],
    name: &str,
    codepage: Codepage,
) -> Result<(), String> {
    let name = checked_name(name)?;
    let node = skeleton_node(skeleton, path).ok_or("there is no such category")?;
    set_name(node, name, codepage)
}

/// Removes the group or category at `path`, with what is in it. Returns
/// the ids of the categories removed: blueprints in them are in no
/// category of the skeleton any more.
pub fn remove_category(skeleton: &mut Gff, path: &[usize]) -> Result<Vec<u8>, String> {
    let (last, parent) = path.split_last().ok_or("there is no such category")?;
    let list = if parent.is_empty() {
        skeleton.root.list_mut("MAIN")
    } else {
        skeleton_node(skeleton, parent).and_then(|n| n.list_mut("LIST"))
    };
    let list = list.filter(|l| *last < l.len()).ok_or("there is no such category")?;
    let removed = list.remove(*last);
    let mut holder = Gff::new(*b"ITP ");
    holder.root.set("MAIN", Value::List(vec![removed]));
    Ok(Palette::read(&holder).ids())
}

/// The categories of `own`, a module's skeleton, that `base` (the
/// skeleton the game and the module's haks give) lacks: those the builder
/// made, which Delete Category takes. In the order `own` has them.
pub fn builders_categories(own: &Gff, base: Option<&Gff>) -> Vec<u8> {
    let theirs = base.map(|b| Palette::read(b).ids()).unwrap_or_default();
    Palette::read(own).ids().into_iter().filter(|id| !theirs.contains(id)).collect()
}

/// The skeleton of `kind` the game and the module's haks give, the
/// module's own aside: what [`builders_categories`] compares a module's
/// with.
pub fn game_skeleton(game: &GameData, kind: BlueprintKind) -> Option<Gff> {
    elsewhere_gff(game, &kind.skeleton_key())
}

/// Where New Palette's skeleton comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum NewStart {
    /// An empty skeleton with one category of this name.
    Nothing(String),
    /// The categories the game and the module's haks give (the module's
    /// own aside), as Palette Categories begins with them.
    Game,
    /// A skeleton file's bytes, kept as they are.
    File(Vec<u8>),
}

/// What New Palette makes: the skeleton, and the module's blueprints
/// that go into its first category.
#[derive(Debug, Clone, PartialEq)]
pub struct NewPalette {
    /// The skeleton to keep in the module (a file's bytes as read).
    pub skeleton: Vec<u8>,
    /// Its first category (in its order), with its name.
    pub first: Option<(u8, PaletteName)>,
    /// The module's blueprints whose category the skeleton lacks, which
    /// go into the first category.
    pub moves: Vec<mg_resman::ResKey>,
    /// The module's blueprints whose category the skeleton lacks, which
    /// stay where they are (the game's categories move none), and so
    /// leave the custom palette.
    pub leaving: Vec<mg_resman::ResKey>,
}

/// An empty skeleton of `kind` with one category, named `name` (in the
/// game's bytes for `codepage`), its id 0.
pub fn empty_skeleton(kind: BlueprintKind, name: &str, codepage: Codepage) -> Result<Gff, String> {
    let mut g = Gff::new(*b"ITP ");
    g.root.set("MAIN", Value::List(Vec::new()));
    g.root.set("NEXT_USEABLE_ID", Value::Byte(0));
    // (As the game's skeletons say what type they sort.)
    g.root.set("RESTYPE", Value::Word(kind.restype().0));
    add_category(&mut g, &[], name, codepage)?;
    Ok(g)
}

/// Checks that `bytes` are a skeleton of `kind`: an ITP file with
/// categories and no blueprints in it (not a standard or custom
/// palette), whose `RESTYPE`, if it has one, is the type's.
pub fn checked_skeleton(bytes: &[u8], kind: BlueprintKind) -> Result<Gff, String> {
    let g = Gff::read(bytes).map_err(|e| format!("not a palette file: {e}"))?;
    if &g.file_type != b"ITP " {
        return Err("not a palette file (ITP)".into());
    }
    let main = g.root.list("MAIN").ok_or("not a palette skeleton: it has no MAIN list")?;
    let restype = g.root.integer("RESTYPE");
    if let Some(r) = restype
        && r != i64::from(kind.restype().0)
    {
        let ext = |t: ResType| t.extension().unwrap_or("?");
        let theirs = u16::try_from(r).map_or("?", |r| ext(ResType(r)));
        let ours = ext(kind.restype());
        return Err(format!("a skeleton of another type ({theirs}, not {ours})"));
    }
    fn has_blueprints(list: &[Struct]) -> bool {
        list.iter()
            .any(|n| n.resref("RESREF").is_some() || has_blueprints(n.list("LIST").unwrap_or(&[])))
    }
    if has_blueprints(main) {
        return Err(
            "a palette with blueprints in it (a standard or custom palette), not a skeleton".into(),
        );
    }
    if first_category(&g).is_none() {
        return Err("a skeleton with no category".into());
    }
    Ok(g)
}

/// The skeleton of `kind` in a file at `path`: a skeleton itself (`.itp`),
/// or the `<type>pal.itp` in a module (a `.mod` or a module folder) or a
/// hak (or any ERF archive). Its bytes, as the file has them.
pub fn skeleton_file(path: &std::path::Path, kind: BlueprintKind) -> Result<Vec<u8>, String> {
    let key = kind.skeleton_key();
    let shown = path.display();
    let bytes = if path.is_dir() {
        let m = Module::open(path).map_err(|e| format!("{shown}: {e}"))?;
        m.get(&key).map(<[u8]>::to_vec).ok_or_else(|| format!("{shown} has no {key}"))?
    } else {
        let data = std::fs::read(path).map_err(|e| format!("{shown}: {e}"))?;
        let itp = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("itp"));
        if itp {
            data
        } else {
            let erf = mg_erf::Erf::read(&data).map_err(|e| format!("{shown}: {e}"))?;
            let entry = erf
                .find(&key.resref, key.restype)
                .ok_or_else(|| format!("{shown} has no {key}"))?;
            erf.data(entry).map_err(|e| format!("{shown}: {e}"))?.into_owned()
        }
    };
    checked_skeleton(&bytes, kind).map_err(|e| format!("{shown}: {e}"))?;
    Ok(bytes)
}

/// The first category of a skeleton, in its order (255 is none: it
/// hides a blueprint).
pub fn first_category(skeleton: &Gff) -> Option<u8> {
    Palette::read(skeleton).ids().into_iter().find(|id| *id != 255)
}

/// New Palette: the skeleton of `kind` from `start`, and the module's
/// blueprints whose category it lacks (a hidden one, 255, is in none and
/// stays hidden). From nothing or a file, they go into its first
/// category; from the game's categories, none moves.
pub fn new_palette(
    module: &Module,
    game: &GameData,
    kind: BlueprintKind,
    start: &NewStart,
) -> Result<NewPalette, String> {
    let (skeleton, bytes, moving) = match start {
        NewStart::Nothing(name) => {
            let g = empty_skeleton(kind, name, game.codepage())?;
            let bytes = g.to_bytes().map_err(|e| e.to_string())?;
            (g, bytes, true)
        }
        NewStart::Game => {
            let mut g = game_skeleton(game, kind)
                .ok_or_else(|| format!("the game has no {}", kind.skeleton_key()))?;
            // (By name, as Palette Categories shows the game's.)
            let name = |s: u32| game.string(StrRef(s)).unwrap_or_default();
            sort_by_name(&mut g, &name);
            let bytes = g.to_bytes().map_err(|e| e.to_string())?;
            (g, bytes, false)
        }
        NewStart::File(bytes) => (checked_skeleton(bytes, kind)?, bytes.clone(), true),
    };
    let ids = Palette::read(&skeleton).ids();
    let first = first_category(&skeleton).map(|id| {
        let path = skeleton_path(&skeleton, id).expect("a category of it");
        let node = node_at(skeleton.root.list("MAIN").expect("has MAIN"), &path).expect("there");
        (id, node_name(node))
    });
    let lacking: Vec<mg_resman::ResKey> = module
        .keys_of(kind.restype())
        .filter(|k| {
            let Some(Ok(g)) = module.gff(k) else { return false };
            category_of(kind, &g.root).is_some_and(|id| !ids.contains(&id))
        })
        .copied()
        .collect();
    let (moves, leaving) = if moving { (lacking, Vec::new()) } else { (Vec::new(), lacking) };
    Ok(NewPalette { skeleton: bytes, first, moves, leaving })
}

/// Where the category `id` is in `skeleton`.
pub fn skeleton_path(skeleton: &Gff, id: u8) -> Option<NodePath> {
    category_path(skeleton.root.list("MAIN")?, id, &mut Vec::new())
}

/// Moves the group or category at `from` into the group at `parent`
/// (empty: the top), before what is at `index` there now (past the end:
/// last). Returns where it is afterwards. A group can't go into itself.
pub fn move_category(
    skeleton: &mut Gff,
    from: &[usize],
    parent: &[usize],
    index: usize,
) -> Result<NodePath, String> {
    let (&at, old_parent) = from.split_last().ok_or("there is no such category")?;
    if parent.starts_with(from) {
        return Err("a group can't be moved into itself".into());
    }
    if skeleton_node(skeleton, from).is_none() {
        return Err("there is no such category".into());
    }
    if !parent.is_empty() && skeleton_node(skeleton, parent).is_none() {
        return Err("there is no such group".into());
    }
    let old = if old_parent.is_empty() {
        skeleton.root.list_mut("MAIN")
    } else {
        skeleton_node(skeleton, old_parent).and_then(|n| n.list_mut("LIST"))
    };
    let node = old.ok_or("there is no such category")?.remove(at);
    // Taken out, what came after it in its list is one place up: the new
    // place too, if it is in that list or under one of those.
    let mut parent = parent.to_vec();
    let mut index = index;
    if parent == old_parent {
        if index > at {
            index -= 1;
        }
    } else if parent.starts_with(old_parent) && parent[old_parent.len()] > at {
        parent[old_parent.len()] -= 1;
    }
    let list = skeleton_list(skeleton, &parent).ok_or("there is no such group")?;
    let index = index.min(list.len());
    list.insert(index, node);
    parent.push(index);
    Ok(parent)
}

/// Puts every level of the skeleton in the order of its names (Windows'
/// word sort, as Aurora lists them), the placeholder first: how the
/// game's categories show before a module arranges its own. `name` looks
/// up a StrRef.
pub fn sort_by_name(skeleton: &mut Gff, name: &dyn Fn(u32) -> String) {
    fn sort(list: &mut [Struct], name: &dyn Fn(u32) -> String) {
        list.sort_by_cached_key(|n| {
            let shown = match node_name(n) {
                PaletteName::StrRef(s) => name(s),
                PaletteName::Text(text) => written(&text),
            };
            (!is_placeholder(n), word_sort_key(&shown))
        });
        for node in list {
            if let Some(children) = node.list_mut("LIST") {
                sort(children, name);
            }
        }
    }
    if let Some(main) = skeleton.root.list_mut("MAIN") {
        sort(main, name);
    }
}

/// How many of the module's blueprints of `kind` are in each of the
/// categories `ids`.
pub fn blueprints_in(module: &Module, kind: BlueprintKind, ids: &[u8]) -> usize {
    blueprints_of(module, kind, ids).len()
}

/// The module's blueprints of `kind` in the categories `ids`, each with
/// the one it is in.
pub fn blueprints_of(
    module: &Module,
    kind: BlueprintKind,
    ids: &[u8],
) -> Vec<(mg_resman::ResKey, u8)> {
    module
        .keys_of(kind.restype())
        .filter_map(|key| {
            let g = module.gff(key)?.ok()?;
            let id = g.root.integer(kind.palette_field()).and_then(|v| u8::try_from(v).ok())?;
            ids.contains(&id).then_some((*key, id))
        })
        .collect()
}

/// A category's or blueprint's name in a palette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteName {
    StrRef(u32),
    /// A name written out, as the file has it: the game's bytes.
    Text(Vec<u8>),
}

impl PaletteName {
    /// The text, looking talk-table strings up in `game` and reading a
    /// name written out as the game reads text in its language.
    pub fn text(&self, game: &GameData) -> String {
        match self {
            PaletteName::StrRef(s) => game.string(StrRef(*s)).unwrap_or_default(),
            PaletteName::Text(t) => text_of(t, game.codepage()),
        }
    }
}

/// A blueprint in a palette.
#[derive(Debug, Clone, PartialEq)]
pub struct PaletteBlueprint {
    pub resref: ResRef,
    pub name: PaletteName,
    /// Creatures: challenge rating and faction name.
    pub cr: Option<f32>,
    pub faction: Option<String>,
    /// Where the blueprint comes from ([`Palette::find_sources`]); `None`
    /// until it is asked, or where the blueprint is nowhere.
    pub source: Option<Source>,
}

/// Where a blueprint comes from, as the palette's Source grouping groups
/// them: the layer of the load order that gives the game its file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Source {
    /// The game's own: its KEY/BIF archives and its patch
    /// ([`mg_resman::Layer::is_stock`]).
    Game,
    /// A hak of the module's (or the content a server published for
    /// NWSync, which holds its haks).
    Hak,
    /// The module.
    Module,
    /// A folder over the game's files: the override, a Steam Workshop
    /// item's, the development folder.
    Override,
}

impl Source {
    pub const ALL: [Source; 4] = [Source::Game, Source::Hak, Source::Module, Source::Override];

    /// Its group's name in the Source grouping.
    pub fn name(self) -> &'static str {
        match self {
            Source::Game => "Game",
            Source::Hak => "Haks",
            Source::Module => "Module",
            Source::Override => "Override",
        }
    }

    /// The source of a layer of the load order: the game's (stock), a
    /// hak's or NWSync's, the module's (and a saved game's), or else a
    /// folder over the game's files. By the layer's priority, so a hak
    /// unpacked into a folder is a hak's all the same.
    pub fn of_layer(layer: &mg_resman::Layer) -> Source {
        use mg_resman::priority as p;
        match layer.priority {
            _ if layer.is_stock() => Source::Game,
            n if p::is_hak(n) || n == p::NWSYNC => Source::Hak,
            p::MODULE | p::SAVE_GAME | p::CURRENT_GAME | p::RIM => Source::Module,
            _ if layer.label == mg_resman::MODULE_LABEL => Source::Module,
            _ => Source::Override,
        }
    }

    /// Where the blueprint `key` comes from: the module, where it has the
    /// file (`module`, the module being edited, before the load order,
    /// whose module layer may be the module as last saved), else the layer
    /// of `resman` that gives it. `None` where neither has it.
    pub fn of(
        key: &mg_resman::ResKey,
        module: Option<&Module>,
        resman: &mg_resman::ResMan,
    ) -> Option<Source> {
        if module.is_some_and(|m| m.contains(key)) {
            return Some(Source::Module);
        }
        resman.find(key).map(|i| Source::of_layer(&resman.layers()[i]))
    }
}

/// A palette branch or category.
#[derive(Debug, Clone, PartialEq)]
pub struct PaletteNode {
    pub name: PaletteName,
    /// The category id blueprints use; `None` for branches.
    pub id: Option<u8>,
    pub children: Vec<PaletteNode>,
    pub blueprints: Vec<PaletteBlueprint>,
}

/// A palette tree.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Palette {
    pub nodes: Vec<PaletteNode>,
}

/// A name written out in a palette (`NAME`, `DELETE_ME`), as text: the
/// game's bytes, in `codepage` (a skeleton's "Compañeros" in
/// Windows-1252, a Polish module's names in Windows-1250). Names that are
/// UTF-8 are read as that: Moonglow wrote them so until 1.19.3 (which
/// the game showed as "HipÃ³lito"); they are written right when the
/// palettes are next made.
pub fn text_of(bytes: &[u8], codepage: Codepage) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => codepage.decode(bytes).into_owned(),
    }
}

/// [`text_of`] where the language is not known (to put names in order):
/// as Windows-1252.
pub fn written(bytes: &[u8]) -> String {
    text_of(bytes, Codepage::WINDOWS_1252)
}

/// A name's bytes as a palette is to carry them: a name left as UTF-8 by
/// Moonglow before 1.19.4 (anything but plain ASCII that reads as UTF-8)
/// in the game's bytes for it, where the codepage has them; any other as
/// it is.
fn game_bytes(bytes: &[u8], codepage: Codepage) -> Vec<u8> {
    if bytes.is_ascii() {
        return bytes.to_vec();
    }
    std::str::from_utf8(bytes)
        .ok()
        .and_then(|text| codepage.encode(text))
        .map_or_else(|| bytes.to_vec(), |b| b.into_owned())
}

/// A palette node's name, as Aurora reads it (captured 2026-10-29: its
/// Select Category and Refresh Palette on a skeleton with every kind):
/// its `STRREF`, if it has one, before a `NAME` written out, and BioWare's
/// older `DELETE_ME` where there is neither. Every reader of a palette's
/// names goes by it (a custom palette, a skeleton, a tileset's palette).
pub fn node_name(s: &Struct) -> PaletteName {
    let strref = s.integer("STRREF").and_then(|r| u32::try_from(r).ok()).filter(|&r| r != u32::MAX);
    match (strref, s.string("NAME")) {
        (Some(r), _) => PaletteName::StrRef(r),
        (None, Some(t)) => PaletteName::Text(t.to_vec()),
        (None, None) => PaletteName::Text(s.string("DELETE_ME").unwrap_or_default().to_vec()),
    }
}

fn name_of(s: &Struct) -> PaletteName {
    node_name(s)
}

impl Palette {
    /// Any palette file: skeleton, standard or custom.
    pub fn read(g: &Gff) -> Palette {
        fn nodes(list: &[Struct]) -> Vec<PaletteNode> {
            let mut out = Vec::new();
            for s in list {
                if s.resref("RESREF").is_some() {
                    continue;
                }
                let children = s.list("LIST").unwrap_or(&[]);
                out.push(PaletteNode {
                    name: name_of(s),
                    id: s.integer("ID").and_then(|v| u8::try_from(v).ok()),
                    children: nodes(children),
                    blueprints: children
                        .iter()
                        .filter_map(|c| {
                            Some(PaletteBlueprint {
                                resref: c.resref("RESREF")?,
                                name: name_of(c),
                                cr: c.float("CR"),
                                faction: c.string("FACTION").map(written),
                                source: None,
                            })
                        })
                        .collect(),
                });
            }
            out
        }
        Palette { nodes: nodes(g.root.list("MAIN").unwrap_or(&[])) }
    }

    /// Every category id of the palette.
    pub fn ids(&self) -> Vec<u8> {
        fn walk(n: &[PaletteNode], out: &mut Vec<u8>) {
            for node in n {
                out.extend(node.id);
                walk(&node.children, out);
            }
        }
        let mut out = Vec::new();
        walk(&self.nodes, &mut out);
        out
    }

    /// Every blueprint with its category id.
    pub fn blueprints(&self) -> Vec<(Option<u8>, &PaletteBlueprint)> {
        fn walk<'a>(n: &'a [PaletteNode], out: &mut Vec<(Option<u8>, &'a PaletteBlueprint)>) {
            for node in n {
                out.extend(node.blueprints.iter().map(|b| (node.id, b)));
                walk(&node.children, out);
            }
        }
        let mut out = Vec::new();
        walk(&self.nodes, &mut out);
        out
    }

    /// The categories blueprints can go in: id and path ("Special / Custom
    /// 1"), in tree order.
    pub fn categories(&self, game: &GameData) -> Vec<(u8, String)> {
        fn walk(n: &[PaletteNode], path: &str, game: &GameData, out: &mut Vec<(u8, String)>) {
            for node in n {
                let name = node.name.text(game);
                let here = if path.is_empty() { name } else { format!("{path} / {name}") };
                if let Some(id) = node.id {
                    out.push((id, here.clone()));
                }
                walk(&node.children, &here, game, out);
            }
        }
        let mut out = Vec::new();
        walk(&self.nodes, "", game, &mut out);
        out
    }

    /// Records where each of its blueprints (of `kind`) comes from
    /// ([`Source::of`]): `module` is the module being edited, if any.
    pub fn find_sources(
        &mut self,
        kind: BlueprintKind,
        module: Option<&Module>,
        resman: &mg_resman::ResMan,
    ) {
        fn walk(nodes: &mut [PaletteNode], source: &dyn Fn(ResRef) -> Option<Source>) {
            for n in nodes {
                n.blueprints.iter_mut().for_each(|b| b.source = source(b.resref));
                walk(&mut n.children, source);
            }
        }
        let restype = kind.restype();
        walk(&mut self.nodes, &|r| Source::of(&mg_resman::ResKey::new(r, restype), module, resman));
    }

    /// The palette without the game's own blueprints (those whose source
    /// is [`Source::Game`]), as moonglow.toml's `[palette] stock = "hide"`
    /// shows it. A category left with no blueprint under it, that had
    /// some, is left out too; one that had none stays.
    pub fn without_game(&self) -> Palette {
        fn walk(nodes: &[PaletteNode]) -> Vec<PaletteNode> {
            let mut out = Vec::new();
            for n in nodes {
                let children = walk(&n.children);
                let blueprints: Vec<PaletteBlueprint> = n
                    .blueprints
                    .iter()
                    .filter(|b| b.source != Some(Source::Game))
                    .cloned()
                    .collect();
                let had = !n.blueprints.is_empty() || any(&n.children);
                if had && blueprints.is_empty() && !any(&children) {
                    continue;
                }
                out.push(PaletteNode { name: n.name.clone(), id: n.id, children, blueprints });
            }
            out
        }
        fn any(nodes: &[PaletteNode]) -> bool {
            nodes.iter().any(|n| !n.blueprints.is_empty() || any(&n.children))
        }
        Palette { nodes: walk(&self.nodes) }
    }
}

/// The name a blueprint shows in palettes, in the game's language: its name
/// field (creatures: the first name only, as the shipped modules' palettes
/// have it).
pub fn blueprint_name(kind: BlueprintKind, s: &Struct, game: &GameData) -> String {
    s.locstring(kind.name_field()).and_then(|l| game.locstring(l)).unwrap_or_default()
}

/// [`blueprint_name`] as the bytes the name has in the blueprint (or the
/// talk table): what a palette carries, so that the game's DM client,
/// which reads a palette's names as it reads the blueprints', shows the
/// same (an accent, a color token's bytes).
fn blueprint_name_bytes(kind: BlueprintKind, s: &Struct, game: &GameData) -> Vec<u8> {
    s.locstring(kind.name_field()).and_then(|l| game.locstring_bytes(l)).unwrap_or_default()
}

/// The talk-table string a blueprint's name is, when the name it shows is
/// one: no text of its own in the game's language, and the talk table has
/// the string. Aurora's Build (and Refresh Palette) writes such a name as
/// the entry's `STRREF`.
fn talk_table_name(kind: BlueprintKind, s: &Struct, game: &GameData) -> Option<u32> {
    let l = s.locstring(kind.name_field())?;
    if l.get(game.language(), mg_core::Gender::Male).is_some_and(|t| !t.is_empty()) {
        return None;
    }
    game.string(l.strref).filter(|t| !t.is_empty())?;
    Some(l.strref.0)
}

/// The module's factions' names, by faction id, as the file has them.
fn faction_names(module: &Module) -> Vec<Vec<u8>> {
    module
        .gff(&mg_resman::ResKey::parse("repute", ResType::FAC).expect("valid"))
        .and_then(Result::ok)
        .and_then(|f| {
            f.root.list("FactionList").map(|l| {
                l.iter().map(|s| s.string("FactionName").unwrap_or_default().to_vec()).collect()
            })
        })
        .unwrap_or_default()
}

/// A blueprint's palette entry, as Aurora's Build writes one: its name
/// (`STRREF` when the name is a talk-table string, else `NAME`, in the
/// bytes the name has), `RESREF`, and for creatures `CR` and `FACTION`
/// (the module's faction name).
fn entry_for(
    kind: BlueprintKind,
    resref: ResRef,
    s: &Struct,
    game: &GameData,
    factions: &[Vec<u8>],
) -> Struct {
    let mut leaf = Struct::new(0);
    match talk_table_name(kind, s, game) {
        Some(strref) => leaf.set("STRREF", Value::Dword(strref)),
        None => leaf.set("NAME", Value::String(blueprint_name_bytes(kind, s, game))),
    }
    leaf.set("RESREF", Value::resref(resref));
    if kind == BlueprintKind::Creature {
        leaf.set("CR", Value::Float(s.float("ChallengeRating").unwrap_or(0.0)));
        let faction = s
            .integer("FactionID")
            .and_then(|f| factions.get(usize::try_from(f).ok()?).cloned())
            .unwrap_or_default();
        leaf.set("FACTION", Value::String(faction));
    }
    leaf
}

/// The category a blueprint goes in: its palette field (255, none: it is
/// in no palette).
fn category_of(kind: BlueprintKind, s: &Struct) -> Option<u8> {
    s.integer(kind.palette_field()).and_then(|v| u8::try_from(v).ok()).filter(|id| *id != 255)
}

/// The module's own blueprints of `kind` as palette entries, without the
/// game: those in a category (not 255, which hides one), each named as its
/// name field has it (the text in the language it has first, English
/// first; else its talk-table string). What a palette pane shows of the
/// module's blueprints where it has no custom palette file (there it is
/// [`rebuild_custom_palette`]'s, which also lists the haks' blueprints,
/// which their standard palettes list as well): Verify, which runs
/// without the game, holds the palette groupings to these.
pub fn own_entries(module: &Module, kind: BlueprintKind) -> Vec<(ResRef, PaletteName)> {
    let english = mg_core::LocStringKey::new(mg_core::Language::ENGLISH, mg_core::Gender::Male);
    module
        .keys_of(kind.restype())
        .filter_map(|k| {
            let g = module.gff(k)?.ok()?;
            category_of(kind, &g.root)?;
            let l = g.root.locstring(kind.name_field());
            let text = l.as_ref().and_then(|l| {
                let first = l.strings.iter().find(|(key, _)| *key == english);
                first.or(l.strings.first()).map(|(_, t)| t.clone()).filter(|t| !t.is_empty())
            });
            let name = match (text, l) {
                (Some(t), _) => PaletteName::Text(t),
                (None, Some(l)) => PaletteName::StrRef(l.strref.0),
                (None, None) => PaletteName::Text(Vec::new()),
            };
            Some((k.resref, name))
        })
        .collect()
}

/// The blueprints of `kind` in the module's haks, as the game reads them
/// (the highest hak that has one), but those the module has itself.
fn hak_blueprints(module: &Module, game: &GameData, kind: BlueprintKind) -> Vec<(ResRef, Gff)> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let rm = &game.resman;
    // (Sorted by layer, the highest first, then by name.)
    let mut keys: Vec<_> = (rm.keys_where(|l| mg_resman::priority::is_hak(l.priority)))
        .filter(|(_, k)| k.restype == kind.restype())
        .collect();
    keys.sort();
    for (layer, key) in keys {
        if module.contains(&key) || !seen.insert(key) {
            continue;
        }
        if let Some(g) = rm.get_in(layer, &key).ok().and_then(|d| Gff::read(&d).ok()) {
            out.push((key.resref, g));
        }
    }
    out
}

/// The module's custom palette of `kind` made anew, as Aurora's Build
/// (Compile › Palettes) and the palette's Refresh Palette make it: the
/// skeleton's categories (as [`custom_palette`]), and in them the
/// blueprints of the module and of its haks (the override folder's are
/// not listed, as in Aurora), each in the category its palette field
/// names (255 hides it, an unknown id drops it), by name, then ResRef.
/// An entry is named as `entry_for` names it: a talk-table name as its
/// `STRREF`. Entries whose blueprint is in neither the module nor its
/// haks are not kept.
///
/// [`custom_palette`]: crate::new::custom_palette
pub fn rebuild_custom_palette(
    module: &Module,
    game: &GameData,
    kind: BlueprintKind,
) -> Result<Gff, String> {
    let mut palette = categories(module, game, kind)?;
    let factions = faction_names(module);
    // Blueprints by category.
    let mut by_category: std::collections::BTreeMap<u8, Vec<(String, Struct)>> = Default::default();
    let own = module.keys_of(kind.restype()).filter_map(|k| Some((k.resref, module.gff(k)?.ok()?)));
    let all: Vec<(ResRef, Gff)> = own.chain(hak_blueprints(module, game, kind)).collect();
    for (resref, g) in &all {
        let Some(id) = category_of(kind, &g.root) else { continue };
        let name = blueprint_name(kind, &g.root, game);
        let leaf = entry_for(kind, *resref, &g.root, game, &factions);
        by_category.entry(id).or_default().push((name, leaf));
    }
    fn fill(
        list: &mut [Struct],
        by_category: &mut std::collections::BTreeMap<u8, Vec<(String, Struct)>>,
    ) {
        for node in list {
            if let Some(id) = node.integer("ID").and_then(|v| u8::try_from(v).ok())
                && let Some(mut leaves) = by_category.remove(&id)
            {
                // By name, then (for equal names) by resref.
                leaves.sort_by(|a, b| {
                    word_sort_key(&a.0).cmp(&word_sort_key(&b.0)).then_with(|| {
                        a.1.resref("RESREF")
                            .map(|r| r.to_string())
                            .cmp(&b.1.resref("RESREF").map(|r| r.to_string()))
                    })
                });
                let mut children = match node.get("LIST") {
                    Some(Value::List(l)) => l.clone(),
                    _ => Vec::new(),
                };
                children.extend(leaves.into_iter().map(|(_, s)| s));
                node.set("LIST", Value::List(children));
            }
            if let Some(Value::List(children)) = node.get_mut("LIST") {
                fill(children, by_category);
            }
        }
    }
    if let Some(Value::List(main)) = palette.root.get_mut("MAIN") {
        fill(main, &mut by_category);
    }
    Ok(palette)
}

/// A custom palette's categories, without blueprints: the skeleton's (the
/// module's own, in the order it has them; the game's or a hak's, by
/// name, as Aurora lists them), named in the game's bytes.
fn categories(module: &Module, game: &GameData, kind: BlueprintKind) -> Result<Gff, String> {
    let own = module.contains(&kind.skeleton_key());
    let skeleton = skeleton(module, game, kind)?;
    let name = |s: u32| game.string(StrRef(s)).unwrap_or_default();
    let mut palette = crate::new::custom_palette_in(&skeleton, name, !own);
    // (Categories a module named in Moonglow before 1.19.4 are UTF-8 in
    // its skeleton: in the game's bytes here.)
    if let Some(Value::List(main)) = palette.root.get_mut("MAIN") {
        names_in_game_bytes(main, game.codepage());
    }
    Ok(palette)
}

/// Puts the names of a palette's nodes that were left in UTF-8 (by
/// Moonglow before 1.19.4) in the game's bytes ([`game_bytes`]); whether
/// any changed.
fn names_in_game_bytes(list: &mut [Struct], codepage: Codepage) -> bool {
    let mut changed = false;
    for node in list {
        for label in ["NAME", "DELETE_ME"] {
            let Some(was) = node.string(label).map(<[u8]>::to_vec) else { continue };
            let now = game_bytes(&was, codepage);
            if now != was {
                node.set(label, Value::String(now));
                changed = true;
            }
        }
        if let Some(Value::List(children)) = node.get_mut("LIST") {
            changed |= names_in_game_bytes(children, codepage);
        }
    }
    changed
}

/// Makes every custom palette of the module anew ([`rebuild_custom_palette`]:
/// Build › Compile › Palettes); how many changed. The module's own
/// categories (its skeletons) named in UTF-8 before 1.19.4 are put in
/// the game's bytes too, for Aurora and the game to read.
pub fn rebuild_custom_palettes(module: &mut Module, game: &GameData) -> Result<usize, String> {
    let mut changed = 0;
    for kind in BlueprintKind::ALL {
        let key = kind.skeleton_key();
        if module.contains(&key)
            && let Some(Ok(mut own)) = module.gff(&key)
            && let Some(Value::List(main)) = own.root.get_mut("MAIN")
            && names_in_game_bytes(main, game.codepage())
        {
            let bytes = own.to_bytes().map_err(|e| e.to_string())?;
            module.set(key, bytes);
        }
        let g = rebuild_custom_palette(module, game, kind)?;
        let bytes = g.to_bytes().map_err(|e| e.to_string())?;
        if module.get(&kind.custom_key()) != Some(&bytes[..]) {
            module.set(kind.custom_key(), bytes);
            changed += 1;
        }
    }
    Ok(changed)
}

/// Whether the game has a blueprint other than in the module: in a hak,
/// the override folder or the game's own files.
fn elsewhere(game: &GameData, key: &mg_resman::ResKey) -> bool {
    use mg_resman::priority::MODULE;
    game.resman.find_where(key, |l| l.priority != MODULE).is_some()
}

fn elsewhere_gff(game: &GameData, key: &mg_resman::ResKey) -> Option<Gff> {
    use mg_resman::priority::MODULE;
    let rm = &game.resman;
    // (A copy that can't be read gives way to the one below it.)
    (rm.copies(key).into_iter())
        .filter(|&i| rm.layers()[i].priority != MODULE)
        .find_map(|i| rm.get_in(i, key).ok())
        .and_then(|bytes| Gff::read(&bytes).ok())
}

/// Where a palette's entries are, by ResRef (each one's path from `MAIN`
/// through the `LIST`s), and its categories, by id (the first, as
/// [`category_path`] finds it), from one walk.
#[derive(Default)]
struct Places {
    entries: std::collections::HashMap<ResRef, Vec<NodePath>>,
    categories: std::collections::HashMap<u8, NodePath>,
}

impl Places {
    fn of(main: &[Struct]) -> Places {
        fn walk(list: &[Struct], path: &mut Vec<usize>, out: &mut Places) {
            for (i, node) in list.iter().enumerate() {
                path.push(i);
                match node.resref("RESREF") {
                    Some(r) => out.entries.entry(r).or_default().push(path.clone()),
                    None => {
                        if let Some(id) = node.integer("ID").and_then(|v| u8::try_from(v).ok()) {
                            out.categories.entry(id).or_insert_with(|| path.clone());
                        }
                        if let Some(children) = node.list("LIST") {
                            walk(children, path, out);
                        }
                    }
                }
                path.pop();
            }
        }
        let mut out = Places::default();
        walk(main, &mut Vec::new(), &mut out);
        out
    }

    fn entries(&self, resref: ResRef) -> Vec<NodePath> {
        self.entries.get(&resref).cloned().unwrap_or_default()
    }
}

/// The path of the category with id `id` (the first, if a palette has it
/// twice).
fn category_path(list: &[Struct], id: u8, path: &mut Vec<usize>) -> Option<NodePath> {
    for (i, node) in list.iter().enumerate() {
        if node.resref("RESREF").is_some() {
            continue;
        }
        path.push(i);
        if node.integer("ID") == Some(i64::from(id)) {
            return Some(path.clone());
        }
        if let Some(children) = node.list("LIST")
            && let Some(found) = category_path(children, id, path)
        {
            return Some(found);
        }
        path.pop();
    }
    None
}

fn node_mut<'a>(main: &'a mut [Struct], path: &[usize]) -> Option<&'a mut Struct> {
    let (first, rest) = path.split_first()?;
    let mut node = main.get_mut(*first)?;
    for i in rest {
        node = node.list_mut("LIST")?.get_mut(*i)?;
    }
    Some(node)
}

fn node_at<'a>(main: &'a [Struct], path: &[usize]) -> Option<&'a Struct> {
    let (first, rest) = path.split_first()?;
    let mut node = main.get(*first)?;
    for i in rest {
        node = node.list("LIST")?.get(*i)?;
    }
    Some(node)
}

/// Takes the node at `path` out of the palette.
fn take_node(main: &mut Vec<Struct>, path: &[usize]) -> Option<Struct> {
    let (last, parent) = path.split_last()?;
    let list =
        if parent.is_empty() { Some(main) } else { node_mut(main, parent)?.list_mut("LIST") };
    let list = list.filter(|l| *last < l.len())?;
    Some(list.remove(*last))
}

/// Puts `entry` into the category at `category`, and that category's
/// entries in order by name, as Aurora's save leaves a category (entries
/// of one name in the order they had, the new one after them: its Save
/// As and Edit Copy captured in `palettes/`): Aurora puts a new or moved entry at
/// its place by name, then every category in order at its save. Moonglow
/// puts in order only the categories it puts an entry into, so that a
/// category the builder's change didn't reach keeps the file's order (and
/// its bytes); the nodes among the entries that aren't entries keep their
/// places.
fn insert_sorted(main: &mut [Struct], category: &[usize], entry: Struct, game: &GameData) {
    let Some(node) = node_mut(main, category) else { return };
    if node.list("LIST").is_none() {
        node.set("LIST", Value::List(Vec::new()));
    }
    let list = node.list_mut("LIST").expect("just made");
    list.push(entry);
    in_order(list, game);
}

/// A category's entries put in order by name (a stable sort: those of one
/// name keep their order), each into one of the places the entries had.
fn in_order(list: &mut [Struct], game: &GameData) {
    let slots: Vec<usize> =
        (0..list.len()).filter(|i| list[*i].resref("RESREF").is_some()).collect();
    let mut entries: Vec<Struct> =
        slots.iter().map(|i| std::mem::replace(&mut list[*i], Struct::new(0))).collect();
    entries.sort_by_cached_key(|s| word_sort_key(&name_of(s).text(game)));
    for (i, e) in slots.into_iter().zip(entries) {
        list[i] = e;
    }
}

/// The ids of a palette's categories that have no `LIST` field.
fn listless(list: &[Struct], out: &mut std::collections::HashSet<u8>) {
    for node in list {
        if node.resref("RESREF").is_some() {
            continue;
        }
        match node.list("LIST") {
            Some(children) => listless(children, out),
            None => out.extend(node.integer("ID").and_then(|v| u8::try_from(v).ok())),
        }
    }
}

/// Takes the empty `LIST` out of the categories `ids` (those that had
/// none): an entry put in and taken out again leaves the category as the
/// file had it, bytes and all.
fn drop_empty_lists(list: &mut [Struct], ids: &std::collections::HashSet<u8>) {
    for node in list {
        if node.resref("RESREF").is_some() {
            continue;
        }
        let id = node.integer("ID").and_then(|v| u8::try_from(v).ok());
        if node.list("LIST").is_some_and(<[Struct]>::is_empty)
            && id.is_some_and(|i| ids.contains(&i))
        {
            node.remove("LIST");
        } else if let Some(children) = node.list_mut("LIST") {
            drop_empty_lists(children, ids);
        }
    }
}

/// Whether a palette entry says what `wanted` (as [`entry_for`] makes
/// it) says: the same name shown (a talk-table string and the same text
/// written out are the same, as in Aurora), and for creatures the same
/// challenge rating and faction.
fn same_entry(kind: BlueprintKind, entry: &Struct, wanted: &Struct, game: &GameData) -> bool {
    name_of(entry).text(game) == name_of(wanted).text(game)
        && (kind != BlueprintKind::Creature
            || (entry.float("CR") == wanted.float("CR")
                && entry.string("FACTION") == wanted.string("FACTION")))
}

/// `entry` saying what `wanted` says: `wanted`'s fields, then those of
/// `entry` it doesn't have (a builder's or another tool's own) as they
/// were.
fn rewritten(entry: Struct, wanted: Struct) -> Struct {
    let mut out = wanted;
    out.id = entry.id;
    for f in entry.fields {
        let label = f.label.as_bytes();
        if !matches!(label, b"NAME" | b"STRREF" | b"DELETE_ME" | b"RESREF" | b"CR" | b"FACTION") {
            out.fields.push(f);
        }
    }
    out
}

/// The palette's categories made again from a skeleton that changed (the
/// module's categories edited, or the game's taken back): its entries go
/// into the categories of the same id, in the order they had, as they
/// are; those of a category the skeleton no longer has go with it.
fn restructured(
    palette: &Gff,
    module: &Module,
    game: &GameData,
    kind: BlueprintKind,
) -> Result<Gff, String> {
    fn entries(list: &[Struct], out: &mut std::collections::HashMap<u8, Vec<Struct>>) {
        for node in list {
            if node.resref("RESREF").is_some() {
                continue;
            }
            let children = node.list("LIST").unwrap_or(&[]);
            if let Some(id) = node.integer("ID").and_then(|v| u8::try_from(v).ok()) {
                let here = children.iter().filter(|c| c.resref("RESREF").is_some()).cloned();
                out.entry(id).or_default().extend(here);
            }
            entries(children, out);
        }
    }
    fn fill(list: &mut [Struct], by_id: &mut std::collections::HashMap<u8, Vec<Struct>>) {
        for node in list {
            if let Some(id) = node.integer("ID").and_then(|v| u8::try_from(v).ok())
                && let Some(leaves) = by_id.remove(&id)
                && !leaves.is_empty()
            {
                if node.list("LIST").is_none() {
                    node.set("LIST", Value::List(Vec::new()));
                }
                node.list_mut("LIST").expect("just made").extend(leaves);
            }
            if let Some(children) = node.list_mut("LIST") {
                fill(children, by_id);
            }
        }
    }
    let mut by_id = Default::default();
    entries(palette.root.list("MAIN").unwrap_or(&[]), &mut by_id);
    let mut fresh = categories(module, game, kind)?;
    if let Some(main) = fresh.root.list_mut("MAIN") {
        fill(main, &mut by_id);
    }
    Ok(fresh)
}

/// The module's custom palette of `kind` brought up to date with what
/// changed since `before` (the module as it was opened or last saved), as
/// Aurora keeps it: only the entries of the module's blueprints that were
/// added, changed or deleted since are touched; every other entry stays
/// as it is, with its fields, its place and its name (a `STRREF` stays
/// one), whether its blueprint is the module's, a hak's, the override
/// folder's or nowhere. `None`: the palette is as it was (and not written
/// again).
///
/// - A blueprint added, or one whose name, category (or, for a creature,
///   challenge rating or faction) no longer matches its entry: the entry
///   (a new one, as `entry_for` makes it, or the old one with what it
///   says made right, its other fields kept) goes into its category at
///   its place by name. A blueprint whose entry still matches keeps it
///   untouched. One hidden (category 255, or one the palette lacks) has
///   its entry taken out.
/// - A blueprint deleted from the module: its entry goes, unless a hak,
///   the override folder or the game still has the blueprint (the entry
///   is then that one's). A blueprint renamed (deleted and added in one
///   category under the same name) takes its old entry, in its place.
/// - The module's categories changed (its skeleton): the categories are
///   made again, each with the entries it had.
///
/// A module without the palette gets it made ([`rebuild_custom_palette`]).
pub fn update_custom_palette(
    module: &Module,
    before: &Module,
    game: &GameData,
    kind: BlueprintKind,
) -> Result<Option<Gff>, String> {
    if !module.contains(&kind.custom_key()) {
        return rebuild_custom_palette(module, game, kind).map(Some);
    }
    let restype = kind.restype();
    let skeleton_changed = resource_differs(module, before, &kind.skeleton_key());
    let changed: Vec<mg_resman::ResKey> = (module.keys_of(restype))
        .chain(before.keys_of(restype))
        .filter(|k| resource_differs(module, before, k))
        .copied()
        .collect();
    updated(module, Some(before), game, kind, changed, skeleton_changed)
}

/// The module's custom palette of `kind` brought up to date with the
/// blueprints `keys` alone ([`update_custom_palette`], every other
/// blueprint taken as its entry has it): those just read again from
/// outside Moonglow, to see whether they change the palette without
/// comparing every blueprint of the module. `None`: they don't, or the
/// module has no such palette.
pub fn update_custom_palette_for(
    module: &Module,
    game: &GameData,
    kind: BlueprintKind,
    keys: &[mg_resman::ResKey],
) -> Result<Option<Gff>, String> {
    if !module.contains(&kind.custom_key()) {
        return Ok(None);
    }
    let restype = kind.restype();
    let changed = keys.iter().filter(|k| k.restype == restype).copied().collect();
    updated(module, None, game, kind, changed, false)
}

/// [`update_custom_palette`] with what changed found: the blueprints
/// `changed` (in the module, changed or added; not in it, deleted), and
/// whether the module's categories did; `before`, the module as it was
/// opened or saved (its palette's categories without a `LIST` are kept
/// so, if they end empty).
fn updated(
    module: &Module,
    before: Option<&Module>,
    game: &GameData,
    kind: BlueprintKind,
    mut changed: Vec<mg_resman::ResKey>,
    skeleton_changed: bool,
) -> Result<Option<Gff>, String> {
    let key = kind.custom_key();
    let Some(data) = module.get(&key) else {
        return rebuild_custom_palette(module, game, kind).map(Some);
    };
    changed.sort();
    changed.dedup();
    if changed.is_empty() && !skeleton_changed {
        return Ok(None);
    }
    let mut palette = Gff::read(data).map_err(|e| format!("{key}: {e}"))?;
    // (Whether anything in it may have changed.)
    let mut touched = skeleton_changed;
    if skeleton_changed {
        palette = restructured(&palette, module, game, kind)?;
    }
    if palette.root.list("MAIN").is_none() {
        palette.root.set("MAIN", Value::List(Vec::new()));
        touched = true;
    }
    let main = palette.root.list_mut("MAIN").expect("just made");
    // The categories without a `LIST`, in the palette and in the file as
    // it was opened or saved.
    let mut had_no_list = std::collections::HashSet::new();
    listless(main, &mut had_no_list);
    if let Some(Some(Ok(file))) = before.map(|b| b.gff(&key)) {
        listless(file.root.list("MAIN").unwrap_or(&[]), &mut had_no_list);
    }
    let factions = faction_names(module);
    // Where the entries and categories are: found in one walk, and again
    // only after the palette changed shape. (A pull's blueprints, read
    // again with their names and categories as they were, change none:
    // two walks of a large palette for each took 44 ms for 250 items.)
    let mut places: Option<Places> = None;
    // Blueprints deleted, that the game no longer has anywhere: their
    // entries, for a renamed one to take, else to go.
    let mut gone: Vec<ResRef> = (changed.iter())
        .filter(|k| !module.contains(k) && !elsewhere(game, k))
        .map(|k| k.resref)
        .collect();
    for key in &changed {
        let (g, allow_insert) = if module.contains(key) {
            let Some(Ok(g)) = module.gff(key) else { continue };
            (g, true)
        } else if elsewhere(game, key) {
            let Some(g) = elsewhere_gff(game, key) else { continue };
            (g, false)
        } else {
            continue;
        };
        let here = places.get_or_insert_with(|| Places::of(main));
        let at = here.entries(key.resref);
        if at.is_empty() && !allow_insert {
            continue;
        }
        let category = category_of(kind, &g.root)
            .and_then(|id| here.categories.get(&id).map(|p| (id, p.clone())));
        let Some((id, category)) = category else {
            // Hidden, or in a category the palette lacks: in no palette.
            for path in at.iter().rev() {
                take_node(main, path);
            }
            if !at.is_empty() {
                (places, touched) = (None, true);
            }
            continue;
        };
        let wanted = entry_for(kind, key.resref, &g.root, game, &factions);
        let Some(first) = at.first() else {
            // New here. Renamed: the old entry in its place, if it is in
            // this category under this name.
            let shown = name_of(&wanted).text(game);
            let renamed = gone.iter().enumerate().find_map(|(i, r)| {
                let path = here.entries(*r).into_iter().find(|p| p.starts_with(&category))?;
                let entry = node_at(main, &path)?;
                (path.len() == category.len() + 1 && name_of(entry).text(game) == shown)
                    .then_some((i, path))
            });
            match renamed {
                Some((i, path)) => {
                    gone.remove(i);
                    let entry = node_mut(main, &path).expect("found");
                    *entry = rewritten(std::mem::replace(entry, Struct::new(0)), wanted);
                }
                None => insert_sorted(main, &category, wanted, game),
            }
            (places, touched) = (None, true);
            continue;
        };
        let entry = node_at(main, first).expect("found");
        let in_place = first.len() == category.len() + 1 && first.starts_with(&category);
        if in_place && same_entry(kind, entry, &wanted, game) {
            continue;
        }
        let old = take_node(main, first).expect("found");
        // (Taken out, the category's path may have moved up by one.)
        let category = category_path(main, id, &mut Vec::new()).expect("still there");
        insert_sorted(main, &category, rewritten(old, wanted), game);
        (places, touched) = (None, true);
    }
    // The entries of those gone, taken out from the last: each path still
    // holds as those after it go.
    let here = places.get_or_insert_with(|| Places::of(main));
    let mut paths: Vec<NodePath> = gone.iter().flat_map(|r| here.entries(*r)).collect();
    paths.sort();
    paths.dedup();
    for path in paths.iter().rev() {
        take_node(main, path);
    }
    if touched || !paths.is_empty() {
        drop_empty_lists(main, &had_no_list);
    }
    // (Nothing moved: as it was, without writing it to see.)
    if !touched && paths.is_empty() {
        return Ok(None);
    }
    let bytes = palette.to_bytes().map_err(|e| format!("{key}: {e}"))?;
    Ok((bytes[..] != *data).then_some(palette))
}

/// Brings every custom palette of the module up to date with what changed
/// since `before` ([`update_custom_palette`]), and gives every creature
/// entry its blueprint's challenge rating and faction
/// ([`creature_entries_made_right`]): what a save does. How many changed;
/// a palette with nothing to change is not written again.
pub fn update_custom_palettes(
    module: &mut Module,
    before: &Module,
    game: &GameData,
) -> Result<usize, String> {
    update_palettes(module, before, game, true)
}

/// [`update_custom_palettes`] for the palettes the module has alone (one
/// it lacks is not made): what a command line's change of blueprints
/// does, where no palette was asked for.
pub fn update_kept_custom_palettes(
    module: &mut Module,
    before: &Module,
    game: &GameData,
) -> Result<usize, String> {
    update_palettes(module, before, game, false)
}

fn update_palettes(
    module: &mut Module,
    before: &Module,
    game: &GameData,
    make_missing: bool,
) -> Result<usize, String> {
    let mut changed = 0;
    for kind in BlueprintKind::ALL {
        if !make_missing && !module.contains(&kind.custom_key()) {
            continue;
        }
        let mut made = update_custom_palette(module, before, game, kind)?;
        if kind == BlueprintKind::Creature {
            if let Some(g) = made.as_mut() {
                creature_entries_made_right(g, module, game);
            } else if let Some(mut g) = module.gff(&kind.custom_key()).and_then(Result::ok)
                && creature_entries_made_right(&mut g, module, game)
            {
                made = Some(g);
            }
        }
        if let Some(g) = made {
            let bytes = g.to_bytes().map_err(|e| e.to_string())?;
            if module.get(&kind.custom_key()) != Some(&bytes[..]) {
                module.set(kind.custom_key(), bytes);
                changed += 1;
            }
        }
    }
    Ok(changed)
}

/// Whether a blueprint, a category skeleton or the module's factions
/// differ between `module` and `before`: whether the custom palettes may
/// have something to bring up to date ([`update_custom_palettes`]), for a
/// command that writes the module to know without reading the game.
pub fn blueprints_changed(module: &Module, before: &Module) -> bool {
    let repute = mg_resman::ResKey::parse("repute", ResType::FAC).expect("valid");
    resource_differs(module, before, &repute)
        || BlueprintKind::ALL.iter().any(|kind| {
            resource_differs(module, before, &kind.skeleton_key())
                || (module.keys_of(kind.restype()))
                    .chain(before.keys_of(kind.restype()))
                    .any(|k| resource_differs(module, before, k))
        })
}

/// Gives every creature entry of a custom palette its blueprint's `CR`
/// and `FACTION` (the module's faction name), as Aurora's save does,
/// stale or not (its Save As, `captures/wave1/saveas.mod`): a creature
/// whose challenge rating changed with its level or its items, a faction
/// renamed (`repute.fac`) or a hak's blueprint changed move their entries
/// so. The blueprint is the module's, else the one the game reads (a
/// hak's, the override folder's); an entry whose blueprint is nowhere is
/// left as it is, and so is every other field. Whether any changed.
pub fn creature_entries_made_right(palette: &mut Gff, module: &Module, game: &GameData) -> bool {
    fn walk(list: &mut [Struct], right: &mut dyn FnMut(&mut Struct) -> bool) -> bool {
        let mut any = false;
        for node in list {
            if node.resref("RESREF").is_some() {
                any |= right(node);
            } else if let Some(children) = node.list_mut("LIST") {
                any |= walk(children, right);
            }
        }
        any
    }
    let factions = faction_names(module);
    let mut right = |entry: &mut Struct| -> bool {
        let Some(resref) = entry.resref("RESREF") else { return false };
        let key = mg_resman::ResKey::new(resref, ResType::UTC);
        let blueprint = match module.gff(&key) {
            Some(g) => g.ok(),
            None => game.resman.get(&key).ok().and_then(|d| Gff::read(&d).ok()),
        };
        let Some(g) = blueprint else { return false };
        let cr = Value::Float(g.root.float("ChallengeRating").unwrap_or(0.0));
        let faction = g
            .root
            .integer("FactionID")
            .and_then(|f| factions.get(usize::try_from(f).ok()?).map(Vec::as_slice))
            .unwrap_or(&[]);
        let mut any = false;
        if entry.get("CR") != Some(&cr) {
            entry.set("CR", cr);
            any = true;
        }
        if entry.string("FACTION") != Some(faction) {
            entry.set("FACTION", Value::String(faction.to_vec()));
            any = true;
        }
        any
    };
    palette.root.list_mut("MAIN").is_some_and(|main| walk(main, &mut right))
}

/// Takes a blueprint's entries out of a palette (Remove from Palette, on
/// an entry whose blueprint isn't the module's: a hak's, the override
/// folder's or one there is no more), every other node as it was, and a
/// category's `LIST` emptied so kept, as Aurora's Delete leaves it.
/// Whether any was.
pub fn remove_entries(palette: &mut Gff, resref: ResRef) -> bool {
    fn walk(list: &mut Vec<Struct>, resref: ResRef) -> bool {
        let before = list.len();
        list.retain(|n| n.resref("RESREF") != Some(resref));
        let mut any = list.len() != before;
        for node in list.iter_mut() {
            if node.resref("RESREF").is_none()
                && let Some(children) = node.list_mut("LIST")
            {
                any |= walk(children, resref);
            }
        }
        any
    }
    palette.root.list_mut("MAIN").is_some_and(|main| walk(main, resref))
}

/// Renames a blueprint's palette entries (a blueprint renamed everywhere):
/// each keeps its place and every other field. Whether any was.
pub fn rename_entries(palette: &mut Gff, from: ResRef, to: ResRef) -> bool {
    fn walk(list: &mut [Struct], from: ResRef, to: ResRef) -> bool {
        let mut any = false;
        for node in list {
            if node.resref("RESREF") == Some(from) {
                node.set("RESREF", Value::resref(to));
                any = true;
            } else if let Some(children) = node.list_mut("LIST") {
                any |= walk(children, from, to);
            }
        }
        any
    }
    palette.root.list_mut("MAIN").is_some_and(|main| walk(main, from, to))
}

#[cfg(test)]
mod kept_tests;

#[cfg(test)]
mod new_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// A node's name, as Aurora reads one (its Select Category and Refresh
    /// Palette on the skeleton of the capture `wave1/pal2-before.mod`): a
    /// StrRef before a name written out, that before `DELETE_ME`; and the
    /// palette built from it has the StrRef alone, as Aurora's.
    #[test]
    fn a_node_s_strref_comes_before_its_name_written_out() {
        let node = |fields: &[(&str, Value)]| {
            let mut s = Struct::new(1);
            for (label, value) in fields {
                s.set(label, value.clone());
            }
            s
        };
        let text = |t: &str| Value::String(t.as_bytes().to_vec());
        let both =
            node(&[("ID", Value::Byte(0)), ("NAME", text("Sk")), ("STRREF", Value::Dword(6688))]);
        let older = node(&[("ID", Value::Byte(1)), ("DELETE_ME", text("Older"))]);
        let named =
            node(&[("ID", Value::Byte(2)), ("NAME", text("Named")), ("DELETE_ME", text("Old"))]);
        let none = node(&[
            ("ID", Value::Byte(3)),
            ("NAME", text("Kept")),
            ("STRREF", Value::Dword(u32::MAX)),
        ]);
        assert_eq!(node_name(&both), PaletteName::StrRef(6688));
        assert_eq!(node_name(&older), PaletteName::Text(b"Older".to_vec()));
        assert_eq!(node_name(&named), PaletteName::Text(b"Named".to_vec()));
        assert_eq!(node_name(&none), PaletteName::Text(b"Kept".to_vec()), "no StrRef there");
        let mut skeleton = Gff::new(*b"ITP ");
        skeleton.root.set("MAIN", Value::List(vec![both, older, named]));
        let built = crate::new::custom_palette(&skeleton, |s| format!("Custom {}", s - 6687));
        let main = built.root.list("MAIN").unwrap();
        // By name: "Custom 1", "Named", "Older".
        assert_eq!(main[0].integer("STRREF"), Some(6688));
        assert!(main[0].get("NAME").is_none(), "the StrRef alone");
        assert_eq!(main[1].string("NAME"), Some(&b"Named"[..]));
        assert_eq!(main[2].string("NAME"), Some(&b"Older"[..]));
    }

    /// A skeleton whose categories are named in `DELETE_ME` alone (no
    /// StrRef, no `NAME`: a builder's palettes) keeps their names in the
    /// palette built from it, in the game's code page.
    #[test]
    fn categories_named_in_the_older_field_alone_keep_their_names() {
        let node = |name: &[u8], id: Option<u8>, children: Vec<Struct>| {
            let mut s = Struct::new(0);
            s.set("DELETE_ME", Value::String(name.to_vec()));
            if let Some(id) = id {
                s.set("ID", Value::Byte(id));
            }
            if !children.is_empty() {
                s.set("LIST", Value::List(children));
            }
            s
        };
        let mut skeleton = Gff::new(*b"ITP ");
        let branch = node(b"Aliados", None, vec![node(b"Compa\xF1eros", Some(3), Vec::new())]);
        skeleton.root.set("MAIN", Value::List(vec![branch]));
        let built = crate::new::custom_palette(&skeleton, |_| String::new());
        let main = built.root.list("MAIN").unwrap();
        assert_eq!(main[0].string("NAME"), Some(&b"Aliados"[..]));
        let leaf = &main[0].list("LIST").unwrap()[0];
        assert_eq!(leaf.string("NAME"), Some(&b"Compa\xF1eros"[..]));
        assert_eq!(written(leaf.string("NAME").unwrap()), "Compañeros");
        assert!(leaf.get("DELETE_ME").is_none(), "the palette has the name once");
        // And read back as a palette: named.
        assert_eq!(name_of(leaf), PaletteName::Text(b"Compa\xf1eros".to_vec()));
        // A name in UTF-8 (a blueprint's, as Moonglow writes it) is read
        // as that.
        assert_eq!(written("Kryształowa czaszka".as_bytes()), "Kryształowa czaszka");
    }

    /// A custom palette carries its blueprints' names, its factions' and
    /// its categories' as the game reads them: the bytes they have in the
    /// module, not UTF-8 (which the game's DM client showed as
    /// "HipÃ³lito", and a color token's bytes as others). A category left
    /// in UTF-8 by Moonglow before 1.19.4 is put right.
    #[test]
    fn a_custom_palette_carries_names_in_the_game_s_bytes() {
        use mg_core::{Gender, Language, LocString};
        let game = GameData::new(mg_resman::ResMan::new(), mg_tlk::Tlk::new(Language::ENGLISH));
        let mut module = Module::new();
        let key = |name: &str, t: ResType| mg_resman::ResKey::parse(name, t).unwrap();
        let category = |name: &[u8], id: u8| {
            let mut s = Struct::new(1);
            s.set("NAME", Value::String(name.to_vec()));
            s.set("ID", Value::Byte(id));
            s
        };
        for kind in BlueprintKind::ALL {
            let mut skeleton = Gff::new(*b"ITP ");
            // (The second as Moonglow wrote "Compañía" before: UTF-8.)
            let main = vec![category(b"Libros", 0), category("Compañía".as_bytes(), 1)];
            skeleton.root.set("MAIN", Value::List(main));
            module.set_gff(kind.skeleton_key(), &skeleton).unwrap();
        }
        let blueprint = |kind: BlueprintKind, name: &[u8], category: u8| {
            let mut g = Gff::new(*b"UTI ");
            let name = LocString::from_text(Language::ENGLISH, Gender::Male, name.to_vec());
            g.root.set(kind.name_field(), Value::LocString(name));
            g.root.set(kind.palette_field(), Value::Byte(category));
            g
        };
        let book = blueprint(BlueprintKind::Item, b"Hip\xf3lito", 0);
        module.set_gff(key("book", ResType::UTI), &book).unwrap();
        // (A color token's bytes are any: one that Windows-1252 has no
        // letter for among them.)
        let forge = blueprint(BlueprintKind::Item, b"<c5\xa9\x81>Forja</c>", 1);
        module.set_gff(key("forge", ResType::UTI), &forge).unwrap();
        let mut guard = blueprint(BlueprintKind::Creature, b"Guardi\xe1n", 0);
        guard.root.set("FactionID", Value::Word(1));
        module.set_gff(key("guard", ResType::UTC), &guard).unwrap();
        let mut repute = Gff::new(*b"FAC ");
        let faction = |name: &[u8]| {
            let mut s = Struct::new(0);
            s.set("FactionName", Value::String(name.to_vec()));
            s
        };
        let factions = vec![faction(b"PC"), faction(b"Compa\xf1\xeda")];
        repute.root.set("FactionList", Value::List(factions));
        module.set_gff(key("repute", ResType::FAC), &repute).unwrap();

        let items = rebuild_custom_palette(&module, &game, BlueprintKind::Item).unwrap();
        let main = items.root.list("MAIN").unwrap();
        let named = |node: &Struct| node.string("NAME").unwrap().to_vec();
        let leaf = |category: usize| main[category].list("LIST").unwrap()[0].clone();
        assert_eq!(named(&leaf(0)), b"Hip\xf3lito");
        assert_eq!(named(&leaf(1)), b"<c5\xa9\x81>Forja</c>");
        assert_eq!(named(&main[0]), b"Libros");
        assert_eq!(named(&main[1]), b"Compa\xf1\xeda", "a name left in UTF-8 is put right");
        // Made with the rest at a save: the module's own categories too.
        let mut saved = module.clone();
        rebuild_custom_palettes(&mut saved, &game).unwrap();
        let own = saved.gff(&BlueprintKind::Item.skeleton_key()).unwrap().unwrap();
        assert_eq!(named(&own.root.list("MAIN").unwrap()[1]), b"Compa\xf1\xeda");
        let creatures = rebuild_custom_palette(&module, &game, BlueprintKind::Creature).unwrap();
        let guard = &creatures.root.list("MAIN").unwrap()[0].list("LIST").unwrap()[0];
        assert_eq!(named(guard), b"Guardi\xe1n");
        assert_eq!(guard.string("FACTION"), Some(&b"Compa\xf1\xeda"[..]));
        // Read back, they show as they are written (and as they were when
        // they were UTF-8).
        let read = Palette::read(&items);
        assert_eq!(read.nodes[0].blueprints[0].name.text(&game), "Hipólito");
        assert_eq!(read.nodes[1].name.text(&game), "Compañía");
        assert_eq!(text_of("Compañía".as_bytes(), Codepage::WINDOWS_1252), "Compañía");
        assert_eq!(
            Palette::read(&creatures).nodes[0].blueprints[0].faction.as_deref(),
            Some("Compañía")
        );
        // A category named in Moonglow is written in the game's bytes; a
        // name the game's text cannot hold is refused, not written as "?".
        let mut skeleton = module.gff(&BlueprintKind::Item.skeleton_key()).unwrap().unwrap();
        let (path, _) = add_category(&mut skeleton, &[], "Año", Codepage::WINDOWS_1252).unwrap();
        let added = skeleton_node(&mut skeleton, &path).unwrap();
        assert_eq!(added.string("NAME"), Some(&b"A\xf1o"[..]));
        assert!(add_category(&mut skeleton, &[], "Żółw", Codepage::WINDOWS_1252).is_err());
        assert!(add_category(&mut skeleton, &[], "Żółw", Codepage::WINDOWS_1250).is_ok());
    }

    /// A skeleton as the game's: the placeholder, a group of two
    /// categories, a category.
    fn a_skeleton() -> Gff {
        let node =
            |strref: u32, id: Option<u8>, kind: Option<u8>, children: Option<Vec<Struct>>| {
                let mut s = Struct::new(1);
                s.set("STRREF", Value::Dword(strref));
                if let Some(id) = id {
                    s.set("ID", Value::Byte(id));
                }
                if let Some(kind) = kind {
                    s.set("TYPE", Value::Byte(kind));
                }
                if let Some(children) = children {
                    s.set("LIST", Value::List(children));
                }
                s
            };
        let special = vec![node(6688, Some(0), None, None), node(6689, Some(1), None, None)];
        let mut g = Gff::new(*b"ITP ");
        g.root.set(
            "MAIN",
            Value::List(vec![
                node(6733, None, Some(0), None),
                node(6687, None, Some(2), Some(special)),
                node(6782, Some(6), None, None),
            ]),
        );
        g.root.set("NEXT_USEABLE_ID", Value::Byte(7));
        g
    }

    /// Delete Category's: the categories the module's skeleton has and
    /// the game's lacks, and where one is.
    #[test]
    fn the_builder_s_categories_are_those_the_game_lacks() {
        let game = a_skeleton();
        let mut own = game.clone();
        let (_, ruins) = add_category(&mut own, &[], "Ruins", Codepage::WINDOWS_1252).unwrap();
        let (_, abyss) = add_category(&mut own, &[1], "Abyss", Codepage::WINDOWS_1252).unwrap();
        assert_eq!(builders_categories(&own, Some(&game)), [abyss, ruins]);
        assert_eq!(builders_categories(&game, Some(&game)), Vec::<u8>::new());
        assert_eq!(builders_categories(&own, None), Palette::read(&own).ids(), "no game's");
        assert_eq!(skeleton_path(&own, abyss), Some(vec![1, 2]));
        assert_eq!(skeleton_path(&own, ruins), Some(vec![3]));
        assert_eq!(skeleton_path(&own, 6), Some(vec![2]));
        assert_eq!(skeleton_path(&own, 200), None);
    }

    #[test]
    fn categories_are_added_renamed_and_removed() {
        let mut g = a_skeleton();
        assert!(is_placeholder(&g.root.list("MAIN").unwrap()[0]));
        assert!(!is_placeholder(&g.root.list("MAIN").unwrap()[1]));
        // A category at the top: the next id, and the count moves on.
        let (path, id) = add_category(&mut g, &[], " Ruins ", Codepage::WINDOWS_1252).unwrap();
        assert_eq!((path.as_slice(), id), (&[3][..], 7));
        assert_eq!(g.root.integer("NEXT_USEABLE_ID"), Some(8));
        let ruins = &g.root.list("MAIN").unwrap()[3];
        assert_eq!(ruins.string("NAME"), Some(&b"Ruins"[..]));
        assert_eq!(ruins.string("DELETE_ME"), Some(&b"Ruins"[..]), "BioWare's older field too");
        assert_eq!(ruins.integer("ID"), Some(7));
        // A group, and a category in it.
        let group = add_group(&mut g, &[], "Planar", Codepage::WINDOWS_1252).unwrap();
        assert_eq!(group, [4]);
        let (path, id) = add_category(&mut g, &group, "Abyss", Codepage::WINDOWS_1252).unwrap();
        assert_eq!((path.as_slice(), id), (&[4, 0][..], 8));
        // One in a group of the game's.
        let (path, id) = add_category(&mut g, &[1], "Custom 3", Codepage::WINDOWS_1252).unwrap();
        assert_eq!((path.as_slice(), id), (&[1, 2][..], 9));
        assert_eq!(Palette::read(&g).ids(), [0, 1, 9, 6, 7, 8]);
        // Renamed: its talk-table name goes.
        rename_category(&mut g, &[2], "Chests", Codepage::WINDOWS_1252).unwrap();
        let chests = &g.root.list("MAIN").unwrap()[2];
        assert_eq!((chests.string("NAME"), chests.get("STRREF")), (Some(&b"Chests"[..]), None));
        assert_eq!(chests.integer("ID"), Some(6), "its id stays: blueprints keep their category");
        // Removed, a group takes its categories with it.
        assert_eq!(remove_category(&mut g, &[4]), Ok(vec![8]));
        assert_eq!(remove_category(&mut g, &[1]), Ok(vec![0, 1, 9]));
        assert_eq!(Palette::read(&g).ids(), [6, 7]);
        // An id is never given twice, whatever was removed.
        assert_eq!(add_category(&mut g, &[], "New", Codepage::WINDOWS_1252).unwrap().1, 10);

        // What can't be done changes nothing.
        let before = g.clone();
        assert!(add_category(&mut g, &[], "  ", Codepage::WINDOWS_1252).is_err());
        assert!(add_category(&mut g, &[9], "Nowhere", Codepage::WINDOWS_1252).is_err());
        assert!(rename_category(&mut g, &[9], "Nothing", Codepage::WINDOWS_1252).is_err());
        assert!(remove_category(&mut g, &[]).is_err());
        assert!(remove_category(&mut g, &[9]).is_err());
        assert_eq!(g, before);
        // Past the last id, the first free one from the start.
        g.root.set("NEXT_USEABLE_ID", Value::Byte(255));
        assert_eq!(add_category(&mut g, &[], "Wrapped", Codepage::WINDOWS_1252).unwrap().1, 0);
    }

    /// GitHub issue 55: the base creature palette holds 0 to 50 and 253
    /// and 254 (Summoned Monsters, Familiars), its count at 51.
    #[test]
    fn a_category_takes_a_free_id_below_a_high_one() {
        let category = |id: u8| {
            let mut s = Struct::new(1);
            s.set("STRREF", Value::Dword(6000 + u32::from(id)));
            s.set("ID", Value::Byte(id));
            s
        };
        let mut g = Gff::new(*b"ITP ");
        g.root.set("MAIN", Value::List((0..=50).chain([253, 254]).map(category).collect()));
        g.root.set("NEXT_USEABLE_ID", Value::Byte(51));
        let add = |g: &mut Gff, name| add_category(g, &[], name, Codepage::WINDOWS_1252);
        assert_eq!(add(&mut g, "Wolves").unwrap().1, 51);
        assert_eq!(g.root.integer("NEXT_USEABLE_ID"), Some(52));
        // A count that runs into the high ones goes on past them, then back
        // to the first free one.
        g.root.set("NEXT_USEABLE_ID", Value::Byte(252));
        assert_eq!(add(&mut g, "Bats").unwrap().1, 252);
        assert_eq!(add(&mut g, "Rats").unwrap().1, 52);
        // Refused only when every id from 0 to 254 is taken.
        while add(&mut g, "More").is_ok() {}
        assert_eq!(Palette::read(&g).ids().len(), 255);
        let before = g.clone();
        assert!(add(&mut g, "One too many").is_err());
        assert_eq!(g, before);
    }

    #[test]
    fn categories_are_moved_and_put_in_order() {
        let ids = |g: &Gff| Palette::read(g).ids();
        let mut g = a_skeleton();
        assert_eq!(ids(&g), [0, 1, 6]);
        // Within the top: the last before the group.
        assert_eq!(move_category(&mut g, &[2], &[], 1), Ok(vec![1]));
        assert_eq!(ids(&g), [6, 0, 1]);
        // Down its own list: the place counted as it was before the move.
        assert_eq!(move_category(&mut g, &[1], &[], 3), Ok(vec![2]));
        assert_eq!(ids(&g), [0, 1, 6]);
        // Into a group that comes after it, whose place moves up by one.
        assert_eq!(move_category(&mut g, &[2], &[], 1), Ok(vec![1]));
        assert_eq!(move_category(&mut g, &[1], &[2], 1), Ok(vec![1, 1]));
        assert_eq!(ids(&g), [0, 6, 1]);
        // Out again, to the end.
        assert_eq!(move_category(&mut g, &[1, 1], &[], 9), Ok(vec![2]));
        assert_eq!(ids(&g), [0, 1, 6]);
        // Not into itself, nor from or to nowhere.
        let before = g.clone();
        assert!(move_category(&mut g, &[1], &[1], 0).is_err());
        assert!(move_category(&mut g, &[7], &[], 0).is_err());
        assert!(move_category(&mut g, &[2], &[7], 0).is_err());
        assert_eq!(g, before);

        // By name: the placeholder stays first.
        let name = |s: u32| match s {
            6687 => "Special".into(),
            6688 => "Zeta".into(),
            6689 => "Alpha".into(),
            6782 => "Containers".into(),
            _ => "Assign".into(),
        };
        sort_by_name(&mut g, &name);
        assert!(is_placeholder(&g.root.list("MAIN").unwrap()[0]));
        assert_eq!(ids(&g), [6, 1, 0], "Containers, then Special's Alpha and Zeta");
    }
}

#[cfg(test)]
mod source_tests {
    use mg_resman::{LayerClass, MemContainer, ResKey, ResMan, priority};

    use super::*;

    fn key(r: &str) -> ResKey {
        ResKey::new(ResRef::from_str(r).unwrap(), ResType::UTP)
    }

    fn holding(names: &[&str]) -> MemContainer {
        let mut c = MemContainer::new();
        names.iter().for_each(|n| c.insert(key(n), vec![0]));
        c
    }

    /// The load order the tests read: the game's archives and its patch,
    /// a hak of the install's, one of the user's, one unpacked into a
    /// folder, NWSync's content, the module, the override, a Steam
    /// Workshop item and the development folder; each holding one
    /// blueprint of its own, and the module one the game has too.
    fn load_order() -> ResMan {
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "key:nwn_base", LayerClass::Key, holding(&["g_key", "g_mine"]));
        rm.add(priority::PATCH, "patch", LayerClass::Directory, holding(&["g_patch"]));
        rm.add(priority::HAK, "hak:a", LayerClass::Erf, holding(&["h_install"]));
        rm.add(priority::HAK_USER, "hak:b", LayerClass::Erf, holding(&["h_user"]));
        rm.add(priority::HAK_USER, "hak:c", LayerClass::Directory, holding(&["h_folder"]));
        rm.add(priority::NWSYNC, "nwsync", LayerClass::NwSync, holding(&["h_nwsync"]));
        rm.add(priority::MODULE, mg_resman::MODULE_LABEL, LayerClass::Erf, holding(&["m_saved"]));
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, holding(&["o_over"]));
        rm.add(priority::WORKSHOP, "workshop", LayerClass::Directory, holding(&["o_shop"]));
        rm.add(priority::DEVELOPMENT, "development", LayerClass::Directory, holding(&["o_dev"]));
        rm
    }

    /// Each layer of the load order gives its blueprints their source;
    /// the module being edited comes first, and a blueprint nowhere has
    /// none.
    #[test]
    fn each_layer_gives_its_blueprints_their_source() {
        let rm = load_order();
        let mut m = Module::new();
        m.set(key("g_mine"), vec![0]);
        m.set(key("m_new"), vec![0]);
        let of = |r: &str, module: Option<&Module>| Source::of(&key(r), module, &rm);
        for (r, want) in [
            ("g_key", Source::Game),
            ("g_patch", Source::Game),
            ("h_install", Source::Hak),
            ("h_user", Source::Hak),
            ("h_folder", Source::Hak),
            ("h_nwsync", Source::Hak),
            ("m_saved", Source::Module),
            ("o_over", Source::Override),
            ("o_shop", Source::Override),
            ("o_dev", Source::Override),
        ] {
            assert_eq!(of(r, None), Some(want), "{r}");
        }
        assert_eq!(of("g_mine", None), Some(Source::Game), "the load order alone");
        assert_eq!(of("g_mine", Some(&m)), Some(Source::Module), "the module's own copy");
        assert_eq!(of("m_new", Some(&m)), Some(Source::Module), "not saved yet");
        assert_eq!(of("nowhere", Some(&m)), None);
        let names: Vec<&str> = Source::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(names, ["Game", "Haks", "Module", "Override"]);
    }

    fn blueprint(r: &str) -> PaletteBlueprint {
        PaletteBlueprint {
            resref: ResRef::from_str(r).unwrap(),
            name: PaletteName::Text(r.as_bytes().to_vec()),
            cr: None,
            faction: None,
            source: None,
        }
    }

    fn node(name: &str, children: Vec<PaletteNode>, bps: &[&str]) -> PaletteNode {
        PaletteNode {
            name: PaletteName::Text(name.as_bytes().to_vec()),
            id: None,
            children,
            blueprints: bps.iter().map(|r| blueprint(r)).collect(),
        }
    }

    /// A palette's blueprints are given their sources, and the palette
    /// without the game's leaves those out, and a category they alone
    /// filled, but keeps a category that was empty already.
    #[test]
    fn the_palette_without_the_game_s_blueprints() {
        let rm = load_order();
        let mut p = Palette {
            nodes: vec![
                node("Stock", vec![node("Deeper", vec![], &["g_patch"])], &["g_key"]),
                node("Mixed", vec![], &["g_key", "h_user", "o_over", "nowhere"]),
                node("Empty", vec![], &[]),
            ],
        };
        p.find_sources(BlueprintKind::Placeable, None, &rm);
        let sources: Vec<Option<Source>> = p.nodes[1].blueprints.iter().map(|b| b.source).collect();
        assert_eq!(sources, [Some(Source::Game), Some(Source::Hak), Some(Source::Override), None]);
        assert_eq!(p.nodes[0].children[0].blueprints[0].source, Some(Source::Game));
        let left = p.without_game();
        let names: Vec<String> = left
            .nodes
            .iter()
            .map(|n| {
                written(match &n.name {
                    PaletteName::Text(t) => t,
                    PaletteName::StrRef(_) => unreachable!(),
                })
            })
            .collect();
        assert_eq!(names, ["Mixed", "Empty"]);
        let kept: Vec<String> =
            left.nodes[0].blueprints.iter().map(|b| b.resref.to_string()).collect();
        assert_eq!(kept, ["h_user", "o_over", "nowhere"]);
    }

    /// A layer whose resources are listed and can't be read.
    #[derive(Debug)]
    struct Broken(MemContainer);

    impl mg_resman::Container for Broken {
        fn contains(&self, key: &ResKey) -> bool {
            self.0.contains(key)
        }
        fn read(&self, key: &ResKey) -> Result<std::borrow::Cow<'_, [u8]>, mg_resman::ResError> {
            Err(mg_resman::ResError::NotFound(*key))
        }
        fn keys(&self) -> Box<dyn Iterator<Item = ResKey> + '_> {
            self.0.keys()
        }
        fn len(&self) -> usize {
            self.0.len()
        }
    }

    /// The blueprint under the module's: a copy that can't be read gives
    /// way to the one below it, the module's layer is passed over, and a
    /// recording sees the copy taken. The haks' blueprints are the highest
    /// hak's, and a module with no haks is noted too: one may be added.
    #[test]
    fn the_layers_blueprints_are_read_where_a_recording_sees_them() {
        use mg_resman::{ListOf, Read};
        let utp = |tag: &str| {
            let mut g = Gff::new(*b"UTP ");
            g.root.set("Tag", Value::String(tag.as_bytes().to_vec()));
            g.to_bytes().unwrap()
        };
        let holds = |names: &[(&str, &str)]| {
            let mut c = MemContainer::new();
            names.iter().for_each(|(n, tag)| c.insert(key(n), utp(tag)));
            c
        };
        let tlk = || mg_tlk::Tlk::new(mg_core::Language::ENGLISH);
        let tag = |g: &Gff| String::from_utf8(g.root.string("Tag").unwrap().to_vec()).unwrap();
        let hits = |reads: &[Read]| -> Vec<String> {
            let of = |r: &Read| match r {
                Read::Hit { layer, .. } => Some(layer.clone()),
                _ => None,
            };
            reads.iter().filter_map(of).collect()
        };

        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, holds(&[("chest", "base")]));
        rm.add(priority::HAK, "hak:bad", LayerClass::Erf, Broken(holds(&[("chest", "bad")])));
        let module_layer = holds(&[("chest", "module"), ("own", "module")]);
        rm.add(priority::MODULE, mg_resman::MODULE_LABEL, LayerClass::Erf, module_layer);
        let game = GameData::new(rm, tlk());
        assert!(elsewhere(&game, &key("chest")) && !elsewhere(&game, &key("own")));
        let r = game.resman.record();
        assert_eq!(tag(&elsewhere_gff(&game, &key("chest")).unwrap()), "base");
        let seen = hits(&r.finish());
        assert!(seen.iter().any(|l| l == "base"), "{seen:?}");
        assert!(seen.iter().all(|l| l != mg_resman::MODULE_LABEL), "{seen:?}");
        assert!(elsewhere_gff(&game, &key("own")).is_none());

        let mut rm = ResMan::new();
        rm.add(priority::HAK, "hak:a", LayerClass::Erf, holds(&[("one", "a"), ("two", "a")]));
        rm.add(priority::HAK, "hak:b", LayerClass::Erf, holds(&[("one", "b"), ("also", "b")]));
        rm.add(priority::KEY, "base", LayerClass::Key, holds(&[("stock", "base")]));
        let game = GameData::new(rm, tlk());
        let r = game.resman.record();
        let found = hak_blueprints(&Module::new(), &game, BlueprintKind::Placeable);
        let names: Vec<(String, String)> =
            found.iter().map(|(r, g)| (r.to_string(), tag(g))).collect();
        let want = [("one", "a"), ("two", "a"), ("also", "b")];
        assert_eq!(names, want.map(|(n, t)| (n.to_string(), t.to_string())));
        assert_eq!(hits(&r.finish()).len(), 3);

        let mut rm = ResMan::new();
        rm.add(priority::KEY, "base", LayerClass::Key, holds(&[("stock", "base")]));
        let game = GameData::new(rm, tlk());
        let r = game.resman.record();
        assert!(hak_blueprints(&Module::new(), &game, BlueprintKind::Placeable).is_empty());
        let reads = r.finish();
        assert!(matches!(&reads[..], [Read::Listing { of: ListOf::All, .. }]), "{reads:?}");
    }
}
