//! Quick Open (M3's T8; SPEC sections 6, 12 and 13: the Command Palette
//! extended to resources): the Top Bar's field "Go to resource or command"
//! and the popover of what it finds under it.
//!
//! What it finds, best first, in three groups:
//!
//! 1. the module's resources, by their file's name (`hello.nss`, as the
//!    Module panel's Filter finds them; so by ResRef too, as the Resources
//!    panel's search does) and, for an area or a blueprint, by its name
//!    (the Filter's other field; the objects placed in an area, their
//!    names and tags, which the Filter also looks through, are left out);
//! 2. the commands: those of the menus, the plugins' commands and entries
//!    and the project's commands (`commands::found`), grayed where they
//!    cannot run now;
//! 3. the load order's resources (the game's, the haks', override's: of
//!    each the copy in the highest layer but the module's own), which open
//!    read-only as the Resources panel opens them; one the module has too
//!    is listed once, as the module's.
//!
//! A last word naming a type narrows the resources to it: `.utc` (alone
//! or after other words), or an extension after another word (`hello
//! nss`) ([`Query`]).
//!
//! Within a group (the rule [`rank`] keeps, held by the unit tests): first
//! those that open in an editor or a viewer of their own (a picture and a
//! sound among them), then those shown only as their bytes (a compiled
//! script, a debug file, a walkmesh: [`has_own_view`]), each half in the
//! order that follows. The
//! whole of what is typed (its words joined by one space, case and
//! accents aside) equal to a field, then a field that starts with it, then
//! one where it starts a word (after a character that is no letter or
//! digit: `formosa` in `m1q3_formosa_9`, `nss` in `hello.nss`), then one
//! that holds it anywhere; then rows that hold every word apart (`sword
//! iron` in "Iron Sword"), and last a command found only with its menu's
//! name (`mod build` finds Verify Module in the Build menu). At one tier,
//! a match on the name before one on the ResRef before one on the file's
//! name (the ResRef with its extension); then the shorter name, then the
//! name, the ResRef and the extension in alphabetical order.
//!
//! What is typed after a `>` looks among the commands alone (Ctrl+Shift+P
//! and Help › Command Palette… open the field with it). SPEC names no other
//! prefix. With nothing typed: the areas of this module opened lately, most
//! recent first (`Settings::recent_areas`); the areas of other recent
//! modules cannot be opened without opening their module, so they are not
//! offered. With no module open: the recent modules, then the commands
//! that work without one. While the field has the keys, the window's
//! commands that change the module or a tab wait ([`runs_from_field`]).
//!
//! The index is made lazily, the first time the field opens: the module's
//! part again only when the workspace's revision changes
//! ([`ModuleStamp`]); the load order's part only when the layers it is
//! made of (all but the module's) changed, looked at when its generation
//! (`Moonglow::load_order`) moves. Names (a blueprint's means reading it)
//! are taken a few at a time, within [`BUDGET`] a frame, and the load
//! order's part is made on a thread of its own where the window runs its
//! work in the background (`Moonglow::background_jobs`), which gives up
//! at once when the game's data is to be let go of: meanwhile the field
//! works on what is in hand and its last row says "Indexing…". At rest
//! (closed) it costs nothing but the field's drawing. The load order's
//! part is kept while a module stays open (Quick Open opens again at
//! once), let go of when its layers change or the game's data is read
//! again, and not kept without game data: for 380,000 resources its
//! entries hold a key, where its file's name is in one shared text, its
//! layer and whether it has a view of its own (at most 40 bytes each,
//! 22 MB with the shared text for the game and 150 haks).

use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use egui::{Rect, Ui};
use mg_core::ResType;
use mg_core::text::{Needle, fold};
use mg_resman::ResKey;
pub(crate) use mg_search::parse;
pub use mg_search::{COMMANDS, MOST};
use mg_search::{Part, Query, Tier, matches, query_of, rank, ranked_matches, tier_of};

use crate::commands::{self, Choice, Id};
use crate::icons::Icon;
use crate::{Action, Moonglow, Tab};

/// The field's accessible name (and the icon button's, in a narrow
/// window).
pub const NAME: &str = "Quick Open";
/// What the field says while empty (`Main.png`).
pub const HINT: &str = "Go to resource or command";
/// The popover's group: its rows are found inside it.
pub const RESULTS: &str = "Quick Open Results";
/// The time a frame gives to naming the module's areas and blueprints,
/// and the most a build may take on the frame before it goes to a thread.
pub const BUDGET: Duration = Duration::from_millis(2);
/// The popover's rows' height (`.menu-row`).
const ROW: f32 = mg_uikit::metrics::MENU_ROW;
/// The gap between the field and the popover (`.popover.below`: 4 px).
const BELOW: f32 = 4.0;
/// The least room kept between the popover and the window's edges.
const EDGE: f32 = 8.0;
/// The popover's widest where its rows want more than the field's width.
const WIDEST: f32 = 640.0;

/// The field's id (its text edit's): the same in the Top Bar and over it.
pub fn field_id() -> egui::Id {
    egui::Id::unique("quick-open-field")
}

/// Whether a resource opens in an editor or a viewer of its own: a tab of
/// its kind (`Tab::for_resource`: a script, an area, a blueprint, a model,
/// any other GFF's tree...), or, read-only, a 2DA's table, a text, a
/// picture or a sound (`browser::resource_ui`, the viewers since M5's W6);
/// not one shown only as its bytes (a compiled script, a script's debug
/// file, a walkmesh). Quick Open lists those first.
pub(crate) fn has_own_view(key: ResKey) -> bool {
    Tab::for_resource(key).is_some()
        || key.restype == ResType::TWODA
        || crate::browser::TEXT_TYPES.contains(&key.restype)
        || crate::viewers::is_picture(key.restype)
        || crate::viewers::is_sound(key.restype)
}

/// A layer as the popover names where a resource comes from.
fn shown_layer(layer: &mg_resman::Layer) -> String {
    match layer.class {
        mg_resman::LayerClass::Key => "Game".to_string(),
        _ => layer.label.clone(),
    }
}

/// A command as the popover ranks it: the palette's row, its name and
/// menu folded.
#[derive(Clone, Debug)]
pub(crate) struct CommandRow {
    pub(crate) row: commands::Row,
    name_fold: String,
    menu_fold: String,
    /// Its other words folded (Aurora's caption, `Row::also`).
    also_fold: String,
}

impl CommandRow {
    pub(crate) fn new(row: commands::Row) -> CommandRow {
        CommandRow {
            name_fold: fold(&row.label),
            menu_fold: fold(&row.menu),
            also_fold: fold(&row.also),
            row,
        }
    }

    /// How it matches, if it does: by its name or its other words (the
    /// better of the two), else (last) with its menu's.
    pub(crate) fn score(&self, needle: &Needle, query: &str) -> Option<Tier> {
        let by = |field: &str| {
            (!field.is_empty())
                .then(|| {
                    tier_of(field, query)
                        .or_else(|| needle.finds_in(&[field]).then_some(Tier::Scattered))
                })
                .flatten()
        };
        let named = match (by(&self.name_fold), by(&self.also_fold)) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        named.or_else(|| {
            needle.finds_in(&[&self.name_fold, &self.menu_fold]).then_some(Tier::WithMenu)
        })
    }
}

/// The commands found, best first (the rule of the module's comment;
/// commands that rank alike keep the menus' order).
pub(crate) fn rank_commands(rows: &[CommandRow], needle: &Needle, query: &str) -> Vec<usize> {
    let mut found: Vec<(Tier, usize, usize)> = rows
        .iter()
        .enumerate()
        .filter_map(|(i, r)| r.score(needle, query).map(|t| (t, r.name_fold.chars().count(), i)))
        .collect();
    // (Stable: the menus' order among equals.)
    found.sort_by_key(|(t, len, _)| (*t, *len));
    found.into_iter().map(|(_, _, i)| i).collect()
}

/// What choosing a row does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// A resource of the module: opened as the Module panel opens it.
    Resource(ResKey),
    /// A load-order resource: opened read-only, as the Resources panel
    /// opens it.
    Game(ResKey),
    /// A command, run as its menu row runs it.
    Command(Choice),
    /// A recent module, opened as File › Recent Modules opens it.
    Module(PathBuf),
    /// The game's own `dialog.tlk`, read-only in the Talk Table tab (M4's
    /// U17): no resource of the load order (a hak's own `dialog.tlk` is
    /// one, and opens as the Resources panel opens it).
    GameTalk,
}

/// A row of the popover.
#[derive(Clone, Debug)]
pub(crate) struct Hit {
    pub(crate) target: Target,
    pub(crate) name: String,
    /// Dim after the name: the ResRef and type, a command's menu, a
    /// load-order resource's layer, a recent module's folder.
    pub(crate) detail: String,
    pub(crate) icon: Icon,
    /// A command's key, as its key cap shows it.
    pub(crate) key: String,
    pub(crate) enabled: bool,
    /// Why it cannot run now (a grayed command's tip).
    pub(crate) why: String,
}

/// What the popover shows for what is typed.
#[derive(Clone, Debug, Default)]
pub(crate) struct Found {
    pub(crate) hits: Vec<Hit>,
    /// How many more were found than shown.
    pub(crate) more: usize,
    /// The load order's part of the index is still being made.
    pub(crate) indexing: bool,
}

/// What the module's part of the index was made from: the workspace's
/// revision, which changes whenever its module does (a command, an undo,
/// a file read again from outside: `Workspace::adopt`) and which no other
/// workspace has had.
type ModuleStamp = u64;

/// The layers a load-order part is made from: each one's label and
/// fingerprint (`Layer::fingerprint`), the module's own aside.
type Layers = Vec<(String, u64)>;

/// Where a test holds a build of the load order's part back
/// ([`QuickOpen::hold_builds`]).
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldAt {
    /// Before it reads the load order (holding the game's data).
    Start,
    /// With its part made, before it hands it over (the game's data let
    /// go of).
    Handing,
}

