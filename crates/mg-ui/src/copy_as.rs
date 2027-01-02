//! Copy…: a resource of the module, or one of the game's, copied into the
//! module under a ResRef that is asked for, and for a blueprint or an area
//! a Tag (the palette's Edit Copy, and Copy… in the module tree). An area
//! is copied with what is placed in it and listed in the module.

use mg_core::{ResRef, ResType};
use mg_edit::{Command, Edit};
use mg_gff::{Gff, Struct, Value};
use mg_module::palette::BlueprintKind;
use mg_resman::ResKey;

use crate::text::{decode, encode};
use crate::widgets::{ResRefText, autofocus};
use crate::{Action, Moonglow, Tab};

/// What the Copy window asks.
#[derive(Debug, Clone, PartialEq)]
pub struct CopyDraft {
    pub from: ResKey,
    pub resref: String,
    /// The copy's tag, where the resource has one.
    pub tag: Option<String>,
    /// The tag of what is copied, as it was.
    pub original_tag: Option<String>,
    /// From the palette: the copy is shown there and opened.
    pub palette: bool,
    /// The tag is the ResRef, as it is typed, until the tag itself is
    /// changed: an area's copy (its tag is what scripts find it by, and
    /// builders name areas' tags as their ResRefs; a builder's ask).
    pub tag_follows: bool,
}

/// The resources that go with one: an area's objects and comments.
pub(crate) fn family(t: ResType) -> Vec<ResType> {
    match t {
        ResType::ARE => vec![ResType::ARE, ResType::GIT, ResType::GIC],
        // (Its compiled script is the same under any name; its debug
        // information names the file, and is made again by a compile.)
        ResType::NSS => vec![ResType::NSS, ResType::NCS],
        t => vec![t],
    }
}

/// The field holding a resource's own resref, where it has one.
fn resref_field(t: ResType) -> Option<&'static str> {
    match t {
        ResType::ARE => Some("ResRef"),
        t => BlueprintKind::from_restype(t).map(BlueprintKind::resref_field),
    }
}

impl Moonglow {
    /// A resource's bytes: the module's as it is now, else the game's.
    pub(crate) fn copy_source(&mut self, key: ResKey) -> Option<Vec<u8>> {
        let ws = self.ws.as_mut()?;
        ws.flush().ok()?;
        let own = ws.module.get(&key).map(<[u8]>::to_vec);
        own.or_else(|| Some(self.game.as_deref()?.resman.get(&key).ok()?.into_owned()))
    }

    /// Whether the module has a resource `name` of the family of `t`.
    fn copy_taken(&self, name: &ResRef, t: ResType) -> bool {
        let ws = self.ws.as_ref();
        ws.is_some_and(|ws| family(t).iter().any(|t| ws.module.contains(&ResKey::new(*name, *t))))
    }

    /// Opens the Copy window for a resource: a free ResRef and its tag, to
    /// change before the copy is made.
    pub(crate) fn copy_dialog(&mut self, key: ResKey, palette: bool) {
        let Some(data) = self.copy_source(key) else {
            self.log.warn(format!("{key} is not there to copy"));
            return;
        };
        let in_game = |k: &ResKey| self.game.as_deref().is_some_and(|g| g.resman.contains(k));
        let taken = |name: &str| {
            ResKey::parse(name, key.restype)
                .is_none_or(|k| self.copy_taken(&k.resref, key.restype) || in_game(&k))
        };
        // (By the builder's code, in a project with one.)
        let naming = (self.ws.as_ref())
            .map(|ws| ws.module.project_file.naming_for(key.restype))
            .unwrap_or_default();
        let from = key.resref.to_string();
        // A blueprint's copy is named as Aurora's Edit Copy names it
        // (captured: `nw_w1copy007` → `w1copy008`): without `nw_`, from
        // the template's number on; other resources (a script, a
        // conversation) the next free number.
        let resref = if BlueprintKind::from_restype(key.restype).is_some() {
            mg_module::palette_add::copy_resref_named(&from, &naming, &taken)
        } else {
            crate::palette_view::copy_resref_named(&from, &naming, &taken)
        };
        let tag = resref_field(key.restype)
            .and_then(|_| Gff::read(&data).ok())
            .and_then(|g| g.root.string("Tag").map(decode));
        let resref = resref.map(|r| r.to_string()).unwrap_or_default();
        // An area's copy is tagged as it is named ([`CopyDraft::tag_follows`]).
        let tag_follows = key.restype == ResType::ARE;
        self.copy_as = Some(CopyDraft {
            from: key,
            original_tag: tag.clone(),
            tag: if tag_follows { Some(resref.clone()) } else { tag },
            resref,
            palette,
            tag_follows,
        });
    }

