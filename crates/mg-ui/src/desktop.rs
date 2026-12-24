//! Native presentation of live dock surfaces. The window owns no document.
//! Wait for the new surface to draw before transferring a live tab.
use crate::{Action, Moonglow, Tab, tabs, widgets};
use egui::{Context, Ui, ViewportCommand as Cmd, ViewportId};
use egui_dock::{DockArea, DockState, Node, Split, SurfaceIndex, Tree};

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

/// eframe can call the immediate UI even if creating its wgpu surface
/// failed. A paint callback runs only once the painter has a render pass
/// for this particular window, before show_viewport_immediate returns.
struct FirstPaint(Arc<AtomicBool>);

impl egui_wgpu::CallbackTrait for FirstPaint {
    fn paint(
        &self,
        _: egui::PaintCallbackInfo,
        _: &mut wgpu::RenderPass<'static>,
        _: &egui_wgpu::CallbackResources,
    ) {
        self.0.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
pub(crate) struct Desktop {
    serial: u64,
    windows: Vec<Window>,
    pending: Option<(Tab, bool)>,
    back: Option<ViewportId>,
    pub focus: Option<ViewportId>,
    pub drawing: bool,
    pub area_target: Option<mg_core::ResRef>,
    project_prompt: bool,
    pub project_drawn: bool,
    project_host: Option<ViewportId>,
    inputs: std::collections::HashMap<ViewportId, EditorInput>,
    local: Option<ViewportId>,
    pub dialogs_drawn: bool,
    pub closing_drawn: bool,
    pub input_blocked: bool,
    prompted: Option<ViewportId>,
    return_focus: Option<ViewportId>,
    before_question: Option<(ViewportId, egui::Id)>,
}

/// Input recorded during drawing is used by shortcuts in the next pass.
/// A different viewport can draw in between, even when it has no focus.
#[derive(Default)]
struct EditorInput {
    typed: Option<egui::Id>,
    grid: Option<Tab>,
    pointer: Option<Tab>,
}

impl EditorInput {
    fn exchange(&mut self, app: &mut Moonglow) {
        std::mem::swap(&mut self.typed, &mut app.text_typed);
        std::mem::swap(&mut self.grid, &mut app.undo_keys);
        std::mem::swap(&mut self.pointer, &mut app.undo_under_pointer);
    }
}

#[derive(Clone)]
struct Window {
    id: ViewportId,
    surface: SurfaceIndex,
    home: Home,
}

#[derive(Clone)]
enum Home {
    // A complete floating surface can simply be shown again.
    Floating,
    Middle,
    // Use neighboring tabs rather than indices that can be reused.
    Group { neighbors: Vec<Tab>, at: usize, sources: Vec<SourcePane> },
}

/// A design and its source can occupy sibling panes while other tabs
/// remain in the original window. Remember the division independently
/// of the nodes that egui_dock collapses on removal.
#[derive(Clone)]
struct SourcePane {
    key: mg_resman::ResKey,
    side: Split,
    share: f32,
}

impl SourcePane {
    fn of(dock: &DockState<Tab>, t: &Tab) -> Option<Self> {
        let Tab::NuiSource(key) = t else { return None };
        let source = dock.find_tab(t)?;
        let design = dock.find_tab(&Tab::Nui(*key))?;
        if source.surface != design.surface || source.node == design.node {
            return None;
        }
        let parent = source.node.parent()?;
        let left = source.node == parent.left();
        let (side, share) = match &dock[source.surface][parent] {
            Node::Horizontal(n) => (if left { Split::Left } else { Split::Right }, n.fraction),
            Node::Vertical(n) => (if left { Split::Above } else { Split::Below }, n.fraction),
            _ => return None,
        };
        Some(Self { key: *key, side, share })
    }

    fn split(&self, dock: &mut DockState<Tab>) {
        let t = Tab::NuiSource(self.key);
        let Some(at) = dock.find_tab(&t) else { return };
        let Some(design) = dock.find_tab(&Tab::Nui(self.key)) else { return };
        if at.surface != design.surface || at.node != design.node {
            return;
        }
        dock.remove_tab(at);
        dock.split(design.node_path(), self.side, self.share, Node::leaf(t));
    }
}

pub(crate) fn host(dock: &DockState<Tab>, s: SurfaceIndex) -> Option<ViewportId> {
    let egui_dock::Surface::Window(_, state) = dock.get_surface(s)? else { return None };
    state.desktop
}

impl Tab {
    fn travels(&self) -> bool {
        match self {
            Tab::Welcome | Tab::NoArea => false,
            Tab::ModuleProperties
            | Tab::Script(_)
            | Tab::Nui(_)
            | Tab::NuiSource(_)
            | Tab::Gff(_)
            | Tab::Factions
            | Tab::Journal
            | Tab::TalkTable
            | Tab::Hak(_)
            | Tab::Table(_)
            | Tab::Tileset(_)
            | Tab::Dialog(_)
            | Tab::Resource(_)
            | Tab::ResourceCopy { .. }
            | Tab::Model(_)
            | Tab::ModelCopy { .. }
            | Tab::InstanceModel { .. }
            | Tab::Blueprint(_)
            | Tab::Blueprints(_)
            | Tab::Area(_)
            | Tab::AreaProperties(_)
            | Tab::AreasProperties(_)
            | Tab::Instance { .. }
            | Tab::Instances { .. }
            | Tab::Manual
            | Tab::References
            | Tab::AdvancedSearch
            | Tab::PlaceableGallery
            | Tab::Options
            | Tab::Plugins
            | Tab::AreasTogether
            | Tab::Tile { .. }
            | Tab::PluginPanel { .. } => true,
        }
    }
}

fn activate(dock: &mut DockState<Tab>, tab: &Tab) {
    if let Some(at) = dock.find_tab(tab) {
        let _ = dock.set_active_tab(at);
        dock.set_focused_node_and_surface(at.node_path());
    }
}

fn active(dock: &DockState<Tab>, surface: SurfaceIndex) -> Option<Tab> {
    let focus = dock[surface].focused_leaf();
    dock.iter_leaves()
        .filter(|(p, _)| p.surface == surface)
        .max_by_key(|(p, _)| Some(p.node) == focus)
        .and_then(|(_, l)| l.tabs.get(l.active.0))
        .cloned()
}

impl Window {
    fn take(dock: &mut DockState<Tab>, id: ViewportId, tab: &Tab, group: bool) -> Option<Self> {
        let at = dock.find_tab(tab)?;
        if !tab.travels() || host(dock, at.surface).is_some() {
            return None;
        }
        let leaf = dock.leaf(at.node_path()).ok()?;
        let mut tabs = if group { leaf.tabs.clone() } else { vec![tab.clone()] };
        let front = if group && !at.surface.is_main() {
            active(dock, at.surface)?
        } else if group {
            leaf.tabs.get(leaf.active.0)?.clone()
        } else {
            tab.clone()
        };
        let neighbors = leaf.tabs.clone();
        let pair: Vec<_> = tabs
            .iter()
            .filter_map(|t| match t {
                Tab::Nui(k) => Some(Tab::NuiSource(*k)),
                _ => None,
            })
            .filter(|t| {
                dock.find_tab(t).is_some_and(|p| p.surface == at.surface) && !tabs.contains(t)
            })
            .collect();
        tabs.extend(pair.iter().cloned());
        let all: Vec<_> = dock
            .iter_all_tabs()
            .filter(|(p, _)| p.surface == at.surface)
            .map(|(_, t)| t.clone())
            .collect();
        let whole =
            all.iter().all(|t| t.travels() && (tabs.contains(t) || group && !at.surface.is_main()));
        let (surface, home) = if whole && !at.surface.is_main() {
            (at.surface, Home::Floating)
        } else if whole {
            let tree = std::mem::replace(dock.main_surface_mut(), Tree::new(vec![]));
            let s = dock.add_window(vec![]);
            dock[s] = tree;
            (s, Home::Middle)
        } else {
            tabs.retain(Tab::travels);
            let sources: Vec<_> = tabs.iter().filter_map(|t| SourcePane::of(dock, t)).collect();
            for t in &tabs {
                if let Some(p) = dock.find_tab(t) {
                    dock.remove_tab(p);
                }
            }
            let s = dock.add_window(tabs);
            for source in &sources {
                source.split(dock);
            }
            (s, Home::Group { neighbors, at: at.tab.0, sources })
        };
        dock.get_window_state_mut(surface)?.desktop = Some(id);
        activate(dock, &front);
        Some(Self { id, surface, home })
    }

    fn valid(&self, dock: &DockState<Tab>) -> bool {
        host(dock, self.surface) == Some(self.id)
    }

    fn restore(&self, dock: &mut DockState<Tab>) {
        if !self.valid(dock) {
            return;
        }
        let s = self.surface;
        // A source can be opened or resized while detached. Use the old
        // division only when the source traveled apart from its design.
        let mut sources: Vec<_> = dock
            .iter_all_tabs()
            .filter(|(p, _)| p.surface == s)
            .filter_map(|(_, t)| SourcePane::of(dock, t))
            .collect();
        if let Home::Group { sources: old, .. } = &self.home {
            for pane in old {
                if dock.find_tab(&Tab::Nui(pane.key)).is_some_and(|p| p.surface != s)
                    && dock.find_tab(&Tab::NuiSource(pane.key)).is_some_and(|p| p.surface == s)
                {
                    sources.push(pane.clone());
                }
            }
        }
        let Some(front) = active(dock, s) else { return };
        dock.get_window_state_mut(s).unwrap().desktop = None;
        match &self.home {
            Home::Floating => {}
            Home::Middle
                if !dock.iter_all_tabs().any(|(p, t)| p.surface.is_main() && t.travels()) =>
            {
                *dock.main_surface_mut() = std::mem::replace(&mut dock[s], Tree::new(vec![]));
                dock.remove_surface(s);
            }
            _ => {
                let anchor = match &self.home {
                    Home::Group { neighbors, at, .. } => neighbors
                        .iter()
                        .filter_map(|t| dock.find_tab(t))
                        .find(|p| p.surface != s && host(dock, p.surface).is_none())
                        .map(|p| (p.node_path(), *at)),
                    _ => None,
                };
                let anchor = anchor.or_else(|| match &self.home {
                    Home::Group { sources, .. } => sources
                        .iter()
                        .filter_map(|pair| dock.find_tab(&Tab::Nui(pair.key)))
                        .find(|p| p.surface != s && host(dock, p.surface).is_none())
                        .map(|p| (p.node_path(), p.tab.0 + 1)),
                    _ => None,
                });
                let mut surface = dock.remove_surface(s).expect("the active window");
                let tabs = surface
                    .iter_nodes_mut()
                    .filter_map(Node::get_leaf_mut)
                    .flat_map(|leaf| leaf.tabs.drain(..));
                for (i, t) in tabs.enumerate() {
                    if let Some((path, at)) = anchor
                        && let Ok(l) = dock.leaf_mut(path)
                    {
                        l.insert_tab((at + i).min(l.tabs.len()), t);
                    } else {
                        dock.main_surface_mut().push_to_focused_leaf(t);
                    }
                }
            }
        }
        for source in sources {
            source.split(dock);
        }
        activate(dock, &front);
    }
}

pub(crate) fn project_action(action: &Action) -> bool {
    matches!(
        action,
        Action::Save
            | Action::SaveAsDialog
            | Action::SaveAsFolderDialog
            | Action::SaveAsProjectDialog
            | Action::SaveThen(_)
            | Action::Close
            | Action::CloseWindow
            | Action::Quit
            | Action::NewModuleDialog
            | Action::OpenModuleDialog
            | Action::OpenFolderDialog
            | Action::OpenModule(_)
            | Action::Recover(_)
            | Action::RestartGraphics(_)
            | Action::RestartToUpdate
            | Action::ProjectCommand(_)
    )
}

impl Moonglow {
    pub(crate) fn desktop_area(&self) -> Option<&Tab> {
        if self.desktop.windows.is_empty() {
            return None;
        }
        let focus = self.dock.focused_leaf();
        let only = self.dock.iter_all_tabs().all(|(p, t)| !p.surface.is_main() || !t.travels());
        self.dock
            .iter_leaves()
            .filter(|(p, _)| host(&self.dock, p.surface).is_some() && (only || Some(*p) == focus))
            .filter_map(|(p, l)| Some((Some(p) == focus, l.tabs.get(l.active.0)?)))
            .filter(|(_, t)| matches!(t, Tab::Area(_)))
            .max_by_key(|(focused, _)| *focused)
            .map(|(_, tab)| tab)
    }

    pub(crate) fn in_app_dock(&self) -> DockState<Tab> {
        let mut dock = self.dock.clone();
        let front = self.front_tab();
        for w in self.desktop.windows.iter().rev() {
            w.restore(&mut dock);
        }
        if let Some(tab) = front {
            activate(&mut dock, &tab);
        }
        dock
    }

    pub(crate) fn desktop_of(&self, t: &Tab) -> Option<ViewportId> {
        host(&self.dock, self.dock.find_tab(t)?.surface)
    }
    pub(crate) fn has_desktop(&self) -> bool {
        self.desktop.windows.iter().any(|w| w.valid(&self.dock))
    }
    pub(crate) fn bring_back(&mut self, ctx: &Context) {
        self.desktop.pending = None;
        for w in self.desktop.windows.drain(..).rev() {
            w.restore(&mut self.dock);
        }
        self.keep_middle();
        ctx.request_repaint();
    }
    pub(crate) fn desktop_menu(&mut self, ui: &mut Ui, t: &Tab) -> bool {
        if !t.travels() || ui.ctx().embed_viewports() {
            return false;
        }
        if self.desktop.drawing {
            if ui.button("Dock Back").clicked() {
                self.desktop.back = Some(ui.ctx().viewport_id());
                ui.close();
            }
            return true;
        }
        for (label, group) in
            [("Move to Desktop Window", false), ("Move Group to Desktop Window", true)]
        {
            if ui.button(label).clicked() {
                self.move_to_desktop(t.clone(), group);
                ui.close();
                ui.ctx().request_repaint();
            }
        }
        false
    }

    /// Request a native editor window on the next pass. Embedded hosts
    /// retain the original editor.
    pub fn move_to_desktop(&mut self, tab: Tab, group: bool) {
        if tab.travels() {
            self.desktop.pending = Some((tab, group));
        }
    }

    fn closing_host(&self) -> Option<ViewportId> {
        // Exit and module changes are one project decision in the main
        // window. A tab's own question stays with the document.
        if self.side_then.is_some() {
            return None;
        }
        self.desktop_of(self.side_closing.front()?)
    }

    pub(crate) fn update_area_target(&mut self) {
        self.desktop.area_target = if self.has_desktop() {
            match self.active_editor() {
                Some(Tab::Area(area)) => Some(*area),
                _ => None,
            }
        } else {
            None
        };
        if let Some(area) = self.desktop.area_target {
            self.palette.area = Some(area);
        }
    }

    pub(crate) fn desktop_input(&mut self, ui: &mut Ui) {
        self.update_area_target();
        let owner = self.closing_host().or(self.desktop.local);
        let blocked = owner.is_some();
        self.desktop.input_blocked = blocked;
        if blocked {
            ui.disable();
            ui.input_mut(|i| i.events.clear());
            if ui.input(|i| i.focused) {
                self.desktop.focus = owner;
            }
        }
    }

    pub(crate) fn desktop_frame(&mut self, ctx: &Context) {
        self.desktop.closing_drawn = false;
        self.desktop.project_drawn = false;
        self.desktop.inputs.retain(|id, _| {
            self.desktop.windows.iter().any(|w| w.id == *id && w.valid(&self.dock))
        });
        let asking = self.has_desktop()
            && (self.confirm_discard.is_some() || self.closing || self.side_then.is_some());
        if asking && !self.desktop.project_prompt {
            ctx.send_viewport_cmd(Cmd::Visible(true));
            ctx.send_viewport_cmd(Cmd::Minimized(false));
            ctx.send_viewport_cmd(Cmd::Focus);
            self.desktop.return_focus = self.front_tab().and_then(|t| self.desktop_of(&t));
        }
        self.desktop.project_prompt = asking;
        // A compositor may deny activation. Leave a way to reach or
        // cancel a project question from the child that still has focus.
        self.desktop.project_host =
            if asking && !ctx.input(|i| i.focused) { self.desktop.return_focus } else { None };
        let prompt = self.closing_host();
        if prompt != self.desktop.prompted {
            self.desktop.prompted = prompt;
            if let Some(id) = prompt {
                self.desktop.focus = Some(id);
                self.desktop.return_focus = Some(id);
            }
        }
        self.desktop.dialogs_drawn = false;
        self.desktop.windows.retain(|w| w.valid(&self.dock));
        if !self.desktop.windows.iter().any(|w| Some(w.id) == self.desktop.local) {
            self.desktop.local = None;
        }
        if !asking
            && self.side_closing.is_empty()
            && !widgets::dialog_open(ctx)
            && let Some(id) = self.desktop.return_focus.take()
        {
            self.desktop.focus = Some(id);
        }
        if let Some(id) = self.desktop.back.take() {
            if let Some(w) = self.desktop.windows.iter().find(|w| w.id == id) {
                w.restore(&mut self.dock);
            }
            self.desktop.windows.retain(|w| w.id != id);
            self.keep_middle();
            ctx.send_viewport_cmd(Cmd::Focus);
        }
        let existing: Vec<_> = self
            .desktop
            .windows
            .iter()
            .filter_map(|w| Some((w.id, active(&self.dock, w.surface)?)))
            .collect();
        self.drops.retain_hosts(|host| existing.iter().any(|(id, _)| *id == host));
        if let Some((tab, group)) = self.desktop.pending.take()
            && self.dock.find_tab(&tab).is_some()
        {
            self.desktop.serial += 1;
            let id = ViewportId::from_hash_of(("editor", self.desktop.serial));
            self.show_desktop(ctx, id, tab, Some(group));
        }
        for (id, tab) in existing {
            self.show_desktop(ctx, id, tab, None);
        }
    }

    fn show_desktop(&mut self, ctx: &Context, id: ViewportId, tab: Tab, request: Option<bool>) {
        let name = self
            .doc_tabs
            .get(&tab)
            .map(|l| format!("{}{} — Moonglow", l.name, if l.modified { " *" } else { "" }))
            .unwrap_or_else(|| "Moonglow".into());
        let builder = egui::ViewportBuilder::default()
            .with_title(name)
            .with_inner_size([960., 700.])
            .with_min_inner_size([360., 240.]);
        // Non-graphical hosts (the UI harness) have no wgpu painter.
        let painted = (request.is_some() && self.viewport.is_some())
            .then(|| Arc::new(AtomicBool::new(false)));
        let mut entered = false;
        let mut accepted = false;
        let blocked = self.desktop.project_prompt
            || self.busy()
            || !self.side_closing.is_empty()
            || widgets::dialog_open(ctx)
            || self.desktop.local.is_some_and(|owner| owner != id);
        // egui expects a callback even if native window creation failed.
        // Only handle failures before the callback. A panic in the editor
        // must still take the application's ordinary recovery path.
        if !ctx.embed_viewports() {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                ctx.show_viewport_immediate(id, builder, |ui, class| {
                    entered = true;
                    if class != egui::ViewportClass::Immediate {
                        return;
                    }
                    accepted = true;
                    if request.is_some() {
                        if let Some(signal) = &painted {
                            ui.centered_and_justified(|ui| ui.spinner());
                            ui.painter().add(egui_wgpu::Callback::new_paint_callback(
                                ui.max_rect(),
                                FirstPaint(signal.clone()),
                            ));
                        }
                        return;
                    }
                    if let Some(w) = self.desktop.windows.iter().find(|w| w.id == id).cloned() {
                        self.desktop_ui(ui, &w, blocked);
                    }
                });
            }));
            if let Err(err) = result
                && entered
            {
                std::panic::resume_unwind(err);
            }
        }
        if accepted && let Some(group) = request {
            accepted = false;
            if painted.as_ref().is_none_or(|signal| signal.load(Ordering::Relaxed))
                && let Some(w) = Window::take(&mut self.dock, id, &tab, group)
            {
                self.desktop.windows.push(w);
                self.keep_middle();
                self.desktop.focus = Some(id);
                accepted = true;
            }
            ctx.request_repaint();
        }
        if !accepted {
            if let Some(w) = self.desktop.windows.iter().find(|w| w.id == id) {
                w.restore(&mut self.dock);
            }
            self.log.error(
                "Could not open a desktop window. The editor is still in the main window."
                    .to_owned(),
            );
            ctx.request_repaint();
        }
    }

    fn desktop_ui(&mut self, ui: &mut Ui, w: &Window, blocked: bool) {
        let ctx = ui.ctx().clone();
        let s = w.surface;
        let focused = ui.input(|i| i.focused);
        if self.desktop.focus == Some(w.id) {
            self.desktop.focus = None;
            ctx.send_viewport_cmd(Cmd::Minimized(false));
            ctx.send_viewport_cmd(Cmd::Focus);
        }
        if ui.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(Cmd::CancelClose);
            if !blocked {
                let tabs = self
                    .dock
                    .iter_all_tabs()
                    .filter(|(p, _)| p.surface == s)
                    .map(|(_, t)| t.clone())
                    .collect();
                self.desktop.return_focus = Some(w.id);
                self.actions.push(Action::CloseTabs(tabs));
            }
        }
        widgets::dialogs_begin(&ctx);
        let question = self.closing_host() == Some(w.id);
        let returning = self.desktop.project_prompt && self.desktop.return_focus == Some(w.id);
        if (question || returning) && self.desktop.before_question.is_none() {
            let focus = ctx.memory(|m| m.focused()).or_else(|| match active(&self.dock, s)? {
                Tab::Script(key) => Some(crate::script_view::editor_id(key)),
                _ => None,
            });
            self.desktop.before_question = focus.map(|id| (w.id, id));
        }
        let fallback = self.desktop.project_host == Some(w.id) && focused;
        if blocked && !question && !fallback {
            ui.input_mut(|i| i.events.clear());
            ui.disable();
            if focused {
                ctx.send_viewport_cmd_to(
                    self.closing_host().or(self.desktop.local).unwrap_or(ViewportId::ROOT),
                    Cmd::Focus,
                );
            }
        }
        widgets::routed_paste_arrives(&ctx, focused && !blocked);
        let mut input = self.desktop.inputs.remove(&w.id).unwrap_or_default();
        input.exchange(self);
        let bars = std::mem::replace(&mut self.pointer_on_bars, false);
        let pressed = self.pressed_side_tab.take();
        let front = active(&self.dock, s);
        if focused
            && !blocked
            && let Some(t) = &front
        {
            activate(&mut self.dock, t);
            self.update_area_target();
        }
        let keys = std::mem::replace(&mut self.keys_tab, front);
        self.desktop.drawing = true;
        let was = std::mem::replace(&mut self.desktop.input_blocked, blocked);
        if !focused && ctx.dragged_id().is_some() {
            ctx.stop_dragging();
        }

        if focused && !blocked {
            widgets::text_menus_begin(&ctx);
            widgets::pastes_begin(&ctx);
            widgets::text_begin(&ctx);
            widgets::clipboard_keys(&ctx);
            widgets::plain_pastes(&ctx);
            crate::script_view::undo_target(self, &ctx);
            self.shortcuts(ui);
        }
        self.undo_keys = None;
        self.undo_under_pointer = None;
        if !focused
            || self.actions.iter().any(project_action)
            || ui.input(|i| i.viewport().close_requested())
        {
            widgets::leave_text(&ctx);
        }
        let buttons = std::mem::take(&mut self.tab_buttons);
        let rects = std::mem::take(&mut self.tab_rects);
        let dragged = self.dragged_tab.take();
        ui.spacing_mut().window_margin = egui::Margin::ZERO;
        let mut dock = std::mem::replace(&mut self.dock, DockState::new(vec![]));
        DockArea::new(&mut dock)
            .tab_context_menus(false)
            .id(w.id.0)
            .style(mg_uikit::dock::doc_tabs_style(ui))
            .show_close_buttons(false)
            .show_leaf_close_all_buttons(false)
            .show_leaf_collapse_buttons(false)
            .secondary_button_on_modifier(false)
            .show_inside(ui, &mut tabs::Viewer { app: self });
        self.dock = dock;
        self.doc_tab_parts(ui);
        if focused && !blocked {
            self.note_worked(&ctx);
        }
        // A native drag can reach an unfocused editor. Use this window's
        // visible tab labels before restoring the main window's rectangles.
        let drop_host = crate::transfer::drops::ui(self, &ctx, blocked);
        let dropped = drop_host == Some(w.id);
        self.tab_buttons = buttons;
        self.tab_rects = rects;
        self.dragged_tab = dragged;
        self.pressed_side_tab = pressed;
        self.pointer_on_bars = bars;
        input.exchange(self);
        self.desktop.inputs.insert(w.id, input);
        self.keys_tab = keys;
        self.desktop.input_blocked = was;
        self.desktop.drawing = false;
        if fallback {
            self.desktop.project_drawn = true;
            crate::wizards::project_question(self, ctx.clone());
            if self.side_then.is_some() {
                self.desktop.closing_drawn = true;
                crate::side_doc::closing_window(self, &ctx);
            }
        }
        if question && !self.desktop.closing_drawn {
            self.desktop.closing_drawn = true;
            crate::side_doc::closing_window(self, &ctx);
        }
        if drop_host == Some(ViewportId::ROOT) {
            // The child may still show its chooser this frame. Release
            // its keyboard grab before Import Resources opens in the main window.
            self.desktop.local = None;
            ctx.send_viewport_cmd_to(ViewportId::ROOT, Cmd::Minimized(false));
            ctx.send_viewport_cmd_to(ViewportId::ROOT, Cmd::Focus);
        } else if !blocked
            && (dropped
                || self.desktop.local == Some(w.id)
                || (self.desktop.local.is_none() && focused && !widgets::dialog_open(&ctx)))
            && (dropped || !self.desktop.dialogs_drawn)
        {
            self.editor_dialogs(ui);
            self.desktop.dialogs_drawn = true;
            self.desktop.local = widgets::dialog_drawn(&ctx).then_some(w.id);
        }
        if focused && !blocked {
            widgets::text_menus_end(&ctx);
        }
        widgets::dialogs_end(&ctx);
        if self.closing_host() != Some(w.id)
            && self.confirm_discard.is_none()
            && !self.closing
            && self.side_then.is_none()
            && let Some((_, widget)) =
                self.desktop.before_question.take_if(|(owner, _)| *owner == w.id)
            && self.side_closing.is_empty()
            && w.valid(&self.dock)
        {
            ctx.memory_mut(|m| m.request_focus(widget));
            ctx.request_repaint();
        }
        if self.desktop.back.is_some() || !self.actions.is_empty() {
            ctx.request_repaint_of(ViewportId::ROOT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_dock::NodeIndex;
    use mg_core::ResType;
    use mg_resman::ResKey;

    fn inventory() -> Vec<Tab> {
        let key = ResKey::parse("editor", ResType::NSS).unwrap();
        let area = key.resref;
        let path = mg_edit::GffPath::root().item("WaypointList", 1);
        vec![
            Tab::ModuleProperties,
            Tab::Script(key),
            Tab::Nui(key),
            Tab::NuiSource(key),
            Tab::Gff(key),
            Tab::Factions,
            Tab::Journal,
            Tab::TalkTable,
            Tab::Hak(1),
            Tab::Table(2),
            Tab::Tileset(3),
            Tab::Dialog(key),
            Tab::Resource(key),
            Tab::ResourceCopy { key, layer: "two".into() },
            Tab::Model(key),
            Tab::ModelCopy { key, layer: "two".into() },
            Tab::InstanceModel { area, path: path.clone() },
            Tab::Blueprint(key),
            Tab::Blueprints(vec![key]),
            Tab::Area(area),
            Tab::AreaProperties(area),
            Tab::AreasProperties(vec![area]),
            Tab::Instance { area, path: path.clone() },
            Tab::Instances { objects: vec![(area, path)].into() },
            Tab::Manual,
            Tab::References,
            Tab::AdvancedSearch,
            Tab::PlaceableGallery,
            Tab::Options,
            Tab::Plugins,
            Tab::AreasTogether,
            Tab::Tile { tileset: area, tile: 3 },
            Tab::PluginPanel { plugin: "p".into(), panel: "p1".into() },
        ]
    }

    #[test]
    fn every_editor_has_one_owner_and_returns_to_its_slot() {
        let tabs = inventory();
        assert_eq!(tabs.len(), 33);
        for t in tabs {
            let original = vec![Tab::Welcome, t.clone(), Tab::NoArea];
            let mut dock = DockState::new(original.clone());
            let id = ViewportId::from_hash_of("editor");
            let w = Window::take(&mut dock, id, &t, false).unwrap();
            assert_eq!(dock.iter_all_tabs().filter(|(_, tab)| **tab == t).count(), 1);
            assert_eq!(host(&dock, dock.find_tab(&t).unwrap().surface), Some(id));
            assert_eq!(active(&dock, w.surface), Some(t.clone()));
            assert!(Window::take(&mut dock, id, &Tab::Welcome, false).is_none());
            assert!(Window::take(&mut dock, id, &Tab::NoArea, false).is_none());
            w.restore(&mut dock);
            assert_eq!(dock.iter_all_tabs().map(|(_, t)| t.clone()).collect::<Vec<_>>(), original);
            assert_eq!(active(&dock, SurfaceIndex::main()), Some(t));
        }
    }

    #[test]
    fn moving_a_split_floating_window_retains_order_ratio_and_active_tab() {
        let mut dock = DockState::new(vec![Tab::Welcome]);
        let s = dock.add_window(vec![Tab::Options, Tab::Manual]);
        dock[s].split_right(NodeIndex::root(), 0.38, vec![Tab::References, Tab::AdvancedSearch]);
        activate(&mut dock, &Tab::AdvancedSearch);
        let w = Window::take(&mut dock, ViewportId::from_hash_of(9), &Tab::Manual, true).unwrap();
        for back in [false, true] {
            if back {
                w.restore(&mut dock);
            }
            assert_eq!(host(&dock, s), (!back).then_some(w.id));
            assert!(
                matches!(&dock[s][NodeIndex::root()],egui_dock::Node::Horizontal(n) if n.fraction==0.38)
            );
            assert_eq!(active(&dock, s), Some(Tab::AdvancedSearch));
            assert_eq!(
                dock.iter_all_tabs().map(|(_, t)| t.clone()).collect::<Vec<_>>(),
                vec![Tab::Welcome, Tab::Options, Tab::Manual, Tab::References, Tab::AdvancedSearch]
            );
        }
    }

    #[test]
    fn designer_takes_its_source_but_source_can_travel_alone() {
        let key = ResKey::parse("editor", ResType::JUI).unwrap();
        let (design, source) = (Tab::Nui(key), Tab::NuiSource(key));
        for (t, count) in [(&design, 2), (&source, 1)] {
            let mut dock = DockState::new(vec![Tab::Manual, design.clone()]);
            dock.main_surface_mut().split_right(NodeIndex::root(), 0.4, vec![source.clone()]);
            let w = Window::take(&mut dock, ViewportId::from_hash_of(7), t, false).unwrap();
            assert_eq!(dock.iter_all_tabs().filter(|(p, _)| p.surface == w.surface).count(), count);
            assert_eq!(dock.iter_all_tabs().count(), 3);
            let check = |tree: &Tree<Tab>| {
                assert!(matches!(&tree[NodeIndex::root()],Node::Horizontal(n) if n.fraction==0.4))
            };
            if count == 2 {
                check(&dock[w.surface]);
            }
            let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
            app.dock = dock.clone();
            app.desktop.windows.push(w.clone());
            check(app.in_app_dock().main_surface());
            w.restore(&mut dock);
            check(dock.main_surface());
            assert!(dock.iter_all_tabs().all(|(p, _)| p.surface.is_main()));
            assert_eq!(dock.iter_all_tabs().count(), 3);
        }
    }

    #[test]
    fn slot_reuse_does_not_adopt_a_replacement_window() {
        let mut dock = DockState::new(vec![Tab::Manual]);
        let old =
            Window::take(&mut dock, ViewportId::from_hash_of(1), &Tab::Manual, false).unwrap();
        dock.remove_surface(old.surface);
        let s = dock.add_window(vec![Tab::Options]);
        assert_eq!(s, old.surface);
        assert!(!old.valid(&dock));
        old.restore(&mut dock);
        assert_eq!(dock.find_tab(&Tab::Options).unwrap().surface, s);
    }

    #[test]
    fn embedded_backend_retains_original_tab_and_history() {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.dock = DockState::new(vec![Tab::Manual, Tab::Options]);
        let ctx = Context::default();
        ctx.set_embed_viewports(true);
        app.move_to_desktop(Tab::Manual, false);
        app.desktop_frame(&ctx);
        assert!(!app.has_desktop());
        assert_eq!(app.dock.find_tab(&Tab::Manual).unwrap().tab.0, 0);
        assert_eq!(app.dock.iter_all_tabs().count(), 2);
    }

    #[test]
    fn unavailable_native_window_does_not_extract_the_source() {
        std::thread::spawn(|| {
            let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
            app.dock = DockState::new(vec![Tab::Manual, Tab::Options]);
            let ctx = Context::default();
            ctx.set_embed_viewports(false);
            Context::set_immediate_viewport_renderer(|_, _| {});
            app.move_to_desktop(Tab::Manual, true);
            ctx.run_ui(Default::default(), |ui| app.desktop_frame(ui.ctx())).textures_delta.clear();
            assert!(!app.has_desktop());
            assert_eq!(app.dock.iter_all_tabs().count(), 2);
            assert!(app.dock.find_tab(&Tab::Manual).unwrap().surface.is_main());
            assert_eq!(app.dock.find_tab(&Tab::Options).unwrap().tab.0, 1);
        })
        .join()
        .unwrap();
    }

    #[test]
    fn options_draft_survives_switching_windows_and_recovery() {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.run(Action::OptionsDialog);
        app.dock = DockState::new(vec![Tab::Options, Tab::Manual]);
        let id = ViewportId::from_hash_of("options");
        let w = Window::take(&mut app.dock, id, &Tab::Options, false).unwrap();
        app.desktop.windows.push(w);
        let old = app.settings.area_names;
        app.options.as_mut().unwrap().area_names = !old;
        activate(&mut app.dock, &Tab::Manual);
        app.run(Action::OpenTab(Tab::Options));
        assert_eq!(app.desktop.focus, Some(id));
        assert_eq!(app.front_tab(), Some(Tab::Options));
        app.bring_back(&Context::default());
        assert!(!app.has_desktop());
        assert_eq!(app.options.as_ref().unwrap().area_names, !old);
        assert_eq!(app.settings.area_names, old);
        let draft = app.options.take().unwrap();
        app.run(Action::ApplyOptions(Box::new(draft)));
        assert_eq!(app.settings.area_names, !old);
    }

    #[test]
    fn table_and_parent_in_separate_hosts_survive_a_failed_archive_write() {
        use mg_module::hak_edit::{Hak, Source};
        let dir = mg_testkit::scratch_dir("native-archive-retry");
        let path = dir.join("items.hak");
        let key = ResKey::parse("prices", ResType::TWODA).unwrap();
        let mut hak = Hak::new();
        let data = b"2DA V2.0\r\n\r\n   Label Cost\r\n0  Bread 1\r\n";
        hak.add_sources(vec![(key, Source::Bytes(data.to_vec().into()))]).unwrap();
        hak.save(Some(&path)).unwrap();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let parent = crate::hak_view::open_at(&mut app, &path).unwrap();
        let table = crate::table_view::open_in_hak(&mut app, parent, key).unwrap();
        let archive = Tab::Hak(parent);
        app.dock = DockState::new(vec![archive.clone(), Tab::Table(table)]);
        for t in [&archive, &Tab::Table(table)] {
            let w = Window::take(&mut app.dock, ViewportId::from_hash_of(t), t, false).unwrap();
            app.desktop.windows.push(w);
        }
        app.tables[0].edit.set(0, 1, Some("9".into())).unwrap();
        assert_eq!(app.save_side_docs(), Some(vec![parent]));
        assert!(!app.tables[0].edit.is_dirty());
        assert!(app.haks[0].hak.is_dirty());
        // A file cannot be the destination directory, even when run as root.
        app.haks[0].hak.path = Some(path.join("invalid.hak"));
        crate::hak_view::save_then(&mut app, parent, false, crate::hak_view::Then::Stay);
        assert!(app.failed_saving(&archive).is_some());
        assert!(app.desktop_of(&archive).is_some());
        assert!(app.desktop_of(&Tab::Table(table)).is_some());
        app.haks[0].hak.path = Some(path.clone());
        crate::hak_view::save_then(&mut app, parent, false, crate::hak_view::Then::Stay);
        assert!(app.failed_saving(&archive).is_none());
        let bytes = Hak::open(&path).unwrap().data(key).unwrap();
        let saved = mg_2da::TwoDa::parse(&bytes, mg_core::Codepage::default()).unwrap();
        assert_eq!(saved.get(0, "Cost"), Some("9"));
    }

    #[test]
    fn a_source_opened_while_detached_keeps_its_live_split_on_return() {
        let key = ResKey::parse("editor", ResType::JUI).unwrap();
        let design = Tab::Nui(key);
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.dock = DockState::new(vec![Tab::Manual, design.clone()]);
        let w = Window::take(&mut app.dock, ViewportId::from_hash_of("design"), &design, false)
            .unwrap();
        let s = w.surface;
        app.desktop.windows.push(w);
        app.run(Action::NuiSource(key, true));
        let Node::Horizontal(columns) = &mut app.dock[s][NodeIndex::root()] else {
            panic!("source not split")
        };
        columns.fraction = 0.67;
        let check = |dock: &DockState<Tab>| {
            let tree = dock.main_surface();
            assert!(matches!(&tree[NodeIndex::root()], Node::Horizontal(n) if n.fraction == 0.67));
            assert_eq!(
                dock.find_tab(&design).unwrap().node,
                dock.find_tab(&Tab::Manual).unwrap().node
            );
            assert_ne!(
                dock.find_tab(&design).unwrap().node,
                dock.find_tab(&Tab::NuiSource(key)).unwrap().node
            );
        };
        check(&app.in_app_dock());
        app.bring_back(&Context::default());
        check(&app.dock);
    }
}
