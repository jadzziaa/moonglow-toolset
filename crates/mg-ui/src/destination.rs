//! Go to Destination and Go to What Leads Here (the owner's request,
//! rulings FT-1 and FT-2): from a placed door or trigger with a
//! destination tag to the object it leads to, and from a door, trigger or
//! waypoint back to what leads to it, by the rule Setup Area Transition
//! uses (`mg_edit::transition::destinations`, `leading_to`). The area
//! view's right-click menu, the Outliner's and the module tree's, and the
//! Go To button of a placed object's Area Transition page offer them.
//!
//! The module's doors, triggers and waypoints are read once for each
//! change of the module (its revision) and kept ([`links`]): a menu is
//! drawn each frame while it is open, and every area's objects read on
//! each took 20 ms on every core in a persistent world's module.

use mg_uikit::PopupMenu as _;
use std::collections::HashMap;
use std::sync::Arc;

use mg_core::{ResRef, ResType};
use mg_edit::transition::{self, Linked, Placed};
use mg_gff::Struct;
use mg_resman::ResKey;
use mg_rules::ObjectKind;

use crate::{Action, Moonglow, Tab};

/// The lists of the objects a transition is set up between or leads to.
const LISTS: [&str; 3] = ["Door List", "TriggerList", "WaypointList"];

/// What `of` makes of each area's GIT, for every area of the workspace's
/// module: an area the workspace has read is taken as it has it (edited,
/// perhaps); the others are read from the module's bytes, their doors',
/// triggers' and waypoints' lists alone, on every core, and not kept
/// (read through the workspace, a persistent world's thousand areas were
/// parsed on the window's thread and left in memory for the session).
pub(crate) fn read_gits<T: Send>(
    ws: &mg_edit::Workspace,
    of: impl Fn(&ResKey, &Struct) -> Vec<T> + Sync,
) -> Vec<T> {
    let mut out = Vec::new();
    let mut unread: Vec<(ResKey, &[u8])> = Vec::new();
    for key in ws.module.keys_of(ResType::GIT) {
        match (ws.loaded(key), ws.module.get(key)) {
            (Some(g), _) => out.extend(of(key, &g.root)),
            (None, Some(data)) => unread.push((*key, data)),
            (None, None) => {}
        }
    }
    // (Their doors', triggers' and waypoints' lists alone: a persistent
    // world's 300 areas read whole, creatures, placeables and the items
    // they hold, took 20 ms on every core.)
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let each = unread.len().div_ceil(threads).max(1);
    let of = &of;
    let read: Vec<Vec<T>> = std::thread::scope(|s| {
        let mut readers = Vec::new();
        for some in unread.chunks(each) {
            readers.push(s.spawn(move || {
                let mut out = Vec::new();
                for (key, data) in some {
                    if let Ok(g) = mg_gff::Gff::read_lists(data, &LISTS) {
                        out.extend(of(key, &g.root));
                    }
                }
                out
            }));
        }
        readers.into_iter().map(|r| r.join().unwrap_or_default()).collect()
    });
    out.extend(read.into_iter().flatten());
    out
}

/// The module's doors, triggers and waypoints as transitions see them, as
/// the module was at one revision.
#[derive(Debug, Clone, Default)]
pub(crate) struct Links {
    pub(crate) all: Vec<Linked>,
    /// The module's list of areas (`Mod_Area_list`), in its order.
    pub(crate) areas: Vec<ResRef>,
    /// Where each object stands (meters), to tell several in one area apart.
    at: HashMap<Placed, [f32; 2]>,
    /// Each area as tabs name it (its ResRef, or its name).
    area_labels: HashMap<ResRef, String>,
    /// What it was read for: the workspace, its revision and resource set,
    /// whether areas go by name, game talk tables, and the editing language.
    of: LinksOf,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct LinksOf {
    stamp: crate::tree::WorkspaceStamp,
    area_names: bool,
    game_names: (u64, u64),
    language: u32,
}

impl Links {
    fn get(&self, object: Placed) -> Option<&Linked> {
        self.all.iter().find(|o| o.object == object)
    }

