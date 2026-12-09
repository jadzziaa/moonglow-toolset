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
#[derive(Debug, Default)]
pub(crate) struct Links {
    pub(crate) all: Vec<Linked>,
    /// The module's list of areas (`Mod_Area_list`), in its order.
    pub(crate) areas: Vec<ResRef>,
    /// Each object's name, as the module tree shows it, and where it
    /// stands (meters), to tell several in one area apart.
    seen: HashMap<Placed, (String, [f32; 2])>,
    /// Each area as tabs name it (its ResRef, or its name).
    area_labels: HashMap<ResRef, String>,
    /// What it was read for: the workspace, its revision, and whether
    /// areas go by name.
    of: (u64, u64, bool),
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

/// [`Links`] of the module as it is now, read again only once it changes.
pub(crate) fn links(app: &mut Moonglow) -> Option<Arc<Links>> {
    let ws = app.ws.as_ref()?;
    let of = (ws.identity(), ws.revision(), app.settings.area_names);
    if let Some(l) = app.destination_links.as_ref().filter(|l| l.of == of) {
        return Some(l.clone());
    }
    let game = app.game.clone();
    let read = read_gits(ws, |key, root| {
        let mut out = Vec::new();
        for o in transition::linked_in(key.resref, root) {
            let Some(s) = root.list(o.object.kind.list()).and_then(|l| l.get(o.object.index))
            else {
                continue;
            };
            let at = match o.object.kind {
                ObjectKind::Trigger => transition::waypoint_position(s),
                kind => mg_module::instances::placement_of(kind.restype(), s).0.position,
            };
            let name = crate::tree::blueprint_name(game.as_deref(), s).trim().to_string();
            out.push((o, name, [at[0], at[1]]));
        }
        out
    });
    let areas = ws.module.areas().unwrap_or_default();
    let mut links = Links { areas, of, ..Default::default() };
    for (o, name, at) in read {
        links.seen.insert(o.object, (name, at));
        links.all.push(o);
    }
    let mut each: Vec<ResRef> = links.all.iter().map(|o| o.object.area).collect();
    each.sort();
    each.dedup();
    for area in each {
        links.area_labels.insert(area, crate::tabs::area_label(app, area));
    }
    let links = Arc::new(links);
    app.destination_links = Some(links.clone());
    Some(links)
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
                let at = links.seen.get(&p).map_or([0.0; 2], |s| s.1);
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
        links.seen.insert(a.object, (String::new(), [18.0, 20.4]));
        links.seen.insert(b.object, (String::new(), [26.0, 20.0]));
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
}
