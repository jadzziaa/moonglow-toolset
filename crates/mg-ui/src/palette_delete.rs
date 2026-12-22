//! The palette's Delete of the module's own blueprints (one, or those
//! chosen): where objects are placed from them, it asks whether they go
//! too, every one of them in every area, as one command Undo puts back.
//! Items held in inventories and stores stay (the owner's ruling, 5.13.0),
//! and so do the objects of an area read-only here (claims), which the
//! command leaves out rather than be refused whole.

use std::collections::HashSet;
use std::sync::Arc;

use egui::Context;
use mg_area::ObjectKind;
use mg_core::{ResRef, ResType};
use mg_edit::{Command, Edit};
use mg_resman::ResKey;

use crate::Moonglow;
use crate::text::count;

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
    counted: Counted,
}

/// The objects placed from `blueprints` in the module's areas, those in
/// areas read-only here apart. Items held by placed objects are not
/// among them.
pub(crate) fn find(app: &Moonglow, blueprints: &[ResKey]) -> Found {
    let Some(ws) = app.ws.as_ref() else { return Found::default() };
    let wanted: HashSet<ResKey> = blueprints.iter().copied().collect();
    let of = |t: ResType, r: ResRef| wanted.contains(&ResKey::new(r, t));
    // (Each area's found with its place in the module's order of areas.)
    let in_area = |at: usize, area: ResRef, git: &mg_gff::Struct| {
        let objects = mg_module::instances::placed_from(git, &of);
        let labels: Vec<String> = (objects.iter())
            .map(|&(kind, index)| crate::bulk::placed_label(area, git, kind, index))
            .collect();
        (at, area, objects, labels)
    };
    // (An area the workspace has read is taken as it is there, edited; the
    // others are read from the module's copy, their instance lists alone,
    // and not kept: a persistent world's 300 areas read whole and kept
    // took 30 ms and held every area's objects for the session.)
    let mut by_area = Vec::new();
    let mut unread: Vec<(usize, ResRef, &[u8])> = Vec::new();
    for (at, area) in mg_module::areas::every(&ws.module).into_iter().enumerate() {
        let key = ResKey::new(area, ResType::GIT);
        match (ws.loaded(&key), ws.module.get(&key)) {
            (Some(g), _) => by_area.push(in_area(at, area, &g.root)),
            (None, Some(data)) => unread.push((at, area, data)),
            (None, None) => {}
        }
    }
    let lists = ObjectKind::ALL.map(ObjectKind::list);
    let (lists, in_area) = (&lists, &in_area);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let each = unread.len().div_ceil(threads).max(1);
    let read: Vec<_> = std::thread::scope(|s| {
        // (Collected on purpose: every reader starts before the first is
        // waited for.)
        #[allow(clippy::needless_collect)]
        let readers: Vec<_> = (unread.chunks(each))
            .map(|some| {
                s.spawn(move || {
                    (some.iter())
                        .filter_map(|&(at, area, data)| {
                            let g = mg_gff::Gff::read_lists(data, lists).ok()?;
                            Some(in_area(at, area, &g.root))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        readers.into_iter().flat_map(|r| r.join().unwrap_or_default()).collect()
    });
    by_area.extend(read);
    by_area.retain(|(_, _, objects, _)| !objects.is_empty());
    by_area.sort_by_key(|(at, ..)| *at);
    let mut found = Found::default();
    for (_, area, objects, labels) in by_area {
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
pub(crate) fn found_now(app: &mut Moonglow, blueprints: &[ResKey]) -> Arc<Found> {
    let counted = now(app);
    if let Some((keys, at, found)) = &app.delete_found
        && keys == blueprints
        && *at == counted
    {
        return found.clone();
    }
    let found = Arc::new(find(app, blueprints));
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

/// Area claims can change which instances Delete removes without any
/// module edit. Both dialogs and their reference lists use the same key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Counted(u64, u64, u64);

pub(crate) fn now(app: &Moonglow) -> Counted {
    app.ws.as_ref().map_or_else(Counted::default, |ws| {
        Counted(ws.identity(), ws.revision(), ws.module.project_reads())
    })
}

/// `keys` that are the module's, once each, in order.
fn the_module_s(app: &Moonglow, keys: &[ResKey]) -> Vec<ResKey> {
    let Some(ws) = &app.ws else { return Vec::new() };
    let mut keys: Vec<ResKey> = keys.iter().copied().filter(|k| ws.module.contains(k)).collect();
    keys.sort();
    keys.dedup();
    keys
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
    let changed = now(app) != draft.counted;
    if changed {
        draft.blueprints = the_module_s(app, &draft.blueprints);
        if draft.blueprints.is_empty() {
            return;
        }
        draft.found = find(app, &draft.blueprints);
        draft.counted = now(app);
        // Don't accept a click on the old count this frame.
        ctx.request_repaint();
    }
    let one = draft.blueprints.len() == 1;
    let title = if one { "Delete Blueprint" } else { "Delete Blueprints" };
    let n = draft.found.removed();
    let with = with_words(n);
    let named = app.names_of(&draft.blueprints, &draft.found);
    let mut find = None;
    let footed = crate::widgets::modal(ctx, title).show_foot(ctx, |ui| {
        ui.set_max_width(460.0);
        // (The question as the module tree's Delete asks it.)
        ui.label(match draft.blueprints.as_slice() {
            [key] => format!("Delete {key}?"),
            several => format!("Delete these {} blueprints?", several.len()),
        });
        instances_ui(ui, &draft.found, &draft.blueprints);
        crate::references::named_ui(ui, named, &mut find);
        ui.weak(UNDO_WORDS);
        let foot = crate::widgets::Foot::new()
            .main(ONLY_WORDS, named.is_some())
            .button(with.clone(), !changed && named.is_some() && n > 0)
            .cancel();
        ((), foot)
    });
    if let Some(key) = find {
        app.find_references(crate::references::Query::Resource(key));
        return;
    }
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

#[cfg(test)]
mod tests {
    use mg_gff::{Gff, Struct, Value};

    use super::*;

    /// A module of `areas` areas, each with `creatures` creatures placed
    /// from `nw_guard` (each holding a few items) and a waypoint from
    /// `nw_waypoint001`.
    fn module(areas: usize, creatures: usize) -> mg_module::Module {
        let r = |s: &str| ResRef::from_str(s).unwrap();
        let mut m = mg_module::Module::new();
        let mut info = Gff::new(*b"IFO ");
        let mut list = Vec::new();
        for i in 0..areas {
            let area = r(&format!("area{i:03}"));
            let mut entry = Struct::new(6);
            entry.set("Area_Name", Value::resref(area));
            list.push(entry);
            m.set(ResKey::new(area, ResType::ARE), Gff::new(*b"ARE ").to_bytes().unwrap());
            let mut git = Gff::new(*b"GIT ");
            let mut placed = Vec::new();
            for c in 0..creatures {
                let mut s = Struct::new(4);
                s.set("TemplateResRef", Value::resref(r("nw_guard")));
                s.set("Tag", Value::String(format!("GUARD{c}").into_bytes()));
                let items = (0..5)
                    .map(|k| {
                        let mut item = Struct::new(k);
                        item.set("InventoryRes", Value::resref(r("nw_it_torch001")));
                        item
                    })
                    .collect();
                s.set("ItemList", Value::List(items));
                placed.push(s);
            }
            git.root.set("Creature List", Value::List(placed));
            let mut wp = Struct::new(5);
            wp.set("TemplateResRef", Value::resref(r("nw_waypoint001")));
            wp.set("Tag", Value::String(format!("WP{i}").into_bytes()));
            git.root.set("WaypointList", Value::List(vec![wp]));
            m.set(ResKey::new(area, ResType::GIT), git.to_bytes().unwrap());
        }
        info.root.set("Mod_Area_list", Value::List(list));
        m.set(mg_module::Module::info_key(), info.to_bytes().unwrap());
        m
    }

    fn app_on(m: mg_module::Module) -> Moonglow {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.ws = Some(mg_edit::Workspace::new(m));
        app
    }

    fn git(i: usize) -> ResKey {
        ResKey::parse(&format!("area{i:03}"), ResType::GIT).unwrap()
    }

    /// A palette Delete finds the objects placed from its blueprints
    /// without keeping every area's objects in the workspace (the review's
    /// BP3, as B21 for Setup Area Transition), and an area the workspace
    /// has read is taken as it is there, edited.
    #[test]
    fn instances_are_found_without_keeping_every_area() {
        let mut app = app_on(module(40, 2));
        let ws = app.ws.as_mut().unwrap();
        // Area 3 read, and its waypoint made another's, not yet written
        // into the module.
        ws.doc(&git(3)).unwrap();
        let other = mg_edit::Edit::SetField {
            key: git(3),
            path: mg_edit::GffPath::root().item("WaypointList", 0),
            label: "TemplateResRef".into(),
            value: Some(Value::resref(ResRef::from_str("nw_other").unwrap())),
        };
        ws.apply(Command::new("other", vec![other])).unwrap();
        let waypoint = ResKey::parse("nw_waypoint001", ResType::UTW).unwrap();
        let found = find(&app, &[waypoint]);
        assert_eq!(found.removed(), 39, "every area's waypoint but area 3's");
        assert!(found.placed.iter().all(|(a, _)| *a != git(3).resref));
        assert_eq!(found.labels[0], "area000 › waypoint WP0 (nw_waypoint001)");
        let ws = app.ws.as_ref().unwrap();
        assert!(ws.loaded(&git(3)).is_some());
        assert!((0..40).filter(|&i| i != 3).all(|i| ws.loaded(&git(i)).is_none()), "not kept");
        let guard = ResKey::parse("nw_guard", ResType::UTC).unwrap();
        assert_eq!(find(&app, &[guard]).removed(), 80);
    }
}
