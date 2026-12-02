//! The Script Wizard window, opened from the Conversation Editor's Text
//! Appears When… and Actions Taken tabs as in Aurora: tick what to test (or
//! do), fill a page for each, name the script. Finish writes the source,
//! compiles it and sets it on the line, in one undoable command.

use mg_uikit::Controls as _;
use std::sync::Arc;

use egui::Ui;
use mg_core::{ResRef, ResType};
use mg_edit::{Command, Edit, GffPath};
use mg_gff::Value;
use mg_module::script_wizard::{
    ABILITIES, ActionScript, Alignment, ClassLevel, Compare, Condition, Difficulty, Entry,
    GOOD_EVIL, LAW_CHAOS, Lists, LocalCheck, LocalSet, Operand, Perform, VarType, action_script,
    condition_script, default_name_named,
};
use mg_resman::ResKey;

use crate::Moonglow;

/// The condition pages: the first page's checkbox and the page's question.
const CONDITION_PAGES: [(&str, &str); 11] = [
    ("Abilities", "What are the ability requirements?"),
    ("Class", "What are the class and level restrictions?"),
    ("Gender", "Which gender(s)?"),
    ("Race", "What are the race restrictions?"),
    ("Alignment", "Allow what alignments?"),
    ("Feats", "What are the required feats?"),
    ("Skills", "What are the required skills?"),
    ("Skill Check", "What skill checks must be done?"),
    ("Item In Inventory", "Which items must be in the inventory?"),
    ("Local Variable", "What local variables have to be set?"),
    ("Random", "How random is this?"),
];

const ACTION_PAGES: [(&str, &str); 4] = [
    ("Give rewards", "Give what rewards?"),
    ("Take from the player", "Take what?"),
    ("Set local variables", "Set what local variables?"),
    ("Perform an action", "What actions would you like to perform?"),
];

/// Where the wizard is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Choosing the pages.
    Choose,
    Page(usize),
    /// Naming the script.
    Name,
}

/// A local variable being entered.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LocalDraft {
    pub ty: VarType,
    pub name: String,
    pub compare: Compare,
    /// The value is another variable (else a constant).
    pub variable: bool,
    pub value: String,
}

impl LocalDraft {
    fn operand(&self) -> Operand {
        if self.variable {
            Operand::Variable(self.value.trim().to_string())
        } else {
            Operand::Constant(self.value.clone())
        }
    }
}

/// The wizard's choices.
#[derive(Debug, Clone)]
pub struct ScriptWizard {
    /// The conversation, and the field the script goes in.
    pub dialog: ResKey,
    pub path: GffPath,
    pub label: String,
    /// A condition (else an action).
    pub condition: bool,
    pub lists: Arc<Lists>,
    pub step: Step,
    /// The pages ticked on the first page.
    pub pages: Vec<bool>,
    pub abilities: [(bool, Compare, i32); 6],
    /// The class to add (an index into the class list; `None` for Any),
    /// at any level or at least `level`.
    pub class: Option<usize>,
    pub specific_level: bool,
    pub level: u32,
    pub classes: Vec<ClassLevel>,
    pub all_classes: bool,
    pub genders: Vec<usize>,
    /// Accepted races (rows).
    pub races: Vec<usize>,
    pub alignment: Alignment,
    pub feats: Vec<usize>,
    pub skills: Vec<usize>,
    pub difficulty: Difficulty,
    pub checks: Vec<(Difficulty, usize)>,
    pub items: Vec<String>,
    pub local: LocalDraft,
    pub locals: Vec<LocalCheck>,
    pub random: (u32, u32),
    pub give_gold: String,
    pub gold_to_party: bool,
    pub give_xp: String,
    pub xp_to_party: bool,
    pub give_items: Vec<String>,
    pub take_gold: String,
    pub destroy_gold: bool,
    pub take_xp: String,
    pub take_items: Vec<String>,
    pub destroy_items: bool,
    pub sets: Vec<LocalSet>,
    pub perform: Perform,
    pub faction: i32,
    /// Text being typed into a page's "add" field.
    pub entry: String,
    /// The selected row of the page's lists: (list, index).
    pub selected: Option<(u8, usize)>,
    /// The feat list's filter.
    pub filter: String,
    pub name: String,
    pub open_editor: bool,
    /// The conversation as it was when the wizard opened: `path` is a place
    /// in it, and the wizard is a window over a live editor, so its line
    /// is found again at Finish ([`ScriptWizard::field_now`]).
    pub(crate) was: Option<Arc<mg_gff::Gff>>,
}

impl ScriptWizard {
    /// Where the wizard's field is in the conversation as it is `now`:
    /// `path` while nothing changed; else its line found again (lines are
    /// numbered by their place, so a line deleted or put back before it
    /// while the wizard was up left `path` on another line), and, for a
    /// condition, its link found again among its parent's. `None` when the
    /// line or the link is no longer there, or can't be told from others.
    pub(crate) fn field_now(&self, now: &mg_gff::Gff) -> Option<GffPath> {
        use mg_edit::Step;
        use mg_module::dialog::{Kind, Renumbering, is_link, link_index};
        let mut path = self.path.clone();
        let Some(was) = self.was.as_deref().filter(|was| *was != now) else {
            return path.get(&now.root).map(|_| path);
        };
        let map = Renumbering::by_lines(was, now);
        // The line: the action's own, or the one a condition's link is on.
        if let Some(Step::Item(list, i)) = path.0.first_mut()
            && let Some(kind) = [Kind::Entry, Kind::Reply].into_iter().find(|k| k.list() == list)
        {
            *i = map.line(kind, u32::try_from(*i).ok()?)? as usize;
        }
        if !self.condition {
            return path.get(&now.root).map(|_| path);
        }
        // The link: the one that leads to the same line, where it is now
        // among its parent's.
        let link = self.path.get(&was.root)?;
        let (links, at) = match path.0.pop()? {
            Step::Item(links, at) => (links, at),
            Step::Field(_) => return None,
        };
        let child = if links == Kind::Entry.links() { Kind::Reply } else { Kind::Entry };
        let to = map.line(child, link_index(link))?;
        let same = |l: &mg_gff::Struct| link_index(l) == to && is_link(l) == is_link(link);
        let list = path.get(&now.root)?.list(&links)?;
        let at = if list.get(at).is_some_and(same) { at } else { list.iter().position(same)? };
        path.0.push(Step::Item(links, at));
        Some(path)
    }

    /// The wizard, opened on conversation `g` as it is now: what its line
    /// is found again by at Finish.
    pub fn opened_on(mut self, g: &mg_gff::Gff) -> ScriptWizard {
        self.was = Some(Arc::new(g.clone()));
        self
    }