/// A build of the load order's part on a thread.
#[derive(Debug)]
struct Building {
    layers: Layers,
    /// Where it hands its part back (none: it gave up).
    rx: mpsc::Receiver<Option<(Part, Duration)>>,
    /// Set to have it give up (the game's data is to be let go of, the
    /// module closes, the window ends).
    cancel: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Building {
    /// Has it give up, and waits for its thread (it looks at the flag
    /// every few thousand resources, and every millisecond while a test
    /// holds it).
    fn stop(mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// The index, made when first asked for and again only when what it was
/// made from changed.
#[derive(Debug, Default)]
pub(crate) struct Index {
    module_for: Option<ModuleStamp>,
    /// The module's own resources.
    own: Part,
    /// How many of `own` have been looked at for a name.
    named: usize,
    /// The load order's generation (`Moonglow::load_order`) `game` is
    /// taken as current for.
    game_for: Option<u64>,
    game: Arc<Part>,
    /// The layers `game` was made from.
    game_layers: Option<Layers>,
    /// The load order's resources the module has (it overrides them, and
    /// lists them as its own), one bit each, and what that was worked out
    /// for: the module's stamp and the load order's build.
    hidden: Vec<u64>,
    hidden_for: Option<(ModuleStamp, u32)>,
    building: Option<Building>,
    /// A test's hold on the next build ([`QuickOpen::hold_builds`]).
    hold: Option<(HoldAt, mpsc::Receiver<()>)>,
    /// How many times each part was made, and how many builds gave up
    /// (for the tests).
    pub(crate) module_builds: u32,
    pub(crate) game_builds: u32,
    pub(crate) gave_up: Arc<AtomicU32>,
    /// How long the last build of the load order's part took, and of the
    /// module's.
    pub(crate) game_took: Duration,
    pub(crate) module_took: Duration,
}

impl Drop for Index {
    fn drop(&mut self) {
        if let Some(b) = self.building.take() {
            b.stop();
        }
    }
}

/// The load order's resources as the index holds them: of each, the copy
/// in the highest of its layers but the module's own (whose resources are
/// the module's group), so the module's layer is no part of it; `None`
/// where `cancel` was set meanwhile.
pub(crate) fn game_entries(resman: &mg_resman::ResMan, cancel: &AtomicBool) -> Option<Part> {
    let layers = resman.layers();
    let labels: Vec<Arc<str>> = layers.iter().map(|l| Arc::from(shown_layer(l))).collect();
    let mut seen = std::collections::HashSet::new();
    let mut keys = Vec::new();
    for (n, (i, key)) in resman.keys_where(|l| l.label != mg_resman::MODULE_LABEL).enumerate() {
        if n % 4096 == 0 && cancel.load(Ordering::Relaxed) {
            return None;
        }
        if seen.insert(key) {
            keys.push((key, i as u16));
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    Some(Part::new(keys, labels, has_own_view))
}

/// The layers `resman`'s load-order part is made from ([`Layers`]).
fn layers_of(resman: &mg_resman::ResMan) -> Layers {
    (resman.layers().iter())
        .filter(|l| l.label != mg_resman::MODULE_LABEL)
        .map(|l| (l.label.clone(), l.fingerprint))
        .collect()
}

impl Index {
    /// The module's part made again where its workspace changed
    /// ([`ModuleStamp`]), and named a few more of it (all of it where the
    /// window waits for its work, as tests have it).
    fn module_part(app: &mut Moonglow) {
        let Moonglow { ws, quick_open, area_names, game, .. } = app;
        let index = &mut quick_open.index;
        let Some(ws) = ws.as_ref() else {
            if index.module_for.is_some() {
                index.module_for = None;
                index.own = Part::default();
                index.named = 0;
            }
            return;
        };
        let stamp = ws.revision();
        if index.module_for != Some(stamp) {
            let began = Instant::now();
            // (The names already known kept, while they are looked at
            // again: a module changed by one edit keeps showing them.)
            index.own.rebuild(ws.module.keys().map(|k| (*k, 0)).collect(), has_own_view);
            index.named = 0;
            index.module_for = Some(stamp);
            index.module_builds += 1;
            index.module_took = began.elapsed();
        }
        let began = Instant::now();
        let game = game.as_deref();
        while index.named < index.own.len() {
            let at = index.named;
            let key = index.own.key(at);
            let named = if key.restype == ResType::ARE {
                Some(area_names.name(ws, game, key.resref))
            } else if mg_area::ObjectKind::from_restype(key.restype).is_some() {
                Some(area_names.blueprint(ws, game, key))
            } else {
                None
            };
            if let Some(name) = named {
                index.own.set_name(at, Some(name));
            }
            index.named += 1;
            if quick_open.background && began.elapsed() > BUDGET {
                break;
            }
        }
    }

    /// The load order's part, current for this generation: kept where the
    /// layers it was made from are those of now (a save, an area made, a
    /// file of the module's read again move the generation and touch only
    /// the module's layer); a build's part taken whenever it arrives, if
    /// its layers are those of now; else made again, on a thread where
    /// the window runs its work in the background, else at once. A part
    /// of other layers is let go of as a new one is begun.
    fn game_part(app: &mut Moonglow, ctx: &egui::Context) {
        let generation = app.load_order;
        let layers = app.game.as_ref().map(|g| layers_of(&g.resman));
        let index = &mut app.quick_open.index;
        if let Some(b) = &index.building {
            match b.rx.try_recv() {
                Ok(Some((part, took))) => {
                    let b = index.building.take().expect("a build");
                    if Some(&b.layers) == layers.as_ref() {
                        index.game = Arc::new(part);
                        index.game_layers = Some(b.layers.clone());
                        index.game_took = took;
                        index.game_builds += 1;
                        index.hidden_for = None;
                    }
                    b.stop();
                }
                Ok(None) | Err(mpsc::TryRecvError::Disconnected) => {
                    index.building.take().expect("a build").stop();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if index.game_for == Some(generation) {
            return;
        }
        let Some(game) = app.game.clone() else {
            index.forget_game();
            index.game_for = Some(generation);
            index.game_builds += 1;
            return;
        };
        let layers = layers.expect("the game's layers");
        if index.game_layers.as_ref() == Some(&layers) {
            index.game_for = Some(generation);
            return;
        }
        if index.building.as_ref().is_some_and(|b| b.layers == layers) {
            return;
        }
        // (Never a part of other layers beside the new one.)
        index.forget_game();
        if app.background_jobs {
            let (tx, rx) = mpsc::channel();
            let cancel = Arc::new(AtomicBool::new(false));
            let gave_up = index.gave_up.clone();
            let hold = index.hold.take();
            let ctx = ctx.clone();
            let stop = cancel.clone();
            let thread = std::thread::spawn(move || {
                // (A test's hold: the flag looked at every millisecond.)
                let held = |at: HoldAt| {
                    let Some((when, gate)) = &hold else { return true };
                    if *when != at {
                        return true;
                    }
                    loop {
                        if stop.load(Ordering::Relaxed) {
                            return false;
                        }
                        match gate.recv_timeout(Duration::from_millis(1)) {
                            Err(mpsc::RecvTimeoutError::Timeout) => {}
                            _ => return true,
                        }
                    }
                };
                let began = Instant::now();
                let part = held(HoldAt::Start).then(|| game_entries(&game.resman, &stop)).flatten();
                // (The game's data let go of at once: what changes it waits
                // for every holder, `Moonglow::release_game_data`.)
                drop(game);
                let part = part.filter(|_| held(HoldAt::Handing));
                if part.is_none() {
                    gave_up.fetch_add(1, Ordering::Relaxed);
                }
                let _ = tx.send(part.map(|p| (p, began.elapsed())));
                ctx.request_repaint();
            });
            index.building = Some(Building { layers, rx, cancel, thread: Some(thread) });
        } else {
            let began = Instant::now();
            let never = AtomicBool::new(false);
            if let Some(part) = game_entries(&game.resman, &never) {
                index.game = Arc::new(part);
                index.game_layers = Some(layers);
                index.game_took = began.elapsed();
                index.game_for = Some(generation);
                index.game_builds += 1;
                index.hidden_for = None;
            }
        }
    }

    /// The load order's part let go of (with a build under way).
    pub(crate) fn forget_game(&mut self) {
        if let Some(b) = self.building.take() {
            b.stop();
        }
        self.game = Arc::new(Part::default());
        self.game_layers = None;
        self.game_for = None;
        self.hidden = Vec::new();
        self.hidden_for = None;
    }

    /// A build under way gives up (the game's data is to be let go of);
    /// it is begun again the next time Quick Open opens.
    pub(crate) fn give_up_build(&mut self) {
        if let Some(b) = self.building.take() {
            b.stop();
            self.game_for = None;
        }
    }

    /// The load order's resources the module has, worked out again where
    /// either changed ([`Index::hidden`]).
    fn hide(&mut self, ws: Option<&mg_edit::Workspace>) {
        let now = (self.module_for.unwrap_or(u64::MAX), self.game_builds);
        if self.hidden_for == Some(now) {
            return;
        }
        let mut hidden = vec![0u64; self.game.len().div_ceil(64)];
        if let Some(ws) = ws {
            for key in ws.module.keys() {
                if let Some(i) = self.game.position(key) {
                    hidden[i / 64] |= 1 << (i % 64);
                }
            }
        }
        self.hidden = hidden;
        self.hidden_for = Some(now);
    }

    /// Whether the index is still being made (names or the load order).
    fn indexing(&self) -> bool {
        self.building.is_some() || self.named < self.own.len()
    }
}

/// What an earlier query found, to narrow from as more is typed (typing
/// on only ever narrows: every word of the shorter query is part of a
/// word of the longer).
#[derive(Debug, Default)]
struct Narrowed {
    text: String,
    query_text: String,
    restype: Option<ResType>,
    module_for: Option<ModuleStamp>,
    named: usize,
    game_for: Option<(u32, Option<(ModuleStamp, u32)>)>,
    own: Vec<u32>,
    /// The best of `own`, in order.
    own_best: Vec<u32>,
    /// How many of the load order's hold every word, and the best.
    game_found: usize,
    game_best: Vec<u32>,
}

/// The keys pressed in the field this frame for the popover.
#[derive(Clone, Copy, Debug, Default)]
struct Keys {
    /// Rows to move by (Down and Up: one, wrapping; the Page keys: a page).
    step: isize,
    wrap: bool,
    enter: bool,
    escape: bool,
}

#[derive(Debug, Clone)]
struct ResultsCache {
    text: String,
    commands_only: bool,
    sig: u64,
    found: std::sync::Arc<Found>,
    want: Option<(u32, f32)>,
}

/// Quick Open's state.
#[derive(Debug, Default)]
pub struct QuickOpen {
    /// What is typed.
    pub text: String,
    /// Open: the field has the keys and the popover is under it.
    pub open: bool,
    /// The row Enter runs, among those shown.
    pub selected: usize,
    /// The field is to take the keys (opened by a key or a menu).
    focus_asked: bool,
    /// The widget that had the keys before (Escape gives them back).
    pub(crate) return_to: Option<egui::Id>,
    pub(crate) index: Index,
    narrowed: Narrowed,
    /// The keys of this frame, read before the field took them.
    keys: Keys,
    /// The field's rectangle, the icon's and the popover's, as last drawn
    /// (a press outside them closes it).
    field: Option<Rect>,
    icon: Option<Rect>,
    popover: Option<Rect>,
    /// Rows the popover shows at once (the Page keys' step).
    page: usize,
    /// The selection moved by the keys: the list goes to it.
    reveal: bool,
    /// The Top Bar's middle was too narrow for the field: it is drawn
    /// over the bar while open.
    as_icon: bool,
    /// The window runs its work in the background (copied each frame).
    background: bool,
    /// The rows last shown (their names) and how many more were found.
    shown: (Vec<String>, usize),
    /// An input method is composing in the field ([`read_keys`]).
    composing: bool,
    /// Last `results` and its measured popover width, reused on idle frames.
    cached: Option<ResultsCache>,
}

impl QuickOpen {
    /// Opens it with `text` typed (empty, or [`COMMANDS`]), the field to
    /// take the keys.
    pub(crate) fn open_with(&mut self, text: &str) {
        if !self.open {
            self.text.clear();
        }
        if text == COMMANDS {
            if !parse(&self.text).0 {
                self.text = COMMANDS.to_string();
            }
        } else if !self.open {
            self.text = text.to_string();
        }
        self.open = true;
        self.focus_asked = true;
        self.selected = 0;
        self.cached = None;
    }

    /// Closes it: what was typed goes, and with `back` the keys go back
    /// to the widget that had them (Escape).
    pub(crate) fn close(&mut self, ctx: &egui::Context, back: bool) {
        if !self.open {
            return;
        }
        self.open = false;
        self.text.clear();
        self.selected = 0;
        self.focus_asked = false;
        self.popover = None;
        self.cached = None;
        let id = field_id();
        ctx.memory_mut(|m| {
            if m.has_focus(id) {
                m.surrender_focus(id);
            }
        });
        if let Some(to) = self.return_to.take().filter(|_| back) {
            ctx.memory_mut(|m| m.request_focus(to));
        }
    }

    /// Whether it is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// How many times the module's and the load order's parts of its
    /// index were made (for the tests).
    #[doc(hidden)]
    pub fn builds(&self) -> (u32, u32) {
        (self.index.module_builds, self.index.game_builds)
    }

    /// Holds the next build of the load order's part `at` that point
    /// until `gate` is sent to (or dropped), for a test to see what the
    /// window does meanwhile; the build gives up as ever if asked to.
    #[doc(hidden)]
    pub fn hold_builds(&mut self, at: HoldAt, gate: mpsc::Receiver<()>) {
        self.index.hold = Some((at, gate));
    }

    /// How many builds of the load order's part gave up (for the tests).
    #[doc(hidden)]
    pub fn builds_given_up(&self) -> u32 {
        self.index.gave_up.load(Ordering::Relaxed)
    }

    /// Whether a build of the load order's part is under way (for the
    /// tests).
    #[doc(hidden)]
    pub fn building(&self) -> bool {
        self.index.building.is_some()
    }

    /// The popover's rectangle, as last drawn (for the tests).
    #[doc(hidden)]
    pub fn popover_rect(&self) -> Option<Rect> {
        self.popover.filter(|_| self.open)
    }

    /// The rows last shown, by name, all of them (the popover lays out
    /// only those in sight), and how many more were found (for the
    /// tests).
    #[doc(hidden)]
    pub fn shown(&self) -> (Vec<String>, usize) {
        self.shown.clone()
    }

    /// How long the last builds of the index took: the module's part (its
    /// names apart) and the load order's (for the timing tests).
    #[doc(hidden)]
    pub fn build_times(&self) -> (Duration, Duration) {
        (self.index.module_took, self.index.game_took)
    }
}

/// Whether a command of the window runs by its keys while Quick Open's
/// field has the keys (open or not). The rule: what saves, builds, tests,
/// shows or hides a panel, opens a view or a tool that changes nothing
/// until asked, or helps runs (Save, Compile, Build Module, Verify, Test
/// Module, the Log's switch, Options, the Faction Editor, the manual...);
/// what changes or closes the module, a resource, a tab or what the
/// window holds waits, its keys left to the field (Undo and Redo, New,
/// Open and Close Module, Import, the wizards and New Script, Close Tab
/// and the tabs' and panes' keys, Reload Resources, Clear Log...): typing
/// a search is no place for them. Cut, Copy, Paste and Delete are the
/// field's own keys, no command's. The plugins' and the project's
/// commands wait too (they read and change the module). Every command is
/// named here (no other arm), so a new one is put on one side or the
/// other where it is added.
pub(crate) fn runs_from_field(id: Id) -> bool {
    match id {
        Id::Save
        | Id::SaveAs
        | Id::SaveAsFolder
        | Id::SaveAsProject
        | Id::Export
        | Id::ExportChanged
        | Id::CompileAll
        | Id::CompileModels
        | Id::BuildModule
        | Id::PublishNwsync
        | Id::NwsyncContent
        | Id::Verify
        | Id::RoundTrip
        | Id::TestModule
        | Id::TestChoose
        | Id::StopTestServer
        | Id::PackTarget
        | Id::AreaStatistics
        | Id::ModuleProperties
        | Id::FindInstance
        | Id::FindReferences
        | Id::AdvancedSearch
        | Id::GoToStart
        | Id::ReorientCamera
        | Id::Header(_)
        | Id::AreaViewTour
        | Id::Factions
        | Id::Journal
        | Id::TalkTable
        | Id::OpenTable
        | Id::Palettes
        | Id::PreviewWindow
        | Id::PlaceableGallery
        | Id::Resources
        | Id::Options
        | Id::Plugins
        | Id::Manual
        | Id::CommandPalette
        | Id::QuickOpen
        | Id::CheckUpdates
        | Id::About
        | Id::FullScreen
        | Id::ViewTree
        | Id::ViewPalettes
        | Id::ViewProperties
        | Id::ViewReference
        | Id::WrapLines
        | Id::ViewLog
        | Id::CopyLog
        | Id::CloseReport
        | Id::SaveLog
        | Id::HidePanels
        | Id::ZoomIn
        | Id::ZoomOut
        | Id::ResetZoom => true,
        Id::NewModule
        | Id::OpenModule
        | Id::OpenFolder
        | Id::Import
        | Id::ImportFiles
        | Id::ImportFolder
        | Id::ImportConversation
        | Id::Close
        | Id::Exit
        | Id::Undo
        | Id::Redo
        | Id::BuilderCode
        | Id::ClaimsTable
        | Id::ResizeArea
        | Id::RotateArea
        | Id::ShiftHeight
        | Id::FlattenTiles
        | Id::FillTiles
        | Id::FillWithCopied
        | Id::ChangeTileset
        | Id::EditAreasTogether
        | Id::UpdateAllInstances
        | Id::ReplaceText
        | Id::IndentToTabs
        | Id::IndentToSpaces
        | Id::AreaWizard
        | Id::CreatureWizard
        | Id::Wizard(_)
        | Id::NewConversation
        | Id::NewScript
        | Id::ScriptEditor
        | Id::NewNui
        | Id::NewTileset
        | Id::OpenTileset
        | Id::NewHak
        | Id::OpenHak
        | Id::BuildHak
        | Id::ReloadResources
        | Id::TakeInLeftOut
        | Id::InstallPlugin
        | Id::CloseTab
        | Id::NextTab
        | Id::PreviousTab
        | Id::ReopenTab
        | Id::MaximizeWindow
        | Id::SplitEditor
        | Id::TabMenu
        | Id::NextPane
        | Id::PreviousPane
        | Id::ClearLog
        | Id::BringEditorsBack
        | Id::ResetLayout => false,
    }
}

/// The field (or, given under [`mg_uikit::shell::QUICK_OPEN_ICON_UNDER`],
/// its icon button) in the Top Bar's middle, `width` wide; `key` the key
/// that opens it (its key cap), `enabled` unless a job has the window.
/// Drawn from the state taken out of the window (the Top Bar's other
/// parts hold it meanwhile); [`after_bar`] does the rest.
pub(crate) fn middle(ui: &mut Ui, width: f32, qo: &mut QuickOpen, key: &str, enabled: bool) {
    qo.field = None;
    qo.icon = None;
    let icon_side = mg_uikit::metrics::ICON_BUTTON;
    qo.as_icon = mg_uikit::shell::Yields::quick_open_as_icon(width);
    if !qo.as_icon {
        field(ui, width, qo, key, enabled);
    } else if width >= icon_side {
        let tip = match key {
            "" => "Go to a resource or a command".to_string(),
            k => format!("Go to a resource or a command ({k})"),
        };
        let r = ui.add_enabled(enabled, crate::widgets::icon_only(Icon::Search, NAME));
        let r = r.on_hover_text(&tip).on_disabled_hover_text(&tip);
        qo.icon = Some(r.rect);
        if r.clicked() {
            qo.return_to = ui.memory(|m| m.focused());
            qo.open_with("");
        }
    }
}

/// The field itself: the glass, what is typed (or the hint), the key cap
/// at its right end; the popover's keys read first while it is open.
fn field(ui: &mut Ui, width: f32, qo: &mut QuickOpen, key: &str, enabled: bool) {
    let id = field_id();
    let before = ui.memory(|m| m.focused());
    if qo.open && before == Some(id) {
        qo.keys = read_keys(ui, &mut qo.composing);
    }
    if qo.focus_asked && enabled {
        qo.focus_asked = false;
        ui.memory_mut(|m| m.request_focus(id));
        // (Opened with `>` or nothing: that is where its Undo stops, not
        // the text of an earlier search.)
        if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
            state.set_undoer(Default::default());
            state.store(ui.ctx(), id);
        }
    }
    let t = mg_uikit::tokens(ui.ctx());
    let cap = if key.is_empty() { 0.0 } else { mg_uikit::marks::key_cap_width(ui, key) };
    let margin = mg_uikit::controls::FIELD_MARGIN;
    let glass = mg_uikit::metrics::ICON as i8 + 4;
    let cap_room = if cap > 0.0 { cap.ceil() as i8 + 4 } else { 0 };
    let margin =
        egui::Margin { left: margin.left + glass, right: margin.right + cap_room, ..margin };
    let filter = egui::EventFilter {
        tab: qo.open,
        horizontal_arrows: true,
        vertical_arrows: qo.open,
        escape: qo.open,
    };
    let edit = mg_uikit::text_field(&mut qo.text)
        .id(id)
        .margin(margin)
        .hint_text(HINT)
        .event_filter(filter)
        .desired_width(width)
        .min_size(egui::vec2(width, mg_uikit::metrics::CONTROL_HEIGHT));
    // (Centered in the bar's height, as the board has it: a row's
    // centered layout left it low.)
    let height = mg_uikit::metrics::CONTROL_HEIGHT;
    let at = ui.max_rect();
    let rect = Rect::from_min_size(
        egui::pos2(at.left(), (at.center().y - height / 2.0).round()),
        egui::vec2(width, height),
    );
    let r = ui.add_enabled_ui(enabled, |ui| ui.put(rect, edit)).inner;
    // (Named Quick Open; its key cap, drawn, said as its description.)
    r.ctx.accesskit_node_builder(r.id, |node| {
        node.set_label(NAME);
        if !key.is_empty() {
            node.set_description(key);
        }
    });
    qo.field = Some(r.rect);
    if ui.is_rect_visible(r.rect) {
        let side = egui::Vec2::splat(mg_uikit::metrics::ICON);
        let at = egui::pos2(r.rect.left() + f32::from(margin.left - glass), r.rect.center().y);
        let rect = Rect::from_min_size(at - egui::vec2(0.0, side.y / 2.0), side);
        Icon::Search.paint(ui.painter(), rect, ui.visuals().weak_text_color());
        if cap > 0.0 {
            let h = mg_uikit::marks::MARK_HEIGHT;
            let right = r.rect.right() - 3.0;
            let rect = Rect::from_min_max(
                egui::pos2(right - cap, r.rect.center().y - h / 2.0),
                egui::pos2(right, r.rect.center().y + h / 2.0),
            );
            mg_uikit::marks::paint_key_cap(ui.painter(), &t, rect, key);
        }
    }
    // A click, or typing, opens it (Tab only passes through: the keys
    // would stay in it once open).
    if !qo.open && (r.clicked() || r.changed()) && r.has_focus() && enabled {
        qo.return_to = before.filter(|b| *b != id);
        // (What was typed to open it, kept.)
        let typed = std::mem::take(&mut qo.text);
        qo.open_with("");
        qo.text = typed;
        qo.focus_asked = false;
    }
    if r.changed() {
        qo.selected = 0;
    }
}

/// The popover's keys, taken from the frame before the field sees them:
/// Down and Up (wrapping), Page Down and Page Up, Enter, Escape; Tab and
/// Shift+Tab are swallowed (the keys stay in the field while it is open).
fn read_keys(ui: &mut Ui, composing: &mut bool) -> Keys {
    use egui::{Event, ImeEvent, Key, Modifiers};
    ui.input_mut(|i| {
        let mut keys = Keys::default();
        // (An input method composing a character: Enter, the arrows and
        // Escape are its, which commit, move in or drop what is composed,
        // in the frame that ends it too.)
        let mut ime = *composing;
        for e in &i.events {
            if let Event::Ime(e) = e {
                ime = true;
                *composing = match e {
                    ImeEvent::Preedit { text, .. } => !text.is_empty(),
                    ImeEvent::Commit(_) => false,
                    _ => *composing,
                };
            }
        }
        if ime {
            return keys;
        }
        let none = Modifiers::NONE;
        if i.consume_key(none, Key::ArrowDown) {
            keys.step += 1;
            keys.wrap = true;
        }
        if i.consume_key(none, Key::ArrowUp) {
            keys.step -= 1;
            keys.wrap = true;
        }
        if i.consume_key(none, Key::PageDown) {
            keys.step += isize::MAX / 4;
        }
        if i.consume_key(none, Key::PageUp) {
            keys.step -= isize::MAX / 4;
        }
        keys.enter = i.consume_key(none, Key::Enter);
        keys.escape = i.consume_key(none, Key::Escape);
        i.consume_key(Modifiers::SHIFT, Key::Tab);
        i.consume_key(none, Key::Tab);
        keys
    })
}

/// After the Top Bar: the field over the bar where its middle has only
/// the icon (or no room), the popover under the field, and what was
/// chosen, done. Nothing at rest.
pub(crate) fn after_bar(app: &mut Moonglow, ui: &mut Ui, bar: Rect) {
    let ctx = ui.ctx().clone();
    // (A job has the window: Quick Open closes, and its field is grayed.)
    if app.busy() {
        app.quick_open.close(&ctx, false);
        return;
    }
    if !app.quick_open.open {
        return;
    }
    // (A menu opened, by the pointer or its key: Quick Open closes, the
    // menu has the keys.)
    if egui::Popup::is_any_open(&ctx) {
        app.quick_open.close(&ctx, false);
        return;
    }
    app.quick_open.background = app.background_jobs;
    // The field over the Top Bar's middle, in a window too narrow for it.
    if app.quick_open.as_icon {
        let key = app.keymap.label(crate::keys::Cmd::QuickOpen, &ctx);
        let window = ctx.content_rect();
        let cap = app.yields.quick_open_cap;
        let width = cap.min(window.width() - 2.0 * EDGE).max(0.0);
        let rect = Rect::from_center_size(
            egui::pos2(window.center().x, bar.center().y),
            egui::vec2(width, bar.height()),
        );
        let t = mg_uikit::tokens(&ctx);
        let qo = &mut app.quick_open;
        egui::Area::new(egui::Id::unique("quick-open-over-bar"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(&ctx, |ui| {
                ui.set_max_size(rect.size());
                egui::Frame::new().fill(t.bar).show(ui, |ui| {
                    ui.set_min_size(rect.size());
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        field(ui, width, qo, &key, true);
                    });
                });
            });
    }
    // Index::module_part and game_part (lazily: only while open).
    Index::module_part(app);
    Index::game_part(app, &ctx);
    let (found, cache_hit) = results(app, &ctx);
    // (Names and the load order taken a few at a time: frames go on until
    // it is all in hand, whatever is typed.)
    if app.quick_open.index.indexing() {
        ctx.request_repaint();
    }
    let qo = &mut app.quick_open;
    if !cache_hit || qo.shown.0.len() != found.hits.len() || qo.shown.1 != found.more {
        qo.shown = (found.hits.iter().map(|h| h.name.clone()).collect(), found.more);
    }
    let n = found.hits.len();
    // The keys read before the field took them.
    let keys = std::mem::take(&mut qo.keys);
    if n > 0 {
        qo.selected = qo.selected.min(n - 1);
        if keys.step != 0 {
            let at = qo.selected as isize;
            let page = qo.page.max(1) as isize;
            qo.selected = if keys.wrap {
                (at + keys.step).rem_euclid(n as isize) as usize
            } else {
                let by = keys.step.signum() * page;
                (at + by).clamp(0, n as isize - 1) as usize
            };
            qo.reveal = true;
        }
    } else {
        qo.selected = 0;
    }
    if keys.escape {
        // (Not a dialog's Escape too: a Properties window under it stays.)
        crate::widgets::keep_escape(&ctx);
        qo.close(&ctx, true);
        return;
    }
    // A press outside the field and the popover closes it, running
    // nothing.
    let pressed_at =
        ctx.input(|i| i.pointer.any_pressed().then(|| i.pointer.press_origin()).flatten());
    if let Some(at) = pressed_at {
        let inside = [qo.field, qo.icon, qo.popover].into_iter().flatten().any(|r| r.contains(at));
        if !inside {
            qo.close(&ctx, false);
            return;
        }
    }
    // (The keys stay in the field while it is open: a press on a row
    // took them.)
    let id = field_id();
    if ctx.memory(|m| m.focused().is_none()) {
        ctx.memory_mut(|m| m.request_focus(id));
    }
    let anchor = qo.field.or(qo.icon).unwrap_or(bar);
    let chosen = popover(ui, qo, &found, anchor);
    let enter = keys.enter.then(|| found.hits.get(qo.selected)).flatten();
    let chosen = chosen.or_else(|| enter.filter(|h| h.enabled).cloned());
    if let Some(hit) = chosen {
        qo.close(&ctx, false);
        choose(app, &ctx, hit.target);
    }
}

/// The popover under `anchor`: its rows (each the kind's icon, the name,
/// a dim detail and a command's key cap), the line of how many more, and
/// "Indexing…" while the index is being made. The row clicked, if one
/// that can run was.
fn popover(ui: &Ui, qo: &mut QuickOpen, found: &Found, anchor: Rect) -> Option<Hit> {
    let ctx = ui.ctx().clone();
    let window = ctx.content_rect();
    let t = mg_uikit::tokens(&ctx);
    // As wide as the field, or wider where the rows want it, never past
    // the window's edges.
    let ppp = ctx.pixels_per_point().to_bits();
    let want =
        if let Some((_, w)) = qo.cached.as_ref().and_then(|c| c.want).filter(|(p, _)| *p == ppp) {
            w
        } else {
            let w = found.hits.iter().map(|h| row_width(ui, h)).fold(0.0, f32::max).min(WIDEST);
            if let Some(c) = qo.cached.as_mut() {
                c.want = Some((ppp, w));
            }
            w
        };
    // (The frame's own margin and line round the rows, kept inside too.)
    let mut style = (*ctx.global_style()).clone();
    mg_uikit::menu_style(&mut style);
    let frame = egui::Frame::popup(&style)
        .inner_margin(mg_uikit::menu::MENU_MARGIN)
        .corner_radius(mg_uikit::metrics::POPOVER_RADIUS);
    let around = frame.total_margin().sum();
    let top = anchor.bottom() + BELOW;
    let extra = usize::from(found.more > 0)
        + usize::from(found.indexing)
        + usize::from(found.hits.is_empty() && !found.indexing);
    // (The notes under the rows, always in sight; the rows scroll.)
    let tallest = (window.bottom() - EDGE - top - around.y - extra as f32 * ROW).max(ROW);
    let all = (found.hits.len() as f32) * ROW;
    let height = all.min(tallest);
    // (Rows that scroll have a scroll bar beside them, kept inside too.)
    let bar = if all > height { style.spacing.scroll.allocated_width() } else { 0.0 };
    let room = (window.width() - 2.0 * EDGE - around.x - bar).max(0.0);
    let width = anchor.width().max(want).min(room);
    let outer = width + around.x + bar;
    let left = anchor.left().min(window.right() - EDGE - outer).max(window.left() + EDGE);
    qo.page = crate::list_keys::page_rows(height, ROW);
    let mut chosen = None;
    let selected = qo.selected;
    let reveal = std::mem::take(&mut qo.reveal);
    let shown = egui::Area::new(egui::Id::unique("quick-open-popover"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(left, top))
        .show(&ctx, |ui| {
            frame.show(ui, |ui| {
                ui.set_style(style);
                ui.set_width(width);
                mg_uikit::name_group(ui, RESULTS);
                let mut area = egui::ScrollArea::vertical()
                    .id_salt("quick-open-rows")
                    .max_height(height)
                    .min_scrolled_height(height)
                    .auto_shrink([false, true]);
                if reveal {
                    let at = selected as f32 * ROW;
                    let offset =
                        ui.data(|d| d.get_temp::<f32>(egui::Id::unique("quick-open-offset")));
                    let offset = offset.unwrap_or(0.0);
                    let new = if at < offset {
                        at
                    } else if at + ROW > offset + height {
                        at + ROW - height
                    } else {
                        offset
                    };
                    area = area.vertical_scroll_offset(new.max(0.0));
                }
                let out = area.show_rows(ui, ROW, found.hits.len(), |ui, range| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for at in range {
                        let hit = &found.hits[at];
                        if hit_row(ui, &t, hit, at == selected, width) && hit.enabled {
                            chosen = Some(hit.clone());
                        }
                    }
                });
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::unique("quick-open-offset"),
                        out.state.clamped_offset().y,
                    )
                });
                ui.spacing_mut().item_spacing.y = 0.0;
                for n in 0..extra {
                    note_row(ui, &note_text(found, n), width);
                }
            });
        });
    qo.popover = Some(shown.response.rect);
    chosen
}

/// The words of the popover's `n`th line after its rows.
fn note_text(found: &Found, n: usize) -> String {
    let mut lines = Vec::new();
    if found.hits.is_empty() && !found.indexing {
        lines.push("Nothing found".to_string());
    }
    if found.more > 0 {
        lines.push(format!("{} more: type more to narrow them", found.more));
    }
    if found.indexing {
        lines.push("Indexing…".to_string());
    }
    lines.get(n).cloned().unwrap_or_default()
}

/// The width a row wants: its icon, name, detail and key cap.
fn row_width(ui: &Ui, hit: &Hit) -> f32 {
    let text = |s: &str, size: f32| {
        ui.fonts_mut(|f| {
            f.layout_no_wrap(
                s.to_string(),
                egui::FontId::proportional(size),
                egui::Color32::PLACEHOLDER,
            )
            .size()
            .x
        })
    };
    let pad = mg_uikit::metrics::CONTROL_PADDING_X;
    let mut w = pad + mg_uikit::metrics::ICON + 8.0 + text(&hit.name, mg_uikit::metrics::BODY_SIZE);
    if !hit.detail.is_empty() {
        w += 12.0 + text(&hit.detail, mg_uikit::metrics::SMALL_SIZE);
    }
    if !hit.key.is_empty() {
        w += 24.0 + mg_uikit::marks::key_cap_width(ui, &hit.key);
    }
    w + pad
}

/// A row of the popover: lit where `selected`; whether it was clicked.
fn hit_row(ui: &mut Ui, t: &mg_uikit::Tokens, hit: &Hit, selected: bool, width: f32) -> bool {
    let (rect, r) = ui.allocate_exact_size(egui::vec2(width, ROW), egui::Sense::click());
    r.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, hit.enabled, selected, &hit.name)
    });
    // (Its detail, the dim words after its name, said as its description:
    // three blueprints named Guard are told apart by their files.)
    if !hit.detail.is_empty() {
        r.ctx.accesskit_node_builder(r.id, |node| {
            if hit.why.is_empty() {
                node.set_description(hit.detail.as_str());
            } else {
                node.set_description(format!("{}. {}", hit.detail, hit.why));
            }
        });
    }
    let r = if hit.why.is_empty() { r } else { r.on_hover_text(&hit.why) };
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        let lit = selected;
        if lit && !hit.enabled {
            painter.rect(
                rect,
                0.0,
                t.hover_row,
                egui::Stroke::new(1.0, t.line_soft),
                egui::StrokeKind::Inside,
            );
        } else if lit {
            painter.rect_filled(rect, 0.0, t.accent_fill);
        } else if r.hovered() {
            painter.rect_filled(rect, 0.0, t.hover_row);
        }
        let (color, dim) = match (hit.enabled, lit) {
            (false, true) => (t.text_off, t.text_3),
            (false, false) => (t.text_off, t.text_off),
            (true, true) => (t.on_fill, t.on_fill),
            (true, false) => (t.text, t.text_3),
        };
        let pad = mg_uikit::metrics::CONTROL_PADDING_X;
        let side = mg_uikit::metrics::ICON;
        let icon = Rect::from_min_size(
            egui::pos2(rect.left() + pad, rect.center().y - side / 2.0),
            egui::vec2(side, side),
        );
        // (A resource's kind in its hue with Options › General › Colored
        // icons, unless the row is chosen or unavailable.)
        let icon_color = match (lit, hit.enabled) {
            (true, true) => t.on_fill,
            (false, true) => mg_uikit::hues::tint(ui.ctx(), hit.icon, dim),
            (_, false) => dim,
        };
        hit.icon.paint(&painter, icon, icon_color);
        let mut right = rect.right() - pad;
        if !hit.key.is_empty() {
            let w = mg_uikit::marks::key_cap_width(ui, &hit.key);
            let h = mg_uikit::marks::MARK_HEIGHT;
            let cap = Rect::from_min_max(
                egui::pos2(right - w, rect.center().y - h / 2.0),
                egui::pos2(right, rect.center().y + h / 2.0),
            );
            mg_uikit::marks::paint_key_cap(&painter, t, cap, &hit.key);
            right = cap.left() - 12.0;
        }
        let x = icon.right() + 8.0;
        let body = egui::FontId::proportional(mg_uikit::metrics::BODY_SIZE);
        let small = egui::FontId::proportional(mg_uikit::metrics::SMALL_SIZE);
        let room = (right - x).max(0.0);
        let name = elided(ui, &hit.name, body, color, room);
        let name_w = name.size().x;
        painter.galley(egui::pos2(x, rect.center().y - name.size().y / 2.0), name, color);
        let left = room - name_w - 12.0;
        let shown_detail = if lit && !hit.enabled && !hit.why.is_empty() {
            if hit.detail.is_empty() {
                hit.why.clone()
            } else {
                format!("{} · {}", hit.detail, hit.why)
            }
        } else {
            hit.detail.clone()
        };
        if !shown_detail.is_empty() && left > 24.0 {
            let detail = elided(ui, &shown_detail, small, dim, left);
            let at = egui::pos2(x + name_w + 12.0, rect.center().y - detail.size().y / 2.0);
            painter.galley(at, detail, dim);
        }
    }
    r.clicked()
}

