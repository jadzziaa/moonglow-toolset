//! The NUI Creator canvas and its offscreen frame. The CLI and editor use
//! the same controls, layout, skin, bindings and font measurements.

use egui::Ui;
#[cfg(test)]
use mg_nui::Binding;
use mg_nui::Settings;
use serde_json::{Value, json};

pub mod design;
pub mod draw;
pub mod form;
mod headless;
mod interaction;
pub mod layouts;
mod preview;
pub mod skin;
pub mod structure;

pub use headless::{Area, Element, Error, Layout, Look, Options, Picture, Window, layout, render};
pub use interaction::Resize;
pub use preview::{canvas, string};

/// What the canvas worked out anew rather than took as kept (the tests').
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Walks {
    /// The variant edited, put together in its window.
    pub contexts: usize,
    /// A long chart's series walked (a line's fingerprint, columns' least
    /// and most).
    pub series: usize,
}

/// Return the generation only for a pass that can reuse the previous layout.
pub fn trusted(ctx: &egui::Context, state: &Canvas) -> Option<u64> {
    (state.proven_in == Some(ctx.cumulative_pass_nr_for(egui::ViewportId::ROOT)))
        .then_some(state.window_gen)
}

/// Shared editor and CLI message for a JSON value that is not a JUI object.
pub const NOT_A_WINDOW: &str = "A window is a JSON object ({ … }): this text is not one";

/// The states the canvas shows the chosen control in.
pub const STATES: [&str; 5] = ["Follow pointer", "Normal", "Hover", "Pressed", "Disabled"];

pub fn array_position(path: &str) -> Option<(String, usize, bool)> {
    let cell = path.ends_with("/0") && path.rsplit('/').nth(2) == Some("row_template");
    let path = if cell { path.strip_suffix("/0")? } else { path };
    let (parent, index) = path.rsplit_once('/')?;
    if !parent.ends_with("/children") && !parent.ends_with("/row_template") {
        return None;
    }
    Some((parent.into(), index.parse().ok()?, cell))
}

/// IDs for a copy going into `document`: one it already has is kept unless
/// the document uses it (a paste into another window keeps its handlers' names).
pub fn assign_ids(node: &mut Value, document: &Value) {
    fn ids(v: &Value, set: &mut std::collections::BTreeSet<String>) {
        match v {
            Value::Object(o) => {
                if let Some(id) = o.get("id").and_then(Value::as_str) {
                    set.insert(id.into());
                }
                for v in o.values() {
                    ids(v, set);
                }
            }
            Value::Array(a) => {
                for v in a {
                    ids(v, set);
                }
            }
            _ => {}
        }
    }
    fn assign(v: &mut Value, set: &mut std::collections::BTreeSet<String>) {
        match v {
            Value::Object(o) => {
                let own = o.get("id").and_then(Value::as_str).filter(|id| !set.contains(*id));
                if let Some(id) = own {
                    set.insert(id.to_owned());
                } else if let Some(ty) = o.get("type").and_then(Value::as_str) {
                    let mut i = 1;
                    while set.contains(&format!("{ty}_{i}")) {
                        i += 1;
                    }
                    let id = format!("{ty}_{i}");
                    set.insert(id.clone());
                    o.insert("id".into(), id.into());
                }
                for v in o.values_mut() {
                    assign(v, set);
                }
            }
            Value::Array(a) => {
                for v in a {
                    assign(v, set);
                }
            }
            _ => {}
        }
    }
    let mut used = std::collections::BTreeSet::new();
    ids(document, &mut used);
    assign(node, &mut used);
}

pub fn resolved<'a>(v: &'a Value, s: &'a Settings) -> &'a Value {
    v.get("bind").and_then(Value::as_str).and_then(|b| s.bindings.get(b)).map_or(v, |b| &b.value)
}

impl Canvas {
    /// A pending drag changes the picture before it changes the document.
    pub fn gesture_in_progress(&self) -> bool {
        self.resizing() || self.draw_drag.is_some() || self.window_move.is_some()
    }

    pub fn resizing(&self) -> bool {
        self.resize.is_some()
    }

    pub fn edit_variant(&mut self, view: Option<String>) {
        self.edit_view = view;
        self.selected = "/root".into();
        self.selected_many.clear();
        self.runtime = None;
        self.preview_interactive = false;
    }