    pub fn new(
        dialog: ResKey,
        path: GffPath,
        label: &str,
        condition: bool,
        lists: Arc<Lists>,
        name: String,
    ) -> ScriptWizard {
        let n = if condition { CONDITION_PAGES.len() } else { ACTION_PAGES.len() };
        ScriptWizard {
            dialog,
            path,
            label: label.to_string(),
            condition,
            lists,
            step: Step::Choose,
            pages: vec![false; n],
            abilities: [(false, Compare::Equal, 8); 6],
            class: None,
            specific_level: false,
            level: 1,
            classes: Vec::new(),
            all_classes: false,
            genders: Vec::new(),
            races: Vec::new(),
            alignment: Alignment::default(),
            feats: Vec::new(),
            skills: Vec::new(),
            difficulty: Difficulty::Easy,
            checks: Vec::new(),
            items: Vec::new(),
            local: LocalDraft::default(),
            locals: Vec::new(),
            random: (1, 100),
            give_gold: String::new(),
            gold_to_party: false,
            give_xp: String::new(),
            xp_to_party: false,
            give_items: Vec::new(),
            take_gold: String::new(),
            destroy_gold: true,
            take_xp: String::new(),
            take_items: Vec::new(),
            destroy_items: true,
            sets: Vec::new(),
            perform: Perform::Nothing,
            faction: 0,
            entry: String::new(),
            selected: None,
            filter: String::new(),
            name,
            open_editor: false,
            was: None,
        }
    }

    fn page_list(&self) -> &'static [(&'static str, &'static str)] {
        if self.condition { &CONDITION_PAGES } else { &ACTION_PAGES }
    }

    fn on(&self, page: usize) -> bool {
        self.pages.get(page).copied().unwrap_or(false)
    }

    fn next(&self) -> Step {
        let from = match self.step {
            Step::Choose => 0,
            Step::Page(i) => i + 1,
            Step::Name => return Step::Name,
        };
        (from..self.pages.len()).find(|&i| self.pages[i]).map_or(Step::Name, Step::Page)
    }

    fn back(&self) -> Step {
        let to = match self.step {
            Step::Choose => return Step::Choose,
            Step::Page(i) => i,
            Step::Name => self.pages.len(),
        };
        (0..to).rev().find(|&i| self.pages[i]).map_or(Step::Choose, Step::Page)
    }

    /// The condition from the pages ticked.
    pub fn to_condition(&self) -> Condition {
        let on = |i| self.on(i);
        Condition {
            abilities: if on(0) {
                (0..6)
                    .filter(|&i| self.abilities[i].0)
                    .map(|i| (i, self.abilities[i].1, self.abilities[i].2))
                    .collect()
            } else {
                Vec::new()
            },
            classes: if on(1) { self.classes.clone() } else { Vec::new() },
            all_classes: self.all_classes,
            genders: on(2).then(|| self.genders.clone()),
            races: on(3).then(|| self.races.clone()),
            alignment: on(4).then_some(self.alignment),
            feats: if on(5) { self.feats.clone() } else { Vec::new() },
            skills: if on(6) { self.skills.clone() } else { Vec::new() },
            skill_checks: if on(7) { self.checks.clone() } else { Vec::new() },
            items: if on(8) { self.items.clone() } else { Vec::new() },
            locals: if on(9) { self.locals.clone() } else { Vec::new() },
            random: on(10).then_some(self.random),
        }
    }

    /// The action from the pages ticked.
    pub fn to_action(&self) -> ActionScript {
        let on = |i| self.on(i);
        // (From 1 to what a script's `int` holds.)
        let amount = mg_module::script_wizard::amount;
        let rewards = on(0);
        let take = on(1);
        ActionScript {
            give_gold: amount(&self.give_gold).filter(|_| rewards).map(|n| (n, self.gold_to_party)),
            give_xp: amount(&self.give_xp).filter(|_| rewards).map(|n| (n, self.xp_to_party)),
            give_items: if rewards { self.give_items.clone() } else { Vec::new() },
            take_gold: amount(&self.take_gold).filter(|_| take).map(|n| (n, self.destroy_gold)),
            take_xp: amount(&self.take_xp).filter(|_| take),
            take_items: if take { self.take_items.clone() } else { Vec::new() },
            destroy_items: self.destroy_items,
            locals: if on(2) { self.sets.clone() } else { Vec::new() },
            perform: if on(3) { self.perform.clone() } else { Perform::Nothing },
            faction: if on(3) { self.faction } else { 0 },
        }
    }

    /// The script's source.
    pub fn source(&self, date: &str) -> String {
        let name = self.name.trim();
        if self.condition {
            condition_script(name, date, &self.to_condition(), &self.lists)
        } else {
            action_script(name, date, &self.to_action())
        }
    }
}

impl Moonglow {
    /// Opens the Script Wizard for a conversation's condition (`Active` on
    /// a link) or action (`Script` on a line).
    pub(crate) fn open_script_wizard(
        &mut self,
        dialog: ResKey,
        path: GffPath,
        label: &str,
        condition: bool,
    ) {
        let Some(game) = &self.game else {
            self.log.error("The Script Wizard needs the game data (Tools › Options)");
            return;
        };
        let lists = Arc::new(mg_module::script_wizard::Lists::load(game));
        let module = self.ws.as_ref().map(|w| &w.module);
        let naming = module.map(|m| m.project_file.naming_for(ResType::NSS)).unwrap_or_default();
        let name = default_name_named(condition, &naming, |n| {
            module.is_some_and(|m| {
                [ResType::NSS, ResType::NCS]
                    .iter()
                    .any(|&t| ResKey::parse(n, t).is_some_and(|k| m.contains(&k)))
            })
        });
        let wizard = ScriptWizard::new(dialog, path, label, condition, lists, name);
        let now = self.ws.as_mut().and_then(|ws| ws.doc(&dialog).ok());
        self.script_wizard = Some(match now {
            Some(g) => wizard.opened_on(g),
            None => wizard,
        });
    }
}

/// A list of rows to pick from, named `name`; returns the row
/// double-clicked.
fn pick_list(
    ui: &mut Ui,
    id: &str,
    name: &str,
    rows: &[(usize, &str)],
    list: u8,
    selected: &mut Option<(u8, usize)>,
    size: [f32; 2],
) -> Option<usize> {
    let mut chosen = None;
    // (One Tab stop: the arrows, Home and End and the letters typed move
    // the selection while the list has the keyboard; a click gives it.)
    let names: Vec<&str> = rows.iter().map(|(_, t)| *t).collect();
    let at = rows.iter().position(|(row, _)| *selected == Some((list, *row)));
    let mut keys = crate::list_keys::ListKeys::begin(
        ui,
        egui::Id::unique(("script-wizard-list", id)),
        name,
        &names,
        at,
        None,
    );
    let keyed = keys.to();
    if let Some((row, _)) = keyed.and_then(|p| rows.get(p)) {
        *selected = Some((list, *row));
    }
    egui::Frame::group(ui.style()).inner_margin(2.0).show(ui, |ui| {
        ui.set_min_size(size.into());
        ui.set_max_width(size[0]);
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            let area =
                egui::ScrollArea::vertical().id_salt(id).max_height(size[1]).auto_shrink(false);
            // (Each row a list row, 22 high: the rows were given the
            // text's height, and drifted from where the list put them.)
            let out = mg_uikit::show_rows_nested(area, ui, rows.len(), |ui, range| {
                // (The row a key went to, out of the rows drawn: scrolled
                // to where it is, each row as high as the next.)
                if let Some(p) = keyed.filter(|p| !range.contains(p)) {
                    let height = mg_uikit::row_height(ui);
                    let top = ui.cursor().top() + (p as f32 - range.start as f32) * height;
                    let rect =
                        egui::Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=top + height);
                    ui.scroll_to_rect(rect, None);
                }
                for &(row, text) in &rows[range] {
                    let on = *selected == Some((list, row));
                    let r = mg_uikit::list_row(ui, on, text);
                    keys.row(ui, &r, on);
                    if r.clicked() {
                        *selected = Some((list, row));
                    }
                    if r.double_clicked() {
                        chosen = Some(row);
                    }
                }
            });
            keys.end(ui, out.inner_rect);
        });
    });
    chosen
}

