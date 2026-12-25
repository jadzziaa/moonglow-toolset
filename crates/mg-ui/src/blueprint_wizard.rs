//! Aurora's blueprint wizards (Wizards › Door Wizard and the others, and the
//! palette's New): each type's own steps, the palette category, the name,
//! and Launch Properties. What they make is `mg_module::blueprints`'.
//!
//! The Creature Wizard has its own window (`creature_wizard`).

use egui::Ui;
use mg_core::{ResRef, ResType};
use mg_edit::{Command, Edit};
use mg_gff::Struct;
use mg_module::blueprints::{self, SoundStyle};
use mg_module::palette::{BlueprintKind, Palette, PaletteNode};
use mg_resman::ResKey;
use mg_rules::GameData;
use mg_rules::item_wizard::{self, Magical};
use mg_uikit::Controls as _;
use mg_uikit::scrolling::NestedScroll as _;

use crate::widgets::ResRefText;
use crate::{Action, Moonglow, Tab};
use mg_module::project_file::Naming;

/// How new ResRefs of type `t` are made in the open module: by the
/// builder's code, in a project with one (Edit › Builder Code…), or the
/// team's prefix (of the kind, `[resrefs] kinds`).
pub(crate) fn naming(app: &Moonglow, t: ResType) -> Naming {
    app.ws.as_ref().map(|ws| ws.module.project_file.naming_for(t)).unwrap_or_default()
}

/// Under a ResRef typed in a wizard, where the project's pattern would
/// put the builder's code (or the team's prefix) and the typed one hasn't
/// it: a button that puts it in. What is typed is taken as typed (a
/// tag-based item's script, say, needs a name of its own).
pub(crate) fn code_button(ui: &mut egui::Ui, typed: &mut String, naming: &Naming) {
    let own = typed.trim();
    if naming.is_plain() || own.is_empty() || naming.strip(own) != own {
        return;
    }
    let with = naming.fit(own, "");
    if with == own.to_ascii_lowercase() {
        return;
    }
    ui.horizontal(|ui| {
        ui.weak("Not named by the project's pattern.");
        if ui.button(format!("Use {with}")).clicked() {
            *typed = with;
        }
    });
}

/// A wizard's ResRef field's tip: where the ResRef left empty comes from.
pub(crate) fn made_from_the_name(naming: &Naming) -> String {
    if naming.is_plain() {
        "Leave blank to generate it from the name".to_string()
    } else {
        format!(
            "Leave blank to use the name with your builder code ({}…{})",
            naming.before(),
            naming.after()
        )
    }
}

/// The types with a wizard.
pub const KINDS: [BlueprintKind; 8] = [
    BlueprintKind::Door,
    BlueprintKind::Encounter,
    BlueprintKind::Item,
    BlueprintKind::Store,
    BlueprintKind::Placeable,
    BlueprintKind::Sound,
    BlueprintKind::Trigger,
    BlueprintKind::Waypoint,
];

/// A wizard page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// Items: the base item.
    ItemType,
    /// Waypoints: the tag and appearance.
    WaypointTag,
    /// Sounds: looping or single shots.
    Timing,
    /// Sounds: where they play from.
    Positioning,
    /// Sounds: the waves.
    Waves,
    /// Encounters: the creatures.
    Creatures,
    Category,
    Name,
}

fn steps(kind: BlueprintKind) -> &'static [Step] {
    use Step::*;
    match kind {
        BlueprintKind::Waypoint => &[WaypointTag, Category],
        BlueprintKind::Sound => &[Category, Timing, Positioning, Waves, Name],
        BlueprintKind::Encounter => &[Category, Creatures, Name],
        BlueprintKind::Item => &[ItemType, Name, Category],
        _ => &[Category, Name],
    }
}

/// Where a sound plays from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Positioning {
    AreaWide,
    Random,
    Positional,
}

