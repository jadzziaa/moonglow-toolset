//! The same placed object has one identity in its area and in a model tab.
//! The index is good only within its GIT list's current binding. A splice,
//! wholesale replacement or unknown edit drops every affected binding.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use mg_core::{ResRef, ResType};
use mg_edit::Step;
use mg_gff::Struct;
use mg_resman::ResKey;
use mg_rules::ObjectKind;

use crate::Moonglow;
use crate::model_view::Source;

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub(super) enum Target {
    Object(ResRef, ObjectKind, usize),
    /// A blueprint (including a particular layer), or an item inside an
    /// instance. The complete path matters for an inventory item's own view.
    Model(ObjectKind, ResKey, Source),
}

impl Target {
    pub(super) fn model(source: &Source) -> Option<Self> {
        match source {
            Source::Appearance { .. } => None,
            Source::Instance { area, path } => {
                let kind = ObjectKind::from_restype(crate::blueprint::instance_type(path)?)?;
                if let [Step::Item(list, i)] = path.0.as_slice()
                    && list == kind.list()
                {
                    return Some(Self::Object(*area, kind, *i));
                }
                Some(Self::Model(kind, ResKey::new(*area, ResType::GIT), source.clone()))
            }
            _ => {
                let key = source.key()?;
                let kind = ObjectKind::from_restype(key.restype)?;
                Some(Self::Model(kind, key, source.clone()))
            }
        }
    }

    pub(super) fn kind(&self) -> ObjectKind {
        match self {
            Self::Object(_, kind, _) | Self::Model(kind, ..) => *kind,
        }
    }

    pub(super) fn area(&self) -> Option<ResRef> {
        match self {
            Self::Object(area, ..) | Self::Model(_, _, Source::Instance { area, .. }) => {
                Some(*area)
            }
            _ => None,
        }
    }

    pub(super) fn resource(&self) -> ResKey {
        match self {
            Self::Object(area, ..) => ResKey::new(*area, ResType::GIT),
            Self::Model(_, key, _) => *key,
        }
    }

    pub(super) fn label(&self) -> String {
        match self {
            Self::Object(area, kind, index) => format!("{area}.git, {} {}", kind.name(), index + 1),
            Self::Model(_, _, source) => source.to_string(),
        }
    }

    /// Snapshot one committed object, never an entire copy of the area or
    /// module per invocation. A static placeable is part of the scenery.
    pub(super) fn snapshot(
        &self,
        app: &mut Moonglow,
    ) -> Result<Option<(Arc<Struct>, usize)>, String> {
        let key = self.resource();
        let read = |s: &Struct| {
            if self.kind() == ObjectKind::Placeable && !mg_rules::tint::takes_tint(s) {
                return Ok(None);
            }
            let size = mg_plugin::preview_field_bytes(s).ok_or_else(|| {
                "The object's fields are too large or too deeply nested".to_owned()
            })?;
            Ok(Some((Arc::new(s.clone()), size)))
        };
        if !matches!(self, Self::Model(_, _, Source::Copy { .. } | Source::Hak { .. }))
            && let Some(ws) = &mut app.ws
            && (ws.module.contains(&key) || ws.is_viewed(&key))
        {
            let doc = ws.doc(&key).map_err(|e| e.to_string())?;
            return self.fields(&doc.root).map_or(Ok(None), read);
        }
        let Self::Model(_, _, source) = self else { return Ok(None) };
        let Some(data) = source.data(app, &key) else { return Ok(None) };
        let doc = mg_gff::Gff::read(&data).map_err(|e| e.to_string())?;
        self.fields(&doc.root).map_or(Ok(None), read)
    }

    fn fields<'a>(&self, root: &'a Struct) -> Option<&'a Struct> {
        match self {
            Self::Object(_, kind, i) => root.list(kind.list())?.get(*i),
            Self::Model(_, _, Source::Instance { path, .. }) => path.get(root),
            _ => Some(root),
        }
    }
}