/// Two lists with -> and <- between them (Feats, Skills, Race): moves rows
/// between `chosen` and the rest of `all`.
#[derive(Clone)]
struct CachedMoveLists {
    key: (u64, u64, String),
    left: Vec<usize>,
    right: Vec<usize>,
}

struct MoveLists<'a> {
    id: &'a str,
    all: &'a [Entry],
    titles: [&'a str; 2],
    lists: [u8; 2],
    filter: Option<&'a str>,
    height: f32,
}

fn move_lists(
    ui: &mut Ui,
    spec: MoveLists<'_>,
    chosen: &mut Vec<usize>,
    selected: &mut Option<(u8, usize)>,
) {
    let filter_str = spec.filter.unwrap_or_default();
    let cache_id = egui::Id::unique(("wizard-move-lists", spec.id));
    // (Keyed by the list's rows themselves, not its length alone: another
    // list as long (another 2DA's, a wizard of another kind) took the
    // rows of the one before: review D9.)
    let all = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for e in spec.all {
            (e.row, &e.name).hash(&mut h);
        }
        h.finish()
    };
    let key = (all, egui::epaint::util::hash(chosen.as_slice()), filter_str.to_string());
    let cached = ui.ctx().data_mut(|d| {
        let slot = d.get_temp_mut_or_insert_with(cache_id, || CachedMoveLists {
            key: (u64::MAX, 0, String::new()),
            left: Vec::new(),
            right: Vec::new(),
        });
        if slot.key != key {
            let needle = mg_core::text::Needle::new(filter_str);
            let chosen_set: std::collections::HashSet<usize> = chosen.iter().copied().collect();
            slot.left.clear();
            slot.right.clear();
            for (i, e) in spec.all.iter().enumerate() {
                if chosen_set.contains(&e.row) {
                    slot.right.push(i);
                } else if needle.finds(&e.name) {
                    slot.left.push(i);
                }
            }
            slot.key = key;
        }
        slot.clone()
    });
    let left: Vec<(usize, &str)> =
        cached.left.iter().map(|&i| (spec.all[i].row, spec.all[i].name.as_str())).collect();
    let right: Vec<(usize, &str)> =
        cached.right.iter().map(|&i| (spec.all[i].row, spec.all[i].name.as_str())).collect();
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.label(spec.titles[0]);
            if let Some(row) = pick_list(
                ui,
                &format!("{}-l", spec.id),
                spec.titles[0],
                &left,
                spec.lists[0],
                selected,
                [200.0, spec.height],
            ) {
                chosen.push(row);
            }
        });
        ui.vertical(|ui| {
            ui.add_space(40.0);
            let to = format!("Move to {}", spec.titles[1]);
            if crate::widgets::icon_button(ui, mg_uikit::Icon::ChevronRight, &to, "").clicked()
                && let Some((l, row)) = *selected
                && l == spec.lists[0]
                && !chosen.contains(&row)
            {
                chosen.push(row);
            }
            let to = format!("Move to {}", spec.titles[0]);
            if crate::widgets::icon_button(ui, mg_uikit::Icon::ChevronLeft, &to, "").clicked()
                && let Some((l, row)) = *selected
                && l == spec.lists[1]
            {
                chosen.retain(|&r| r != row);
            }
        });
        ui.vertical(|ui| {
            ui.label(spec.titles[1]);
            if let Some(row) = pick_list(
                ui,
                &format!("{}-r", spec.id),
                spec.titles[1],
                &right,
                spec.lists[1],
                selected,
                [200.0, spec.height],
            ) {
                chosen.retain(|&r| r != row);
            }
        });
    });
}

/// Inserts `tag` into `items` (if absent), sorting when `sorted` is set while
/// preserving which item `selected` points to in list `0`.
fn insert_list_item(
    items: &mut Vec<String>,
    tag: String,
    sorted: bool,
    selected: &mut Option<(u8, usize)>,
) {
    if items.contains(&tag) {
        return;
    }
    let keep = if sorted {
        selected.and_then(|(l, i)| (l == 0).then(|| items.get(i).cloned()).flatten())
    } else {
        None
    };
    items.push(tag);
    if sorted {
        items.sort_by_cached_key(|s| (s.to_lowercase(), s.clone()));
        if let Some(keep) = keep {
            *selected = items.iter().position(|s| *s == keep).map(|i| (0, i));
        }
    }
}

/// A text field with Add (and "…" for the item picker), and the list it
/// adds to with Remove. Returns whether "…" was clicked.
fn add_list(
    ui: &mut Ui,
    id: &str,
    entry: &mut String,
    items: &mut Vec<String>,
    sorted: bool,
    selected: &mut Option<(u8, usize)>,
    picker: bool,
) -> bool {
    let mut pick = false;
    ui.horizontal(|ui| {
        ui.add(mg_uikit::text_field(entry).desired_width(200.0).id_salt(id));
        if picker {
            pick = ui.small_button("…").on_hover_text("Select an item blueprint").clicked();
        }
        let tag = entry.trim().to_string();
        if ui.add_enabled(!tag.is_empty(), egui::Button::new("Add")).clicked() {
            insert_list_item(items, tag, sorted, selected);
        }
    });
    let rows: Vec<(usize, &str)> = items.iter().enumerate().map(|(i, s)| (i, s.as_str())).collect();
    let mut remove = None;
    ui.horizontal_top(|ui| {
        pick_list(ui, id, "Items", &rows, 0, selected, [200.0, 120.0]);
        if ui.add_enabled(selected.is_some(), egui::Button::new("Remove")).clicked()
            && let Some((0, i)) = *selected
        {
            remove = Some(i);
        }
    });
    if let Some(i) = remove.filter(|&i| i < items.len()) {
        items.remove(i);
        *selected = None;
    }
    pick
}

fn combo<T: Copy + PartialEq>(
    ui: &mut Ui,
    id: &str,
    value: &mut T,
    options: &[T],
    label: impl Fn(T) -> String,
) {
    crate::widgets::dropdown(id)
        .selected_text(label(*value))
        .show(ui, value, options, |o| label(*o));
}