/// A blueprint wizard's choices.
#[derive(Debug, Clone, PartialEq)]
pub struct BlueprintWizard {
    pub kind: BlueprintKind,
    step: usize,
    pub category: Option<u8>,
    /// The name (a waypoint's: its tag).
    pub name: String,
    /// Whether the name was typed (else it follows the category).
    named: bool,
    /// A ResRef and a Tag of the builder's own; empty, they are made from
    /// the name as Aurora's wizards make them.
    pub resref: String,
    pub tag: String,
    /// The ResRef typed can't be used (it isn't one, or the module has it).
    resref_refused: bool,
    pub launch: bool,
    pub appearance: u8,
    pub looping: Option<bool>,
    pub positioning: Option<Positioning>,
    pub sounds: Vec<ResRef>,
    pub creatures: Vec<Struct>,
    pub base_item: Option<u32>,
    /// Items: Magical, with random properties for an item level band
    /// (0: 1-5 ... 3: 16-20) and quality (0: Low ... 3: Godly), chosen
    /// with `seed`.
    pub magical: bool,
    pub item_level: Option<u8>,
    pub item_quality: Option<u8>,
    pub seed: u64,
    /// Fields the blueprint is made with, over the wizard's own (the
    /// appearance an Appearance Gallery's double click gives it).
    pub given: Vec<(&'static str, mg_gff::Value)>,
}

impl BlueprintWizard {
    pub fn new(kind: BlueprintKind) -> BlueprintWizard {
        BlueprintWizard {
            kind,
            step: 0,
            category: None,
            name: String::new(),
            named: false,
            resref: String::new(),
            tag: String::new(),
            resref_refused: false,
            // Aurora launches the properties after the Sound Wizard only.
            launch: kind == BlueprintKind::Sound,
            appearance: 1,
            looping: None,
            positioning: None,
            sounds: Vec::new(),
            creatures: Vec::new(),
            base_item: None,
            magical: false,
            item_level: None,
            item_quality: None,
            seed: fastrand::u64(..),
            given: Vec::new(),
        }
    }

    /// The wizard as the Wizards menu and a palette's New… open it: its
    /// Launch Properties Dialog box checked where Options › General ›
    /// Open a new blueprint's Properties is on, else as [`Self::new`] has
    /// it (the Sound Wizard's alone). The box decides for its run.
    pub fn opened(kind: BlueprintKind, settings: &crate::Settings) -> BlueprintWizard {
        let mut w = BlueprintWizard::new(kind);
        w.launch |= settings.open_new_blueprints;
        w
    }

