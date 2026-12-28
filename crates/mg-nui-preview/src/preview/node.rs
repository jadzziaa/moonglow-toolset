//! One control on the canvas: what every kind shares (its place, the
//! pointer, its state and tint), and the kind's own drawing after that.
use super::*;

pub(super) struct Renderer<'a> {
    pub(super) s: &'a Settings,
    pub(super) assets: &'a skin::Assets,
    /// Points to the canvas's pixels: the UI scale times the zoom.
    pub(super) scale: f32,
    /// The game's UI scale.
    pub(super) ui_scale: f32,
    pub(super) state: &'a mut Canvas,
    pub(super) dropped: &'a mut Option<(String, &'static str)>,
    pub(super) unsupported: &'a mut BTreeSet<String>,
    pub(super) window_font: &'a str,
    pub(super) changes: &'a mut Vec<interaction::Change>,
    pub(super) row_values: &'a std::collections::BTreeMap<(String, usize), Value>,
    pub(super) selected_bounds: &'a mut Option<Rect>,
    pub(super) ancestor_disabled: bool,
    pub(super) context_prefix: Option<&'a str>,
    /// The window's revision (its generation, and Interact's session's
    /// stamp where that is what is drawn), where it is known not to have
    /// changed since the last pass: what is worked out of it alone (a long
    /// chart's series) is kept under it.
    pub(super) revision: Option<(u64, Option<u64>)>,
    /// A row of a column with a control of its own width after it: the
    /// row's path, and the right edge its last button without a width
    /// stretches to (`Renderer::children`).
    pub(super) reach: Option<(String, f32)>,
    /// The controls' natural sizes worked out in this pass.
    pub(super) naturals: Naturals,
}

/// A control being drawn: where, in which state and with what. The kinds'
/// own drawing (`Renderer::button`, `list`...) starts from this.
pub(super) struct Control<'a> {
    pub s: &'a Settings,
    pub a: &'a skin::Assets,
    pub scale: f32,
    pub node: &'a Value,
    pub ty: &'a str,
    /// The control's place in the window being edited, and in what is shown
    /// (the two differ where a variant is shown inside its window).
    pub path: &'a str,
    pub source_path: &'a str,
    pub row: Option<usize>,
    pub depth: usize,
    /// Inside the control's padding.
    pub body: Rect,
    pub p: Painter,
    pub response: egui::Response,
    /// The entries of Options and Tabs.
    pub choices: Vec<Rect>,
    pub editable: bool,
    pub disabled: bool,
    /// A simulation takes input for it.
    pub interactive: bool,
    pub state_key: &'static str,
    pub tint: Color32,
    pub fg: Color32,
    pub font: &'a str,
    /// What the control's input makes of its value (`Some(None)`: a click).
    pub changed: Option<Option<Value>>,
    /// The client's own correction of a value, not an input.
    pub normalization: bool,
}

impl Control<'_> {
    pub(super) fn label(&self, r: Rect, content: &str, align: Align2, wrap: bool) {
        text(
            &self.p,
            self.a,
            r,
            content,
            TextStyle { font: self.font, scale: self.scale, color: self.fg, align, wrap },
        );
    }

    pub(super) fn frame(&self, section: &str, r: Rect) {
        let (a, p, scale, tint) = (self.a, &self.p, self.scale, self.tint);
        let state_key = self.state_key;
        if !a.paint(p, &format!("{section}.{state_key}"), r, scale, true, tint) {
            // (No skin: the state still shows, a lit edge under the
            // pointer and a darker gold while pressed.)
            let (fill, edge) = match state_key {
                "hover" => (Color32::BLACK, Color32::from_rgb(230, 200, 140)),
                "active" => (Color32::from_rgb(60, 45, 20), GOLD),
                _ => (Color32::BLACK, GOLD),
            };
            p.rect_filled(r, 0, fill);
            p.rect_stroke(r, 0, Stroke::new(scale, edge * tint), StrokeKind::Inside);
        }
    }

    pub(super) fn props(&self) -> Props<'_> {
        Props { node: self.node, s: self.s, row: self.row }
    }
}