fn local_draft(ui: &mut Ui, w: &mut ScriptWizard, condition: bool) -> Option<(String, Operand)> {
    let d = &mut w.local;
    egui::Grid::new("wiz-local").num_columns(2).show(ui, |ui| {
        combo(ui, "wiz-local-type", &mut d.ty, &VarType::ALL, |t| t.label().to_string());
        ui.add(mg_uikit::text_field(&mut d.name).hint_text("variable name"));
        ui.end_row();
        if condition {
            if !d.ty.comparisons().contains(&d.compare) {
                d.compare = Compare::Equal;
            }
            combo(ui, "wiz-local-cmp", &mut d.compare, d.ty.comparisons(), |c| {
                c.label().to_string()
            });
            ui.end_row();
        }
        let ty = d.ty.label();
        combo(ui, "wiz-local-src", &mut d.variable, &[false, true], |v| {
            format!("{} {ty}", if v { "variable" } else { "constant" })
        });
        ui.add(mg_uikit::text_field(&mut d.value).hint_text(if d.variable {
            "variable name"
        } else {
            "value"
        }));
        ui.end_row();
    });
    let name = d.name.trim().to_string();
    let operand = d.operand();
    let valid = !name.is_empty()
        && d.ty.value(&operand).is_some()
        && !matches!(&operand, Operand::Variable(v) if v.is_empty());
    valid.then_some((name, operand))
}

