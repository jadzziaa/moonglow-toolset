//! Apply answers at the last step before the editor composes a picture.
//! The unmodified look stays available for exports and for withdrawing
//! a contribution, even while another provider is still running.

use std::collections::{BTreeSet, HashMap};

use mg_edit::Workspace;
use mg_rules::ObjectKind;

use super::{Previews, Target, cache::Row};
use crate::Moonglow;
use crate::area_view::{AreaView, Orbit};
use crate::model_view::Source;

impl Previews {
    fn revisit(&mut self, ctx: &egui::Context) {
        self.replan = true;
        ctx.request_repaint();
    }

    fn model_row(&self, source: &Source) -> Option<&Row> {
        if self.cache.rows.is_empty() {
            return None;
        }
        self.cache.rows.get(&Target::model(source)?).filter(|row| row.stamp != 0)
    }

    pub(crate) fn append_model(&self, source: &Source, preview: &mut mg_preview::Preview) {
        if let Some(row) = self.model_row(source) {
            row.append(preview);
        }
    }

    pub(crate) fn model_note(&self, source: &Source, line: &mut String) {
        if let Some(row) = self.model_row(source) {
            line.push_str(" · Material previews by ");
            line.push_str(&row.ids().collect::<Vec<_>>().join(", "));
        }
    }

    pub(crate) fn selection_note(&self, view: &AreaView) -> String {
        if self.cache.rows.is_empty() {
            return String::new();
        }
        let ids: BTreeSet<_> = view
            .selection
            .iter()
            .filter_map(|&(k, i)| self.cache.rows.get(&Target::Object(view.area, k, i)))
            .flat_map(Row::ids)
            .collect();
        if ids.is_empty() {
            String::new()
        } else {
            format!(
                "\nMaterial previews for the selection by {}",
                ids.into_iter().collect::<Vec<_>>().join(", ")
            )
        }
    }
}

/// Register an open model view, including a detached editor. Return the
/// version drawn, or zero while the ordinary look alone is current.
pub(crate) fn model(app: &mut Moonglow, source: &Source, ctx: &egui::Context) -> u64 {
    if app.previews.providers.is_empty() || !app.game_shaders() {
        return 0;
    }
    let Some(target) = Target::model(source) else { return 0 };
    let previews = &mut app.previews;
    let edited = previews.revision != app.ws.as_ref().map_or(0, Workspace::revision);
    if !previews.views.models.contains(&target) || edited {
        previews.revisit(ctx);
    }
    let stamp = previews.cache.rows.get(&target).map_or(0, |r| r.stamp);
    previews.seen.models.insert(target);
    if edited { 0 } else { stamp }
}

/// By place in this scene's model, never reused for another model.
#[derive(Default, Debug)]
pub(crate) struct Applied {
    stamps: HashMap<usize, u64>,
    checked: Option<u64>,
    model: Option<u64>,
    camera: Option<(Option<Orbit>, egui::Rect)>,
    selection: Vec<(ObjectKind, usize)>,
}

impl Applied {
    /// An ordinary incremental scene update put back the stored look.
    pub(crate) fn reread(&mut self, places: &[usize]) {
        for i in places {
            self.stamps.remove(i);
        }
        self.checked = None;
    }
}

pub(crate) fn area(app: &mut Moonglow, view: &mut AreaView, ctx: &egui::Context) {
    let active = !app.previews.providers.is_empty() && app.game_shaders();
    let applied = &mut view.materials;
    if !active && applied.stamps.is_empty() {
        return;
    }
    let (Some(scene), Some(model), Some(vp), Some(game)) =
        (&mut view.scene, &view.model, &app.viewport, app.game.as_deref())
    else {
        return;
    };
    let previews = &mut app.previews;
    let edited = previews.revision != app.ws.as_ref().map_or(0, Workspace::revision);
    let selection_changed = applied.selection != view.selection;
    if active {
        previews.seen.areas.insert(view.area);
        let camera = (view.orbit, view.rect);
        let changed = applied.model != Some(view.model_gen);
        if changed
            || edited
            || selection_changed
            || !previews.views.areas.contains(&view.area)
            || (previews.cache.full() || !previews.cache.wanted.is_empty())
                && applied.camera != Some(camera)
        {
            previews.revisit(ctx);
        }
        applied.camera = Some(camera);
        applied.model = Some(view.model_gen);
        if selection_changed {
            applied.selection.clone_from(&view.selection);
        } else if !edited && !changed && applied.checked == Some(previews.cache.version) {
            return;
        }
    }
    let row = |i: usize| {
        let o = &model.objects[i];
        if !active
            || edited
            || o.preview.is_none()
            || o.is_static && o.kind == ObjectKind::Placeable
        {
            return None;
        }
        let row = previews.cache.rows.get(&Target::Object(view.area, o.kind, o.index))?;
        if row.stamp == 0
            || selection_changed && row.selected != view.selection.contains(&(o.kind, o.index))
        {
            return None;
        }
        Some(row)
    };
    let mut changed = Vec::new();
    for i in 0..model.objects.len() {
        let stamp = row(i).map_or(0, |r| r.stamp);
        if applied.stamps.get(&i).copied().unwrap_or(0) == stamp {
            continue;
        }
        changed.push(i);
        if stamp == 0 {
            applied.stamps.remove(&i);
        } else {
            applied.stamps.insert(i, stamp);
        }
    }
    applied.checked = (active && !edited).then_some(previews.cache.version);
    if !changed.is_empty() {
        scene.update_previews(&vp.gpu, game, model, &changed, |i| {
            let row = row(i)?;
            let mut preview = model.objects[i].preview.clone()?;
            row.append(&mut preview);
            Some(preview)
        });
        view.redraw_all();
    }
}
