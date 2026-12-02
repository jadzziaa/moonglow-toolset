//! The palette's Delete of the module's own blueprints (one, or those
//! chosen): where objects are placed from them, it asks whether they go
//! too, every one of them in every area, as one command Undo puts back.
//! Items held in inventories and stores stay (the owner's ruling, 5.13.0),
//! and so do the objects of an area read-only here (claims), which the
//! command leaves out rather than be refused whole.

use std::collections::HashSet;

use egui::Context;
use mg_area::ObjectKind;
use mg_core::{ResRef, ResType};
use mg_edit::{Command, Edit};
use mg_resman::ResKey;

use crate::Moonglow;

/// The objects placed from blueprints about to be deleted.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Found {
    /// Those that go with them, by area: each one's kind and place in its
    /// list.
    pub placed: Vec<(ResRef, Vec<(ObjectKind, usize)>)>,
    /// Each of them as Update Instances lists it (`area › waypoint GATE
    /// (mg_gate)`), in the same order.
    pub labels: Vec<String>,
    /// The areas read-only here that hold some, which stay: the area, why,
    /// and how many.
    pub kept: Vec<(ResRef, String, usize)>,
}

impl Found {
    /// How many go with the blueprints.
    pub fn removed(&self) -> usize {
        self.placed.iter().map(|(_, o)| o.len()).sum()
    }

    /// How many there are, those that stay included.
    pub fn total(&self) -> usize {
        self.removed() + self.kept.iter().map(|(.., n)| n).sum::<usize>()
    }

    /// How many areas they are in, those that stay included.
    pub fn areas(&self) -> usize {
        self.placed.len() + self.kept.len()
    }
}

/// The Delete Blueprint window: the blueprints, and what is placed from
/// them.
#[derive(Debug, Clone, PartialEq)]
pub struct DeleteDraft {
    pub blueprints: Vec<ResKey>,
    pub found: Found,
    /// The module (its identity and revision) as they were counted: the
    /// window is no barrier to other edits, and counts again after one.
    counted: (u64, u64),
}

/// The objects placed from `blueprints` in the module's areas, those in
/// areas read-only here apart. Items held by placed objects are not
/// among them.
pub(crate) fn find(app: &mut Moonglow, blueprints: &[ResKey]) -> Found {
    let Some(ws) = app.ws.as_mut() else { return Found::default() };
    let wanted: HashSet<ResKey> = blueprints.iter().copied().collect();
    let of = |t: ResType, r: ResRef| wanted.contains(&ResKey::new(r, t));
    let mut by_area = Vec::new();
    for area in mg_module::areas::every(&ws.module) {
        let Ok(git) = ws.doc(&ResKey::new(area, ResType::GIT)) else { continue };
        let objects = mg_module::instances::placed_from(&git.root, &of);
        if objects.is_empty() {
            continue;
        }
        let labels: Vec<String> = (objects.iter())
            .map(|&(kind, index)| crate::bulk::placed_label(area, &git.root, kind, index))
            .collect();
        by_area.push((area, objects, labels));
    }
    let mut found = Found::default();
    for (area, objects, labels) in by_area {
        match crate::claims::read_only(app, area) {
            Some(why) => found.kept.push((area, why, objects.len())),
            None => {
                found.placed.push((area, objects));
                found.labels.extend(labels);
            }
        }
    }
    found
}

/// [`find`], kept for `blueprints` while the module is unchanged (the
/// module tree's Delete window asks for it at every frame).
pub(crate) fn found_now(app: &mut Moonglow, blueprints: &[ResKey]) -> Found {
    let counted = now(app);
    if let Some((keys, at, found)) = &app.delete_found
        && keys == blueprints
        && *at == counted
    {
        return found.clone();
    }
    let found = find(app, blueprints);
    app.delete_found = Some((blueprints.to_vec(), counted, found.clone()));
    found
}

/// The blueprints among `keys`: the types objects are placed from.
pub(crate) fn blueprints_of(keys: &[ResKey]) -> Vec<ResKey> {
    keys.iter().copied().filter(|k| ObjectKind::from_restype(k.restype).is_some()).collect()
}