    /// The wizard making its blueprint with `fields` (an appearance), named
    /// `name` where that isn't empty (the name typed: it doesn't follow
    /// the category), its Properties opened after.
    pub fn given(mut self, fields: Vec<(&'static str, mg_gff::Value)>, name: &str) -> Self {
        // The Waypoint Wizard has its own appearance picker. Seed it
        // without overriding a later choice when the wizard finishes.
        if self.kind == BlueprintKind::Waypoint
            && let [("Appearance", mg_gff::Value::Byte(row))] = fields.as_slice()
        {
            self.appearance = *row;
        } else {
            self.given = fields;
        }
        if !name.trim().is_empty() {
            self.name = name.trim().to_string();
            self.named = true;
        }
        self.launch = true;
        self
    }

    fn page(&self) -> Step {
        steps(self.kind)[self.step]
    }

    fn last(&self) -> bool {
        self.step + 1 == steps(self.kind).len()
    }

    /// Whether the page's choices let the wizard go on.
    fn complete(&self) -> bool {
        match self.page() {
            Step::ItemType => self.base_item.is_some(),
            Step::WaypointTag => !self.name.trim().is_empty(),
            Step::Timing => self.looping.is_some(),
            Step::Positioning => self.positioning.is_some(),
            Step::Waves => !self.sounds.is_empty(),
            Step::Creatures => !self.creatures.is_empty(),
            Step::Category => self.category.is_some(),
            Step::Name => {
                !self.name.trim().is_empty()
                    && !self.resref_refused
                    && (!self.magical || self.item_level.is_some() && self.item_quality.is_some())
            }
        }
    }

    fn style(&self) -> SoundStyle {
        match (self.looping.unwrap_or(true), self.positioning.unwrap_or(Positioning::Positional)) {
            (true, Positioning::AreaWide) => SoundStyle::LoopingAreaWide,
            (true, _) => SoundStyle::LoopingPositional,
            (false, Positioning::AreaWide) => SoundStyle::SingleShotAreaWide,
            (false, Positioning::Random) => SoundStyle::SingleShotRandom,
            (false, Positioning::Positional) => SoundStyle::SingleShotPositional,
        }
    }

    /// The blueprint, with the resref it takes in the module.
    fn build(
        &self,
        game: &GameData,
        naming: &Naming,
        taken: impl Fn(&ResRef) -> bool,
    ) -> (ResRef, mg_gff::Gff) {
        let name = self.name.trim();
        // The ResRef typed, unless the module has it by now (it is checked
        // on the Name page, which isn't every kind's last, and the window
        // doesn't block): then the next free one from it, as the Creature
        // Wizard takes, and no blueprint is replaced.
        let own = ResRef::from_str(self.resref.trim()).ok().filter(|r| !r.is_empty());
        let resref = match own {
            Some(r) if !taken(&r) => r,
            Some(r) => blueprints::resref_named(&r.to_string(), naming, &taken),
            None => blueprints::resref_named(name, naming, &taken),
        };
        let category = self.category.unwrap_or(0);
        let mut g = match self.kind {
            BlueprintKind::Waypoint => {
                blueprints::waypoint(resref, &blueprints::tag(name), self.appearance, category)
            }
            BlueprintKind::Sound => {
                blueprints::sound(resref, name, category, self.style(), &self.sounds)
            }
            BlueprintKind::Trigger => blueprints::trigger(game, resref, name, category),
            BlueprintKind::Encounter => {
                blueprints::encounter(resref, name, category, self.creatures.clone())
            }
            BlueprintKind::Store => blueprints::store(resref, name, category),
            BlueprintKind::Placeable => blueprints::placeable(resref, name, category),
            BlueprintKind::Door => blueprints::door(resref, name, category),
            BlueprintKind::Item => {
                let mut g =
                    blueprints::item(game, resref, name, self.base_item.unwrap_or(0), category);
                if let (true, Some(level), Some(quality)) =
                    (self.magical, self.item_level, self.item_quality)
                {
                    let magic = Magical { level, quality, seed: self.seed };
                    blueprints::make_magical(game, &mut g, magic);
                }
                g
            }
            BlueprintKind::Creature => unreachable!("the Creature Wizard's own window"),
        };
        for (label, value) in &self.given {
            g.root.set(label, value.clone());
        }
        let tag = self.tag.trim();
        if !tag.is_empty() {
            g.root.set("Tag", mg_gff::Value::String(crate::text::encode(tag)));
        }
        (resref, g)
    }
}

/// The type's palette categories, as Aurora's wizards list them: by name,
/// those of the custom palette, without the skeleton's nodes of `TYPE` 0
/// and 1 (the empty "assign" branch, and the creatures' Familiars and
/// Summoned Monsters: Aurora's Creature Wizard offers Monsters, NPCs,
/// Special and Tutorial, captured 2026-10-30).
///
/// Of the skeleton the palettes go by (`mg_module::palette::skeleton`):
/// the module's own where it has one (as it is now, its categories just
/// changed too), else the load order's.
pub(crate) fn categories(
    game: &GameData,
    module: Option<&mg_module::Module>,
    kind: BlueprintKind,
) -> Vec<PaletteNode> {
    let skeleton = match module {
        Some(m) => mg_module::palette::skeleton(m, game, kind).ok(),
        None => {
            (game.resman.get(&kind.skeleton_key()).ok()).and_then(|d| mg_gff::Gff::read(&d).ok())
        }
    };
    let skeleton = skeleton
        .map(|mut g| {
            if let Some(main) = g.root.list_mut("MAIN") {
                main.retain(|n| !matches!(n.integer("TYPE"), Some(0 | 1)));
            }
            Palette::read(&g)
        })
        .unwrap_or_default();
    fn sorted(nodes: &[PaletteNode], game: &GameData) -> Vec<PaletteNode> {
        let mut out: Vec<PaletteNode> = nodes
            .iter()
            .filter(|n| n.id.is_some() || !n.children.is_empty())
            .map(|n| PaletteNode { children: sorted(&n.children, game), ..n.clone() })
            .collect();
        out.sort_by_key(|n| n.name.text(game).to_lowercase());
        out
    }
    sorted(&skeleton.nodes, game)
}

fn category_name(nodes: &[PaletteNode], id: u8, game: &GameData) -> Option<String> {
    nodes.iter().find_map(|n| {
        if n.id == Some(id) {
            Some(n.name.text(game))
        } else {
            category_name(&n.children, id, game)
        }
    })
}

/// A wizard's palette categories in `area`, the one chosen `chosen`:
/// one Tab stop, the arrows, Home and End and the letters typed moving
/// along the categories and their branches while it has the keyboard,
/// Right and Left opening and folding a branch. Its folds and cursor are
/// each `kind`'s own.
pub(crate) fn category_tree(
    ui: &mut Ui,
    area: egui::ScrollArea,
    (nodes, kind): (&[PaletteNode], BlueprintKind),
    game: &GameData,
    chosen: &mut Option<u8>,
) {
    use crate::list_keys::{ListKeys, TreeRow};
    let id = egui::Id::unique(("wizard-category-tree", kind));
    let cursor_id = id.with("cursor");
    let fold_id = |path: &[usize]| id.with(("branch", path));
    let mut cursor: Option<Vec<usize>> = ui.data(|d| d.get_temp(cursor_id)).flatten();
    let mut rows = Vec::new();
    category_rows(ui, &mut rows, nodes, game, &[], &fold_id);
    let (rows, names): (Vec<TreeRow<u8>>, Vec<String>) = rows.into_iter().unzip();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let at = crate::list_keys::tree_at(&rows, cursor.as_deref(), chosen.as_ref());
    let mut keys = ListKeys::begin(ui, id, "Categories", &names, at, None).tree(ui);
    let owns = keys.owns(ui);
    match crate::list_keys::tree_keys(ui, &keys, &rows, at, fold_id).and_then(|i| rows.get(i)) {
        Some(TreeRow::Branch(p, _)) => cursor = Some(p.clone()),
        Some(TreeRow::Leaf(_, c)) => {
            *chosen = Some(*c);
            cursor = None;
        }
        None => {}
    }
    let out = mg_uikit::scrolling::NestedScroll::show_nested(area, ui, |ui| {
        mg_uikit::list_rows(ui);
        let mut at = Categories { game, chosen, cursor: &mut cursor, owns, keys: &mut keys };
        at.draw(ui, nodes, &[], &fold_id);
    });
    keys.end(ui, crate::list_keys::taken(&out));
    ui.data_mut(|d| d.insert_temp(cursor_id, cursor));
}

/// [`category_tree`]'s rows as they show, with their names.
fn category_rows(
    ui: &Ui,
    rows: &mut Vec<(crate::list_keys::TreeRow<u8>, String)>,
    nodes: &[PaletteNode],
    game: &GameData,
    path: &[usize],
    fold_id: &dyn Fn(&[usize]) -> egui::Id,
) {
    use crate::list_keys::TreeRow;
    for (i, n) in nodes.iter().enumerate() {
        let name = n.name.text(game);
        match n.id {
            Some(id) if n.children.is_empty() => {
                rows.push((TreeRow::Leaf(path.to_vec(), id), name))
            }
            _ => {
                let mut p = path.to_vec();
                p.push(i);
                let open = egui::collapsing_header::CollapsingState::load_with_default_open(
                    ui.ctx(),
                    fold_id(&p),
                    false,
                )
                .is_open();
                rows.push((TreeRow::Branch(p.clone(), open), name));
                if open {
                    category_rows(ui, rows, &n.children, game, &p, fold_id);
                }
            }
        }
    }
}

/// [`category_tree`] as it draws.
struct Categories<'a> {
    game: &'a GameData,
    chosen: &'a mut Option<u8>,
    cursor: &'a mut Option<Vec<usize>>,
    owns: bool,
    keys: &'a mut crate::list_keys::ListKeys,
}

impl Categories<'_> {
    fn draw(
        &mut self,
        ui: &mut Ui,
        nodes: &[PaletteNode],
        path: &[usize],
        fold_id: &dyn Fn(&[usize]) -> egui::Id,
    ) {
        for (i, n) in nodes.iter().enumerate() {
            let name = n.name.text(self.game);
            match n.id {
                Some(id) if n.children.is_empty() => {
                    let on = *self.chosen == Some(id) && !(self.owns && self.cursor.is_some());
                    let r = mg_uikit::list_row(ui, on, name);
                    self.keys.row(ui, &r, on);
                    if r.clicked() {
                        *self.chosen = Some(id);
                        *self.cursor = None;
                    }
                }
                _ => {
                    let mut p = path.to_vec();
                    p.push(i);
                    let mut state =
                        egui::collapsing_header::CollapsingState::load_with_default_open(
                            ui.ctx(),
                            fold_id(&p),
                            false,
                        );
                    let on = self.owns && self.cursor.as_deref() == Some(p.as_slice());
                    let r = crate::list_keys::branch_row(ui, &mut state, on, &name);
                    self.keys.row(ui, &r, on);
                    if r.clicked() {
                        *self.cursor = Some(p.clone());
                    }
                    state.show_body_indented(&r, ui, |ui| self.draw(ui, &n.children, &p, fold_id));
                }
            }
        }
    }
}

