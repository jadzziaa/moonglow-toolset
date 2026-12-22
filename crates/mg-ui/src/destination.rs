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
    identity: u64,
    revision: u64,
    names_revision: u64,
    area_names: bool,
    game_names: (u64, u64),
    language: u32,
}

impl Links {
    fn get(&self, object: Placed) -> Option<&Linked> {
        self.all.iter().find(|o| o.object == object)
    }

    /// The objects `object` leads to, the game's first.
    pub(crate) fn destinations(&self, object: Placed) -> Vec<&Linked> {
        let Some(o) = self.get(object).filter(|o| o.leads()) else { return Vec::new() };
        transition::destinations(&o.linked, o.flags, &self.all, &self.areas, &[object])
    }

    /// The doors and triggers that lead to `object`.
    pub(crate) fn leading_to(&self, object: Placed) -> Vec<&Linked> {
        let Some(o) = self.get(object) else { return Vec::new() };
        transition::leading_to(o, &self.all, &self.areas)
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

/// [`Links`] of the module as it is now, kept in `cache` and updated
/// incrementally via [`mg_edit::Workspace::touched_since`] so unrelated edits
/// cost nothing and single-area edits re-read only the touched area(s).
pub(crate) fn links_in(
    ws: &mg_edit::Workspace,
    game: Option<&mg_rules::GameData>,
    area_names: &mut crate::tree::AreaNames,
    by_name: bool,
    game_names: (u64, u64),
    cache: &mut Option<Arc<Links>>,
) -> Arc<Links> {
    let now = LinksOf {
        identity: ws.identity(),
        revision: ws.revision(),
        names_revision: ws.module.names_revision(),
        area_names: by_name,
        game_names,
        language: crate::text::edit_language().0,
    };
    if let Some(l) = cache.as_ref().filter(|l| l.of == now) {
        return l.clone();
    }
    let incremental = cache.as_ref().and_then(|prev| {
        if prev.of.identity != now.identity {
            return None;
        }
        if prev.of.revision == now.revision {
            return (prev.of.names_revision == now.names_revision).then(Vec::new);
        }
        let touched = ws.touched_since(prev.of.revision)?;
        if prev.of.names_revision != now.names_revision && !touched.iter().any(|t| t.whole) {
            return None;
        }
        Some(touched)
    });
    if let Some(touched) = incremental {
        let mut dirty_gits: Vec<ResRef> = Vec::new();
        let mut dirty_ares: Vec<ResRef> = Vec::new();
        let mut dirty_ifo = false;
        for t in &touched {
            match t.key.restype {
                ResType::GIT if touches_transition_list(t) => dirty_gits.push(t.key.resref),
                ResType::ARE => dirty_ares.push(t.key.resref),
                ResType::IFO => dirty_ifo = true,
                _ => {}
            }
        }
        dirty_gits.sort();
        dirty_gits.dedup();
        if dirty_gits.len() <= 8 {
            dirty_ares.sort();
            dirty_ares.dedup();
            let slot = cache.as_mut().expect("checked above");
            let prev_of = slot.of;
            let links = Arc::make_mut(slot);
            let labels_stale = prev_of.area_names != now.area_names
                || prev_of.game_names != now.game_names
                || prev_of.language != now.language;
            if dirty_ifo {
                links.areas = module_areas(ws);
            }
            if !dirty_gits.is_empty() {
                links.all.retain(|o| dirty_gits.binary_search(&o.object.area).is_err());
                links.at.retain(|p, _| dirty_gits.binary_search(&p.area).is_err());
                for area in &dirty_gits {
                    let entries = read_one_git(ws, *area);
                    if entries.is_empty() {
                        links.area_labels.remove(area);
                    } else {
                        for (o, at) in entries {
                            links.at.insert(o.object, at);
                            links.all.push(o);
                        }
                        if !labels_stale {
                            let label = area_names.label(ws, game, *area, by_name);
                            links.area_labels.insert(*area, label);
                        }
                    }
                }
            }
            if labels_stale {
                let mut each: Vec<ResRef> = links.all.iter().map(|o| o.object.area).collect();
                each.sort();
                each.dedup();
                links.area_labels.clear();
                for area in each {
                    links.area_labels.insert(area, area_names.label(ws, game, area, by_name));
                }
            } else if by_name {
                for area in dirty_ares {
                    if links.area_labels.contains_key(&area) {
                        let label = area_names.label(ws, game, area, true);
                        links.area_labels.insert(area, label);
                    }
                }
            }
            links.of = now;
            return slot.clone();
        }
    }
    let read = read_gits(ws, |key, root| read_git_entries(key.resref, root));
    let areas = module_areas(ws);
    let mut links = Links { areas, of: now, ..Default::default() };
    for (o, at) in read {
        links.at.insert(o.object, at);
        links.all.push(o);
    }
    let mut each: Vec<ResRef> = links.all.iter().map(|o| o.object.area).collect();
    each.sort();
    each.dedup();
    for area in each {
        links.area_labels.insert(area, area_names.label(ws, game, area, by_name));
    }
    let links = Arc::new(links);
    *cache = Some(links.clone());
    links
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
    objects
        .iter()
        .map(|o| {
            let p = o.object;
            let area =
                links.area_labels.get(&p.area).cloned().unwrap_or_else(|| p.area.to_string());
            let shared = objects
                .iter()
                .filter(|x| x.object.area == p.area && x.object.kind == p.kind)
                .count()
                > 1;
            let mut line = kind_title(p.kind);
            let tag = crate::text::decode(&o.tag);
            if with_tag && !tag.is_empty() {
                line = format!("{line} {tag}");
            }
            line = format!("{line} in {area}");
            if shared && (!with_tag || tag.is_empty()) {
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
fn list(
    ui: &mut egui::Ui,
    links: &Links,
    note: String,
    objects: &[&Linked],
    with_tag: bool,
    games: Option<Placed>,
) -> Option<Placed> {
    mg_uikit::menu_note(ui, note);
    let mut to = None;
    for (o, line) in objects.iter().zip(lines(links, objects, with_tag, games)) {
        let mut b = ui.button(line);
        if games == Some(o.object) {
            b = b.on_hover_text("The game takes this one: it is loaded last");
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
    if let Some(o) = links.get(object).filter(|o| o.leads()) {
        let found = links.destinations(object);
        let games =
            transition::destination(&o.linked, o.flags, &links.all, &links.areas, &[object])
                .map(|d| d.object);
        let none = no_destination(&o.linked, o.flags);
        let note = destinations_note(&found);
        to = to.or(item(ui, "Go to Destination", &found, none, |ui| {
            list(ui, links, note, &found, false, games)
        }));
    }
    if matches!(object.kind, ObjectKind::Door | ObjectKind::Trigger | ObjectKind::Waypoint) {
        let found = links.leading_to(object);
        let none = format!("Nothing leads to this {}", object.kind.name());
        let note = leading_note(&found);
        to = to.or(item(ui, "Go to What Leads Here", &found, none, |ui| {
            list(ui, links, note, &found, true, None)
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
            let b = ui.button("Go To").on_hover_text("Pick which of them to go to");
            let games = transition::destination(linked, flags, &links.all, &links.areas, except)
                .map(|d| d.object);
            let note = destinations_note(&found);
            egui::Popup::menu(&b)
                .style(mg_uikit::menu_style)
                .show_menu(|ui| list(ui, links, note, &found, false, games))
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
    fn links_in_incremental_matches_full_rebuild_across_edits_undo_and_adopt() {
        use mg_core::{Gender, Language, LocString};
        use mg_edit::{Command, Edit, GffPath, Workspace};
        use mg_gff::{Gff, Value};

        let text = |s: &str| Value::String(s.as_bytes().to_vec());
        let loc =
            |s: &str| Value::LocString(LocString::from_text(Language::ENGLISH, Gender::Male, s));
        let make_door = |tag: &str, to: &str, x: f32| {
            let mut s = Struct::new(8);
            s.set("Tag", text(tag));
            s.set("LinkedTo", text(to));
            s.set("LinkedToFlags", Value::Byte(2));
            s.set("X", Value::Float(x));
            s.set("Y", Value::Float(2.0));
            s.set("Z", Value::Float(0.0));
            s
        };
        let make_wp = |tag: &str, x: f32| {
            let mut s = Struct::new(5);
            s.set("Tag", text(tag));
            s.set("XPosition", Value::Float(x));
            s.set("YPosition", Value::Float(4.0));
            s.set("ZPosition", Value::Float(0.0));
            s
        };
        let make_plc = |x: f32| {
            let mut s = Struct::new(9);
            s.set("Tag", text("PLC_1"));
            s.set("X", Value::Float(x));
            s.set("Y", Value::Float(1.0));
            s.set("Z", Value::Float(0.0));
            s
        };
        let make_are = |name: &str| {
            let mut g = Gff::new(*b"ARE ");
            g.root.set("Name", loc(name));
            g.to_bytes().unwrap()
        };

        let a1 = ResRef::from_str("area1").unwrap();
        let a2 = ResRef::from_str("area2").unwrap();
        let mut m = mg_module::Module::new();
        m.set(ResKey::new(a1, ResType::ARE), make_are("First Area"));
        m.set(ResKey::new(a2, ResType::ARE), make_are("Second Area"));

        let mut git1 = Gff::new(*b"GIT ");
        git1.root.set("Door List", Value::List(vec![make_door("D1", "WP_DUP", 10.0)]));
        git1.root.set("WaypointList", Value::List(vec![make_wp("WP_DUP", 12.0)]));
        git1.root.set("Placeable List", Value::List(vec![make_plc(5.0)]));
        m.set(ResKey::new(a1, ResType::GIT), git1.to_bytes().unwrap());

        let mut git2 = Gff::new(*b"GIT ");
        git2.root.set("WaypointList", Value::List(vec![make_wp("WP_DUP", 22.0)]));
        m.set(ResKey::new(a2, ResType::GIT), git2.to_bytes().unwrap());

        let mut ifo = Gff::new(*b"IFO ");
        let area_entry = |r: ResRef| {
            let mut e = Struct::new(6);
            e.set("Area_Name", Value::resref(r));
            e
        };
        ifo.root.set("Mod_Area_list", Value::List(vec![area_entry(a1), area_entry(a2)]));
        m.set(mg_module::Module::info_key(), ifo.to_bytes().unwrap());
        let sc = ResKey::parse("sc_a", ResType::NSS).unwrap();
        m.set(sc, b"void main() {}\n".to_vec());

        let mut ws = Workspace::new(m);
        let mut names = crate::tree::AreaNames::default();
        let mut cache: Option<Arc<Links>> = None;

        let check = |ws: &Workspace,
                     names: &mut crate::tree::AreaNames,
                     cache: &mut Option<Arc<Links>>,
                     by_name: bool,
                     game_names: (u64, u64)| {
            let inc = links_in(ws, None, names, by_name, game_names, cache);
            let mut fresh_names = crate::tree::AreaNames::default();
            let mut fresh_cache = None;
            let full = links_in(ws, None, &mut fresh_names, by_name, game_names, &mut fresh_cache);
            assert_eq!(inc.areas, full.areas, "areas");
            assert_eq!(inc.at, full.at, "positions");
            assert_eq!(inc.area_labels, full.area_labels, "area_labels");
            let door = Placed::new(a1, ObjectKind::Door, 0);
            let dest_inc: Vec<_> = inc.destinations(door).into_iter().cloned().collect();
            let dest_full: Vec<_> = full.destinations(door).into_iter().cloned().collect();
            assert_eq!(dest_inc, dest_full, "destinations order");
            let wp2 = Placed::new(a2, ObjectKind::Waypoint, 0);
            let lead_inc: Vec<_> = inc.leading_to(wp2).into_iter().cloned().collect();
            let lead_full: Vec<_> = full.leading_to(wp2).into_iter().cloned().collect();
            assert_eq!(lead_inc, lead_full, "leading_to");
            inc
        };

        let l0 = check(&ws, &mut names, &mut cache, true, (0, 0));
        assert_eq!(l0.area_labels[&a2], "Second Area");
        assert_eq!(l0.destinations(Placed::new(a1, ObjectKind::Door, 0))[0].object.area, a2);

        // Unrelated script edit and non-transition placeable edit keep exact data.
        ws.apply(Command::new(
            "Edit script",
            vec![Edit::SetResource { key: sc, data: Some(b"void main() { int x; }\n".to_vec()) }],
        ))
        .unwrap();
        check(&ws, &mut names, &mut cache, true, (0, 0));

        ws.apply(Command::new(
            "Move placeable",
            vec![Edit::SetField {
                key: ResKey::new(a1, ResType::GIT),
                path: GffPath::root().item("Placeable List", 0),
                label: "X".into(),
                value: Some(Value::Float(99.0)),
            }],
        ))
        .unwrap();
        check(&ws, &mut names, &mut cache, true, (0, 0));

        // Single-area door edit + undo + redo.
        ws.apply(Command::new(
            "Retarget door",
            vec![Edit::SetField {
                key: ResKey::new(a1, ResType::GIT),
                path: GffPath::root().item("Door List", 0),
                label: "LinkedTo".into(),
                value: Some(text("WP_NEW")),
            }],
        ))
        .unwrap();
        let l1 = check(&ws, &mut names, &mut cache, true, (0, 0));
        assert!(l1.destinations(Placed::new(a1, ObjectKind::Door, 0)).is_empty());

        ws.undo().unwrap();
        let l2 = check(&ws, &mut names, &mut cache, true, (0, 0));
        assert_eq!(l2.destinations(Placed::new(a1, ObjectKind::Door, 0)).len(), 2);

        ws.redo().unwrap();
        ws.undo().unwrap();
        check(&ws, &mut names, &mut cache, true, (0, 0));

        // Unflushed Mod_Area_list reorder changes the game's pick.
        ws.apply(Command::new(
            "Reorder areas",
            vec![Edit::SetField {
                key: mg_module::Module::info_key(),
                path: GffPath::root(),
                label: "Mod_Area_list".into(),
                value: Some(Value::List(vec![area_entry(a2), area_entry(a1)])),
            }],
        ))
        .unwrap();
        let l3 = check(&ws, &mut names, &mut cache, true, (0, 0));
        assert_eq!(l3.destinations(Placed::new(a1, ObjectKind::Door, 0))[0].object.area, a1);

        // Area rename updates area_labels when by_name is true.
        ws.apply(Command::new(
            "Rename area2",
            vec![Edit::SetField {
                key: ResKey::new(a2, ResType::ARE),
                path: GffPath::root(),
                label: "Name".into(),
                value: Some(loc("Renamed Courtyard")),
            }],
        ))
        .unwrap();
        let l4 = check(&ws, &mut names, &mut cache, true, (0, 0));
        assert_eq!(l4.area_labels[&a2], "Renamed Courtyard");

        // Toggling area_names switches labels without re-reading GITs.
        let l5 = check(&ws, &mut names, &mut cache, false, (0, 0));
        assert_eq!(l5.area_labels[&a2], "area2");
        check(&ws, &mut names, &mut cache, true, (0, 1));

        // External refresh (adopt) forces full rebuild and picks up new waypoint.
        let mut git2_ext = Gff::new(*b"GIT ");
        git2_ext.root.set(
            "WaypointList",
            Value::List(vec![make_wp("WP_DUP", 22.0), make_wp("WP_DUP", 44.0)]),
        );
        ws.adopt(&[(ResKey::new(a2, ResType::GIT), Some(git2_ext.to_bytes().unwrap().into()))])
            .unwrap();
        let l6 = check(&ws, &mut names, &mut cache, true, (0, 1));
        assert_eq!(l6.destinations(Placed::new(a1, ObjectKind::Door, 0)).len(), 3);
    }

    #[test]
    fn unrelated_popup_does_not_populate_destination_links() {
        use mg_edit::{Command, Edit, Workspace};
        use mg_gff::{Gff, Value};

        let mut m = mg_module::Module::new();
        let area = ResRef::from_str("yard").unwrap();
        m.set(ResKey::new(area, ResType::ARE), Gff::new(*b"ARE ").to_bytes().unwrap());
        let mut git = Gff::new(*b"GIT ");
        let mut d = Struct::new(8);
        d.set("Tag", Value::String(b"DOOR_A".to_vec()));
        d.set("LinkedTo", Value::String(b"WP_GATE".to_vec()));
        d.set("LinkedToFlags", Value::Byte(2));
        git.root.set("Door List", Value::List(vec![d]));
        m.set(ResKey::new(area, ResType::GIT), git.to_bytes().unwrap());
        let sc = ResKey::parse("sc_one", ResType::NSS).unwrap();
        m.set(sc, b"void main() {}\n".to_vec());

        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.settings.no_last_area = true;
        app.settings.areas_height = crate::AreasHeight::Fit;
        app.palette_dock = false;
        app.ws = Some(Workspace::new(m));

        let ctx = egui::Context::default();
        let run = |ctx: &egui::Context, app: &mut Moonglow| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1600.0, 900.0),
                )),
                ..Default::default()
            };
            ctx.run_ui(input, |ui| app.ui(ui)).textures_delta.clear();
        };
        run(&ctx, &mut app);
        run(&ctx, &mut app);
        assert!(app.destination_links.is_none());

        // Edit a script and open an unrelated popup: destination_links stays None.
        app.ws
            .as_mut()
            .unwrap()
            .apply(Command::new(
                "Edit script",
                vec![Edit::SetResource {
                    key: sc,
                    data: Some(b"void main() { int a; }\n".to_vec()),
                }],
            ))
            .unwrap();
        let unrelated = egui::Id::unique("unrelated-popup-test");
        egui::Popup::open_id(&ctx, unrelated);
        run(&ctx, &mut app);
        assert!(
            app.destination_links.is_none(),
            "an unrelated popup must not parse GITs for destination links"
        );
    }
}