/// A scrollbar as the pointer finds it: its strip along `axis` (end
/// buttons and track), an end button's length at each end of it, and how
/// far its view scrolls at most.
pub(super) struct Bar {
    pub strip: Rect,
    pub axis: usize,
    pub button: f32,
    pub max: f32,
}

/// The frames a second the client is taken to draw at, for how fast an
/// end button held scrolls ([`end_button_scroll`]): its scrolling is by
/// the frame, so it is as fast as the client draws (60 where it waits on
/// a 60 Hz display).
const CLIENT_FPS: f32 = 60.0;

/// How far an end button held for `seconds` scrolls a bar whose strip is
/// `length` long: 1% of the length a frame of the client's, for a list's,
/// a group's and a text's alike (Nuklear's repeating end buttons:
/// `reading_scrollbar_end_buttons` in `client_render.rs`, where a group
/// 150, 300 and 600 high scrolled 1, 2 and 5 pixels a frame down, 2, 3 and
/// 6 up, the client keeping whole pixels, and a list a row at a time).
/// A click shorter than a frame scrolls nothing in the client.
pub(super) fn end_button_scroll(length: f32, seconds: f32) -> f32 {
    0.01 * length * CLIENT_FPS * seconds
}

/// How far a view is scrolled after this frame's input, from `offset`:
/// the wheel over `over` (the control), an end button of the bar held
/// ([`end_button_scroll`] for the frame's time, the window drawn again
/// while it is held), and a click or a drag on its track, which goes from
/// the view's start to its end between the two buttons. In the canvas's
/// pixels, as `offset` is: what is kept between frames is kept in points
/// (`offset / scale`), so that a change of zoom or of the UI scale leaves
/// the view where it was. A group's bars, a list's and a text's all
/// scroll by this (each had its own copy, and the list's kept pixels: at
/// 200% a list scrolled to row 30 showed row 15; a click on an end button
/// scrolled a group 20 points, a text a line and a list to the track's
/// end).
pub(super) fn scroll_by(
    ui: &Ui,
    response: &egui::Response,
    over: Rect,
    bar: &Bar,
    offset: f32,
) -> f32 {
    let Bar { strip, axis, button, max } = *bar;
    let mut offset = offset;
    if ui.rect_contains_pointer(over) {
        offset -= ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta[axis]));
    }
    let (start, end) = (strip.min[axis] + button, strip.max[axis] - button);
    let on_button = |p: egui::Pos2| p[axis] < start || p[axis] > end;
    // (Where the press began: a drag begun on the track that runs over a
    // button still drags the track, and a press begun on a button scrolls
    // until it is let go, wherever the pointer goes.)
    let origin = ui.input(|i| i.pointer.press_origin());
    if response.is_pointer_button_down_on()
        && let Some(from) = origin.filter(|&p| on_button(p))
    {
        let seconds = ui.input(|i| i.stable_dt).min(0.1);
        let by = end_button_scroll(strip.size()[axis], seconds);
        offset += if from[axis] < start { -by } else { by };
        ui.ctx().request_repaint();
    } else if let Some(pointer) = response.interact_pointer_pos()
        && (response.dragged() || (response.clicked() && !on_button(pointer)))
    {
        offset = ((pointer[axis] - start) / (end - start).max(1.0)).clamp(0.0, 1.0) * max;
    }
    offset.clamp(0.0, max)
}

/// The skin's name for how a control looks now: `mode` is 2 under the
/// pointer and 3 while pressed.
fn look(disabled: bool, mode: usize, encouraged: bool) -> &'static str {
    if disabled {
        "normal"
    } else {
        match mode {
            2 => "hover",
            3 => "active",
            // An encouraged control breathes between its normal and hover
            // looks (NWN EE 8193.37, np_misc); a still preview shows the peak.
            _ if encouraged => "hover",
            _ => "normal",
        }
    }
}

