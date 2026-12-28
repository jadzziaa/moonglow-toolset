//! Draw layer properties in the NUI Creator.
use super::*;
use egui::vec2;
pub(super) use mg_nui_preview::draw::KINDS;
use mg_nui_preview::draw::{Gesture, handles, paint, template};
/// What the editor did to a control's draw layers' order: what is kept by
/// a layer's number (the layer chosen in Layers) follows by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Moved {
    /// Two layers changed places (Up, Down).
    Swapped(usize, usize),
    /// A layer was removed.
    Removed(usize),
}

impl Moved {
    /// The layer chosen of the control at `control`, after the change: the
    /// same layer where it is now, none when it was the one removed. (It
    /// stayed a number: Up put the canvas's handles on the layer that came
    /// down, and Remove Drawing on the one after.)
    pub(super) fn follow(self, chosen: &mut Option<(String, usize)>, control: &str) {
        let Some((_, at)) = chosen.as_mut().filter(|(path, _)| path == control) else { return };
        match self {
            Moved::Swapped(a, b) if *at == a => *at = b,
            Moved::Swapped(a, b) if *at == b => *at = a,
            Moved::Removed(gone) if *at == gone => *chosen = None,
            Moved::Removed(gone) if *at > gone => *at -= 1,
            _ => {}
        }
    }
}

/// Where the draw layer chosen in Layers waits for the Draw Layers section
/// of `owner`'s Properties (a designer's key and the control's path,
/// `draw_owner`): one designer's choice never opens another's.
pub(super) fn reveal_of(owner: egui::Id) -> egui::Id {
    egui::Id::unique("nui-reveal-draw").with(owner)
}

/// The owner of the Draw Layers drawn next (Properties says it before them,
/// [`draw_owner`]), its reveal's id.
fn reveal_id(ctx: &egui::Context) -> egui::Id {
    let owner = ctx.data(|d| d.get_temp::<egui::Id>(egui::Id::unique("nui-draw-owner")));
    reveal_of(owner.unwrap_or(egui::Id::NULL))
}

/// Says whose control's Draw Layers are drawn next: designer `key`'s at
/// `path`.
pub(super) fn draw_owner(ctx: &egui::Context, key: ResKey, path: &str) -> egui::Id {
    let owner = egui::Id::unique((key, path));
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("nui-draw-owner"), owner));
    owner
}