/// `text` laid out on one line, cut with an ellipsis to `width`.
fn elided(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: egui::Color32,
    width: f32,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(1.0));
    ui.fonts_mut(|f| f.layout_job(job))
}

/// A quiet line after the rows (how many more, "Indexing…").
fn note_row(ui: &mut Ui, text: &str, width: f32) {
    let (rect, r) = ui.allocate_exact_size(egui::vec2(width, ROW), egui::Sense::hover());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    let color = ui.visuals().weak_text_color();
    let font = egui::FontId::proportional(mg_uikit::metrics::SMALL_SIZE);
    let pad = mg_uikit::metrics::CONTROL_PADDING_X;
    let galley = elided(ui, text, font, color, width - 2.0 * pad);
    let at = egui::pos2(rect.left() + pad, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, color);
}

/// Why a command cannot run now (its row's tip).
fn why(app: &Moonglow, choice: &Choice) -> String {
    let no_module = app.ws.is_none();
    match choice {
        Choice::Window(id) => id.why_disabled(app).to_string(),
        Choice::Plugin(..) | Choice::Entry(..) if no_module => "Open a module first".into(),
        Choice::Project(_) => "The project defines no action for this command".into(),
        Choice::Editor(_) => "Choose a line first".into(),
        // (An exporter for what is selected: `plugin_entry_enabled`.)
        Choice::Entry(kind, plugin, id) => {
            let entries = app.plugin_entries(*kind);
            let entry = entries.iter().find(|e| e.plugin == *plugin && e.id == *id);
            let targets: Vec<String> =
                entry.map(|e| e.targets.iter().map(|t| t.name()).collect()).unwrap_or_default();
            match targets.is_empty() {
                true => "The plugin cannot use the current selection".into(),
                false => format!("Select a supported resource first: {}", targets.join(", ")),
            }
        }
        Choice::Plugin(..) => "The plugin cannot use the current selection".into(),
    }
}