fn condition_page(ui: &mut Ui, w: &mut ScriptWizard, page: usize) {
    let lists = w.lists.clone();
    match page {
        0 => {
            egui::Grid::new("wiz-abilities").num_columns(3).show(ui, |ui| {
                for (i, (name, _)) in ABILITIES.iter().enumerate() {
                    let (on, cmp, value) = &mut w.abilities[i];
                    ui.check_box(on, *name);
                    ui.add_enabled_ui(*on, |ui| {
                        combo(ui, &format!("wiz-ab-{i}"), cmp, &Compare::ALL, |c| {
                            c.label().to_string()
                        });
                    });
                    ui.add_enabled_ui(*on, |ui| {
                        crate::widgets::spin_draft(ui, value, 0..=255, 1.0, |d| d);
                    });
                    ui.end_row();
                }
            });
        }
        1 => {
            ui.horizontal(|ui| {
                let name = |c: Option<usize>| {
                    c.and_then(|i| lists.classes.get(i)).map_or("Any".into(), |e| e.name.clone())
                };
                let options: Vec<Option<usize>> =
                    std::iter::once(None).chain((0..lists.classes.len()).map(Some)).collect();
                combo(ui, "wiz-class", &mut w.class, &options, name);
                ui.vertical(|ui| {
                    ui.radio_choice(&mut w.specific_level, false, "Any level");
                    ui.horizontal(|ui| {
                        ui.radio_choice(&mut w.specific_level, true, "Specific level");
                        ui.add_enabled_ui(w.specific_level, |ui| {
                            crate::widgets::spin_draft(ui, &mut w.level, 1..=60, 1.0, |d| d);
                        });
                    });
                });
                if ui.button("Add").clicked() {
                    w.classes.push(ClassLevel {
                        class: w.class.and_then(|i| lists.classes.get(i)).map(|e| e.row),
                        level: w.specific_level.then_some(w.level),
                    });
                }
            });
            let class_name = |c: &ClassLevel| {
                c.class
                    .and_then(|r| lists.classes.iter().find(|e| e.row == r))
                    .map_or("Any".into(), |e| e.name.clone())
            };
            let mut remove = None;
            // (One Tab stop, the arrows inside.)
            let texts: Vec<String> = w.classes.iter().map(class_name).collect();
            let names: Vec<&str> = texts.iter().map(String::as_str).collect();
            let at = w.selected.filter(|s| s.0 == 0).map(|s| s.1);
            let mut keys = crate::list_keys::ListKeys::begin(
                ui,
                egui::Id::unique("script-wizard-classes"),
                "Classes",
                &names,
                at,
                None,
            );
            if let Some(i) = keys.to() {
                w.selected = Some((0, i));
            }
            ui.horizontal_top(|ui| {
                let framed = egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_size([280.0, 100.0].into());
                    ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                        mg_uikit::list_rows(ui);
                        egui::Grid::new("wiz-classes").num_columns(2).striped(true).show(
                            ui,
                            |ui| {
                                ui.strong("Class");
                                ui.strong("Min Level");
                                ui.end_row();
                                for (i, c) in w.classes.iter().enumerate() {
                                    let on = w.selected == Some((0, i));
                                    let row = egui::Button::selectable(on, texts[i].as_str())
                                        .sense(egui::Sense::CLICK);
                                    let r = ui.add(row);
                                    keys.row(ui, &r, on);
                                    if r.clicked() {
                                        w.selected = Some((0, i));
                                    }
                                    ui.label(c.level.map_or("Any".into(), |l| l.to_string()));
                                    ui.end_row();
                                }
                            },
                        );
                    });
                });
                keys.end(ui, framed.response.rect);
                if ui.add_enabled(w.selected.is_some(), egui::Button::new("Remove")).clicked()
                    && let Some((0, i)) = w.selected
                {
                    remove = Some(i);
                }
            });
            if let Some(i) = remove.filter(|&i| i < w.classes.len()) {
                w.classes.remove(i);
                w.selected = None;
            }
            ui.add_enabled_ui(w.classes.len() > 1, |ui| {
                ui.radio_choice(
                    &mut w.all_classes,
                    false,
                    "The player needs to meet only one of the restrictions",
                );
                ui.radio_choice(
                    &mut w.all_classes,
                    true,
                    "The player needs to meet all of the restrictions",
                );
            });
        }
        2 => {
            ui.label("Select required genders");
            // (One Tab stop: the arrows move the cursor, Space turns the
            // gender at it on or off, as a click does.)
            let names: Vec<&str> = lists.genders.iter().map(|e| e.name.as_str()).collect();
            let id = egui::Id::unique("script-wizard-genders");
            let at = ui.data(|d| d.get_temp::<Option<usize>>(id.with("cursor"))).flatten();
            let mut keys = crate::list_keys::ListKeys::begin(ui, id, "Genders", &names, at, None);
            let mut cursor = keys.to().or(at);
            // (Not while letters are typed: the space is the name's.)
            let space = keys.owns(ui)
                && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space))
                && !keys.typing();
            let mut toggle = space.then_some(cursor).flatten();
            let framed = egui::Frame::group(ui.style()).show(ui, |ui| {
                mg_uikit::list_rows(ui);
                for (i, e) in lists.genders.iter().enumerate() {
                    let on = w.genders.contains(&e.row);
                    let r = ui.add(egui::Button::selectable(on, &e.name).sense(egui::Sense::CLICK));
                    keys.row(ui, &r, cursor == Some(i));
                    if keys.owns(ui) && cursor == Some(i) {
                        let stroke = crate::list_keys::ring(ui);
                        ui.painter().rect_stroke(r.rect, 2.0, stroke, egui::StrokeKind::Inside);
                    }
                    if r.clicked() {
                        cursor = Some(i);
                        toggle = Some(i);
                    }
                }
            });
            keys.end(ui, framed.response.rect);
            if let Some(e) = toggle.and_then(|i| lists.genders.get(i)) {
                if w.genders.contains(&e.row) {
                    w.genders.retain(|&r| r != e.row);
                } else {
                    w.genders.push(e.row);
                }
            }
            ui.data_mut(|d| d.insert_temp(id.with("cursor"), cursor));
        }
        3 => {
            for (list, title, ids) in
                [(&lists.player_races, "Player", [0u8, 1]), (&lists.other_races, "Other", [2, 3])]
            {
                crate::widgets::field_label(ui, title);
                let titles = ["Rejected", "Accepted"];
                move_lists(
                    ui,
                    MoveLists {
                        id: &format!("wiz-race-{title}"),
                        all: list,
                        titles,
                        lists: ids,
                        filter: None,
                        height: 95.0,
                    },
                    &mut w.races,
                    &mut w.selected,
                );
            }
        }
        4 => {
            for (i, (name, _)) in GOOD_EVIL.iter().enumerate() {
                ui.check_box(&mut w.alignment.good_evil[i], *name);
            }
            ui.add_space(8.0);
            for (i, (name, _)) in LAW_CHAOS.iter().enumerate() {
                ui.check_box(&mut w.alignment.law_chaos[i], *name);
            }
        }
        5 => {
            ui.horizontal(|ui| {
                crate::widgets::field_label(ui, "Filter");
                crate::widgets::SearchField::new(
                    egui::Id::unique("script-wizard-feats"),
                    &mut w.filter,
                )
                .hint("Find a feat")
                .width(200.0)
                .find_over()
                .show(ui);
            });
            move_lists(
                ui,
                MoveLists {
                    id: "wiz-feats",
                    all: &lists.feats,
                    titles: ["All Feats", "Required Feats"],
                    lists: [0, 1],
                    filter: Some(&w.filter),
                    height: 200.0,
                },
                &mut w.feats,
                &mut w.selected,
            );
        }
        6 => {
            move_lists(
                ui,
                MoveLists {
                    id: "wiz-skills",
                    all: &lists.skills_by_name(),
                    titles: ["All Skills", "Required Skills"],
                    lists: [0, 1],
                    filter: None,
                    height: 220.0,
                },
                &mut w.skills,
                &mut w.selected,
            );
        }
        7 => {
            let skills: Vec<(usize, &str)> =
                lists.skills.iter().map(|e| (e.row, e.name.as_str())).collect();
            let mut remove = None;
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    crate::widgets::field_label(ui, "Available Skills");
                    pick_list(
                        ui,
                        "wiz-check-skills",
                        "Skills",
                        &skills,
                        0,
                        &mut w.selected,
                        [180.0, 200.0],
                    );
                });
                ui.vertical(|ui| {
                    crate::widgets::field_label(ui, "Difficulty");
                    // (Wrapped, and Remove under the list, where the page
                    // is narrow: the step list beside it, the least window.)
                    ui.horizontal_wrapped(|ui| {
                        for d in Difficulty::ALL {
                            ui.radio_choice(&mut w.difficulty, d, d.label());
                        }
                    });
                    let skill = w.selected.filter(|s| s.0 == 0).map(|s| s.1);
                    if ui.add_enabled(skill.is_some(), egui::Button::new("Add")).clicked()
                        && let Some(row) = skill
                    {
                        w.checks.push((w.difficulty, row));
                    }
                    crate::widgets::field_label(ui, "Checks");
                    let checks: Vec<String> = w
                        .checks
                        .iter()
                        .map(|(d, row)| {
                            let c = lists.skills.iter().find(|e| e.row == *row);
                            format!(
                                "AutoDC({}, {}, GetPCSpeaker())",
                                d.constant(),
                                c.map_or_else(|| row.to_string(), |e| e.constant.clone())
                            )
                        })
                        .collect();
                    let rows: Vec<(usize, &str)> =
                        checks.iter().enumerate().map(|(i, s)| (i, s.as_str())).collect();
                    let list_w = 260.0_f32.min(ui.available_width() - 8.0);
                    let beside = ui.available_width() >= list_w + 90.0;
                    let layout = match beside {
                        true => egui::Layout::left_to_right(egui::Align::Min),
                        false => egui::Layout::top_down(egui::Align::Min),
                    };
                    ui.with_layout(layout, |ui| {
                        pick_list(
                            ui,
                            "wiz-checks",
                            "Checks",
                            &rows,
                            1,
                            &mut w.selected,
                            [list_w, 100.0],
                        );
                        if ui
                            .add_enabled(
                                w.selected.is_some_and(|s| s.0 == 1),
                                egui::Button::new("Remove"),
                            )
                            .clicked()
                            && let Some((1, i)) = w.selected
                        {
                            remove = Some(i);
                        }
                    });
                });
            });
            if let Some(i) = remove.filter(|&i| i < w.checks.len()) {
                w.checks.remove(i);
                w.selected = None;
            }
        }
        8 => {
            ui.label("Enter a new tag");
            add_list(ui, "wiz-items", &mut w.entry, &mut w.items, true, &mut w.selected, false);
        }
        9 => {
            let draft = local_draft(ui, w, true);
            if ui.add_enabled(draft.is_some(), egui::Button::new("Add")).clicked()
                && let Some((name, value)) = draft
            {
                let d = &w.local;
                w.locals.push(LocalCheck { ty: d.ty, name, compare: d.compare, value });
            }
            crate::widgets::field_label(ui, "Local Expressions");
            let mut exprs: Vec<(usize, String)> = w
                .locals
                .iter()
                .enumerate()
                .filter_map(|(i, l)| l.expression().map(|e| (i, e)))
                .collect();
            exprs.sort_by_cached_key(|(_, e)| e.to_lowercase());
            local_list(ui, &mut w.locals, &exprs, &mut w.selected);
        }
        _ => {
            ui.label("Has the chance of appearing of");
            let most = w.random.1.max(1);
            crate::widgets::spin_draft(ui, &mut w.random.0, 1..=most, 1.0, |d| d);
            ui.label("in");
            crate::widgets::spin_draft(ui, &mut w.random.1, 1..=10_000, 1.0, |d| d);
            w.random.0 = w.random.0.min(w.random.1);
        }
    }
}

/// The added local variables (as their expressions) with Remove.
fn local_list<T>(
    ui: &mut Ui,
    items: &mut Vec<T>,
    shown: &[(usize, String)],
    selected: &mut Option<(u8, usize)>,
) {
    let rows: Vec<(usize, &str)> = shown.iter().map(|(i, s)| (*i, s.as_str())).collect();
    let mut remove = None;
    ui.horizontal_top(|ui| {
        pick_list(ui, "wiz-locals", "Variables", &rows, 5, selected, [380.0, 100.0]);
        if ui.add_enabled(selected.is_some(), egui::Button::new("Remove")).clicked()
            && let Some((5, i)) = *selected
        {
            remove = Some(i);
        }
    });
    if let Some(i) = remove.filter(|&i| i < items.len()) {
        items.remove(i);
        *selected = None;
    }
}