    /// Makes the copy (one command); its key.
    pub(crate) fn copy_resource(&mut self, draft: &CopyDraft) -> Option<ResKey> {
        let to = ResRef::from_str(draft.resref.trim()).ok()?;
        let new = ResKey::new(to, draft.from.restype);
        let mut edits = Vec::new();
        for t in family(draft.from.restype) {
            let Some(mut data) = self.copy_source(ResKey::new(draft.from.resref, t)) else {
                continue;
            };
            if t == draft.from.restype
                && let Some(field) = resref_field(t)
                && let Ok(mut gff) = Gff::read(&data)
            {
                gff.root.set(field, Value::resref(to));
                // (Following the ResRef: as it is, however it was set.)
                let follows = draft.tag_follows.then(|| draft.resref.trim());
                if let Some(tag) = follows.or(draft.tag.as_deref()) {
                    gff.root.set("Tag", Value::String(encode(tag.trim())));
                }
                mg_module::uuids::unassign(t, &mut gff.root);
                data = gff.to_bytes().ok()?;
            } else if t == ResType::GIT
                && let Ok(mut gff) = Gff::read(&data)
                && mg_module::uuids::unassign(t, &mut gff.root)
            {
                data = gff.to_bytes().ok()?;
            }
            edits.push(Edit::SetResource { key: ResKey::new(to, t), data: Some(data) });
        }
        if edits.is_empty() {
            return None;
        }
        // An area is one of the module's once the module lists it.
        let ifo = crate::module_props::info_key();
        if draft.from.restype == ResType::ARE
            && let Some(ws) = self.ws.as_mut()
            && let Ok(info) = ws.doc(&ifo)
        {
            let mut item = Struct::new(6);
            item.set("Area_Name", Value::resref(to));
            edits.push(Edit::insert_item(
                ifo,
                mg_edit::GffPath::root(),
                "Mod_Area_list",
                info.root.list("Mod_Area_list").map_or(0, <[Struct]>::len),
                item,
            ));
        }
        // (With what the plugins do on what is made, in the same command.)
        let made = crate::plugin_events::Made::resources("copy", vec![new]);
        let cmd = Command::new(format!("Copy {} as {new}", draft.from), edits);
        let cmd = crate::plugin_events::with_plugins(self, cmd, &made);
        // A blueprint's copy opens in its window (`window`), whose Cancel
        // takes the copy back, as Aurora's Edit Copy makes it only at OK.
        let opens = BlueprintKind::from_restype(new.restype).is_some();
        if opens {
            crate::blueprint::note_made(self, new, &[], &cmd);
        }
        // (Held for the Protected Area window: what goes ahead from there
        // is this copy whole, its log and its tags' check too.)
        let again = Action::CopyResource(Box::new(draft.clone()));
        match self.apply_or_ask(cmd, Some(again)) {
            Ok(true) => {
                self.log.info(format!("Copied {} as {new}", draft.from));
                // An area's copy has its objects' tags, and perhaps its own.
                if new.restype == ResType::ARE {
                    let git = ResKey::new(to, ResType::GIT);
                    let mut made =
                        vec![crate::tag_clash::Made { key: new, path: mg_edit::GffPath::root() }];
                    if let Some(ws) = self.ws.as_mut()
                        && let Ok(doc) = ws.doc(&git)
                    {
                        for kind in mg_area::ObjectKind::ALL {
                            let n = doc.root.list(kind.list()).map_or(0, <[Struct]>::len);
                            made.extend((0..n).map(|i| crate::tag_clash::Made {
                                key: git,
                                path: mg_edit::GffPath::root().item(kind.list(), i),
                            }));
                        }
                    }
                    let what = format!("The copy of {}", draft.from.resref);
                    crate::tag_clash::check(self, &what, made, true);
                }
                Some(new)
            }
            held => {
                if opens {
                    self.properties_changed.remove(&(new, mg_edit::GffPath::root()));
                }
                // (Held: the Protected Area window says it.)
                if let Err(e) = held {
                    self.log.error(e.to_string());
                }
                None
            }
        }
    }
}

/// Makes the copy the Copy window asked for, and what follows it: what
/// is said of a blueprint's tag another has, the palette showing it, and
/// a blueprint's copy opened, to change.
pub(crate) fn make(app: &mut Moonglow, draft: &CopyDraft) {
    // (As it is before the copy has the tag too.)
    let blueprint = BlueprintKind::from_restype(draft.from.restype).is_some();
    let warned = draft.tag.as_deref().filter(|_| blueprint).and_then(|tag| {
        let original = draft.original_tag.as_deref();
        crate::tag_clash::blueprint_copy_warning(app, draft.from, original, tag)
    });
    let Some(new) = app.copy_resource(draft) else { return };
    if let Some(w) = warned {
        app.log.warn(format!("{new}: {w}"));
    }
    if draft.palette {
        app.palette.custom = true;
        app.palette.selected = Some(new);
    }
    // A blueprint's copy is opened, to change.
    if BlueprintKind::from_restype(new.restype).is_some()
        && let Some(t) = Tab::for_resource(new)
    {
        app.actions.push(Action::OpenTab(t));
    }
}