/// The Draw layers section of a control's properties. Returns what it did
/// to the layers' order, for what is kept by a layer's number
/// ([`Moved::follow`]).
pub(super) fn editor(
    ui: &mut Ui,
    node: &mut Value,
    s: &mut Settings,
    assets: &skin::Assets,
) -> Option<Moved> {
    // A control written as something else (by hand, in the JSON) has no layers.
    if !node.is_object() {
        return None;
    }
    let mut moved = None;
    // (The draw layer chosen in Layers for this designer's control: each
    // designer's own, `reveal_id`.)
    let reveal_id = reveal_id(ui.ctx());
    let revealing = ui.ctx().data(|d| d.get_temp::<usize>(reveal_id).is_some());
    form::section(
        ui,
        "nui-draw-layers",
        "Draw Layers",
        false,
        revealing.then_some(true),
        None,
        |ui| {
            {
                form::plus("Draw Primitive").menu(ui, |ui| {
                    mg_uikit::menu_rows(ui);
                    for (kind, name) in KINDS.iter().enumerate() {
                        if ui.button(*name).clicked() {
                            if !node["draw_list"].is_array() {
                                node["draw_list"] = json!([]);
                                // Clip to control clips nothing in the 8193.37 client and
                                // blanks a window whose last draw list has it on: written
                                // off and not offered. One authored on is flagged.
                                if node.get("draw_list_scissor").is_none() {
                                    node["draw_list_scissor"] = false.into();
                                }
                            }
                            if let Some(items) = node["draw_list"].as_array_mut() {
                                items.push(template(kind));
                            }
                            ui.close();
                        }
                    }
                });
                let Some(items) = node.get_mut("draw_list").and_then(Value::as_array_mut) else {
                    return;
                };
                let mut remove = None;
                let mut move_item = None;
                let total = items.len();
                // Each layer's header (whether it is open) and its thumbnail's
                // gesture are kept by a key of the layer's own, which Up, Down and
                // Remove Drawing take along: by its number, the open header stayed
                // at the place, on the layer that came there.
                let keys_id = ui.scope_id().with("draw-layer-keys");
                let mut keys: Vec<u64> = ui.data(|d| d.get_temp(keys_id)).unwrap_or_default();
                keys.truncate(total);
                while keys.len() < total {
                    keys.push(keys.iter().max().map_or(0, |k| k + 1));
                }
                for (i, item) in items.iter_mut().enumerate() {
                    let name = KINDS
                        .get(item["type"].as_u64().unwrap_or(99) as usize)
                        .unwrap_or(&"Unknown");
                    // Chosen in Layers: shown open.
                    let reveal = ui.ctx().data_mut(|d| d.remove_temp::<usize>(reveal_id));
                    let header = egui::CollapsingHeader::new(format!("{} · {name}", i + 1))
                        .icon(mg_uikit::collapsing_icon)
                        .id_salt(("draw-layer", keys[i]))
                        .open((reveal == Some(i)).then_some(true));
                    if let Some(other) = reveal.filter(|r| *r != i) {
                        ui.ctx().data_mut(|d| d.insert_temp(reveal_id, other));
                    }
                    header.show(ui, |ui| {
                        let id = ui.scope_id().with("draw-gesture");
                        let mut drag = ui.ctx().data_mut(|d| d.get_temp::<Gesture>(id));
                        if drag.as_ref().is_some_and(|g| g.source != *item)
                            || ui.input(|i| i.key_pressed(egui::Key::Escape))
                        {
                            drag = None;
                        }
                        let width = ui.available_width().max(100.0);
                        let scale = width / 300.0;
                        let (area, _) =
                            ui.allocate_exact_size(vec2(width, 160.0), egui::Sense::hover());
                        ui.painter().rect_filled(area, 0, ui.visuals().extreme_bg_color);
                        if let Some(g) = &mut drag
                            && let Some(p) = ui.input(|i| i.pointer.latest_pos())
                        {
                            g.drag_to(p, scale);
                        }
                        let shown = drag.as_ref().map_or(&*item, |g| &g.draft);
                        let host = json!({"draw_list":[shown]});
                        // The editor's own thumbnail stays inside its area.
                        let painter = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
                        for before in [false, true] {
                            paint(
                                &painter,
                                &host,
                                area,
                                scale,
                                s,
                                assets,
                                None,
                                before,
                                [true, true, true, true],
                            );
                        }
                        let started = handles(ui, id, shown, area.min, scale, s, false);
                        if let Some((field, size, pressed)) = started {
                            drag = Some(Gesture::begin(item, field, size, pressed));
                        }
                        if ui.input(|i| i.pointer.any_released())
                            && let Some(g) = drag.take()
                        {
                            *item = g.draft;
                        }
                        ui.ctx().data_mut(|d| {
                            if let Some(g) = drag {
                                d.insert_temp(id, g);
                            } else {
                                d.remove::<Gesture>(id);
                            }
                        });
                        let mut remove_field = None;
                        if let Some(obj) = item.as_object_mut() {
                            const ORDER: [&str; 23] = [
                                "rect",
                                "points",
                                "a",
                                "b",
                                "ctrl0",
                                "ctrl1",
                                "c",
                                "radius",
                                "amin",
                                "amax",
                                "text",
                                "font",
                                "image",
                                "image_aspect",
                                "image_halign",
                                "image_valign",
                                "color",
                                "fill",
                                "line_thickness",
                                "enabled",
                                "order",
                                "render",
                                "arrayBinds",
                            ];
                            let rank =
                                |k: &str| ORDER.iter().position(|o| *o == k).unwrap_or(ORDER.len());
                            let mut fields: Vec<_> = obj.iter_mut().collect();
                            fields.sort_by_key(|(k, _)| rank(k));
                            for (key, value) in fields {
                                if *name == "Image"
                                    && matches!(key.as_str(), "color" | "fill" | "line_thickness")
                                {
                                    continue;
                                }
                                ui.push_id(key, |ui| match key.as_str() {
                                    "type" => {}
                                    "order" => {
                                        let was = value.as_i64().unwrap_or(1);
                                        let mut n = was;
                                        let label = widgets::field_label(ui, "Paint order");
                                        let name = |n: &i64| {
                                            if *n < 0 { "Before control" } else { "After control" }
                                        };
                                        widgets::dropdown("order")
                                            .selected_text(name(&n))
                                            .show(ui, &mut n, &[-1, 1], name)
                                            .labelled_by(label.id);
                                        // Only a choice writes: looking at a layer never edits it.
                                        if n != was {
                                            *value = json!(n);
                                        }
                                    }
                                    "render" => {
                                        let was = value.as_u64().unwrap_or(0) as usize;
                                        let mut n = was;
                                        let choices = [
                                            "Always",
                                            "Mouse outside",
                                            "Hover",
                                            "Left held",
                                            "Right held",
                                            "Middle held",
                                        ];
                                        let label = widgets::field_label(ui, "Show when");
                                        let all: Vec<usize> = (0..choices.len()).collect();
                                        widgets::dropdown("render")
                                            .selected_text(*choices.get(n).unwrap_or(&"Unknown"))
                                            .show(ui, &mut n, &all, |i| choices[*i])
                                            .labelled_by(label.id);
                                        if n != was {
                                            *value = json!(n);
                                        }
                                    }
                                    "image" if value.is_string() => {
                                        widgets::field_label(ui, "Image");
                                        let Value::String(picture) = value else { return };
                                        ui.horizontal(|ui| {
                                            fields::hinted(ui, picture, 140.0, "Picture name");
                                            if let Some(name) = images::from_disk(ui) {
                                                *picture = name;
                                            }
                                            // The pictures of the module and the game, by what is typed.
                                            mg_uikit::menu_button(ui, "Choose…", |ui| {
                                                mg_uikit::menu_rows(ui);
                                                egui::ScrollArea::vertical()
                                                    .max_height(240.0)
                                                    .show(ui, |ui| {
                                                        let typed = picture.to_lowercase();
                                                        for name in assets
                                                            .catalog
                                                            .iter()
                                                            .filter(|n| n.contains(&typed))
                                                            .take(40)
                                                        {
                                                            if ui.button(name).clicked() {
                                                                *picture = name.clone();
                                                                ui.close();
                                                            }
                                                        }
                                                    });
                                            });
                                        });
                                    }
                                    "arrayBinds" => {
                                        // A bound array gives each list row its own value.
                                        if let Value::Bool(b) = value {
                                            ui.check_box(b, "Per-row values (in a list)");
                                        }
                                    }
                                    _ => property(ui, key, "draw", value, s, &mut remove_field),
                                });
                            }
                            if let Some(key) = remove_field {
                                obj.remove(&key);
                            }
                        }
                        ui.horizontal(|ui| {
                            if ui.add_enabled(i > 0, egui::Button::new("Up").small()).clicked() {
                                move_item = Some((i, i - 1));
                            }
                            if ui
                                .add_enabled(i + 1 < total, egui::Button::new("Down").small())
                                .clicked()
                            {
                                move_item = Some((i, i + 1));
                            }
                            if ui.small_button("Remove Drawing").clicked() {
                                remove = Some(i);
                            }
                        });
                    });
                }
                if let Some(i) = remove {
                    items.remove(i);
                    keys.remove(i);
                    moved = Some(Moved::Removed(i));
                } else if let Some((a, b)) = move_item
                    && b < items.len()
                {
                    items.swap(a, b);
                    keys.swap(a, b);
                    moved = Some(Moved::Swapped(a, b));
                }
                ui.data_mut(|d| d.insert_temp(keys_id, keys));
            }
        },
    );
    moved
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layers(n: usize) -> Value {
        let layers: Vec<Value> = (0..n)
            .map(|i| {
                let mut layer = template(7);
                layer["rect"]["x"] = json!(10.0 * i as f64);
                layer
            })
            .collect();
        json!({"type": "spacer", "draw_list": layers})
    }

    /// The layer chosen in Layers is the layer, not its number: Up and Down
    /// take it along, and Remove Drawing leaves none chosen (or the same
    /// layer, one up). (It stayed a number: after Up the canvas's handles
    /// were on the layer that had come down, and a drag moved that one.)
    #[test]
    fn the_layer_chosen_follows_up_down_and_remove() {
        use egui_kittest::{Harness, kittest::Queryable};
        let chosen = |at: usize| Some(("/root/children/0".to_owned(), at));
        for (moved, was, now) in [
            (Moved::Swapped(2, 1), 2, chosen(1)),
            (Moved::Swapped(2, 1), 1, chosen(2)),
            (Moved::Swapped(2, 1), 0, chosen(0)),
            (Moved::Removed(1), 1, None),
            (Moved::Removed(1), 2, chosen(1)),
            (Moved::Removed(1), 0, chosen(0)),
        ] {
            let mut at = chosen(was);
            moved.follow(&mut at, "/root/children/0");
            assert_eq!(at, now, "{moved:?} with {was} chosen");
            // Another control's layers are not this one's.
            let mut other = chosen(was);
            moved.follow(&mut other, "/root/children/1");
            assert_eq!(other, chosen(was));
        }
        // In the editor: the third layer's Up, then its Remove Drawing.
        struct Shown {
            node: Value,
            chosen: Option<(String, usize)>,
        }
        let assets = skin::Assets::default();
        let state = Shown { node: layers(3), chosen: chosen(2) };
        let mut h = Harness::builder()
            .with_context_setup(mg_uikit::FieldLabels::install)
            .with_size(vec2(420.0, 1400.0))
            .build_ui_state(
                |ui, shown: &mut Shown| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let mut s = Settings::default();
                        if let Some(moved) = editor(ui, &mut shown.node, &mut s, &assets) {
                            moved.follow(&mut shown.chosen, "/root/children/0");
                        }
                    });
                },
                state,
            );
        h.run();
        h.get_by_label("Draw Layers").click();
        h.run();
        h.get_by_label("3 · Rectangle").click();
        h.run();
        let x = |h: &Harness<'_, Shown>, at: usize| {
            h.state().node["draw_list"][at]["rect"]["x"].clone()
        };
        assert_eq!(x(&h, 2), json!(20.0));
        h.get_by_label("Up").click();
        h.run();
        assert_eq!((x(&h, 1), x(&h, 2)), (json!(20.0), json!(10.0)));
        assert_eq!(h.state().chosen, chosen(1), "the layer chosen went up with it");
        // The open header went up with its layer (it stayed at the third
        // place, on the layer that came down: the last pass's item 12).
        let open = h.get_by_label("Remove Drawing").rect().center().y;
        let (second, third) =
            (h.get_by_label("2 · Rectangle").rect().center().y, h.get_by_label("3 · Rectangle"));
        assert!(second < open && open < third.rect().center().y, "the second is open");
        h.get_by_label("Remove Drawing").click();
        h.run();
        assert_eq!((x(&h, 0), x(&h, 1)), (json!(0.0), json!(10.0)), "the layer moved went");
        assert_eq!(h.state().chosen, None, "the layer chosen was removed");
    }
}