/// The base items the Item Wizard offers, by name.
fn item_types(game: &GameData) -> Vec<(u32, String)> {
    let Ok(t) = game.table("baseitems") else { return Vec::new() };
    let mut out: Vec<(u32, String)> = (0..t.len())
        .filter(|&r| t.get_int(r, "StorePanel").is_some())
        .filter_map(|r| {
            let name = game.string(mg_core::StrRef(t.get_int(r, "Name")? as u32))?;
            (!name.is_empty()).then_some((r as u32, name))
        })
        .collect();
    out.sort_by_key(|(_, n)| n.to_lowercase());
    out
}

/// The Item Wizard's Magical, Item Level and Item Quality, as Aurora's
/// Name page has them: the level and quality chosen once Magical is
/// ticked, for the base items it offers magic for.
fn magic_ui(ui: &mut Ui, w: &mut BlueprintWizard, game: &GameData) {
    let offered = w.base_item.is_some_and(|b| item_wizard::offered(game, b));
    w.magical &= offered;
    ui.add_space(6.0);
    ui.add_enabled(offered, mg_uikit::Checkbox::new(&mut w.magical, "Magical"))
        .on_hover_text("Generate random magic properties for this level and quality");
    ui.add_enabled_ui(w.magical, |ui| {
        egui::Grid::new("item-wizard-magic").num_columns(2).spacing([40.0, 2.0]).show(ui, |ui| {
            crate::widgets::field_label(ui, "Item Level")
                .on_hover_text("Target player level for the item");
            crate::widgets::field_label(ui, "Item Quality")
                .on_hover_text("How powerful the item is");
            ui.end_row();
            for (i, (level, quality)) in
                item_wizard::LEVELS.iter().zip(item_wizard::QUALITIES).enumerate()
            {
                let i = i as u8;
                if ui.radio_button(w.item_level == Some(i), *level).clicked() {
                    w.item_level = Some(i);
                }
                if ui.radio_button(w.item_quality == Some(i), quality).clicked() {
                    w.item_quality = Some(i);
                }
                ui.end_row();
            }
        });
    });
}