fn action_page(app: &mut Moonglow, ui: &mut Ui, w: &mut ScriptWizard, page: usize) {
    let number = |ui: &mut Ui, s: &mut String, id: &str| {
        ui.add(mg_uikit::text_field(s).desired_width(70.0).id_salt(id));
        s.retain(|c| c.is_ascii_digit());
    };
    match page {
        0 => {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    crate::widgets::field_label(ui, "Give gold");
                    number(ui, &mut w.give_gold, "wiz-give-gold");
                    ui.check_box(&mut w.gold_to_party, "To Party");
                });
                ui.vertical(|ui| {
                    crate::widgets::field_label(ui, "Give XP");
                    number(ui, &mut w.give_xp, "wiz-give-xp");
                    ui.check_box(&mut w.xp_to_party, "To Party");
                });
                ui.vertical(|ui| {
                    let id = egui::Id::unique("wiz-give-item-pick");
                    if let Some(r) = app.take_pick(id) {
                        w.entry = r.to_string();
                    }
                    crate::widgets::field_label(ui, "Give item (by resref)");
                    if add_list(
                        ui,
                        "wiz-give-items",
                        &mut w.entry,
                        &mut w.give_items,
                        false,
                        &mut w.selected,
                        true,
                    ) {
                        app.open_picker(id, "Select an item blueprint", &[ResType::UTI]);
                    }
                });
            });
        }
        1 => {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    crate::widgets::field_label(ui, "Take gold");
                    number(ui, &mut w.take_gold, "wiz-take-gold");
                    ui.radio_choice(&mut w.destroy_gold, true, "Destroy");
                    ui.radio_choice(&mut w.destroy_gold, false, "Keep");
                    ui.add_space(12.0);
                    crate::widgets::field_label(ui, "Take XP");
                    number(ui, &mut w.take_xp, "wiz-take-xp");
                });
                ui.vertical(|ui| {
                    crate::widgets::field_label(ui, "Take item (by Tag)");
                    add_list(
                        ui,
                        "wiz-take-items",
                        &mut w.entry,
                        &mut w.take_items,
                        false,
                        &mut w.selected,
                        false,
                    );
                    ui.radio_choice(&mut w.destroy_items, true, "Destroy");
                    ui.radio_choice(&mut w.destroy_items, false, "Keep");
                });
            });
        }
        2 => {
            crate::widgets::field_label(ui, "Set local variable");
            let draft = local_draft(ui, w, false);
            if ui.add_enabled(draft.is_some(), egui::Button::new("Add")).clicked()
                && let Some((name, value)) = draft
            {
                w.sets.push(LocalSet { ty: w.local.ty, name, value });
            }
            crate::widgets::field_label(ui, "Local Expressions");
            let mut shown: Vec<(usize, String)> = w
                .sets
                .iter()
                .enumerate()
                .filter_map(|(i, s)| s.statement().map(|e| (i, e)))
                .collect();
            shown.sort_by_cached_key(|(_, e)| e.to_lowercase());
            local_list(ui, &mut w.sets, &shown, &mut w.selected);
        }
        _ => {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                let store = matches!(w.perform, Perform::Store { .. });
                if ui.radio_button(w.perform == Perform::Nothing, "No Action").clicked() {
                    w.perform = Perform::Nothing;
                }
                if ui.radio_button(w.perform == Perform::Attack, "Attack").clicked() {
                    w.perform = Perform::Attack;
                }
                if ui.radio_button(store, "Open a Store").clicked() && !store {
                    w.perform = Perform::Store { tag: String::new(), appraise: true };
                }
                let (mut tag, mut appraise) = match &w.perform {
                    Perform::Store { tag, appraise } => (tag.clone(), *appraise),
                    _ => (String::new(), true),
                };
                ui.add_enabled_ui(store, |ui| {
                    ui.indent("wiz-store", |ui| {
                        ui.check_box(&mut appraise, "Use appraise checks");
                        crate::widgets::field_label(ui, "Script Tag");
                        ui.add(mg_uikit::text_field(&mut tag).id_salt("wiz-store-tag"));
                    });
                });
                if store {
                    w.perform = Perform::Store { tag, appraise };
                }
            });
            ui.add_space(8.0);
            let attack = w.perform == Perform::Attack;
            let mut faction = if attack { -100 } else { w.faction };
            ui.add_enabled_ui(!attack, |ui| {
                ui.horizontal(|ui| {
                    crate::widgets::field_label(ui, "Modify Faction");
                    ui.spacing_mut().slider_width = 320.0;
                    mg_uikit::slider(ui, egui::Slider::new(&mut faction, -100..=100).step_by(10.0));
                });
            });
            if !attack {
                w.faction = faction;
            }
        }
    }
}

/// The icon of each condition page's bar, in `CONDITION_PAGES`' order.
const CONDITION_ICONS: [mg_uikit::Icon; 11] = [
    mg_uikit::Icon::Ability,
    mg_uikit::Icon::Class,
    mg_uikit::Icon::Creature,
    mg_uikit::Icon::Faction,
    mg_uikit::Icon::Compass,
    mg_uikit::Icon::Feat,
    mg_uikit::Icon::Skill,
    mg_uikit::Icon::Dice,
    mg_uikit::Icon::Inventory,
    mg_uikit::Icon::Variables,
    mg_uikit::Icon::Bolt,
];

/// The icon of each action page's bar, in `ACTION_PAGES`' order.
const ACTION_ICONS: [mg_uikit::Icon; 4] = [
    mg_uikit::Icon::Item,
    mg_uikit::Icon::Inventory,
    mg_uikit::Icon::Variables,
    mg_uikit::Icon::Play,
];

/// The page bar's icon and its title: the page's question.
fn page_bar_of(w: &ScriptWizard) -> (mg_uikit::Icon, &'static str) {
    let pages = w.page_list();
    match w.step {
        Step::Choose if w.condition => {
            (mg_uikit::Icon::Wizard, "What conditions would you like to test for?")
        }
        Step::Choose => (mg_uikit::Icon::Wizard, "What actions would you like to perform?"),
        Step::Page(i) => {
            let icons: &[mg_uikit::Icon] =
                if w.condition { &CONDITION_ICONS } else { &ACTION_ICONS };
            (icons[i], pages[i].1)
        }
        Step::Name => (mg_uikit::Icon::Script, "Congratulations!"),
    }
}