/// The skin's key of a section's text color in a look (`button.text_hover`),
/// named without a string made for each control drawn.
fn text_color(section: &'static str, look: &'static str) -> &'static str {
    macro_rules! keys {
        ($($s:literal)*) => {
            match (section, look) {
                $(($s, "hover") => concat!($s, ".text_hover"),
                ($s, "active") => concat!($s, ".text_active"),)*
                $(($s, _) => concat!($s, ".text_normal"),)*
                _ => "text.text_normal",
            }
        };
    }
    keys!("button" "selectable" "checkbox" "edit" "combo" "text")
}

/// The skin's section that colors a kind's text.
fn text_section(ty: &str) -> &'static str {
    match ty {
        "button" | "button_image" => "button",
        "button_select" => "selectable",
        "check" => "checkbox",
        "textedit" => "edit",
        "combo" => "combo",
        _ => "text",
    }
}

impl Renderer<'_> {
    /// A control's size in points on the canvas as the game scales it:
    /// whole pixels at its UI scale, rounded down (NWN EE 8193.37: a row 34
    /// high is 37 at 111%, not 37.7), then zoomed.
    pub(super) fn scaled(&self, size: Vec2) -> Vec2 {
        let ui = if self.ui_scale > 0.0 { self.ui_scale } else { 1.0 };
        // (A hair over, so that a size that is whole in decimals stays so.)
        (size * ui + Vec2::splat(1e-3)).floor() * (self.scale / ui)
    }

    /// A length in points as the game scales it ([`Renderer::scaled`]).
    pub(super) fn px(&self, length: f32) -> f32 {
        self.scaled(vec2(length, 0.0)).x
    }

    /// How much farther out a control's own margin puts it than the
    /// default 2, as the game scales margins: each a whole number of
    /// pixels, rounded down (NWN EE 8193.37 at 111%: margins of 2 and 5
    /// are 2 and 5 pixels, ten buttons 30 high 37 and 43 apart).
    pub(super) fn margin_px(&self, node: &Value, row: Option<usize>) -> f32 {
        let extra = extra_margin(node, self.s, row);
        if extra == 0.0 { 0.0 } else { self.px(2.0 + extra) - self.px(2.0) }
    }

    /// The gap the layout puts between two controls (`child_gap`, the two
    /// default margins between them), each margin whole pixels.
    pub(super) fn gap_px(&self, gap: f32) -> f32 {
        2.0 * self.px(gap / 2.0)
    }

    /// A control's room, margins included, as the game scales it: its size
    /// and each margin whole pixels apart.
    pub(super) fn cell(&self, node: &Value, row: Option<usize>, depth: usize) -> Vec2 {
        let extra = extra_margin(node, self.s, row);
        let core = natural(node, self.s, row, depth, Some(&self.naturals));
        let core = (core - Vec2::splat(2.0 * extra)).max(Vec2::ZERO);
        self.scaled(core) + Vec2::splat(2.0 * self.margin_px(node, row))
    }

    /// A control in the room `outer` its parent gives it: drawn, and noted
    /// where it went when that is asked for (`mg nui layout`), drawn or not.
    pub(super) fn node(
        &mut self,
        ui: &mut Ui,
        node: &Value,
        path: &str,
        outer: Rect,
        row: Option<usize>,
        depth: usize,
    ) {
        let entered = depth <= 32
            && outer.is_finite()
            && self.assets.recording()
            && self.assets.enter(
                path,
                row,
                node,
                outer.shrink(self.margin_px(node, row)),
                ui.clip_rect(),
            );
        self.draw_node(ui, node, path, outer, row, depth);
        self.assets.leave(entered);
    }

    fn draw_node(
        &mut self,
        ui: &mut Ui,
        node: &Value,
        path: &str,
        outer: Rect,
        row: Option<usize>,
        depth: usize,
    ) {
        // (A rectangle that is not finite comes of sizes no window has, such
        // as an aspect of 1e-40.) What can't be seen isn't drawn, unless
        // where it goes is asked for: then it is laid out, its controls with
        // it, and drawn clipped, to nothing.
        if depth > 32
            || !outer.is_finite()
            || !outer.is_positive()
            || (!outer.intersects(ui.clip_rect()) && !self.assets.recording())
        {
            return;
        }
        let source_path = path;
        let mapped = layouts::canvas_path(path, self.context_prefix);
        let editable = mapped.is_some();
        let path = mapped.as_deref().unwrap_or(path);
        let mut local_node;
        let node = if let Some(value) = row.and_then(|r| self.row_values.get(&(path.into(), r))) {
            local_node = node.clone();
            local_node["value"] = value.clone();
            &local_node
        } else {
            node
        };
        let ty = node["type"].as_str().unwrap_or("unknown");
        let s = self.s;
        let scale = self.scale;
        let rect = outer.shrink(self.margin_px(node, row));
        if !rect.is_positive() {
            return;
        }
        let live = self.state.preview_interactive && editable;
        let padding = layout_padding(node, s, row) * scale;
        let body = rect.shrink(padding);
        let choices = if matches!(ty, "options" | "tabbar") {
            choice_rects(
                body,
                val(&node["elements"], s, row).as_array().map_or(0, Vec::len),
                val(&node["direction"], s, row).as_i64() == Some(1),
                ty == "tabbar",
                scale,
            )
        } else {
            Vec::new()
        };
        let painted_bounds = choices.iter().fold(rect, |bounds, item| bounds.union(*item));
        let response = ui.interact(
            if live { painted_bounds } else { rect },
            ui.scope_id().with(("canvas", source_path, row)),
            if !editable {
                Sense::hover()
            } else if !live || matches!(ty, "slider" | "sliderf") {
                Sense::click_and_drag()
            } else {
                Sense::click()
            },
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                true,
                format!(
                    "{} {}{}",
                    if editable { "Canvas" } else { "Context" },
                    design::node_name(node),
                    row.map_or(String::new(), |r| format!(" · row {r}"))
                ),
            )
        });
        if editable {
            self.select_and_drag(ui, node, path, &response, live);
        }
        let selected = editable && self.state.selected == path;
        if selected && self.selected_bounds.is_none() {
            *self.selected_bounds = Some(rect);
        }
        let visible = flag(&node["visible"], s, row, true);
        let parent_disabled = self.ancestor_disabled;
        // (A state asked for off the screen, by the control's ID or for all.
        // Disabled by its ID, what is in it is too, as in the game; all
        // disabled, each is, and one given another state by ID has it.)
        let still = &self.state.still_states;
        let id = node["id"].as_str();
        let in_row = id
            .zip(row)
            .and_then(|(id, r)| self.state.still_row_states.get(&(id.to_owned(), r)).copied());
        let by_id = in_row.or_else(|| id.and_then(|id| still.get(&Some(id.to_owned()))).copied());
        let asked = by_id.or_else(|| still.get(&None).copied());
        let disabled = parent_disabled
            || !flag(&node["enabled"], s, row, true)
            || (!live && selected && self.state.preview_state == 4);
        self.ancestor_disabled = disabled || by_id == Some(4);
        let disabled = disabled || asked == Some(4);
        let mode = if let Some(mode) = asked.filter(|m| *m != 4) {
            mode
        } else if !live && selected && self.state.preview_state > 0 {
            self.state.preview_state
        } else if response.is_pointer_button_down_on() {
            3
        } else if response.hovered() {
            2
        } else {
            1
        };
        let state_key = look(disabled, mode, flag(&node["encouraged"], s, row, false));
        self.assets.record_look(match state_key {
            _ if disabled => "disabled",
            "hover" => "hover",
            "active" => "pressed",
            _ => "normal",
        });
        let tint = if disabled { Color32::from_gray(115) } else { Color32::WHITE };
        let p = ui.painter().with_clip_rect(painted_bounds.intersect(ui.clip_rect()));
        let a = self.assets;
        let default_color = a.color("text.color", Color32::WHITE);
        let text_section = text_section(ty);
        let default_color = a.color(text_color(text_section, state_key), default_color);
        let fg = rgba(val(&node["foreground_color"], s, row), default_color) * tint;
        let font = localized_string(&node["font"], s, row, a);
        let font = if font.is_empty() { self.window_font } else { &font };
        let interactive = live && visible && !disabled;
        let mouse = ui.input(|i| {
            [
                response.contains_pointer(),
                i.pointer.primary_down(),
                i.pointer.secondary_down(),
                i.pointer.middle_down(),
            ]
        });
        let mut c = Control {
            s,
            a,
            scale,
            node,
            ty,
            path,
            source_path,
            row,
            depth,
            body,
            p,
            response,
            choices,
            editable,
            disabled,
            interactive,
            state_key,
            tint,
            fg,
            font,
            changed: None,
            normalization: false,
        };
        // The window's root draws no draw list of its own when it is a group
        // (8193.37-17: a row's and a column's are drawn).
        let drawn = visible && !(source_path == "/root" && ty == "group");
        if drawn {
            draw::paint(ui.painter(), node, body, scale, s, a, row, true, mouse);
        }
        if interactive && c.response.clicked() {
            match ty {
                "button" | "button_image" => c.changed = Some(None),
                // A Toggle button with a literal value stays as it is in the
                // client, on or off (NWN EE 8193.37, np_bsel); a bound one flips.
                "button_select" if node["value"].get("bind").is_none() => {}
                "check" | "button_select" => {
                    c.changed = Some(Some(json!(!flag(&node["value"], s, row, false))))
                }
                _ => {}
            }
        }
        if !visible {
            if self.state.guides() {
                c.p.rect_stroke(rect, 0, Stroke::new(1.0, Color32::DARK_GRAY), StrokeKind::Inside);
                text(
                    &c.p,
                    a,
                    rect,
                    "Hidden",
                    TextStyle {
                        font,
                        scale,
                        color: Color32::GRAY,
                        align: Align2::CENTER_CENTER,
                        wrap: false,
                    },
                );
            }
        } else {
            self.control(ui, &mut c);
        }
        if drawn {
            draw::paint(ui.painter(), node, body, scale, s, a, row, false, mouse);
        }
        self.ancestor_disabled = parent_disabled;
        self.finish(ui, c, rect, selected, live);
    }

    /// After a control is drawn: its input goes to the simulation, and it
    /// gets its outline and tooltip.
    fn finish(&mut self, ui: &mut Ui, c: Control<'_>, rect: Rect, selected: bool, live: bool) {
        let Control { s, a, node, path, row, disabled, .. } = c;
        // The client's own correction of a value (a combo's first entry, a
        // slider's range) is asked for only where the simulation can write
        // it: with no such bind, or no such row of it, it was asked for
        // again every frame, each one saying "Missing preview bind" over
        // whatever the event line showed, and asking for the next.
        if let Some(value) = c.changed
            && value.as_ref().is_none_or(|v| v != val(&node["value"], s, row))
            && (!c.normalization || interaction::has_place(node, s, row))
        {
            self.changes.push(interaction::Change {
                path: path.into(),
                row,
                value,
                normalization: c.normalization,
            });
        }
        if self.state.guides()
            && (selected
                || (!live && c.response.hovered())
                || c.response.dnd_hover_payload::<design::Insert>().is_some())
        {
            ui.painter().rect_stroke(
                rect,
                0,
                Stroke::new(if selected { 2.0 } else { 1.0 }, ui.visuals().selection.bg_fill),
                StrokeKind::Inside,
            );
        }
        let tooltip = if disabled { &node["disabled_tooltip"] } else { &node["tooltip"] };
        let tooltip = localized_string(tooltip, s, row, a);
        if !tooltip.is_empty() {
            c.response.on_hover_text(tooltip);
        }
    }

    /// What the pointer does to a control that is edited: a click selects
    /// it, a drag moves it in the structure, and a layout takes what is
    /// dropped on it.
    fn select_and_drag(
        &mut self,
        ui: &mut Ui,
        node: &Value,
        path: &str,
        response: &egui::Response,
        live: bool,
    ) {
        let layout = matches!(node["type"].as_str(), Some("col" | "row" | "group" | "list"));
        if response.clicked() && !live && self.state.resize.is_none() {
            structure::select(self.state, path, ui.input(|i| i.modifiers.command));
        }
        if !live && response.drag_started() {
            egui::DragAndDrop::set_payload(
                ui.ctx(),
                structure::Drag { path: path.into(), node: node.clone() },
            );
        }
        if layout {
            structure::drag_target(ui, response, path, self.state, true);
        }
        if layout && let Some(payload) = response.dnd_release_payload::<design::Insert>() {
            *self.dropped = Some((path.into(), payload.0));
        }
    }

    /// The control's own drawing, by its kind.
    fn control(&mut self, ui: &mut Ui, c: &mut Control<'_>) {
        match c.ty {
            "col" | "row" | "group" => self.container(ui, c),
            "list" => self.list(ui, c),
            "button" | "button_image" | "button_select" => Self::button(c),
            "label" => Self::label(c),
            "text" => self.text_block(ui, c),
            "textedit" => Self::textedit(ui, c),
            "combo" => self.combo(c),
            "check" => Self::check(c),
            "slider" | "sliderf" | "progress" => Self::slider(ui, c),
            "image" => Self::image(c),
            "options" | "tabbar" => Self::choices(ui, c),
            "color_picker" => Self::color_picker(ui, c),
            "chart" => self.chart(ui, c),
            "spacer" => {}
            other => {
                let (p, body, node) = (&c.p, c.body, c.node);
                self.unsupported.insert(other.into());
                p.rect_stroke(body, 0, Stroke::new(1.0, GOLD), StrokeKind::Inside);
                c.label(
                    body,
                    &format!("{} · preview in NWN", design::node_name(node)),
                    Align2::CENTER_CENTER,
                    true,
                );
            }
        }
    }

    pub(super) fn scrollbar(
        &self,
        p: &Painter,
        rect: Rect,
        fraction: f32,
        offset: f32,
        horizontal: bool,
    ) {
        let width = self.assets.number(
            if horizontal { "window.scrollbar_size_y" } else { "window.scrollbar_size_x" },
            18.0,
        ) * self.scale;
        let inset = 2.0 * self.scale;
        let strip = if horizontal {
            Rect::from_min_max(
                pos2(rect.left() + inset, rect.bottom() - width - inset),
                rect.right_bottom() - Vec2::splat(inset),
            )
        } else {
            Rect::from_min_max(
                pos2(rect.right() - width - inset, rect.top() + inset),
                rect.right_bottom() - Vec2::splat(inset),
            )
        };
        let axis = usize::from(!horizontal);
        let mut dec = strip;
        dec.max[axis] = (dec.min[axis] + width).min(strip.max[axis]);
        // Nuklear doesn't shrink the end buttons of a short bar: the second
        // is drawn over the first (NWN EE 8193.37, a one-entry combo list).
        let mut inc = strip;
        inc.min[axis] = (inc.max[axis] - width).max(strip.min[axis]);
        let mut track = strip;
        track.min[axis] = dec.max[axis];
        track.max[axis] = inc.min[axis].max(track.min[axis]);
        let section = if horizontal { "scrollh" } else { "scrollv" };
        for (property, r) in
            [("normal", track), ("dec_button.normal", dec), ("inc_button.normal", inc)]
        {
            self.assets.paint(
                p,
                &format!("{section}.{property}"),
                r,
                self.scale,
                true,
                Color32::WHITE,
            );
        }
        let mut thumb = track.shrink(self.scale * 2.0);
        let length = thumb.size()[axis];
        if length <= 0.0 {
            return;
        }
        let size = length * fraction.clamp(0.05, 1.0);
        thumb.min[axis] += (length - size) * offset.clamp(0.0, 1.0);
        thumb.max[axis] = thumb.min[axis] + size;
        self.assets.paint_tiled(
            p,
            &format!("{section}.cursor_normal"),
            thumb,
            self.scale,
            horizontal,
            Color32::WHITE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each kind's text color key in each look is the one the skin names.
    #[test]
    fn a_text_color_key_is_its_section_and_look() {
        for ty in ["button", "button_image", "button_select", "check", "textedit", "combo", "label"]
        {
            for (disabled, mode) in [(false, 1), (false, 2), (false, 3), (true, 2)] {
                let (section, look) = (text_section(ty), look(disabled, mode, false));
                assert_eq!(text_color(section, look), format!("{section}.text_{look}"));
            }
        }
    }
}