    /// The document whose pictures and strings the canvas will draw.
    pub fn asset_source<'a>(
        &'a mut self,
        generation: Option<u64>,
        v: &'a Value,
        s: &'a Settings,
    ) -> (&'a Value, &'a Settings, Option<u64>) {
        if self.preview_interactive
            && let Some(r) = &mut self.runtime
            && r.matches(generation, v, s)
        {
            return (&r.doc, &r.settings, Some(r.revision));
        }
        (v, s, None)
    }

    /// Interact turned on or off (the header's toggle, the canvas's row's
    /// before M4's U18): a new simulation, from the start.
    pub fn interact(&mut self, on: bool) {
        if on != self.preview_interactive {
            self.preview_interactive = on;
            self.runtime = None;
            self.resize = None;
            self.forget_scrolls();
        }
    }

    /// Reset (the header's): the simulation's controls back to their
    /// initial values, in Interact.
    pub fn reset(&mut self) {
        if self.preview_interactive {
            self.runtime = None;
            self.forget_scrolls();
        }
    }

    fn guides(&self) -> bool {
        !self.preview_clean
    }

    /// Every list, group and text block of the canvas back at its start
    /// (a new simulation, Interact turned on or off, Reset). The five
    /// were cleared by hand in three places.
    fn forget_scrolls(&mut self) {
        for kept in [
            &mut self.list_scroll,
            &mut self.group_scroll_x,
            &mut self.group_scroll_y,
            &mut self.text_scroll_x,
            &mut self.text_scroll_y,
        ] {
            kept.clear();
        }
    }
}

/// The canvas keeps its layout and interaction state across editor frames.
#[derive(Default)]
pub struct Canvas {
    /// The control selected, as a JSON pointer into the window (or into the
    /// variant edited in its place); empty for none, `/root` for the root.
    pub selected: String,
    /// The canvas's zoom (0: Fit).
    pub zoom: f32,
    /// The GUI scale the canvas shows the window at, as the client's UI
    /// Scale option (0: not set yet, taken as 1).
    pub preview_scale: f32,
    /// The state the canvas shows the selected control in: 0 follows the
    /// pointer, then normal, hover, pressed and disabled.
    pub preview_state: usize,
    /// The states controls are drawn in off the screen (`mg nui render
    /// --state`), counted as `preview_state` is, by ID (`None`: all but
    /// those given by ID).
    still_states: std::collections::BTreeMap<Option<String>, usize>,
    /// The states of controls of a list's rows off the screen, one row's
    /// (`--state STATE:ID@ROW`), by ID and row: over `still_states`.
    still_row_states: std::collections::BTreeMap<(String, usize), usize>,
    /// Resources: under the canvas's toolbar, where each picture and font
    /// came from and what was not found.
    pub preview_info: bool,
    /// The canvas shows the window alone, without the editor's guides.
    pub preview_clean: bool,
    /// Interact: the canvas's controls take values, in `runtime`.
    pub preview_interactive: bool,
    /// Where the canvas drew the window last frame.
    pub preview_rect: Option<egui::Rect>,
    /// The preview session while Interact is on: the values its controls
    /// were given, none of them the module's.
    runtime: Option<interaction::Session>,
    /// A control or the window being sized on the canvas, until release.
    resize: Option<interaction::Resize>,
    /// How far each list, group and text block of the canvas is scrolled,
    /// by path.
    list_scroll: std::collections::BTreeMap<String, f32>,
    group_scroll_x: std::collections::BTreeMap<String, f32>,
    group_scroll_y: std::collections::BTreeMap<String, f32>,
    text_scroll_x: std::collections::BTreeMap<String, f32>,
    text_scroll_y: std::collections::BTreeMap<String, f32>,
    /// The controls selected together, by path; `selected` is among them.
    pub selected_many: std::collections::BTreeSet<String>,
    /// A draw layer chosen in Layers: its control's path and its index.
    pub draw_item: Option<(String, usize)>,
    /// A draw layer being moved or sized on the canvas, until release.
    draw_drag: Option<draw::CanvasDrag>,
    /// A control dropped on another this frame: moved once the tree is drawn.
    pub move_pending: Option<(structure::Drag, String, structure::Position)>,
    /// The swap layout variant edited in the window's place, if one is.
    pub edit_view: Option<String>,
    /// A swap layout just added, by its path, until its ID is noted in the
    /// settings.
    pub new_swap_slot: Option<String>,
    /// The window itself as last parsed: what Layers shows while a variant
    /// is edited in its place.
    pub main_doc: Option<Value>,
    /// The canvas shows the window on a screen of `screen_size`.
    pub screen_preview: bool,
    pub screen_size: egui::Vec2,
    /// The window being moved on that screen, until release.
    window_move: Option<interaction::WindowMove>,
    /// Revision shared by layout, chart and resource caches. The editor
    /// assigns numbers from one counter across all open windows so two
    /// windows cannot share a cached result by accident.
    pub window_gen: u64,
    /// The pass in which the editor last proved that the window was unchanged.
    /// Only that pass can reuse cached results ([`trusted`]).
    pub proven_in: Option<u64>,
    measured: Option<((u64, u32, u32), preview::Measured)>,
    /// The variant edited, shown inside its window as last put together
    /// (`layouts::Context`), kept under the window's generation and lent
    /// to the canvas.
    context: Option<layouts::Context>,
    /// How many times the canvas put the variant's window together, and
    /// walked a long chart's series (the tests').
    pub walks: Walks,
    /// How many passes drew with the layout kept from the one before (the
    /// tests').
    pub carried: usize,
}

impl std::fmt::Debug for Canvas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Canvas")
            .field("selected", &self.selected)
            .field("window_gen", &self.window_gen)
            .finish_non_exhaustive()
    }
}