/// The step list: Choose, a step for each page (Off where the first page did
/// not tick it), and the name.
fn steps(ui: &mut Ui, w: &ScriptWizard) {
    use mg_uikit::dialog::{StepList, StepState};
    let pages = w.page_list();
    let total = pages.len() + 2;
    let at = match w.step {
        Step::Choose => 0,
        Step::Page(i) => i + 1,
        Step::Name => total - 1,
    };
    let mut list = StepList::new(format!("Step {} of {}", at + 1, total));
    let state = |i: usize, on: bool| match (i.cmp(&at), on) {
        (_, false) => StepState::Off,
        (std::cmp::Ordering::Less, _) => StepState::Done,
        (std::cmp::Ordering::Equal, _) => StepState::Current,
        (std::cmp::Ordering::Greater, _) => StepState::ToCome,
    };
    list = list.step("Choose", state(0, true));
    for (i, (name, _)) in pages.iter().enumerate() {
        list = list.step(*name, state(i + 1, w.on(i)));
    }
    list = list.step("Name", state(total - 1, true));
    let _ = list.show(ui);
}

/// The page shown, in its scroll area.
fn page(app: &mut Moonglow, ui: &mut Ui, w: &mut ScriptWizard) {
    let pages = w.page_list();
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        match w.step {
            Step::Choose => {
                ui.columns(2, |cols| {
                    let half = if w.condition { 8 } else { pages.len() };
                    for (i, (label, _)) in pages.iter().enumerate() {
                        let col = usize::from(i >= half);
                        cols[col].check_box(&mut w.pages[i], *label);
                    }
                });
            }
            Step::Page(i) if w.condition => condition_page(ui, w, i),
            Step::Page(i) => action_page(app, ui, w, i),
            Step::Name => {
                ui.label("Enter the script name");
                let field = ui.add(
                    crate::widgets::resref_edit(&mut crate::widgets::ResRefText(&mut w.name))
                        .id_salt("wiz-name"),
                );
                crate::widgets::autofocus(ui, &field);
                let exists = ResRef::from_str(w.name.trim()).ok().is_some_and(|r| {
                    app.ws
                        .as_ref()
                        .is_some_and(|ws| ws.module.contains(&ResKey::new(r, ResType::NSS)))
                });
                if exists {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        "The module has a script of this name; it will be replaced.",
                    );
                }
                ui.check_box(&mut w.open_editor, "Start the script editor");
            }
        }
        crate::widgets::focus_in_sight(ui);
    });
}

/// Draws the Script Wizard, if open.
pub(crate) fn window(app: &mut Moonglow, ui: &mut Ui) {
    let Some(mut w) = app.script_wizard.take() else { return };
    let ctx = ui.ctx().clone();
    let mut close = false;
    let mut finish = false;
    let valid_name = ResRef::from_str(w.name.trim()).ok().is_some_and(|r| !r.is_empty());
    let last = w.step == Step::Name;
    let footed = crate::widgets::modal(&ctx, "Script Wizard")
        .resizable(true)
        .default_size([720.0, 500.0])
        .min_size([560.0, 420.0])
        .flush()
        .show_foot(&ctx, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                if crate::widgets::step_list_fits(ui) {
                    steps(ui, &w);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (icon, title) = page_bar_of(&w);
                    mg_uikit::dialog::page_bar(ui, Some(icon), title);
                    let pad = mg_uikit::dialog::PAGE_PADDING;
                    egui::Frame::NONE
                        .inner_margin(egui::Margin::symmetric(pad.x as i8, pad.y as i8))
                        .show(ui, |ui| {
                            ui.set_min_size(ui.available_size());
                            page(app, ui, &mut w);
                        });
                });
            });
            (
                (),
                crate::blueprint_wizard::finish_foot(
                    w.step != Step::Choose,
                    !last,
                    last,
                    valid_name,
                ),
            )
        });
    if let Some(f) = footed {
        if f.pressed.clicked("< Back") {
            w.step = w.back();
            w.selected = None;
            w.entry.clear();
        } else if f.pressed.main() && !last {
            w.step = w.next();
            w.selected = None;
            w.entry.clear();
        }
        finish = last && f.pressed.main();
        close = f.pressed.cancelled();
    }
    // (One that could not finish stays, with its pages.)
    if finish && finish_wizard(app, &w) {
        close = true;
    }
    if !close {
        app.script_wizard = Some(w);
    }
}