    fn destinations(&self, from: &Linked) -> Vec<&Linked> {
        transition::destinations(&from.linked, from.flags, &self.all, &self.areas, &[from.object])
    }
}

/// Doors, triggers and waypoints of one area's GIT root, with each
/// object's position in meters.
fn read_git_entries(area: ResRef, root: &Struct) -> Vec<(Linked, [f32; 2])> {
    let mut out = Vec::new();
    for o in transition::linked_in(area, root) {
        let Some(s) = root.list(o.object.kind.list()).and_then(|l| l.get(o.object.index)) else {
            continue;
        };
        let at = match o.object.kind {
            ObjectKind::Trigger => transition::waypoint_position(s),
            kind => mg_module::instances::placement_of(kind.restype(), s).0.position,
        };
        out.push((o, [at[0], at[1]]));
    }
    out
}

/// Reads one area's doors, triggers and waypoints from the workspace (loaded
/// document if open, else partial GIT parse from module bytes).
fn read_one_git(ws: &mg_edit::Workspace, area: ResRef) -> Vec<(Linked, [f32; 2])> {
    let key = ResKey::new(area, ResType::GIT);
    match (ws.loaded(&key), ws.module.get(&key)) {
        (Some(g), _) => read_git_entries(area, &g.root),
        (None, Some(data)) => mg_gff::Gff::read_lists(data, &LISTS)
            .map(|g| read_git_entries(area, &g.root))
            .unwrap_or_default(),
        (None, None) => Vec::new(),
    }
}

/// The module's area list (`Mod_Area_list`), reading the open `module.ifo`
/// document when loaded so unflushed edits are reflected.
fn module_areas(ws: &mg_edit::Workspace) -> Vec<ResRef> {
    let key = mg_module::Module::info_key();
    match ws.loaded(&key) {
        Some(info) => mg_module::areas_of(&info.root),
        None => ws.module.areas().unwrap_or_default(),
    }
}

/// Whether a GIT edit could have changed its doors, triggers or waypoints.
fn touches_transition_list(t: &mg_edit::Touched) -> bool {
    t.whole || LISTS.contains(&t.path.first().map_or(t.label.as_str(), mg_edit::Step::label))
}

/// Read the transition lists only for areas that could have changed.
/// The first read and large or untracked edits use the parallel reader.
pub(crate) fn links_in(
    ws: &mg_edit::Workspace,
    game: Option<&mg_rules::GameData>,
    area_names: &mut crate::tree::AreaNames,
    by_name: bool,
    game_names: (u64, u64),
    cache: &mut Option<Arc<Links>>,
) -> Arc<Links> {
    let now = LinksOf {
        stamp: crate::tree::WorkspaceStamp::of(ws),
        area_names: by_name,
        game_names,
        language: crate::text::edit_language().0,
    };
    if let Some(links) = cache.as_ref().filter(|l| l.of == now) {
        return links.clone();
    }
    let changes = cache.as_ref().and_then(|l| l.of.stamp.changes(ws));
    let mut update = std::collections::BTreeSet::new();
    let mut list = false;
    let mut labels = cache.as_ref().is_none_or(|l| LinksOf { stamp: now.stamp, ..l.of } != now);
    for change in changes.iter().flatten() {
        match change.key.restype {
            ResType::GIT if touches_transition_list(change) => {
                update.insert(change.key.resref);
            }
            ResType::ARE => labels |= by_name,
            ResType::IFO => list = true,
            _ => {}
        }
    }

    let slot = cache.get_or_insert_with(Default::default);
    let links = Arc::make_mut(slot);
    let read = if changes.is_none() || update.len() > 8 {
        links.all.clear();
        links.at.clear();
        labels = true;
        list = true;
        read_gits(ws, |key, root| read_git_entries(key.resref, root))
    } else if update.is_empty() {
        Vec::new()
    } else {
        links.all.retain(|o| !update.contains(&o.object.area));
        links.at.retain(|p, _| !update.contains(&p.area));
        for area in &update {
            links.area_labels.remove(area);
        }
        update.iter().copied().flat_map(|area| read_one_git(ws, area)).collect()
    };
    for (o, at) in read {
        links.at.insert(o.object, at);
        links.all.push(o);
    }
    if list {
        links.areas = module_areas(ws);
    }
    if labels {
        links.area_labels.clear();
    }
    if labels || !update.is_empty() {
        for o in &links.all {
            let area = o.object.area;
            links
                .area_labels
                .entry(area)
                .or_insert_with(|| area_names.label(ws, game, area, by_name));
        }
    }
    links.of = now;
    slot.clone()
}

/// [`Links`] of the module as it is now, read again only once it changes.
pub(crate) fn links(app: &mut Moonglow) -> Option<Arc<Links>> {
    let game_names = app.game_names();
    let by_name = app.settings.area_names;
    let Moonglow { ws, game, area_names, destination_links, .. } = app;
    let ws = ws.as_ref()?;
    Some(links_in(ws, game.as_deref(), area_names, by_name, game_names, destination_links))
}

/// Goes to a placed object: its area's view opened (or brought forward),
/// the object selected and framed, as Find Instance goes to one. Its kind
/// is shown there if the view hides it.
pub(crate) fn go(app: &mut Moonglow, to: Placed) {
    crate::tree::show_kinds_of(app, to.area, &[(to.kind, to.index)]);
    app.area_focus = Some((to.area, to.kind, to.index));
    app.actions.push(Action::OpenTab(Tab::Area(to.area)));
}

/// A kind's name in a menu (`Waypoint`).
fn kind_title(kind: ObjectKind) -> String {
    let name = kind.name();
    name[..1].to_uppercase() + &name[1..]
}

/// A count with its noun, singular for one (`2 waypoints`).
fn counted(n: usize, kind: ObjectKind) -> String {
    format!("{n} {}{}", kind.name(), if n == 1 { "" } else { "s" })
}

/// Each object's line in a list of them: its kind and area, and where
/// several of one kind share the area, its tag (`with_tag`) or else where
/// it stands; the one the game takes (`games`) marked.
fn lines(links: &Links, objects: &[&Linked], with_tag: bool, games: Option<Placed>) -> Vec<String> {
    let mut counts = HashMap::new();
    for o in objects {
        *counts.entry((o.object.area, o.object.kind)).or_insert(0usize) += 1;
    }
    objects
        .iter()
        .map(|o| {
            let p = o.object;
            let area =
                links.area_labels.get(&p.area).cloned().unwrap_or_else(|| p.area.to_string());
            let shared = counts[&(p.area, p.kind)] > 1;
            let mut line = kind_title(p.kind);
            let tag = if with_tag { crate::text::decode(&o.tag) } else { String::new() };
            if !tag.is_empty() {
                line = format!("{line} {tag}");
            }
            line = format!("{line} in {area}");
            if shared && tag.is_empty() {
                let at = links.at.get(&p).copied().unwrap_or([0.0; 2]);
                line = format!("{line} at {:.0}, {:.0}", at[0], at[1]);
            }
            if games == Some(p) {
                line.push_str(" (the game's)");
            }
            line
        })
        .collect()
}

/// The list of several objects to go to (a submenu, or the Go To button's
/// popup): a note above, then a line each. The one clicked, if any.
fn list(ui: &mut egui::Ui, links: &Links, objects: &[&Linked], incoming: bool) -> Option<Placed> {
    let games = if incoming {
        mg_uikit::menu_note(ui, leading_note(objects));
        None
    } else {
        mg_uikit::menu_note(ui, destinations_note(objects));
        transition::game_pick(objects, &links.areas).map(|d| d.object)
    };
    let mut to = None;
    for (o, line) in objects.iter().zip(lines(links, objects, incoming, games)) {
        let mut b = ui.button(line);
        if games == Some(o.object) {
            b = b.on_hover_text("The game uses the last object it loads with this tag");
        }
        if b.clicked() {
            to = Some(o.object);
            ui.close();
        }
    }
    to
}

/// The note above several destinations (`2 waypoints have the tag WP_GATE`).
fn destinations_note(objects: &[&Linked]) -> String {
    let kind = objects.first().map_or(ObjectKind::Waypoint, |o| o.object.kind);
    let tag = objects.first().map(|o| crate::text::decode(&o.tag)).unwrap_or_default();
    format!("{} have the tag {tag}", counted(objects.len(), kind))
}

/// The note above several that lead here (`2 doors and 1 trigger lead here`).
fn leading_note(objects: &[&Linked]) -> String {
    let parts: Vec<String> = [ObjectKind::Door, ObjectKind::Trigger]
        .into_iter()
        .map(|k| (k, objects.iter().filter(|o| o.object.kind == k).count()))
        .filter(|(_, n)| *n > 0)
        .map(|(k, n)| counted(n, k))
        .collect();
    let verb = if objects.len() == 1 { "leads" } else { "lead" };
    format!("{} {verb} here", parts.join(" and "))
}

/// Why there is nowhere to go (`No waypoint has the tag WP_GATE`).
fn no_destination(linked: &[u8], flags: i64) -> String {
    let (kind, tag) = transition::leads_to(linked, flags).unwrap_or((ObjectKind::Waypoint, linked));
    format!("No {} has the tag {}", kind.name(), crate::text::decode(tag))
}

/// One item that goes to one of `objects`: off with `none` as its tooltip
/// when there are none, a button for one, a submenu listing them for
/// several.
fn item(
    ui: &mut egui::Ui,
    title: &str,
    objects: &[&Linked],
    none: String,
    several: impl FnOnce(&mut egui::Ui) -> Option<Placed>,
) -> Option<Placed> {
    match objects {
        [] => {
            ui.add_enabled(false, egui::Button::new(title)).on_disabled_hover_text(none);
            None
        }
        [one] => {
            let to = ui.button(title).clicked().then_some(one.object);
            if to.is_some() {
                ui.close();
            }
            to
        }
        _ => mg_uikit::menu_button(ui, title, several).inner.flatten(),
    }
}

/// The menu items Go to Destination (a placed door or trigger with a
/// destination tag) and Go to What Leads Here (a placed door, trigger or
/// waypoint), for `object`: the object to go to, once one is clicked.
pub(crate) fn menu_items(ui: &mut egui::Ui, links: &Links, object: Placed) -> Option<Placed> {
    let mut to = None;
    let current = links.get(object);
    if let Some(o) = current.filter(|o| o.leads()) {
        let found = links.destinations(o);
        let none = no_destination(&o.linked, o.flags);
        to = item(ui, "Go to Destination", &found, none, |ui| list(ui, links, &found, false));
    }
    if matches!(object.kind, ObjectKind::Door | ObjectKind::Trigger | ObjectKind::Waypoint) {
        let found = current
            .map(|o| transition::leading_to(o, &links.all, &links.areas))
            .unwrap_or_default();
        let none = format!("Nothing leads to this {}", object.kind.name());
        to = to.or(item(ui, "Go to What Leads Here", &found, none, |ui| {
            list(ui, links, &found, true)
        }));
    }
    to
}

/// The Go To button beside the destination tag of a placed object's Area
/// Transition page: to the object a transition with `linked` and `flags`
/// leads to, a list of them to pick from where several have the tag (as
/// the menus' submenu), off where none has. `differs`: objects edited
/// together with different destination tags, which have no one place to
/// go to (`off`: why). `except`: the objects edited, never their own
/// destination.
pub(crate) fn go_to_button(
    ui: &mut egui::Ui,
    links: &Links,
    linked: &[u8],
    flags: i64,
    off: Option<&str>,
    except: &[Placed],
) -> Option<Placed> {
    if let Some(why) = off {
        ui.add_enabled(false, egui::Button::new("Go To")).on_disabled_hover_text(why);
        return None;
    }
    let found = transition::destinations(linked, flags, &links.all, &links.areas, except);
    match found.as_slice() {
        [] => {
            let b = ui.add_enabled(false, egui::Button::new("Go To"));
            b.on_disabled_hover_text(if linked.is_empty() {
                "No destination tag".to_string()
            } else {
                no_destination(linked, flags)
            });
            None
        }
        [one] => {
            let b = ui.button("Go To").on_hover_text("Go to the destination in its area");
            b.clicked().then_some(one.object)
        }
        _ => {
            let b = ui.button("Go To").on_hover_text("Choose a destination");
            egui::Popup::menu(&b)
                .style(mg_uikit::menu_style)
                .show_menu(|ui| list(ui, links, &found, false))
                .and_then(|r| r.inner)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linked(area: &str, kind: ObjectKind, index: usize, tag: &str) -> Linked {
        let area = ResRef::from_str(area).unwrap();
        Linked {
            object: Placed::new(area, kind, index),
            tag: tag.as_bytes().to_vec(),
            linked: Vec::new(),
            flags: 0,
        }
    }

    /// The lines of a list: kind and area; where two of one kind share an
    /// area, where each stands (or its tag, in What Leads Here's); the
    /// game's marked. And its notes, counted with their nouns.
    #[test]
    fn the_list_s_lines_tell_the_objects_apart() {
        let mut links = Links::default();
        let a = linked("yard", ObjectKind::Waypoint, 1, "WP_X");
        let b = linked("yard", ObjectKind::Waypoint, 0, "WP_X");
        let c = linked("road", ObjectKind::Waypoint, 0, "WP_X");
        links.at.insert(a.object, [18.0, 20.4]);
        links.at.insert(b.object, [26.0, 20.0]);
        links.area_labels.insert(a.object.area, "Courtyard".into());
        let objects = [&a, &b, &c];
        assert_eq!(
            lines(&links, &objects, false, Some(a.object)),
            [
                "Waypoint in Courtyard at 18, 20 (the game's)",
                "Waypoint in Courtyard at 26, 20",
                "Waypoint in road"
            ]
        );
        assert_eq!(destinations_note(&objects), "3 waypoints have the tag WP_X");
        let d = linked("road", ObjectKind::Door, 0, "GATE");
        let e = linked("road", ObjectKind::Door, 1, "POSTERN");
        let t = linked("yard", ObjectKind::Trigger, 0, "TT_IN");
        assert_eq!(
            lines(&links, &[&d, &e], true, None),
            ["Door GATE in road", "Door POSTERN in road"]
        );
        assert_eq!(leading_note(&[&d, &e, &t]), "2 doors and 1 trigger lead here");
        assert_eq!(leading_note(&[&t]), "1 trigger leads here");
        assert_eq!(no_destination(b"WP_GATE", 2), "No waypoint has the tag WP_GATE");
        assert_eq!(no_destination(b"DOOR", 1), "No door has the tag DOOR");
    }

    #[test]
    fn destination_order_follows_unsaved_area_and_waypoint_edits() {
        use mg_edit::{Command, Edit, GffPath, Workspace};
        use mg_gff::{Gff, Value};
        let mut module = mg_module::Module::new();
        let a = ResRef::from_str("yard").unwrap();
        let b = ResRef::from_str("road").unwrap();
        let mut area_list = Vec::new();
        for area in [a, b] {
            let mut e = Struct::new(6);
            e.set("Area_Name", Value::resref(area));
            area_list.push(e);
            let mut wp = Struct::new(5);
            wp.set("Tag", Value::String(b"WP_END".to_vec()));
            let mut git = Gff::new(*b"GIT ");
            git.root.set("WaypointList", Value::List(vec![wp]));
            if area == a {
                let mut door = Struct::new(8);
                door.set("LinkedTo", Value::String(b"WP_END".to_vec()));
                door.set("LinkedToFlags", Value::Byte(2));
                git.root.set("Door List", Value::List(vec![door]));
            }
            module.set(ResKey::new(area, ResType::GIT), git.to_bytes().unwrap());
        }
        let info = mg_module::Module::info_key();
        let mut ifo = Gff::new(*b"IFO ");
        ifo.root.set("Mod_Area_list", Value::List(area_list.clone()));
        module.set(info, ifo.to_bytes().unwrap());
        let mut ws = Workspace::new(module);
        let (mut names, mut cache) = (Default::default(), None);
        let mut first = |ws: &Workspace| {
            let links = links_in(ws, None, &mut names, false, (0, 0), &mut cache);
            let door = links.get(Placed::new(a, ObjectKind::Door, 0)).unwrap();
            links.destinations(door)[0].object.area
        };
        assert_eq!(first(&ws), b);
        area_list.reverse();
        let set = |key, path, label: &str, value| {
            Command::new(
                "Change",
                vec![Edit::SetField { key, path, label: label.into(), value: Some(value) }],
            )
        };
        ws.apply(set(info, GffPath::root(), "Mod_Area_list", Value::List(area_list))).unwrap();
        assert_eq!(first(&ws), a);
        let git = ResKey::new(a, ResType::GIT);
        ws.apply(set(
            git,
            GffPath::root().item("WaypointList", 0),
            "Tag",
            Value::String(b"new".to_vec()),
        ))
        .unwrap();
        assert_eq!(first(&ws), b);
        ws.undo().unwrap();
        assert_eq!(first(&ws), a);
        ws.adopt(&[(git, None)]).unwrap();
        assert!(
            links_in(&ws, None, &mut names, false, (0, 0), &mut cache)
                .all
                .iter()
                .all(|o| o.object.area == b)
        );
    }
}