/// The edits that take `found`'s objects out of their areas' GITs, but
/// for the areas in `going` (deleted whole).
pub(crate) fn instance_edits(found: &Found, going: &[ResRef]) -> Vec<Edit> {
    let mut edits = Vec::new();
    for (area, objects) in found.placed.iter().filter(|(a, _)| !going.contains(a)) {
        edits.extend(mg_area::edit::delete_edits(ResKey::new(*area, ResType::GIT), objects));
    }
    edits
}

/// After objects were taken out of `areas`: those after them moved up
/// their lists, so what is selected and marked there, and the Properties
/// open, would be others', as the module tree's Delete of objects has it.
pub(crate) fn after_removed(app: &mut Moonglow, areas: impl IntoIterator<Item = ResRef>) {
    for area in areas {
        if let Some(view) = app.area_views.get_mut(&area) {
            view.selection.clear();
        }
        if app.tree_object.is_some_and(|(a, ..)| a == area) {
            app.tree_object = None;
            app.tree_object_pending = false;
        }
        if app.tree_objects.as_ref().is_some_and(|(a, _)| *a == area) {
            app.tree_objects = None;
            app.tree_objects_anchor = None;
        }
        crate::tabs::close_tabs(&mut app.dock, |t| !t.edits_in(area));
    }
}

/// The main action of a Delete that offers to take the instances too:
/// what is chosen goes, the objects placed from it stay.
pub(crate) const ONLY_WORDS: &str = "Delete, Keep Instances";

/// The last line of a Delete window, the palette's and the module tree's.
pub(crate) const UNDO_WORDS: &str = "Edit › Undo brings back what is deleted.";

/// The button that takes the `n` instances too. (Short enough that the
/// three buttons fit the least window.)
pub(crate) fn with_words(n: usize) -> String {
    match n {
        1 => "Delete with 1 Instance".to_string(),
        n => format!("Delete with {n} Instances"),
    }
}

/// What a Delete window says of the objects placed from `blueprints`:
/// how many, in how many areas, each listed as Update Instances lists
/// it; those of read-only areas, which stay; that items held stay.
pub(crate) fn instances_ui(ui: &mut egui::Ui, found: &Found, blueprints: &[ResKey]) {
    let (total, areas) = (found.total(), found.areas());
    let placed = format!("{} in {}", count(total, "instance"), count(areas, "area"));
    ui.label(match blueprints {
        [key] => format!("{} has {placed}:", key.resref),
        many => format!("These {} blueprints have {placed}:", many.len()),
    });
    if blueprints.len() > 1 {
        let names: Vec<String> = blueprints.iter().map(|k| k.resref.to_string()).collect();
        ui.weak(crate::text::some_of(&names, 7));
    }
    // (The rows in sight alone are laid out, as Update Instances lists
    // them: a blueprint may be placed thousands of times.)
    let labels = &found.labels;
    if !labels.is_empty() {
        let rows = egui::ScrollArea::vertical()
            .id_salt("delete-instances-rows")
            .max_height(200.0)
            .auto_shrink([false, true]);
        mg_uikit::show_rows(rows, ui, labels.len(), |ui, range| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            for label in &labels[range] {
                ui.label(label);
            }
        });
    }
    for (area, why, k) in &found.kept {
        ui.weak(format!(
            "Not removed: {} in {area}, which is read-only here ({why}).",
            count(*k, "instance")
        ));
    }
    if blueprints.iter().any(|k| k.restype == ResType::UTI) {
        ui.weak("Items held in inventories and stores are not removed.");
    }
}

/// The module's identity and revision.
fn now(app: &Moonglow) -> (u64, u64) {
    app.ws.as_ref().map_or((0, 0), |ws| (ws.identity(), ws.revision()))
}

/// `keys` that are the module's, once each, in order.
fn the_module_s(app: &Moonglow, keys: &[ResKey]) -> Vec<ResKey> {
    let Some(ws) = &app.ws else { return Vec::new() };
    let mut keys: Vec<ResKey> = keys.iter().copied().filter(|k| ws.module.contains(k)).collect();
    keys.sort();
    keys.dedup();
    keys
}