/// A resource's row: the `i`th of the module's part, or (`game`) of the
/// load order's.
fn resource_hit(part: &Part, i: usize, game: bool) -> Hit {
    let key = part.key(i);
    let layer = part.layer(i).to_owned();
    let detail = match (part.name(i), game) {
        (Some(_), true) => format!("{}, {layer}", part.file(i)),
        (None, true) => layer,
        (Some(_), false) => part.file(i).to_string(),
        (None, false) => String::new(),
    };
    Hit {
        target: if game { Target::Game(key) } else { Target::Resource(key) },
        name: part.shown(i),
        detail,
        icon: crate::browser::kind_icon(key.restype),
        key: String::new(),
        enabled: true,
        why: String::new(),
    }
}

/// A command's row.
fn command_hit(app: &Moonglow, ctx: &egui::Context, row: &commands::Row) -> Hit {
    let icon = match row.choice {
        Choice::Window(_) | Choice::Project(_) | Choice::Editor(_) => Icon::Command,
        Choice::Plugin(..) | Choice::Entry(..) => Icon::Plugin,
    };
    Hit {
        target: Target::Command(row.choice.clone()),
        name: row.label.clone(),
        // (Its Aurora caption beside its menu, so that a builder who typed
        // it sees why the row was found.)
        detail: match row.also.as_str() {
            "" => row.menu.clone(),
            also => format!("{} · Aurora: {also}", row.menu),
        },
        icon,
        key: app.keymap.label_of(&row.key_id, ctx),
        enabled: row.enabled,
        why: if row.enabled { String::new() } else { why(app, &row.choice) },
    }
}