/// A wizard's footer where Finish needs `ok` (the last page's choices
/// made): [`crate::creature_wizard::wizard_foot`] with Finish held off
/// until then.
pub(crate) fn finish_foot(back: bool, next: bool, last: bool, ok: bool) -> crate::widgets::Foot {
    let foot = crate::widgets::Foot::new().button("< Back", back);
    let foot = match last {
        false => foot.main("Next >", next).button("Finish", false),
        true => foot.button("Next >", false).main("Finish", ok),
    };
    foot.cancel()
}

/// The page's icon and its title (the step list's and the page bar's).
fn page_bar_of(step: Step) -> (mg_uikit::Icon, &'static str) {
    use mg_uikit::Icon;
    match step {
        Step::ItemType => (Icon::Item, "Item Type"),
        Step::WaypointTag => (Icon::Waypoint, "Waypoint"),
        Step::Timing => (Icon::Timeline, "Timing"),
        Step::Positioning => (Icon::Compass, "Positioning"),
        Step::Waves => (Icon::Sound, "Wave List"),
        Step::Creatures => (Icon::Creature, "Creature List"),
        Step::Category => (Icon::Palette, "Assign Palette Category"),
        Step::Name => (Icon::Tag, "Name"),
    }
}

/// The wizard's step list: the pages before the one shown done, it
/// current, those after to come.
fn step_list(ui: &mut Ui, w: &BlueprintWizard) {
    use mg_uikit::dialog::{StepList, StepState};
    let pages = steps(w.kind);
    let mut list = StepList::new(format!("Step {} of {}", w.step + 1, pages.len()));
    for (i, step) in pages.iter().enumerate() {
        let state = match i.cmp(&w.step) {
            std::cmp::Ordering::Less => StepState::Done,
            std::cmp::Ordering::Equal => StepState::Current,
            std::cmp::Ordering::Greater => StepState::ToCome,
        };
        list = list.step(page_bar_of(*step).1, state);
    }
    let _ = list.show(ui);
}