/// `n` of `one`, in the plural where it is not 1: `1 instance`, `3 areas`.
fn count(n: usize, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}

impl Moonglow {
    /// The palette's Delete of the module's blueprints `keys` (those of
    /// them the module has): deleted at once where nothing is placed from
    /// them, as one command; else the Delete Blueprint window asks whether
    /// the objects go too.
    pub fn delete_blueprints(&mut self, keys: Vec<ResKey>) {
        let keys = the_module_s(self, &keys);
        if keys.is_empty() {
            return;
        }
        let found = find(self, &keys);
        if found.total() == 0 {
            self.delete_blueprints_now(&keys, false);
            return;
        }
        let counted = now(self);
        self.palette_delete = Some(DeleteDraft { blueprints: keys, found, counted });
    }

    /// Deletes the blueprints `keys` (the module's), and with
    /// `with_instances` the objects placed from them in every area not
    /// read-only here, as one command. Whether it was applied.
    pub fn delete_blueprints_now(&mut self, keys: &[ResKey], with_instances: bool) -> bool {
        let keys = the_module_s(self, keys);
        if keys.is_empty() {
            return false;
        }
        // (Found again here, as the module is now: what the window listed
        // may have moved in its lists since.)
        let found = if with_instances { find(self, &keys) } else { Found::default() };
        let mut edits = instance_edits(&found, &[]);
        edits.extend(keys.iter().map(|k| Edit::SetResource { key: *k, data: None }));
        let n = found.removed();
        let label = match (keys.as_slice(), n) {
            ([key], 0) => format!("Delete {key}"),
            ([key], _) => format!("Delete {key} and its instances"),
            (many, 0) => format!("Delete {} blueprints", many.len()),
            (many, _) => format!("Delete {} blueprints and their instances", many.len()),
        };
        match self.apply_or_ask(Command::new(label, edits), None) {
            Ok(true) => {}
            Ok(false) => return false,
            Err(e) => {
                self.log.error(e.to_string());
                return false;
            }
        }
        after_removed(self, found.placed.iter().map(|(a, _)| *a));
        if n > 0 {
            let what = match keys.as_slice() {
                [key] => key.to_string(),
                many => count(many.len(), "blueprint"),
            };
            self.log.info(format!(
                "Deleted {what} and {} in {}",
                count(n, "instance"),
                count(found.placed.len(), "area")
            ));
        }
        true
    }
}

/// The Delete Blueprint window (the palette's Delete, where objects are
/// placed from the blueprints): Delete, Keep Instances, its main action,
/// leaves them; Delete with N Instances takes them too.
pub(crate) fn window(app: &mut Moonglow, ctx: &Context) {
    let Some(mut draft) = app.palette_delete.take() else { return };
    // (Counted again after another edit: N is what goes.)
    if now(app) != draft.counted {
        draft.blueprints = the_module_s(app, &draft.blueprints);
        if draft.blueprints.is_empty() {
            return;
        }
        draft.found = find(app, &draft.blueprints);
        draft.counted = now(app);
    }
    let one = draft.blueprints.len() == 1;
    let title = if one { "Delete Blueprint" } else { "Delete Blueprints" };
    let n = draft.found.removed();
    let with = with_words(n);
    let footed = crate::widgets::modal(ctx, title).show_foot(ctx, |ui| {
        ui.set_max_width(460.0);
        // (The question as the module tree's Delete asks it.)
        ui.label(match draft.blueprints.as_slice() {
            [key] => format!("Delete {key}?"),
            several => format!("Delete these {} blueprints?", several.len()),
        });
        instances_ui(ui, &draft.found, &draft.blueprints);
        ui.weak(UNDO_WORDS);
        let foot =
            crate::widgets::Foot::new().main(ONLY_WORDS, true).button(with.clone(), n > 0).cancel();
        ((), foot)
    });
    let Some(f) = footed else {
        app.palette_delete = Some(draft);
        return;
    };
    let with_instances = f.pressed.clicked(&with);
    if f.pressed.main() || with_instances {
        app.delete_blueprints_now(&draft.blueprints, with_instances);
    } else if !f.pressed.cancelled() {
        app.palette_delete = Some(draft);
    }
}
