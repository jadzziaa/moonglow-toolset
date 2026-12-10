//! Plugins' panels shown as pages of Properties (API 0.15; issue 63,
//! part 2): a panel whose manifest says `place = "properties"` is a page of
//! the Properties of the kinds of object its `for` names, after Variables
//! (and the Project Variables page), in the Properties window and the
//! Properties panel of the Right Dock alike. Its code is a pane's: it runs
//! beside the window ([`crate::plugin_kinds`]), on what the page shows,
//! and again after each edit; the page draws what it last returned, or the
//! error in its place.
//!
//! The forms name their pages by `&'static str` (the rail, the page kept
//! by type, the open tabs' record), so a plugin page's name is kept for
//! the life of the program ([`intern`]), once a name. A title that is the
//! name of another page of the form, or of a page of Moonglow's own, has
//! its plugin's name after it.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use mg_core::ResType;
use mg_edit::GffPath;
use mg_plugin::{Selected, Target};

use crate::Moonglow;
use crate::plugin_kinds::{PageKey, PanelOf};

/// A plugin's panel as a page of a Properties form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PluginPage {
    /// Its name on the rail and over it: the panel's title, or with its
    /// plugin's name after it where the title is another page's.
    pub name: &'static str,
    pub plugin: String,
    pub plugin_name: String,
    pub panel: String,
    pub hint: String,
}

/// The names given to plugin pages so far.
fn names() -> &'static Mutex<HashSet<&'static str>> {
    static NAMES: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    NAMES.get_or_init(Default::default)
}

/// A plugin page's name, kept for the life of the program: each name is
/// kept once, however often it is asked for.
fn intern(name: String) -> &'static str {
    let mut set = names().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(n) = set.get(name.as_str()) {
        return n;
    }
    let n: &'static str = Box::leak(name.into_boxed_str());
    set.insert(n);
    n
}

/// Whether `page` is a name a plugin page was given (its rail button
/// carries the plugin mark). No page of Moonglow's own has one.
pub(crate) fn is_plugin_page(page: &str) -> bool {
    names().lock().unwrap_or_else(|e| e.into_inner()).contains(page)
}

/// What the Properties of `restype` at `path` are, as a plugin's `for`
/// names it: a blueprint's (the root), or a placed object's (an item of
/// an area's list). An item held in an inventory (a deeper path) is
/// neither: `ctx.selection` could only name its holder, so it has no
/// plugin page.
fn target(restype: ResType, path: &GffPath) -> Option<Target> {
    let kind = mg_rules::ObjectKind::from_restype(restype)?;
    match path.0.as_slice() {
        [] => Some(Target::Blueprint(kind)),
        [mg_edit::Step::Item(..)] => Some(Target::Placed(kind)),
        _ => None,
    }
}

/// The plugin pages of the Properties of `restype` at `path` ([`target`]),
/// in the enabled plugins' order and each one's order, named apart from
/// `pages` (the form's own) and from each other.
pub(crate) fn of(
    app: &Moonglow,
    restype: ResType,
    path: &GffPath,
    pages: &[&str],
) -> Vec<PluginPage> {
    let Some(what) = target(restype, path) else { return Vec::new() };
    // (Named apart from every page of the form, those the project hides
    // too: a page is named alike wherever its name is looked up.)
    let own = own_pages(app, restype, path);
    let mut out: Vec<PluginPage> = Vec::new();
    for p in app.enabled_plugins() {
        for d in p.manifest.panels.iter().filter(|d| d.page_of(what)) {
            let taken = |n: &str| {
                pages.contains(&n)
                    || own.contains(&n)
                    || out.iter().any(|o| o.name == n)
                    || crate::properties_panel::builtin_icon(n).is_some()
            };
            let mut name = d.title.clone();
            if taken(&name) {
                name = format!("{} ({})", d.title, p.manifest.name);
            }
            if taken(&name) {
                name = format!("{} ({}, {})", d.title, p.manifest.name, d.id);
            }
            out.push(PluginPage {
                name: intern(name),
                plugin: p.manifest.id.clone(),
                plugin_name: p.manifest.name.clone(),
                panel: d.id.clone(),
                hint: d.hint.clone(),
            });
        }
    }
    out
}