/// A recent module's row.
fn module_hit(path: &std::path::Path) -> Hit {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let folder = path.parent().map(|p| p.display().to_string()).unwrap_or_default();
    Hit {
        target: Target::Module(path.to_path_buf()),
        name,
        detail: folder,
        icon: Icon::Module,
        key: String::new(),
        enabled: true,
        why: String::new(),
    }
}

/// Hash of every external input affecting [`results`].
fn results_sig(app: &Moonglow, ctx: &egui::Context, commands: &[commands::Row]) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let index = &app.quick_open.index;
    index.module_for.hash(&mut h);
    index.named.hash(&mut h);
    index.own.len().hash(&mut h);
    index.game_for.hash(&mut h);
    index.game_builds.hash(&mut h);
    index.game.len().hash(&mut h);
    index.building.is_some().hash(&mut h);
    app.ws.as_ref().map(|ws| (ws.identity(), ws.revision())).hash(&mut h);
    app.load_order.hash(&mut h);
    app.game.as_ref().map(|g| g.language.0).hash(&mut h);
    let mod_path = app.module_path();
    mod_path.hash(&mut h);
    if let Some(m) = mod_path {
        app.settings.recent_areas(&m).hash(&mut h);
    }
    app.settings.recent.hash(&mut h);
    commands.len().hash(&mut h);
    for c in commands {
        c.choice.hash(&mut h);
        c.label.hash(&mut h);
        c.menu.hash(&mut h);
        c.key_id.hash(&mut h);
        c.enabled.hash(&mut h);
        c.also.hash(&mut h);
    }
    app.keymap.fingerprint().hash(&mut h);
    (ctx.os() as u8).hash(&mut h);
    // HashSet order is non-deterministic: combine elements with XOR so `sig` stays stable.
    app.tree_selected.len().hash(&mut h);
    let mut tree_xor = 0u64;
    for k in &app.tree_selected {
        let mut kh = std::collections::hash_map::DefaultHasher::new();
        k.hash(&mut kh);
        tree_xor ^= kh.finish();
    }
    tree_xor.hash(&mut h);
    for p in app.enabled_plugins() {
        p.manifest.id.hash(&mut h);
    }
    h.finish()
}