/// The open blueprint wizard.
pub(crate) fn ui(app: &mut Moonglow, ui: &mut Ui) {
    let Some(mut w) = app.blueprint_wizard.take() else { return };
    if app.game.is_none() {
        return;
    }
    let ctx = ui.ctx().clone();
    let mut close = false;
    let mut finish = false;
    let title = format!("{} Wizard", w.kind.label().trim_end_matches('s'));
    let footed = crate::widgets::modal(&ctx, &title)
        .resizable(true)
        .default_size([640.0, 460.0])
        .min_size([520.0, 380.0])
        .flush()
        .show_foot(&ctx, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                if crate::widgets::step_list_fits(ui) {
                    step_list(ui, &w);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (icon, name) = page_bar_of(w.page());
                    mg_uikit::dialog::page_bar(ui, Some(icon), name);
                    let pad = mg_uikit::dialog::PAGE_PADDING;
                    egui::Frame::NONE
                        .inner_margin(egui::Margin::symmetric(pad.x as i8, pad.y as i8))
                        .show(ui, |ui| {
                            ui.set_min_size(ui.available_size());
                            egui::ScrollArea::vertical().auto_shrink([false, false]).show_nested(ui, |ui| {
        let key_taken = |app: &Moonglow, r: &ResRef| {
            app.ws.as_ref().is_some_and(|ws| ws.module.contains(&ResKey::new(*r, w.kind.restype())))
        };
        let naming = naming(app, w.kind.restype());
        match w.page() {
            Step::ItemType => {
                ui.label("Please choose the type of item you wish to create");
                let game = app.game.as_deref().expect("checked");
                let types = crate::blueprint::kept_for_key(
                    ui.ctx(),
                    egui::Id::unique("blueprint-wizard-item-types"),
                    &app.game_names(),
                    || std::sync::Arc::new(item_types(game)),
                );
                let names: Vec<&str> = types.iter().map(|(_, n)| n.as_str()).collect();
                let at = types.iter().position(|(row, _)| w.base_item == Some(*row));
                let mut keys = crate::list_keys::ListKeys::begin(
                    ui,
                    egui::Id::unique("blueprint-wizard-item-type-list"),
                    "Item types",
                    &names,
                    at,
                    None,
                )
                .autofocus(ui);
                if let Some(&(row, _)) = keys.to().and_then(|p| types.get(p)) {
                    w.base_item = Some(row);
                }
                let height = crate::widgets::list_down_to_foot(ui, 200.0);
                let out = egui::ScrollArea::vertical().max_height(height).show_nested(ui, |ui| {
                    mg_uikit::list_rows(ui);
                    for &(row, ref name) in types.iter() {
                        let r = mg_uikit::list_row(ui, w.base_item == Some(row), name);
                        keys.row(ui, &r, w.base_item == Some(row));
                        if r.clicked() {
                            w.base_item = Some(row);
                        }
                    }
                });
                keys.end(ui, crate::list_keys::taken(&out));
            }
            Step::WaypointTag => {
                egui::Grid::new("wizard-waypoint").num_columns(2).show(ui, |ui| {
                    crate::widgets::field_label(ui, "Tag");
                    ui.add(mg_uikit::text_field(&mut w.name));
                    ui.end_row();
                    crate::widgets::field_label(ui, "Appearance");
                    let id = egui::Id::unique("wizard-waypoint-look");
                    let current = i64::from(w.appearance);
                    if let Some(row) = crate::blueprint::waypoint_appearance(app, ui, id, current, false) {
                        w.appearance = row;
                    }
                    ui.end_row();
                });
            }
            Step::Timing => {
                ui.label("Choose how you want the Sound Object to play.");
                if ui.radio_button(w.looping == Some(true), "Seamlessly looping").clicked() {
                    w.looping = Some(true);
                    w.sounds.clear();
                }
                ui.weak("One wave that seamlessly repeats over and over again with no breaks");
                if ui.radio_button(w.looping == Some(false), "Single-shot(s)").clicked() {
                    w.looping = Some(false);
                    w.sounds.clear();
                }
                ui.weak(
                    "One or more waves that are played separately with a random delay between each",
                );
            }
            Step::Positioning => {
                ui.label("Choose where you would like this Sound Object to play from.");
                let single = w.looping == Some(false);
                if w.positioning == Some(Positioning::Random) && !single {
                    w.positioning = None;
                }
                for (p, text, enabled) in [
                    (Positioning::AreaWide, "Area-wide", true),
                    (Positioning::Random, "Random Positional", single),
                    (Positioning::Positional, "Positional", true),
                ] {
                    if ui
                        .add_enabled(
                            enabled,
                            mg_uikit::RadioButton::new(w.positioning == Some(p), text),
                        )
                        .clicked()
                    {
                        w.positioning = Some(p);
                    }
                }
            }
            Step::Waves => {
                ui.label("Select the Wave files that this Sound Object will play");
                let pick_id = egui::Id::unique("wizard-waves");
                if let Some(r) = app.take_pick(pick_id).filter(|r| !r.is_empty()) {
                    // A looping sound plays one wave.
                    if w.looping == Some(true) {
                        w.sounds.clear();
                    }
                    w.sounds.push(r);
                }
                let mut remove = None;
                for (i, s) in w.sounds.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(s.to_string());
                        if ui.small_button("Remove").clicked() {
                            remove = Some(i);
                        }
                    });
                }
                if let Some(i) = remove {
                    w.sounds.remove(i);
                }
                let can_add = w.looping == Some(false) || w.sounds.is_empty();
                if ui.add_enabled(can_add, egui::Button::new("Add Sounds…")).clicked() {
                    app.open_picker(pick_id, "Add a sound", &[ResType::WAV]);
                    if let Some(p) = app.picker.as_mut() {
                        p.filter = if w.looping == Some(true) { "al_" } else { "as_" }.into();
                    }
                }
            }
            Step::Creatures => {
                ui.label("Select the creatures that this Encounter can spawn.");
                let add = crate::blueprint::picker::palette_picker(
                    app,
                    ui,
                    BlueprintKind::Creature,
                    "Add Creature",
                    egui::Id::unique("wizard-creatures"),
                    Some(360.0),
                );
                if let Some(r) = add {
                    w.creatures.push(crate::blueprint::encounter::creature_entry(app, r));
                }
                let mut remove = None;
                for (i, c) in w.creatures.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let r = c.resref("ResRef").unwrap_or(ResRef::EMPTY);
                        ui.label(format!("{r}  (CR {})", c.float("CR").unwrap_or(0.0)));
                        if ui.small_button("Remove").clicked() {
                            remove = Some(i);
                        }
                    });
                }
                if let Some(i) = remove {
                    w.creatures.remove(i);
                }
            }
            Step::Category => {
                ui.label("Choose the palette category that this new blueprint should appear under");
                let game = app.game.as_deref().expect("checked");
                // (Read and sorted once for the load order, the module as it
                // is and the type: it was every frame the page showed.)
                let module = app.ws.as_ref().map(|ws| &ws.module);
                let mark = (
                    app.load_order,
                    w.kind.label(),
                    app.ws.as_ref().map(|ws| (ws.identity(), ws.revision())),
                );
                let id = egui::Id::unique("blueprint-wizard-categories");
                let nodes: std::sync::Arc<Vec<PaletteNode>> =
                    crate::blueprint::kept_for_key(ui.ctx(), id, &mark, || {
                        std::sync::Arc::new(categories(game, module, w.kind))
                    });
                let before = w.category;
                let height = crate::widgets::list_down_to_foot(ui, 200.0);
                let area = egui::ScrollArea::vertical().max_height(height);
                category_tree(ui, area, (&nodes, w.kind), game, &mut w.category);
                // The suggested name follows the category.
                if w.category != before
                    && !w.named
                    && w.kind != BlueprintKind::Item
                    && w.kind != BlueprintKind::Waypoint
                    && let Some(name) = w.category.and_then(|id| category_name(&nodes, id, game))
                {
                    w.name = blueprints::suggested_name(&name, &naming, |r| key_taken(app, r));
                }
            }
            Step::Name => {
                ui.label("Please enter a name for the new blueprint");
                let edit = mg_uikit::text_field(&mut w.name).hint_text("Name");
                let field = ui.add(edit);
                crate::widgets::autofocus(ui, &field);
                if field.changed() {
                    w.named = true;
                }
                // The ResRef and Tag it gets: made from the name, as in
                // Aurora, unless others are typed here.
                ui.add_space(6.0);
                let kind = w.kind.restype();
                let taken = |r: &ResRef| key_taken(app, r);
                let made = blueprints::resref_named(w.name.trim(), &naming, taken);
                egui::Grid::new("bw-names").num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
                    crate::widgets::field_label(ui, "ResRef");
                    ui.add(
                        crate::widgets::resref_edit(&mut ResRefText(&mut w.resref))
                            .hint_text(made.to_string())
                            .desired_width(180.0),
                    )
                    .on_hover_text(made_from_the_name(&naming));
                    ui.end_row();
                    crate::widgets::field_label(ui, "Tag");
                    ui.add(
                        mg_uikit::text_field(&mut w.tag)
                            .hint_text(blueprints::tag(w.name.trim()))
                            .char_limit(mg_module::tags::MAX_TAG)
                            .desired_width(180.0),
                    )
                    .on_hover_text("Leave blank to generate it from the name");
                    ui.end_row();
                });
                let typed = w.resref.trim();
                let problem = match ResRef::from_str(typed) {
                    _ if typed.is_empty() => None,
                    Err(e) => Some(e.to_string()),
                    Ok(r) if key_taken(app, &r) => {
                        Some(format!("The module has a {} already", ResKey::new(r, kind)))
                    }
                    Ok(_) => None,
                };
                w.resref_refused = problem.is_some();
                if let Some(p) = problem {
                    ui.colored_label(ui.visuals().warn_fg_color, p);
                }
                code_button(ui, &mut w.resref, &naming);
                if w.kind == BlueprintKind::Item {
                    let game = app.game.as_deref().expect("checked");
                    magic_ui(ui, &mut w, game);
                }
            }
        }
        crate::widgets::focus_in_sight(ui);
});
                        });
                });
            });
            let ok = w.complete();
            let foot = finish_foot(w.step > 0, ok && !w.last(), w.last(), ok);
            let launch = w.launch;
            ((), if w.last() { foot.check("Launch Properties Dialog", launch, None) } else { foot })
        });
    if let Some(f) = footed {
        if let Some(on) = f.pressed.checked {
            w.launch = on;
        }
        // (Finish is the last page's main action as it was drawn: Next on
        // the page before it is not.)
        finish = w.last() && f.pressed.main();
        if f.pressed.clicked("< Back") {
            w.step -= 1;
        } else if f.pressed.main() && !w.last() {
            w.step += 1;
        }
        close = f.pressed.cancelled();
    }
    if finish {
        let taken = |r: &ResRef| {
            app.ws.as_ref().is_some_and(|ws| ws.module.contains(&ResKey::new(*r, w.kind.restype())))
        };
        let naming = naming(app, w.kind.restype());
        let (resref, g) = w.build(app.game.as_deref().expect("checked"), &naming, taken);
        let key = ResKey::new(resref, w.kind.restype());
        match g.to_bytes() {
            Ok(data) => {
                app.actions.push(Action::ApplyMade(
                    Command::new(
                        format!("New {}", w.kind.label().trim_end_matches('s').to_lowercase()),
                        vec![Edit::SetResource { key, data: Some(data) }],
                    ),
                    crate::plugin_events::Made::resources("wizard", vec![key]),
                ));
                if w.launch {
                    app.actions.push(Action::OpenTab(Tab::Blueprint(key)));
                }
            }
            Err(e) => app.log.error(e.to_string()),
        }
        close = true;
    }
    if !close {
        app.blueprint_wizard = Some(w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opened from the menu or a palette: each wizard's Launch Properties
    /// box checked with Open a new blueprint's Properties on; off,
    /// the Sound Wizard's alone.
    #[test]
    fn the_launch_box_starts_from_the_setting() {
        let off = crate::Settings::default();
        let on = crate::Settings { open_new_blueprints: true, ..crate::Settings::default() };
        for kind in KINDS {
            assert!(BlueprintWizard::opened(kind, &on).launch, "{kind:?} on");
            let sound = kind == BlueprintKind::Sound;
            assert_eq!(BlueprintWizard::opened(kind, &off).launch, sound, "{kind:?} off");
        }
        assert!(crate::creature_wizard::CreatureWizard::opened(&on).launch);
        assert!(!crate::creature_wizard::CreatureWizard::opened(&off).launch);
    }

    /// A ResRef typed that the module has by the time Finish is clicked
    /// (free when the Name page checked it) is not taken as it is, which
    /// replaced that blueprint (the review's B10): the next free one from
    /// it is, as in the Creature Wizard.
    /// The wizards list the categories of the skeleton the palettes go by:
    /// the module's own where it has one (the review's B29: they read the
    /// load order's by its name, whatever the module's was by then).
    #[test]
    fn the_wizards_categories_are_the_module_s_own_skeleton_s() {
        use mg_gff::{Struct, Value};
        let game =
            GameData::new(mg_resman::ResMan::new(), mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let kind = BlueprintKind::Waypoint;
        let mut skeleton = mg_gff::Gff::new(*b"ITP ");
        let node = |id: u8, name: &str| {
            let mut s = Struct::new(0);
            s.set("ID", Value::Byte(id));
            s.set("NAME", Value::String(name.as_bytes().to_vec()));
            s
        };
        skeleton.root.set("MAIN", Value::List(vec![node(1, "Posts"), node(0, "Gates")]));
        let mut m = mg_module::Module::new();
        m.set_gff(kind.skeleton_key(), &skeleton).unwrap();
        let names = |nodes: Vec<PaletteNode>| -> Vec<String> {
            nodes.iter().map(|n| n.name.text(&game)).collect()
        };
        assert_eq!(names(categories(&game, Some(&m), kind)), ["Gates", "Posts"], "by name");
        assert!(categories(&game, None, kind).is_empty(), "the load order has none");
        assert!(categories(&game, Some(&mg_module::Module::new()), kind).is_empty());
    }

    #[test]
    fn a_typed_resref_taken_by_finish_gives_the_next_free_one() {
        let game =
            GameData::new(mg_resman::ResMan::new(), mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let mut w = BlueprintWizard::new(BlueprintKind::Waypoint);
        w.name = "Post".into();
        w.resref = "wp_post".into();
        let naming = Naming::default();
        let (free, _) = w.build(&game, &naming, |_| false);
        assert_eq!(free.to_string(), "wp_post");
        let (next, g) = w.build(&game, &naming, |r| r.to_string() == "wp_post");
        assert_eq!(next.to_string(), "wp_post001");
        assert_eq!(g.root.resref("TemplateResRef"), Some(next));
    }
}