/// `pages` with the plugin pages of the Properties of `restype` after
/// Variables and Project Variables (at the end where neither is).
pub(crate) fn with_pages(
    app: &Moonglow,
    mut pages: Vec<&'static str>,
    restype: ResType,
    path: &GffPath,
) -> Vec<&'static str> {
    let added = of(app, restype, path, &pages);
    if added.is_empty() {
        return pages;
    }
    let after = |p: &&str| *p == crate::blueprint::project_vars::PAGE || *p == "Variables";
    let at = pages.iter().rposition(after).map_or(pages.len(), |i| i + 1);
    pages.splice(at..at, added.iter().map(|p| p.name));
    pages
}

/// [`with_pages`] for a form whose pages have titles of their own (the
/// project's names, `blueprint::project_pages`): each plugin page's title
/// is its name.
pub(crate) fn with_titled_pages(
    app: &Moonglow,
    pages: Vec<&'static str>,
    titles: Vec<String>,
    restype: ResType,
    path: &GffPath,
) -> (Vec<&'static str>, Vec<String>) {
    let old: Vec<(&str, String)> = pages.iter().copied().zip(titles).collect();
    let pages = with_pages(app, pages, restype, path);
    let titles = (pages.iter())
        .map(|p| old.iter().find(|(o, _)| o == p).map_or_else(|| p.to_string(), |(_, t)| t.clone()))
        .collect();
    (pages, titles)
}

/// Every page of the Properties of `restype` at `path` of Moonglow's own
/// and the project's variables, before the project hides any.
fn own_pages(app: &Moonglow, restype: ResType, path: &GffPath) -> Vec<&'static str> {
    let own = match path.0.is_empty() {
        false => crate::blueprint::instance_pages(restype),
        true => crate::blueprint::pages(restype).to_vec(),
    };
    let owner = crate::blueprint::project_vars::owner_of(restype);
    crate::blueprint::project_vars::with_page(app, own, owner)
}

/// The plugin page named `page` of the Properties of `restype` at `path`,
/// if it is one.
pub(crate) fn named(
    app: &Moonglow,
    restype: ResType,
    path: &GffPath,
    page: &str,
) -> Option<PluginPage> {
    if !is_plugin_page(page) {
        return None;
    }
    of(app, restype, path, &[]).into_iter().find(|p| p.name == page)
}

/// A plugin page drawn, for what its Properties show (`on`: the object or
/// blueprint, then those edited together with it): its plugin, its
/// Refresh, and what its code last returned (or its error, in its place).
pub(crate) fn page_ui(app: &mut Moonglow, ui: &mut egui::Ui, page: &PluginPage, on: Vec<Selected>) {
    let key: PageKey = (page.plugin.clone(), page.panel.clone(), on);
    let pass = ui.ctx().cumulative_pass_nr();
    let state = app.plugins.pages.entry(key.clone()).or_default();
    state.drawn_in = pass;
    state.drawn_at = std::time::Instant::now();
    let state = &mut state.panel;
    // (Wrapped: in a narrow dock its Refresh goes under the words.)
    ui.horizontal_wrapped(|ui| {
        mg_uikit::icon(ui, mg_uikit::Icon::Plugin);
        let took =
            state.took.map(|t| format!(", drawn in {} ms", t.as_millis())).unwrap_or_default();
        let from = ui.weak(format!("From the plugin {}{took}", page.plugin_name));
        if !page.hint.is_empty() {
            from.on_hover_text(&page.hint);
        }
        if state.drawing() {
            ui.spinner();
        }
        let refresh = mg_uikit::IconButton::new(mg_uikit::Icon::Sync, "Refresh");
        if ui.add(refresh).on_hover_text("Draw the page again").clicked() {
            state.stale = true;
        }
    });
    let on = key.2.clone();
    crate::plugin_kinds::shown_ui(app, ui, &PanelOf::Page(key), &page.plugin_name, Some(&on));
}