/// The Copy window.
pub(crate) fn window(app: &mut Moonglow, ctx: &egui::Context) {
    let Some(mut draft) = app.copy_as.take() else { return };
    let title = format!("Copy {}", draft.from);
    let mut open = true;
    let (mut done, mut cancel) = (false, false);
    let footed = crate::widgets::dialog(ctx, &title, &mut open)
        .collapsible(false)
        .resizable(false)
        .show_foot(ctx, |ui| {
            egui::Grid::new("copy-as").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                crate::widgets::field_label(ui, "ResRef");
                let mut text = ResRefText(&mut draft.resref);
                let r = ui.add(crate::widgets::resref_edit(&mut text).desired_width(200.0));
                autofocus(ui, &r);
                ui.end_row();
                if r.changed()
                    && draft.tag_follows
                    && let Some(tag) = &mut draft.tag
                {
                    tag.clone_from(&draft.resref);
                }
                if let Some(tag) = &mut draft.tag {
                    crate::widgets::field_label(ui, "Tag");
                    // (As many characters as the game keeps of a tag.)
                    let limit = mg_module::tags::MAX_TAG;
                    let edit = mg_uikit::text_field(tag).char_limit(limit).desired_width(200.0);
                    if ui.add(edit).changed() {
                        draft.tag_follows = false;
                    }
                    ui.end_row();
                }
            });
            let name = draft.resref.trim();
            let parsed = ResRef::from_str(name);
            // (message, whether it stops the copy)
            let problem = match &parsed {
                _ if name.is_empty() => Some(("Type the copy's ResRef".to_string(), true)),
                Err(e) => Some((e.to_string(), true)),
                Ok(r) if app.copy_taken(r, draft.from.restype) => {
                    Some((format!("The module has a {name} already"), true))
                }
                Ok(r) => {
                    let key = ResKey::new(*r, draft.from.restype);
                    let game = app.game.as_deref().is_some_and(|g| g.resman.contains(&key));
                    game.then(|| (format!("The game has a {key}: this one replaces it"), false))
                }
            };
            let stops = problem.as_ref().is_some_and(|p| p.1);
            if let Some((p, _)) = &problem {
                ui.colored_label(ui.visuals().warn_fg_color, p);
            }
            // (A blueprint's tag another has: said, and in the log once
            // copied, not stopping it.)
            let blueprint = BlueprintKind::from_restype(draft.from.restype).is_some();
            let warned = draft.tag.as_deref().filter(|_| blueprint && !stops).and_then(|tag| {
                #[allow(clippy::type_complexity)]
                type WarnCache = (
                    (Option<(u64, u64, u64)>, u64, bool, ResKey, Option<String>, String),
                    Option<String>,
                );
                let ws_key = app
                    .ws
                    .as_ref()
                    .map(|ws| (ws.identity(), ws.revision(), ws.module.project_reads()));
                let key = (
                    ws_key,
                    app.load_order,
                    app.settings.warn_duplicate_tags,
                    draft.from,
                    draft.original_tag.clone(),
                    tag.to_string(),
                );
                let warn_id = egui::Id::unique("copy-as-tag-warning");
                if !app.references.is_reading()
                    && let Some((was, cached)) = ui.data(|d| d.get_temp::<WarnCache>(warn_id))
                    && was == key
                {
                    return cached;
                }
                let original = draft.original_tag.as_deref();
                let res = crate::tag_clash::blueprint_copy_warning(app, draft.from, original, tag);
                if !app.references.is_reading() {
                    ui.data_mut(|d| d.insert_temp::<WarnCache>(warn_id, (key, res.clone())));
                }
                res
            });
            if let Some(w) = &warned {
                ui.colored_label(ui.visuals().warn_fg_color, w);
            }
            if draft.from.restype == ResType::ARE {
                ui.weak("The area is copied with everything placed in it.");
            }
            ((), crate::widgets::Foot::new().main("Create Copy", !stops).cancel())
        });
    if let Some(f) = footed {
        done = f.pressed.main();
        cancel = f.pressed.cancelled();
    }
    if done {
        app.actions.push(Action::CopyResource(Box::new(draft)));
    } else if open && !cancel {
        app.copy_as = Some(draft);
    }
}