#[derive(Default)]
pub(super) struct Changes {
    whole: HashSet<ResKey>,
    placed: HashSet<(ResRef, ObjectKind, usize)>,
    pub tables: HashSet<ResRef>,
}

impl Changes {
    pub(super) fn since(touched: Vec<mg_edit::Touched>) -> Self {
        let mut changes = Self::default();
        for edit in touched {
            let key = edit.key;
            if key.restype == ResType::TWODA {
                changes.tables.insert(key.resref);
            } else if key.restype == ResType::GIT
                && !edit.whole
                && let Some(Step::Item(list, index)) = edit.path.0.first()
                && let Some(kind) = ObjectKind::from_list(list)
            {
                changes.placed.insert((key.resref, kind, *index));
            } else {
                changes.whole.insert(key);
            }
        }
        changes
    }

    pub(super) fn touches(&self, target: &Target) -> bool {
        if self.whole.contains(&target.resource()) {
            return true;
        }
        match target {
            Target::Object(area, kind, index) => self.placed.contains(&(*area, *kind, *index)),
            Target::Model(_, _, Source::Instance { area, path }) => {
                matches!(path.0.first(), Some(Step::Item(list, index))
                    if ObjectKind::from_list(list).is_some_and(|kind| self.placed.contains(&(*area, kind, *index))))
            }
            _ => false,
        }
    }
}

#[derive(Default, PartialEq, Eq)]
pub(super) struct Views {
    pub areas: BTreeSet<ResRef>,
    pub models: HashSet<Target>,
    behind: BTreeSet<ResRef>,
}

impl Views {
    /// A loaded tab keeps its results when the Plugins tab covers it,
    /// including failures the builder can inspect and retry there.
    pub(super) fn include_loaded(&mut self, app: &Moonglow) {
        self.models.extend(app.model_views.keys().filter_map(Target::model));
        for (&key, area) in &app.area_views {
            if area.scene.is_some() && self.areas.insert(key) {
                self.behind.insert(key);
            }
        }
    }

    pub(super) fn selected(&self, app: &Moonglow) -> HashSet<Target> {
        let mut selected = HashSet::new();
        for (&area, view) in &app.area_views {
            let open = self.areas.contains(&area);
            if open || !self.models.is_empty() {
                selected.extend(view.selection.iter().filter_map(|&(k, i)| {
                    let target = Target::Object(area, k, i);
                    (open || self.models.contains(&target)).then_some(target)
                }));
            }
        }
        if !self.models.is_empty() {
            for s in app.plugin_selection() {
                if let mg_plugin::Selected::Blueprint(key) = s
                    && let Some(t) = Target::model(&Source::Resource(key))
                    && self.models.contains(&t)
                {
                    selected.insert(t);
                }
            }
        }
        selected
    }

    /// Model views first, then selected objects, then those in the last
    /// picture and finally the rest. No provider runs on a camera move
    /// unless it brings a previously deferred target into the cache.
    pub(super) fn targets<'a>(
        &'a self,
        app: &'a Moonglow,
        selected: &'a HashSet<Target>,
    ) -> impl Iterator<Item = (Target, bool)> + 'a {
        let focused = self.models.iter().map(|t| (t.clone(), selected.contains(t)));
        let placed = (0..4).flat_map(move |priority| {
            self.areas.iter().filter_map(|a| app.area_views.get(a)).flat_map(move |view| {
                view.model.iter().flat_map(|model| &model.objects).filter_map(move |o| {
                    if o.preview.is_none() || o.is_static && o.kind == ObjectKind::Placeable {
                        return None;
                    }
                    let target = Target::Object(view.area, o.kind, o.index);
                    if self.models.contains(&target) {
                        return None;
                    }
                    let chosen = selected.contains(&target);
                    let rank = if self.behind.contains(&view.area) {
                        3
                    } else if chosen {
                        0
                    } else if view.in_sight(o.position) {
                        1
                    } else {
                        2
                    };
                    (rank == priority).then_some((target, chosen))
                })
            })
        });
        focused.chain(placed)
    }
}