/// What the popover shows now, with whether it was reused from [`QuickOpen::cached`].
fn results(app: &mut Moonglow, ctx: &egui::Context) -> (Arc<Found>, bool) {
    let text = app.quick_open.text.clone();
    let (commands_only, typed) = parse(&text);
    let raw_commands = commands::found(app);
    let sig = results_sig(app, ctx, &raw_commands);
    if let Some(c) = app.quick_open.cached.as_ref()
        && c.commands_only == commands_only
        && c.sig == sig
        && c.text == text
    {
        return (Arc::clone(&c.found), true);
    }
    // (The commands by every word typed; the resources by the words, a
    // last word naming a type narrowing them: [`Query`].)
    let needle = Needle::new(typed);
    let query = query_of(&needle);
    let q = Query::new(typed);
    let commands: Vec<CommandRow> = raw_commands
        .into_iter()
        .filter(|r| !matches!(r.choice, Choice::Window(Id::QuickOpen | Id::CommandPalette)))
        .map(CommandRow::new)
        .collect();
    let indexing = app.quick_open.index.indexing();
    let mut hits: Vec<Hit> = Vec::new();
    let mut total = 0;
    let found = if needle.is_empty() {
        // (This module's areas opened lately, most recent first.)
        let recent =
            app.module_path().map(|m| app.settings.recent_areas(&m).to_vec()).unwrap_or_default();
        if commands_only {
            total = commands.len();
            hits.extend(commands.iter().take(MOST).map(|c| command_hit(app, ctx, &c.row)));
        } else if let Moonglow { quick_open, area_names, game, ws: Some(ws), .. } = &mut *app {
            for area in recent {
                let Some(key) = ResKey::parse(&area, ResType::ARE) else { continue };
                if !ws.module.contains(&key) {
                    continue;
                }
                // (Named at once, where the index has not come to it yet.)
                let own = &quick_open.index.own;
                let known = own.position(&key).and_then(|i| own.name(i).map(str::to_string));
                let name =
                    known.unwrap_or_else(|| area_names.name(ws, game.as_deref(), key.resref));
                let mut part = Part::new(vec![(key, 0)], Vec::new(), has_own_view);
                part.set_name(0, Some(name));
                hits.push(resource_hit(&part, 0, false));
            }
            total = hits.len();
        } else {
            let recent = app.settings.recent.clone();
            hits.extend(recent.iter().map(|p| module_hit(p)));
            let free = commands.iter().filter(|c| c.row.enabled);
            hits.extend(free.map(|c| command_hit(app, ctx, &c.row)));
            total = hits.len();
            hits.truncate(MOST);
        }
        Found { more: total - hits.len(), indexing: false, hits }
    } else {
        // Typed: the module's (or the recent modules), the commands, the load
        // order's, each ranked.
        narrow(app, typed, &q, commands_only);
        let qo = &app.quick_open;
        let index = &qo.index;
        if !commands_only {
            if app.ws.is_some() {
                total += qo.narrowed.own.len();
                let best = qo.narrowed.own_best.iter();
                hits.extend(best.map(|&i| resource_hit(&index.own, i as usize, false)));
            } else if q.restype.is_none() {
                let mut found: Vec<(Tier, &PathBuf)> = (app.settings.recent.iter())
                    .filter_map(|p| {
                        let name = fold(&p.file_name().unwrap_or_default().to_string_lossy());
                        tier_of(&name, &query)
                            .or_else(|| needle.finds_in(&[&name]).then_some(Tier::Scattered))
                            .map(|t| (t, p))
                    })
                    .collect();
                found.sort_by_key(|(t, _)| *t);
                total += found.len();
                hits.extend(found.into_iter().map(|(_, p)| module_hit(p)));
            }
        }
        let found = rank_commands(&commands, &needle, &query);
        total += found.len();
        let room = MOST.saturating_sub(hits.len());
        hits.extend(found.iter().take(room).map(|&i| command_hit(app, ctx, &commands[i].row)));
        if !commands_only {
            // (The game's own dialog.tlk, no resource of the load order: read
            // only in its tab, M4's U17. First of the load order's, as the
            // talk table the game reads.)
            if let Some(game) = app.game.as_deref()
                && q.restype.is_none_or(|t| t == ResType::TLK)
            {
                let named = fold("dialog.tlk");
                let found = tier_of(&named, &query).is_some() || needle.finds_in(&[&named]);
                if found {
                    total += 1;
                }
                // (Within the rows shown, as every hit.)
                if found && hits.len() < MOST {
                    hits.push(Hit {
                        target: Target::GameTalk,
                        name: "dialog.tlk".into(),
                        detail: crate::browser::game_talk_layer(game.language),
                        icon: Icon::TalkTable,
                        key: String::new(),
                        enabled: true,
                        why: String::new(),
                    });
                }
            }
            total += qo.narrowed.game_found;
            let room = MOST.saturating_sub(hits.len());
            let best = qo.narrowed.game_best.iter().take(room);
            hits.extend(best.map(|&i| resource_hit(&index.game, i as usize, true)));
        }
        hits.truncate(MOST);
        Found { more: total.saturating_sub(hits.len()), indexing, hits }
    };
    let found = Arc::new(found);
    app.quick_open.cached =
        Some(ResultsCache { text, commands_only, sig, found: Arc::clone(&found), want: None });
    (found, false)
}

/// The module's and the load order's entries that match (`narrowed`),
/// found again only where what is typed or the index changed, and from
/// those found before where what is typed only grew. The load order's
/// leave out those the module has ([`Index::hide`]): a resource the
/// module overrides is listed once, as the module's.
fn narrow(app: &mut Moonglow, typed: &str, q: &Query, commands_only: bool) {
    let Moonglow { quick_open: qo, ws, .. } = app;
    let n = &mut qo.narrowed;
    if commands_only {
        n.text.clear();
        n.query_text.clear();
        n.restype = None;
        n.own.clear();
        n.own_best.clear();
        n.game_best.clear();
        n.game_found = 0;
        n.module_for = None;
        n.game_for = None;
        return;
    }
    qo.index.hide(ws.as_ref());
    let index = &qo.index;
    let n = &mut qo.narrowed;
    let same_index = n.module_for == index.module_for && n.named == index.named;
    let game_now = Some((index.game_builds, index.hidden_for));
    let same_game = n.game_for == game_now;
    if n.text == typed && same_index && same_game {
        return;
    }
    // (Typing on narrows when both the type filter and the stripped base
    // words stay a monotonic superset: switching from `.ut` as text to
    // `.utc` as a type removes words from `q.text` and cannot reuse the old
    // slice.)
    let grew = !n.text.is_empty()
        && (n.restype.is_none() || n.restype == q.restype)
        && q.text.starts_with(n.query_text.as_str());
    let module_within = (grew && same_index).then_some(n.own.as_slice());
    (n.own, n.own_best) = ranked_matches(&index.own, module_within, q, MOST);
    // (The load order's searched anew: [`Part::find`].)
    if !(same_game && n.text == typed) {
        (n.game_found, n.game_best) = index.game.find(q, &index.hidden, MOST);
    }
    n.text = typed.to_string();
    n.query_text = q.text.clone();
    n.restype = q.restype;
    n.module_for = index.module_for;
    n.named = index.named;
    n.game_for = game_now;
}

/// Does what a row stands for, the popover closed.
fn choose(app: &mut Moonglow, ctx: &egui::Context, target: Target) {
    match target {
        // (As the Module panel opens it: an area's tab, a blueprint's
        // Properties, a script's editor; one open is brought to the front.
        // One with no editor of its own, read-only, as the Resources
        // panel shows it.)
        Target::Resource(key) if Tab::for_resource(key).is_some() => {
            app.actions.push(Action::OpenResource(key))
        }
        Target::Resource(key) => app.actions.push(Action::OpenTab(Tab::Resource(key))),
        // (As the Resources panel opens it, read-only.)
        Target::Game(key) => {
            let tab = crate::browser::tab_for(app, key, None);
            app.actions.push(Action::OpenTab(tab));
        }
        Target::Command(choice) => commands::run_choice(app, ctx, choice),
        // (Asked about unsaved work first, as File › Recent Modules is.)
        Target::Module(path) => app.actions.push(Action::OpenModule(path)),
        Target::GameTalk => app.actions.push(Action::ShowGameTalk),
    }
}

/// What a keystroke costs on the load order `resman` (for the timing
/// test): the index made (and how long it took, the best of `tries`),
/// then each of `queries` looked for in the whole of it and the best 50
/// ranked: how many it found and how long that took (the best of
/// `tries`).
#[doc(hidden)]
pub fn time_keystrokes(
    resman: &mg_resman::ResMan,
    queries: &[&str],
    tries: usize,
) -> (usize, usize, Duration, Vec<(String, usize, Duration)>) {
    let best = |f: &mut dyn FnMut()| {
        (0..tries.max(1))
            .map(|_| {
                let began = Instant::now();
                f();
                began.elapsed()
            })
            .min()
            .unwrap_or_default()
    };
    let mut game = Part::default();
    let never = AtomicBool::new(false);
    let built = best(&mut || game = game_entries(resman, &never).unwrap_or_default());
    let mut out = Vec::new();
    for typed in queries {
        let q = Query::new(typed);
        let mut found = 0;
        let took = best(&mut || found = game.find(&q, &[], MOST).0);
        out.push((typed.to_string(), found, took));
    }
    (game.len(), game.bytes(), built, out)
}

/// What a keystroke costs on a module of `count` resources (for the
/// timing test): blueprints with names, as a persistent world's are
/// (`plc_tree_0001`, "Tree 1"...), each of `queries` found anew and the
/// best 50 ranked as a keystroke does it; how many it found and how long
/// it took, the best of `tries`.
#[doc(hidden)]
pub fn time_module_keystrokes(
    count: usize,
    queries: &[&str],
    tries: usize,
) -> Vec<(String, usize, Duration)> {
    const KINDS: [(&str, &str, ResType); 4] = [
        ("plc_tree", "Tree", ResType::UTP),
        ("cre_guard", "Guard", ResType::UTC),
        ("itm_sword", "Iron Sword", ResType::UTI),
        ("are_road", "Road", ResType::ARE),
    ];
    let keys: Vec<(ResKey, u16)> = (0..count)
        .filter_map(|i| {
            let (prefix, _, t) = KINDS[i % KINDS.len()];
            Some((ResKey::parse(&format!("{prefix}_{i:05}"), t)?, 0))
        })
        .collect();
    let mut part = Part::new(keys, Vec::new(), has_own_view);
    for i in 0..part.len() {
        let n: usize = part.resref(i)[part.resref(i).len() - 5..].parse().unwrap_or_default();
        let name = KINDS[n % KINDS.len()].1;
        part.set_name(i, Some(format!("{name} {n}")));
    }
    queries
        .iter()
        .map(|typed| {
            let q = Query::new(typed);
            let mut found = 0;
            let took = (0..tries.max(1))
                .map(|_| {
                    let began = Instant::now();
                    let all = matches(&part, None, &q);
                    rank(&part, &all, &q, MOST);
                    found = all.len();
                    began.elapsed()
                })
                .min()
                .unwrap_or_default();
            (typed.to_string(), found, took)
        })
        .collect()
}