/// Writes, compiles and sets the script on the line the wizard was opened
/// for, where that is now. Whether it is done with: not where the line is
/// gone or the command was refused, which the log says.
fn finish_wizard(app: &mut Moonglow, w: &ScriptWizard) -> bool {
    let Ok(name) = ResRef::from_str(w.name.trim()) else { return false };
    let now = app.ws.as_mut().and_then(|ws| ws.doc(&w.dialog).ok());
    let Some(path) = now.and_then(|now| w.field_now(now)) else {
        app.log.error(format!(
            "Script Wizard: the line this script was for is no longer in {} as it was. Undo the \
             change to the conversation and finish again, or cancel the wizard.",
            w.dialog
        ));
        return false;
    };
    let source = w.source(&mg_core::time::today());
    let nss = ResKey::new(name, ResType::NSS);
    let mut edits = vec![
        Edit::SetResource { key: nss, data: Some(crate::text::encode_script(&source)) },
        Edit::SetField {
            key: w.dialog,
            path,
            label: w.label.clone(),
            value: Some(Value::resref(name)),
        },
    ];
    match crate::script_view::compile_source(app, nss, &source) {
        Ok(ncs) => {
            edits.push(Edit::SetResource { key: ResKey::new(name, ResType::NCS), data: Some(ncs) })
        }
        Err(e) => app.log.error(e.message),
    }
    // (Made by a wizard: the plugins' resource-created handlers see it.)
    let cmd = Command::new(format!("Script Wizard: {name}"), edits);
    let made = match &app.ws {
        Some(ws) => crate::plugin_events::Made::new_in(ws, &cmd, "wizard"),
        None => crate::plugin_events::Made::resources("wizard", Vec::new()),
    };
    // Applied here, not as the frame ends: what the log says of it is said
    // once it is done (it said "wrote" of a command that then failed).
    let cmd = crate::plugin_events::with_plugins(app, cmd, &made);
    if let Err(e) = app.apply(cmd) {
        // (One held for an answer says so in its window, and is applied
        // by the answer.)
        let held = std::mem::take(&mut app.claims.held);
        if !held {
            app.log.error(format!("Script Wizard: {e}"));
        }
        return held;
    }
    app.log.info(format!("Script Wizard: wrote {nss}"));
    if w.open_editor {
        app.actions.push(crate::Action::OpenResource(nss));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The two lists are worked out again for another list as long as the
    /// one before (another wizard's, another 2DA's): kept by length alone,
    /// they had the rows of the one before (review D9).
    #[test]
    fn move_lists_follow_the_rows_not_their_count() {
        let entry = |row: usize, name: &str| mg_module::script_wizard::Entry {
            row,
            name: name.into(),
            constant: String::new(),
        };
        let ctx = egui::Context::default();
        let frame = |all: &[mg_module::script_wizard::Entry], chosen: &mut Vec<usize>| {
            let mut selected = None;
            let out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let spec = MoveLists {
                    id: "feats",
                    all,
                    titles: ["Feats", "Has"],
                    lists: [0, 1],
                    filter: None,
                    height: 100.0,
                };
                move_lists(ui, spec, chosen, &mut selected);
            });
            { out }.textures_delta.clear();
            let id = egui::Id::unique(("wizard-move-lists", "feats"));
            let kept: CachedMoveLists = ctx.data(|d| d.get_temp(id)).unwrap();
            let names = |l: &[usize]| l.iter().map(|&i| all[i].name.clone()).collect::<Vec<_>>();
            (names(&kept.left), names(&kept.right))
        };
        let mut chosen = vec![2];
        let feats = [entry(1, "Alertness"), entry(2, "Dodge"), entry(3, "Mobility")];
        let (left, right) = frame(&feats, &mut chosen);
        assert_eq!(
            (left, right),
            (vec!["Alertness".into(), "Mobility".into()], vec!["Dodge".into()])
        );
        let skills = [entry(7, "Hide"), entry(8, "Listen"), entry(9, "Spot")];
        let (left, right) = frame(&skills, &mut chosen);
        assert_eq!(left, ["Hide", "Listen", "Spot"]);
        assert!(right.is_empty(), "{right:?}");
    }

    #[test]
    fn the_date_is_iso() {
        let d = mg_core::time::today();
        assert_eq!(d.len(), 10);
        assert!(d.starts_with("20"));
        assert_eq!(&d[4..5], "-");
    }

    /// The wizard's field is where its line is at Finish, not where it was
    /// when the wizard opened: with a reply deleted before the one it was
    /// opened on (in the conversation behind it), Finish set the script on
    /// the reply that had taken its number.
    #[test]
    fn the_wizard_s_field_follows_its_line() {
        use mg_module::dialog::{self, Kind, Parent};
        let key = ResKey::parse("d", ResType::DLG).unwrap();
        let mut g = dialog::new_dialog();
        let hello = dialog::add_node(&mut g, Parent::Root, "Hello.");
        let replies: Vec<u32> = ["One.", "Two.", "Three.", "Four."]
            .iter()
            .map(|text| dialog::add_node(&mut g, Parent::Node(Kind::Entry, hello), text))
            .collect();
        let wizard = |g: &mg_gff::Gff, path: GffPath, condition: bool| {
            let label = if condition { "Active" } else { "Script" };
            let lists = Arc::new(Lists::default());
            ScriptWizard::new(key, path, label, condition, lists, "sc_001".into()).opened_on(g)
        };
        let line = |i: u32| GffPath::root().item("ReplyList", i as usize);
        let link = |pos: usize| GffPath::root().item("EntryList", 0).item("RepliesList", pos);
        let text_at = |g: &mg_gff::Gff, path: &GffPath| {
            let at = path.get(&g.root).expect("a struct");
            // (A link's line, for a condition's.)
            let at = match at.dword("Index") {
                Some(i) => dialog::node(g, Kind::Reply, i).unwrap(),
                None => at,
            };
            dialog::text(at)
        };
        // An action on "Three.", a condition on the link to "Three." too.
        let action = wizard(&g, line(replies[2]), false);
        let condition = wizard(&g, link(2), true);
        assert_eq!(action.field_now(&g), Some(line(replies[2])), "nothing changed");
        assert_eq!(condition.field_now(&g), Some(link(2)));
        // "Two." deleted behind the wizard: every later reply has another
        // number, and every later link another place. Where the wizard
        // was opened is "Four." now.
        let mut after = g.clone();
        dialog::remove(&mut after, Parent::Node(Kind::Entry, hello), 1);
        assert_eq!(text_at(&after, &line(replies[2])), "Four.");
        assert_eq!(text_at(&after, &link(2)), "Four.");
        let now = action.field_now(&after).expect("found again");
        assert_eq!(text_at(&after, &now), "Three.");
        let now = condition.field_now(&after).expect("found again");
        assert_eq!(text_at(&after, &now), "Three.");
        assert_eq!(now, link(1));
        // Its text changed: the same line.
        let mut typed = g.clone();
        let reply = dialog::node_mut(&mut typed, Kind::Reply, replies[2]).unwrap();
        *reply = dialog::new_node(Kind::Reply, "Three, said otherwise.");
        assert_eq!(action.field_now(&typed), Some(line(replies[2])));
        assert_eq!(condition.field_now(&typed), Some(link(2)));
        // The line itself deleted: nowhere, and Finish refuses.
        let mut gone = g.clone();
        dialog::remove(&mut gone, Parent::Node(Kind::Entry, hello), 2);
        assert_eq!(action.field_now(&gone), None);
        assert_eq!(condition.field_now(&gone), None);
        // The starting line's condition, with another start before it.
        let mut two = g.clone();
        dialog::add_node(&mut two, Parent::Root, "Later.");
        let start = wizard(&two, GffPath::root().item("StartingList", 1), true);
        let mut after = two.clone();
        dialog::remove(&mut after, Parent::Root, 0);
        assert_eq!(start.field_now(&after), Some(GffPath::root().item("StartingList", 0)));
        // A wizard made without the conversation (as the pictures' is)
        // keeps its path where there is such a place.
        let mut plain = wizard(&g, line(replies[2]), false);
        plain.was = None;
        assert_eq!(plain.field_now(&g), Some(line(replies[2])));
        assert_eq!(plain.field_now(&dialog::new_dialog()), None);
    }

    #[test]
    fn next_and_back_visit_the_ticked_pages() {
        let key = ResKey::parse("d", ResType::DLG).unwrap();
        let mut w = ScriptWizard::new(
            key,
            GffPath::root(),
            "Active",
            true,
            Arc::new(Lists::default()),
            "sc_001".into(),
        );
        w.pages[2] = true;
        w.pages[8] = true;
        assert_eq!(w.next(), Step::Page(2));
        w.step = Step::Page(2);
        assert_eq!(w.next(), Step::Page(8));
        w.step = Step::Page(8);
        assert_eq!(w.next(), Step::Name);
        assert_eq!(w.back(), Step::Page(2));
        w.step = Step::Name;
        assert_eq!(w.back(), Step::Page(8));
    }

    #[test]
    fn insert_list_item_preserves_selected_item_across_sorted_insert() {
        let mut items = vec!["beta".to_string(), "gamma".to_string()];
        let mut selected = Some((0u8, 0usize));
        insert_list_item(&mut items, "alpha".into(), true, &mut selected);
        assert_eq!(items, ["alpha", "beta", "gamma"]);
        assert_eq!(selected, Some((0, 1)));

        let mut unsorted = vec!["beta".to_string(), "gamma".to_string()];
        let mut unsorted_sel = Some((0u8, 0usize));
        insert_list_item(&mut unsorted, "alpha".into(), false, &mut unsorted_sel);
        assert_eq!(unsorted, ["beta", "gamma", "alpha"]);
        assert_eq!(unsorted_sel, Some((0, 0)));
    }
}