/// What a whole keystroke costs in `app` (for the timing test): the index
/// made first (all of it, names too), then each of `queries` typed anew
/// (nothing narrowed from before) and the popover's rows made, commands
/// and all, as a frame makes them; how many rows were found and how long
/// it took, the best of `tries`.
#[doc(hidden)]
pub fn time_whole_keystrokes(
    app: &mut Moonglow,
    queries: &[&str],
    tries: usize,
) -> Vec<(String, usize, Duration)> {
    let ctx = egui::Context::default();
    app.quick_open.background = false;
    app.quick_open.open_with("");
    Index::module_part(app);
    Index::game_part(app, &ctx);
    queries
        .iter()
        .map(|typed| {
            let mut found = 0;
            let took = (0..tries.max(1))
                .map(|_| {
                    app.quick_open.narrowed = Narrowed::default();
                    app.quick_open.cached = None;
                    app.quick_open.text = typed.to_string();
                    let began = Instant::now();
                    let (f, _) = results(app, &ctx);
                    found = f.hits.len() + f.more;
                    began.elapsed()
                })
                .min()
                .unwrap_or_default();
            (typed.to_string(), found, took)
        })
        .collect()
}

/// The tab a load-order resource opens in from Quick Open (the Resources
/// panel's choice: [`crate::browser::tab_for`]).
#[doc(hidden)]
pub fn game_tab(app: &Moonglow, key: ResKey) -> Tab {
    crate::browser::tab_for(app, key, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(name: &str, t: ResType) -> ResKey {
        ResKey::parse(name, t).unwrap()
    }

    /// The game's part is made from the layers' names: a recording sees
    /// them listed, and a hak that gains a resource changes what it saw.
    #[test]
    fn a_recording_sees_the_game_s_part_listed() {
        use mg_resman::{LayerClass, ListOf, MemContainer, Read, priority};
        let noted = |names: &[&str]| {
            let mut hak = MemContainer::new();
            names.iter().for_each(|n| hak.insert(key(n, ResType::UTC), &b"x"[..]));
            let mut rm = mg_resman::ResMan::new();
            rm.add(priority::HAK, "hak:x", LayerClass::Erf, hak);
            let r = rm.record();
            let part = game_entries(&rm, &AtomicBool::new(false)).unwrap();
            (part.len(), r.finish())
        };
        let (n, one) = noted(&["orc"]);
        assert_eq!(n, 1);
        assert!(matches!(&one[..], [Read::Listing { of: ListOf::All, .. }]), "{one:?}");
        let (n, two) = noted(&["orc", "ogre"]);
        assert_eq!(n, 2);
        assert_ne!(two, one);
    }

    #[test]
    fn commands_rank_by_name_then_with_their_menu() {
        let row = |label: &str, menu: &str| {
            CommandRow::new(commands::Row {
                choice: Choice::Project(label.into()),
                label: label.into(),
                menu: menu.into(),
                key_id: String::new(),
                enabled: true,
                also: String::new(),
            })
        };
        let rows = vec![
            row("Verify Module", "Build"),
            row("Build Module…", "Build"),
            row("Open Module…", "File"),
            row("Build", "Plugins"),
        ];
        let needle = Needle::new("mod build");
        let found = rank_commands(&rows, &needle, &query_of(&needle));
        // (By name first, then by its menu's name too; Open Module isn't
        // in a menu named Build.)
        assert_eq!(found, [1, 0]);
        let needle = Needle::new("build");
        assert_eq!(rank_commands(&rows, &needle, "build"), [3, 1, 0]);
    }

    /// The index is made when first asked for, and again only when the
    /// workspace's revision or the load order's generation changed: the
    /// builds counted.
    #[test]
    fn the_index_is_made_again_only_when_what_it_was_made_from_changed() {
        let ctx = egui::Context::default();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let mut module = mg_module::Module::new();
        module.set(key("inn", ResType::ARE), b"x".to_vec());
        app.ws = Some(mg_edit::Workspace::new(module));
        let refresh = |app: &mut Moonglow| {
            Index::module_part(app);
            Index::game_part(app, &ctx);
            (app.quick_open.index.module_builds, app.quick_open.index.game_builds)
        };
        assert_eq!(refresh(&mut app), (1, 1));
        assert_eq!(refresh(&mut app), (1, 1), "nothing changed: not made again");
        let nothing = mg_edit::Command::new("Nothing", Vec::new());
        app.apply(nothing).unwrap();
        assert_eq!(refresh(&mut app), (2, 1), "a new revision: the module's part");
        assert_eq!(refresh(&mut app), (2, 1));
        app.load_order += 1;
        assert_eq!(refresh(&mut app), (2, 2), "a new load order: the load order's part");
        assert_eq!(refresh(&mut app), (2, 2));
        // (A file read again from outside: a new revision too.)
        let data: Arc<[u8]> = Arc::from(&b"x"[..]);
        app.ws.as_mut().unwrap().adopt(&[(key("cellar", ResType::ARE), Some(data))]).unwrap();
        assert_eq!(refresh(&mut app), (3, 2), "a resource read from outside");
        let own = &app.quick_open.index.own;
        let keys: Vec<&str> = (0..own.len()).map(|i| own.file(i)).collect();
        assert_eq!(keys, ["cellar.are", "inn.are"]);
    }

    /// What has a view of its own (a tab of its kind, a 2DA's table, a
    /// text, since M5's W6 a picture's or a sound's viewer) and what opens
    /// only as its bytes, as `Tab::for_resource` and the Resources panel's
    /// view have them.
    #[test]
    fn what_opens_in_a_view_of_its_own() {
        for t in [ResType::NSS, ResType::ARE, ResType::UTC, ResType::DLG, ResType::MDL] {
            assert!(has_own_view(key("x", t)), "{t:?}");
        }
        for t in [ResType::TWODA, ResType::TXT, ResType::SET, ResType::GIT] {
            assert!(has_own_view(key("x", t)), "{t:?}");
        }
        for t in [ResType::TGA, ResType::DDS, ResType::PLT, ResType::WAV, ResType::BMU] {
            assert!(has_own_view(key("x", t)), "{t:?}");
        }
        for t in [ResType::NCS, ResType::NDB, ResType::WOK] {
            assert!(!has_own_view(key("x", t)), "{t:?}");
        }
    }

    /// A new load-order generation whose layers but the module's are as
    /// they were (a save, an area made) keeps the load order's part; a
    /// layer added or read anew makes it again.
    #[test]
    fn the_load_order_s_part_is_kept_when_only_the_module_s_layer_moved() {
        use mg_resman::{LayerClass, MemContainer, ResMan};
        let ctx = egui::Context::default();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let layer = |name: &str| {
            let mut c = MemContainer::new();
            c.insert(key(name, ResType::NSS), b"x".to_vec());
            c
        };
        let mut rm = ResMan::new();
        rm.add(1, "key:base", LayerClass::Key, layer("nw_c2_default1"));
        rm.add(9, mg_resman::MODULE_LABEL, LayerClass::Erf, layer("own_script"));
        app.game = Some(Arc::new(mg_rules::GameData::new(
            rm,
            mg_tlk::Tlk::new(mg_core::Language::ENGLISH),
        )));
        let refresh = |app: &mut Moonglow| {
            Index::game_part(app, &ctx);
            let game = &app.quick_open.index.game;
            let names: Vec<String> = (0..game.len()).map(|i| game.file(i).to_string()).collect();
            (app.quick_open.index.game_builds, names)
        };
        // (The module's own layer is no part of it.)
        assert_eq!(refresh(&mut app), (1, vec!["nw_c2_default1.nss".to_string()]));
        app.load_order += 1;
        assert_eq!(refresh(&mut app).0, 1, "the module's layer alone moved: kept");
        let mut rm = ResMan::new();
        rm.add(1, "key:base", LayerClass::Key, layer("nw_c2_default1"));
        rm.add(5, "hak:extra", LayerClass::Erf, layer("hak_script"));
        app.game = Some(Arc::new(mg_rules::GameData::new(
            rm,
            mg_tlk::Tlk::new(mg_core::Language::ENGLISH),
        )));
        app.load_order += 1;
        let (builds, names) = refresh(&mut app);
        assert_eq!(builds, 2, "a hak added: made again");
        assert_eq!(names, ["hak_script.nss", "nw_c2_default1.nss"]);
    }

    /// The load order's part is made of every layer but the module's:
    /// what a module overrides is still in it, and shows once, as the
    /// module's (the load order's row left out while the module has the
    /// key). Opening another module, or a copy the module gets or loses,
    /// changes no build; a hak added or taken away does.
    #[test]
    fn the_module_s_layer_is_no_part_of_the_load_order_s() {
        use mg_resman::{LayerClass, MemContainer, ResMan};
        let ctx = egui::Context::default();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let layer = |keys: &[ResKey]| {
            let mut c = MemContainer::new();
            for k in keys {
                c.insert(*k, b"x".to_vec());
            }
            c
        };
        let script = key("nw_c2_default1", ResType::NSS);
        let base =
            [script, key("nw_c2_default1", ResType::NCS), key("nw_c2_default1", ResType::NDB)];
        let game = |module: &[ResKey], hak: bool| {
            let mut rm = ResMan::new();
            rm.add(1, "key:base", LayerClass::Key, layer(&base));
            if hak {
                rm.add(5, "hak:extra", LayerClass::Erf, layer(&[key("nw_c2_hak", ResType::NSS)]));
            }
            rm.add(9, mg_resman::MODULE_LABEL, LayerClass::Erf, layer(module));
            let tlk = mg_tlk::Tlk::new(mg_core::Language::ENGLISH);
            Some(Arc::new(mg_rules::GameData::new(rm, tlk)))
        };
        let module = |keys: &[ResKey]| {
            let mut m = mg_module::Module::new();
            for k in keys {
                m.set(*k, b"x".to_vec());
            }
            Some(mg_edit::Workspace::new(m))
        };
        // What "nw_c2" finds: each row's file and whether it is the module's.
        let found = |app: &mut Moonglow| {
            app.load_order += 1;
            app.quick_open.open_with("");
            app.quick_open.text = "nw_c2".into();
            Index::module_part(app);
            Index::game_part(app, &ctx);
            let (found, _) = results(app, &ctx);
            let rows: Vec<(String, bool)> = (found.hits.iter())
                .filter_map(|h| match h.target {
                    Target::Resource(k) => Some((k.to_string(), true)),
                    Target::Game(k) => Some((k.to_string(), false)),
                    _ => None,
                })
                .collect();
            (app.quick_open.index.game_builds, rows)
        };
        let owned = |rows: &[(&str, bool)]| -> Vec<(String, bool)> {
            rows.iter().map(|(f, m)| (f.to_string(), *m)).collect()
        };
        // Module A has the script: it shows once, as the module's.
        app.game = game(&[script], false);
        app.ws = module(&[script]);
        let a = owned(&[
            ("nw_c2_default1.nss", true),
            ("nw_c2_default1.ncs", false),
            ("nw_c2_default1.ndb", false),
        ]);
        assert_eq!(found(&mut app), (1, a.clone()));
        // Module B hasn't it: the game's copy, the same build.
        app.game = game(&[], false);
        app.ws = module(&[]);
        let b = owned(&[
            ("nw_c2_default1.nss", false),
            ("nw_c2_default1.ncs", false),
            ("nw_c2_default1.ndb", false),
        ]);
        assert_eq!(found(&mut app), (1, b.clone()), "the reviewer's case");
        // A copy into the module, and taken away again.
        let data: Arc<[u8]> = Arc::from(&b"x"[..]);
        app.ws.as_mut().unwrap().adopt(&[(script, Some(data))]).unwrap();
        app.game = game(&[script], false);
        assert_eq!(found(&mut app), (1, a));
        app.ws.as_mut().unwrap().adopt(&[(script, None)]).unwrap();
        app.game = game(&[], false);
        assert_eq!(found(&mut app), (1, b.clone()));
        // A hak added: made again, its script found; taken away: again.
        app.game = game(&[], true);
        let (builds, rows) = found(&mut app);
        assert_eq!(builds, 2);
        assert!(rows.contains(&("nw_c2_hak.nss".to_string(), false)), "{rows:?}");
        app.game = game(&[], false);
        assert_eq!(found(&mut app), (3, b));
    }

    /// Game data of a base layer and, with `hak`, a hak's (its script
    /// `hak_script`).
    fn game_data(hak: Option<&str>) -> Option<Arc<mg_rules::GameData>> {
        use mg_resman::{LayerClass, MemContainer, ResMan};
        let layer = |name: &str| {
            let mut c = MemContainer::new();
            c.insert(key(name, ResType::NSS), b"x".to_vec());
            c
        };
        let mut rm = ResMan::new();
        rm.add(1, "key:base", LayerClass::Key, layer("nw_c2_default1"));
        if let Some(hak) = hak {
            rm.add(5, format!("hak:{hak}"), LayerClass::Erf, layer(hak));
        }
        let tlk = mg_tlk::Tlk::new(mg_core::Language::ENGLISH);
        Some(Arc::new(mg_rules::GameData::new(rm, tlk)))
    }

    /// The load order's part looked at until the build under way ends
    /// (a deadline, not a count of tries).
    fn until_built(app: &mut Moonglow, ctx: &egui::Context) {
        let deadline = Instant::now() + Duration::from_secs(30);
        while app.quick_open.index.building.is_some() {
            assert!(Instant::now() < deadline, "the build never ended");
            Index::game_part(app, ctx);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn game_files(app: &Moonglow) -> Vec<String> {
        let game = &app.quick_open.index.game;
        (0..game.len()).map(|i| game.file(i).to_string()).collect()
    }

    /// A build's part is taken whenever it arrives if the layers it was
    /// made from are those of now, though the generation moved meanwhile
    /// (a save while Quick Open was closed); one made from other layers is
    /// dropped and the part made again.
    #[test]
    fn a_finished_build_is_kept_for_the_layers_it_was_made_from() {
        let ctx = egui::Context::default();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.background_jobs = true;
        app.game = game_data(Some("hak_one"));
        let (hand, held) = mpsc::channel();
        app.quick_open.hold_builds(HoldAt::Handing, held);
        Index::game_part(&mut app, &ctx);
        assert!(app.quick_open.index.building.is_some());
        // (A save: the generation moves, the layers but the module's not.)
        app.load_order += 1;
        Index::game_part(&mut app, &ctx);
        hand.send(()).unwrap();
        until_built(&mut app, &ctx);
        Index::game_part(&mut app, &ctx);
        assert_eq!(app.quick_open.index.game_builds, 1, "taken");
        assert_eq!(app.quick_open.index.game_for, Some(app.load_order));
        assert_eq!(game_files(&app), ["hak_one.nss", "nw_c2_default1.nss"]);
        // Held again while another hak replaces it: dropped, made again.
        app.game = game_data(Some("hak_two"));
        app.load_order += 1;
        let (hand, held) = mpsc::channel();
        app.quick_open.hold_builds(HoldAt::Handing, held);
        Index::game_part(&mut app, &ctx);
        app.game = game_data(Some("hak_three"));
        app.load_order += 1;
        hand.send(()).unwrap();
        until_built(&mut app, &ctx);
        Index::game_part(&mut app, &ctx);
        until_built(&mut app, &ctx);
        assert_eq!(game_files(&app), ["hak_three.nss", "nw_c2_default1.nss"]);
        assert_eq!(app.quick_open.index.game_builds, 2, "the one of other layers not taken");
    }

    /// A build gives up as soon as the game's data is to be let go of:
    /// releasing it waits for no build (the build sees the flag and ends
    /// without a part); one is begun again on the next look. Dropping the
    /// window ends a build too: no thread outlives it.
    #[test]
    fn a_release_does_not_wait_for_a_build() {
        let ctx = egui::Context::default();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.background_jobs = true;
        app.game = game_data(None);
        // (Held where it holds the game's data, as a long build would.)
        let (_hand, held) = mpsc::channel();
        app.quick_open.hold_builds(HoldAt::Start, held);
        Index::game_part(&mut app, &ctx);
        assert_eq!(Arc::strong_count(app.game.as_ref().unwrap()), 2, "the build holds it");
        app.release_game_data();
        assert_eq!(Arc::strong_count(app.game.as_ref().unwrap()), 1, "let go of");
        assert!(app.quick_open.index.building.is_none());
        assert_eq!(app.quick_open.builds_given_up(), 1);
        assert_eq!(app.quick_open.index.game_builds, 0, "no part from it");
        // Begun again (not held), and made.
        Index::game_part(&mut app, &ctx);
        until_built(&mut app, &ctx);
        Index::game_part(&mut app, &ctx);
        assert_eq!(app.quick_open.index.game_builds, 1);
        // A build held when the window goes: it ends with it.
        app.load_order += 1;
        app.game = game_data(Some("hak_one"));
        let (_hand, held) = mpsc::channel();
        app.quick_open.hold_builds(HoldAt::Start, held);
        Index::game_part(&mut app, &ctx);
        let gave_up = app.quick_open.index.gave_up.clone();
        let game = app.game.clone().unwrap();
        drop(app);
        assert_eq!(gave_up.load(Ordering::Relaxed), 2);
        assert_eq!(Arc::strong_count(&game), 1, "no thread holds it");
    }

    /// One list in three groups: the module's resources, then the
    /// commands, then the load order's resources (opened read-only).
    #[test]
    fn the_module_comes_first_then_the_commands_then_the_load_order() {
        use mg_resman::{LayerClass, MemContainer, ResMan};
        let ctx = egui::Context::default();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let mut base = MemContainer::new();
        base.insert(key("new_game", ResType::NSS), b"x".to_vec());
        let mut rm = ResMan::new();
        rm.add(1, "key:base", LayerClass::Key, base);
        let tlk = mg_tlk::Tlk::new(mg_core::Language::ENGLISH);
        app.game = Some(Arc::new(mg_rules::GameData::new(rm, tlk)));
        let mut module = mg_module::Module::new();
        module.set(key("new_mine", ResType::NSS), b"x".to_vec());
        app.ws = Some(mg_edit::Workspace::new(module));
        app.quick_open.open_with("");
        app.quick_open.text = "new".into();
        Index::module_part(&mut app);
        Index::game_part(&mut app, &ctx);
        let (found, _) = results(&mut app, &ctx);
        let group = |t: &Target| match t {
            Target::Resource(_) | Target::Module(_) => 0,
            Target::Command(_) => 1,
            Target::Game(_) | Target::GameTalk => 2,
        };
        let groups: Vec<u8> = found.hits.iter().map(|h| group(&h.target)).collect();
        assert!(groups.windows(2).all(|w| w[0] <= w[1]), "{groups:?}");
        assert_eq!(groups.first(), Some(&0));
        assert!(groups.contains(&1), "New Module… and the rest");
        assert_eq!(groups.last(), Some(&2));
        assert_eq!(found.hits.last().unwrap().name, "new_game.nss");
        assert_eq!(found.hits.last().unwrap().detail, "Game");
        assert_eq!(found.hits[0].target, Target::Resource(key("new_mine", ResType::NSS)));
        // (`>`: the commands alone.)
        app.quick_open.text = ">new".into();
        let (found, _) = results(&mut app, &ctx);
        assert!(found.hits.iter().all(|h| matches!(h.target, Target::Command(_))));
        assert!(!found.hits.is_empty());
    }

    /// The commands with keys, each on one side of the field's rule: what
    /// changes or closes the module or a tab waits, saving and building
    /// run.
    #[test]
    fn every_command_with_a_key_runs_from_the_field_or_waits() {
        let keymap = crate::keys::Keymap::default();
        let keyed: Vec<Id> =
            Id::all().into_iter().filter(|id| !keymap.keys_of(&id.id()).is_empty()).collect();
        assert!(keyed.len() > 20, "{keyed:?}");
        let (run, wait): (Vec<Id>, Vec<Id>) =
            keyed.into_iter().partition(|id| runs_from_field(*id));
        for id in [Id::Undo, Id::Redo, Id::NewModule, Id::OpenModule, Id::CloseTab] {
            assert!(wait.contains(&id), "{id:?} waits");
        }
        // (Given a key by the user: Close Module waits too.)
        assert!(!runs_from_field(Id::Close));
        for id in [Id::NextTab, Id::ReopenTab, Id::ScriptEditor, Id::NewConversation, Id::Exit] {
            assert!(wait.contains(&id), "{id:?} waits");
        }
        for id in [Id::Save, Id::CompileAll, Id::TestModule, Id::ViewLog, Id::QuickOpen] {
            assert!(run.contains(&id), "{id:?} runs");
        }
    }

    #[test]
    fn a_layer_of_the_game_is_named_so() {
        // (No layers: nothing; the module's own is left out.)
        let rm = mg_resman::ResMan::new();
        let never = AtomicBool::new(false);
        assert!(game_entries(&rm, &never).unwrap().is_empty());
    }

    #[test]
    fn narrow_does_not_reuse_across_type_token_suffix_changes() {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let mut m = mg_module::Module::new();
        for k in [
            key("foo", ResType::UTC),
            key("foo", ResType::UTP),
            key("foo", ResType::NSS),
            key("foo_nss2", ResType::NSS),
        ] {
            m.set(k, b"x".to_vec());
        }
        app.ws = Some(mg_edit::Workspace::new(m));
        Index::module_part(&mut app);

        let files = |app: &Moonglow| -> Vec<String> {
            (app.quick_open.narrowed.own.iter())
                .map(|&i| app.quick_open.index.own.file(i as usize).to_string())
                .collect()
        };

        narrow(&mut app, "foo .ut", &Query::new("foo .ut"), false);
        assert!(files(&app).contains(&"foo.utc".to_string()));
        narrow(&mut app, "foo .utc", &Query::new("foo .utc"), false);
        let after_utc = files(&app);
        assert!(after_utc.contains(&"foo.utc".to_string()), "{after_utc:?}");
        assert!(!after_utc.contains(&"foo.utp".to_string()), "{after_utc:?}");

        narrow(&mut app, "foo nss", &Query::new("foo nss"), false);
        narrow(&mut app, "foo nss2", &Query::new("foo nss2"), false);
        let after_nss2 = files(&app);
        assert!(after_nss2.contains(&"foo_nss2.nss".to_string()), "{after_nss2:?}");
    }
}
