use super::super::*;
use egui_kittest::{Harness, kittest::Queryable};
use mg_core::ResType;
use mg_resman::ResKey;

/// The header's Interact and Reset over the canvas (M4's U18: the
/// canvas's row had them), for the cases that draw the canvas alone.
fn header(ui: &mut Ui, state: &mut Canvas) {
    // (A panel of its own over the canvas: the canvas under it at whole
    // pixels, as under the header.)
    egui::Panel::top("test-header").exact_size(24.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            let mut on = state.preview_interactive;
            if ui.toggle_value(&mut on, "Interact").changed() {
                state.interact(on);
            }
            if ui.add_enabled(on, egui::Button::new("Reset")).clicked() {
                state.reset();
            }
        });
    });
}

struct Case {
    doc: Value,
    settings: Settings,
    state: Canvas,
    assets: skin::Assets,
}

fn harness(children: Value, settings: Settings) -> Harness<'static, Case> {
    let mut doc = mg_nui::window();
    doc["geometry"]["h"] = 520.0.into();
    doc["root"]["children"] = children;
    Harness::builder()
        .with_context_setup(mg_uikit::FieldLabels::install)
        .with_size(egui::vec2(900.0, 850.0))
        .build_ui_state(
            |ui, t: &mut Case| {
                header(ui, &mut t.state);
                preview::canvas(ui, &mut t.doc, &t.settings, &mut t.state, &mut t.assets)
            },
            Case { doc, settings, state: Canvas::default(), assets: skin::Assets::default() },
        )
}

fn click_at(h: &mut Harness<'_, Case>, pos: egui::Pos2) {
    hold_at(h, pos, 1);
}

/// The pointer pressed at `pos` for `frames` frames, then let go. (A
/// frame at a time while it is held: an end button held draws the window
/// again each frame.)
fn hold_at(h: &mut Harness<'_, Case>, pos: egui::Pos2, frames: usize) {
    h.hover_at(pos);
    h.run();
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        if pressed {
            for _ in 0..frames {
                h.step();
            }
        } else {
            h.run();
        }
    }
}

fn drag(h: &mut Harness<'_, Case>, from: egui::Pos2, by: egui::Vec2) {
    h.hover_at(from);
    h.run();
    h.event(egui::Event::PointerButton {
        pos: from,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    h.run();
    for step in 1..=4 {
        h.hover_at(from + by * step as f32 / 4.0);
        h.run();
    }
    h.event(egui::Event::PointerButton {
        pos: from + by,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.run();
}

/// A draw layer chosen in Layers is sized by its corner and moved from
/// inside on the canvas, and lands in the document on release.
#[test]
fn draw_layer_is_sized_and_moved_on_the_canvas() {
    let mut h = harness(
        json!([{"type":"spacer","height":200.0,"draw_list_scissor":false,"draw_list":[
            {"type":7,"enabled":true,"order":1,"render":0,"arrayBinds":false,"fill":false,
             "line_thickness":2.0,"color":{"r":220,"g":180,"b":80,"a":255},
             "rect":{"x":10.0,"y":10.0,"w":100.0,"h":50.0}}]}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.selected = "/root/children/0".into();
    h.state_mut().state.draw_item = Some(("/root/children/0".into(), 0));
    h.run();
    let corner = h.get_by_label("Size the draw layer").rect().center();
    drag(&mut h, corner, egui::vec2(20.0, 10.0));
    let r = h.state().doc["root"]["children"][0]["draw_list"][0]["rect"].clone();
    assert_eq!(r, json!({"x":10.0,"y":10.0,"w":120.0,"h":60.0}));
    // From inside, it moves; a click elsewhere is not a drag.
    drag(&mut h, corner - egui::vec2(40.0, 15.0), egui::vec2(15.0, 5.0));
    let r = h.state().doc["root"]["children"][0]["draw_list"][0]["rect"].clone();
    assert_eq!(r, json!({"x":25.0,"y":15.0,"w":120.0,"h":60.0}));
}

#[test]
fn column_preserves_native_control_widths_when_window_grows() {
    // Native Controls demo: an omitted width is 150, not the window's width.
    let mut h = harness(
        json!([
            {"type":"button","label":"Default","height":30.0},
            {"type":"button","label":"Explicit","width":260.0,"height":30.0},
            {"type":"col","children":[{"type":"button","label":"Nested","height":30.0}]}
        ]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    let original = h.state().doc.clone();
    for width in [420.0, 680.0] {
        h.state_mut().doc["geometry"]["w"] = json!(width);
        h.run();
        for (name, expected) in [("Default", 150.0), ("Explicit", 260.0), ("Nested", 150.0)] {
            let rect = h.get_by_label(&format!("Canvas Button · {name}")).rect();
            assert!((rect.width() - expected).abs() < 0.1, "{name}: {rect:?}");
            assert!((rect.height() - 30.0).abs() < 0.1);
        }
    }
    assert_eq!(h.state().doc["root"], original["root"], "Preview must not rewrite layout");
}

#[test]
fn collapse_button_obeys_window_contract_and_reset() {
    let mut h =
        harness(json!([{"type":"button","label":"Content","height":30.0}]), Settings::default());
    h.state_mut().state.preview_interactive = true;
    let original = h.state().doc.clone();
    h.run();
    h.get_by_label("Collapse preview window").click();
    h.run();
    assert!(h.query_by_label("Canvas Button · Content").is_none());
    h.get_by_label("Expand preview window").click();
    h.run();
    assert!(h.query_by_label("Canvas Button · Content").is_some());
    h.get_by_label("Collapse preview window").click();
    h.run();
    h.get_by_label("Reset").click();
    h.run();
    assert!(h.query_by_label("Canvas Button · Content").is_some());
    assert_eq!(h.state().doc, original);
    h.state_mut().doc["collapsed"] = json!(false);
    h.run();
    assert!(h.query_by_label("Collapse preview window").is_none());
}

#[test]
fn whole_window_view_changes_only_root_and_reset_restores_it() {
    let mut settings = Settings::default();
    let layout = json!({"type":"label","value":"Details"});
    settings.variants.insert("details".into(), layout.clone());
    settings.handlers.push(mg_nui::Handler {
        event: "click".into(),
        element: "details_button".into(),
        action: mg_nui::Action::Variant { group: "_window_".into(), variant: "details".into() },
        extra: Default::default(),
    });
    let doc = mg_nui::window();
    let mut session = interaction::Session::new(&doc, &settings, None);
    session.row_values.insert(("old_list".into(), 0), true.into());
    session.dispatch("click", "details_button", None, 0);
    let mut expected = doc.clone();
    expected["root"] = layout;
    assert_eq!(session.doc, expected);
    assert!(session.row_values.is_empty());
    assert_eq!(settings.variants["details"]["value"], "Details");
    assert_eq!(interaction::Session::new(&doc, &settings, None).doc, doc);
}

#[test]
fn declarative_preview_switches_views_watches_and_resets_without_authoring_changes() {
    use mg_nui::{Action as NuiAction, Handler};
    let mut s = Settings::default();
    s.bindings.insert("flag".into(), Binding { value: json!(false), ..Default::default() });
    s.bindings.insert("caption".into(), Binding { value: json!("Before"), ..Default::default() });
    s.variants.insert("details".into(), json!({"type":"label","value":{"bind":"caption"}}));
    s.handlers = vec![
        Handler::new("click", "mg_close", NuiAction::Close),
        Handler {
            event: "click".into(),
            element: "next".into(),
            action: NuiAction::Variant { group: "host".into(), variant: "details".into() },
            extra: Default::default(),
        },
        Handler {
            event: "click".into(),
            element: "toggle".into(),
            action: NuiAction::Toggle { bind: "flag".into() },
            extra: Default::default(),
        },
        Handler {
            event: "watch".into(),
            element: "flag".into(),
            action: NuiAction::Set { bind: "caption".into(), value: json!("After") },
            extra: Default::default(),
        },
    ];
    let mut h = harness(
        json!([
            {"type":"group","id":"host","children":[{"type":"label","value":"Main"}],"height":80},
            {"type":"button","id":"next","label":"Next view","height":30},
            {"type":"button","id":"toggle","label":"Toggle flag","height":30},
            {"type":"button","id":"mg_close","label":"Close","height":30}
        ]),
        s,
    );
    h.run();
    let original = h.state().doc.clone();
    let settings = h.state().settings.clone();
    h.get_by_label("Interact").click();
    h.run();
    h.get_by_label("Canvas Button · Toggle flag").click();
    h.run();
    h.get_by_label("Canvas Button · Next view").click();
    h.run();
    let r = h.state().state.runtime.as_ref().unwrap();
    assert_eq!(r.doc["root"]["children"][0]["children"][0]["value"], json!({"bind":"caption"}));
    assert_eq!(r.settings.bindings["caption"].value, "After");
    assert_eq!(h.state().doc, original);
    assert_eq!(h.state().settings, settings);
    h.get_by_label("Canvas Button · Close").click();
    h.run();
    assert!(h.state().state.runtime.as_ref().unwrap().closed);
    h.get_by_label("Reset").click();
    h.run();
    let r = h.state().state.runtime.as_ref().unwrap();
    assert!(!r.closed);
    assert_eq!(r.doc, original);
    assert_eq!(r.settings, settings);
}

#[test]
fn screen_position_drag_commits_on_release_and_escape_cancels() {
    let mut h = harness(json!([]), Settings::default());
    h.state_mut().state.screen_preview = true;
    h.state_mut().state.screen_size = egui::vec2(1280.0, 720.0);
    h.run();
    let original = h.state().doc.clone();
    let from = h.get_by_label("Canvas window").rect().center();
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    h.hover_at(from + egui::vec2(30.0, 20.0));
    h.run();
    assert_eq!(h.state().doc, original);
    h.drop_at(from + egui::vec2(30.0, 20.0));
    h.run();
    assert!(h.state().doc["geometry"]["x"].as_f64().unwrap() > 0.0);
    assert_eq!(h.state().doc["geometry"]["w"], original["geometry"]["w"]);
    let moved = h.state().doc.clone();
    let from = h.get_by_label("Canvas window").rect().center();
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    h.hover_at(from + egui::vec2(20.0, 20.0));
    h.run();
    h.key_press(egui::Key::Escape);
    h.run();
    h.drop_at(from + egui::vec2(20.0, 20.0));
    h.run();
    assert_eq!(h.state().doc, moved);
}

#[test]
fn wrapped_preview_toolbar_stays_compact() {
    for width in [360.0, 480.0, 540.0, 640.0, 900.0] {
        for live in [false, true] {
            let mut assets = skin::Assets::default();
            assets.loaded = true;
            let mut h = Harness::builder()
                .with_context_setup(mg_uikit::FieldLabels::install)
                .with_size(egui::vec2(width, 760.0))
                .build_ui_state(
                    |ui, t: &mut Case| {
                        header(ui, &mut t.state);
                        preview::canvas(ui, &mut t.doc, &t.settings, &mut t.state, &mut t.assets)
                    },
                    Case {
                        doc: mg_nui::window(),
                        settings: Settings::default(),
                        state: Canvas { preview_interactive: live, ..Default::default() },
                        assets,
                    },
                );
            h.run();
            let label = if live {
                "Interact · UI scale 100%"
            } else {
                "Game preview · UI scale 100% · State: Follow pointer"
            };
            h.get_by_label(label);
            let top = h.get_by_label("Interact").rect().top();
            let canvas = h.state().state.preview_rect.unwrap();
            assert!(
                canvas.top() - top < 110.0,
                "width={width}, live={live}, gap={}",
                canvas.top() - top
            );
            assert!(canvas.height() > 580.0);
        }
    }
}

#[test]
fn bound_window_geometry_is_not_replaced_by_authoring_handles() {
    let mut h = harness(json!([]), Settings::default());
    h.state_mut().doc["geometry"] = json!({"bind":"bounds"});
    h.state_mut().settings.bindings.insert(
        "bounds".into(),
        Binding { value: json!({"x":-1,"y":-1,"w":420,"h":240}), ..Default::default() },
    );
    h.run();
    assert!(h.query_by_label("Resize window width and height").is_none());
    assert_eq!(h.state().doc["geometry"], json!({"bind":"bounds"}));
}

#[test]
fn interact_changes_bind_values_and_inputs_without_editing_the_document() {
    let mut settings = Settings::default();
    settings
        .bindings
        .insert("checked".into(), Binding { value: false.into(), ..Default::default() });
    settings.bindings.insert("name".into(), Binding { value: "".into(), ..Default::default() });
    let mut h = harness(
        json!([
            {"type":"check","label":"Flag","value":{"bind":"checked"},"height":30},
            {"type":"button_select","label":"Toggle","value":false,"height":30},
            {"type":"slider","id":"amount","value":0,"min":0,"max":100,"step":5,"height":30},
            {"type":"textedit","label":"Name","value":{"bind":"name"},"max":8,"height":30},
            {"type":"combo","id":"language","elements":[["Polski",7],["English",9]],"value":7,"height":30},
            {"type":"tabbar","elements":["First","Second"],"value":0,"height":30},
            {"type":"button","id":"run","label":"Run","height":30},
            {"type":"check","label":"Disabled","value":false,"enabled":false,"height":30},
            {"type":"check","label":"Hidden","value":false,"visible":false,"height":30}
        ]),
        settings,
    );
    h.run();
    let original = h.state().doc.clone();
    let original_settings = h.state().settings.clone();
    h.get_by_label("Interact").click();
    h.run();
    h.get_by_label("Canvas Checkbox · Flag").click();
    h.run();
    assert_eq!(h.state().state.runtime.as_ref().unwrap().settings.bindings["checked"].value, true);
    h.get_by_label("Canvas Toggle button · Toggle").click();
    h.run();
    // A literal value stays: the client doesn't toggle it (np_bsel).
    assert_eq!(
        h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][1]["value"],
        false
    );
    let slider = h.get_by_label("Canvas Integer slider").rect();
    click_at(&mut h, slider.left_center() + egui::vec2(slider.width() * 0.75, 0.0));
    assert_eq!(h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][2]["value"], 75);
    h.get_by_role(egui::accesskit::Role::TextInput).click();
    h.run();
    h.event(egui::Event::Text("Zażółć12345".into()));
    h.run();
    assert_eq!(h.state().state.runtime.as_ref().unwrap().settings.bindings["name"].value, "Zażół");
    h.get_by_label("Canvas Dropdown").click();
    h.run();
    h.get_by_label("English").click();
    h.run();
    assert_eq!(h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][4]["value"], 9);
    let tabs = h.get_by_label("Canvas Tabs").rect();
    click_at(&mut h, tabs.right_center() - egui::vec2(12.0, 0.0));
    assert_eq!(h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][5]["value"], 1);
    h.get_by_label("Canvas Button · Run").click();
    h.run();
    assert_eq!(h.state().state.runtime.as_ref().unwrap().last_event, "Local click: run");
    h.get_by_label("Canvas Checkbox · Disabled").click();
    h.run();
    h.get_by_label("Canvas Checkbox · Hidden").click();
    h.run();
    for i in [7, 8] {
        assert_eq!(
            h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][i]["value"],
            false
        );
    }
    assert_eq!(h.state().doc, original);
    assert_eq!(h.state().settings, original_settings);
    h.get_by_label("Reset").click();
    h.run();
    assert_eq!(h.state().state.runtime.as_ref().unwrap().settings, original_settings);
    assert_eq!(h.state().state.runtime.as_ref().unwrap().doc, original);
    h.get_by_label("Interact").click();
    h.run();
    assert!(h.state().state.runtime.is_none());
}

#[test]
fn interact_list_rows_and_disabled_ancestors_are_isolated() {
    let mut settings = Settings::default();
    settings.bindings.insert(
        "rows".into(),
        Binding { value: json!([false, false, false]), ..Default::default() },
    );
    let mut h = harness(
        json!([
            {"type":"list","row_template":[[{"type":"check","label":"Row","value":{"bind":"rows"}},150,true],[{"type":"check","label":"Local","value":false},150,true]],"row_count":3,"row_height":28,"height":100},
            {"type":"col","enabled":false,"children":[{"type":"check","label":"Blocked","value":false,"height":30}]}
        ]),
        settings,
    );
    h.run();
    h.get_by_label("Interact").click();
    h.run();
    h.get_by_label("Canvas Checkbox · Row · row 1").click();
    h.run();
    h.get_by_label("Canvas Checkbox · Local · row 1").click();
    h.run();
    let runtime = h.state().state.runtime.as_ref().unwrap();
    assert_eq!(runtime.settings.bindings["rows"].value, json!([false, true, false]));
    assert_eq!(runtime.row_values.len(), 1);
    assert_eq!(runtime.row_values[&("/root/children/0/row_template/1/0".into(), 1)], true);
    h.get_by_label("Canvas Checkbox · Blocked").click();
    h.run();
    assert_eq!(
        h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][1]["children"][0]["value"],
        false
    );
    // An external authoring change resets stale simulation instead of replaying old binds.
    h.state_mut().doc["title"] = "Changed".into();
    h.run();
    assert_eq!(
        h.state().state.runtime.as_ref().unwrap().settings.bindings["rows"].value,
        json!([false, false, false])
    );
}

#[test]
fn list_scroll_reaches_later_rows_without_changing_source() {
    let mut h = harness(
        json!([{"type":"list","row_template":[[{"type":"label","value":"Entry"},150,true]],"row_count":40,"row_height":25,"height":120,"scrollbars":2}]),
        Settings::default(),
    );
    h.run();
    let before = h.state().doc.clone();
    let scroll = h.get_by_label("Scroll list /root/children/0").rect();
    // (The down button held until the end.)
    hold_at(&mut h, scroll.center_bottom() - egui::vec2(0.0, 3.0), 400);
    assert!(h.state().state.list_scroll.values().any(|v| *v > 500.0));
    assert!(h.query_by_label("Canvas Label · Entry · row 0").is_none());
    assert!(h.query_by_label("Canvas Label · Entry · row 39").is_some());
    assert_eq!(h.state().doc, before);
}

/// An end button held scrolls a list, a group and a text alike, 1% of the
/// bar's length a frame of the client's, as long as it is held, and back
/// with the other end's (`reading_scrollbar_end_buttons`: the client's
/// buttons repeat each frame they are held). A click on one scrolled a
/// group 20 points, a text a line, and a list to the track's end.
#[test]
fn an_end_button_held_scrolls_a_hundredth_of_its_bar_a_client_frame() {
    let lines: Vec<String> = (0..40).map(|i| format!("Line {i}")).collect();
    let labels: Vec<Value> =
        (0..40).map(|i| json!({"type":"label","value":format!("G {i}"),"height":30})).collect();
    type Offset = fn(&Canvas) -> f32;
    let cases: [(Value, &str, Offset); 3] = [
        (
            json!({"type":"list","row_template":[[{"type":"label","value":"Entry"},150,true]],
                "row_count":40,"row_height":30,"width":200,"height":300,"scrollbars":2}),
            "Scroll list /root/children/0",
            |s| s.list_scroll.values().copied().next().unwrap_or(0.0),
        ),
        (
            json!({"type":"group","width":200,"height":300,"scrollbars":2,
                "children":[{"type":"col","children":labels}]}),
            "Scroll group vertically /root/children/0",
            |s| s.group_scroll_y.values().copied().next().unwrap_or(0.0),
        ),
        (
            json!({"type":"text","value":lines.join("\n"),"width":200,"height":300,
                "scrollbars":2}),
            "Scroll text vertically /root/children/0",
            |s| s.text_scroll_y.values().copied().next().unwrap_or(0.0),
        ),
    ];
    for (control, label, offset) in cases {
        let mut h = harness(json!([control]), Settings::default());
        h.state_mut().state.zoom = 1.0;
        h.state_mut().state.preview_interactive = true;
        h.run();
        let bar = h.get_by_label(label).rect();
        let press = |h: &mut Harness<'_, Case>, pos: egui::Pos2, pressed: bool| {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        };
        // Held for ten frames: ten frames' worth, the window drawn again
        // while it is held.
        let down = egui::pos2(bar.center().x, bar.bottom() - 3.0);
        h.hover_at(down);
        h.run();
        press(&mut h, down, true);
        for _ in 0..10 {
            h.step();
        }
        let frame = super::super::node::end_button_scroll(
            bar.height(),
            h.ctx.input(|i| i.stable_dt).min(0.1),
        );
        let held = offset(&h.state().state);
        assert!(h.ctx.has_requested_repaint(), "{label}: drawn again while held");
        press(&mut h, down, false);
        h.run();
        assert!((held - 10.0 * frame).abs() < frame * 1.01, "{label}: {held}, a frame {frame}");
        assert_eq!(offset(&h.state().state), held, "{label}: let go, it stops");
        // A click (a press and its release a frame apart): a frame's worth.
        click_at(&mut h, down);
        let clicked = offset(&h.state().state) - held;
        assert!(clicked <= 2.0 * frame && clicked >= 0.0, "{label}: a click {clicked}");
        // The other end's, held as long: back.
        let up = egui::pos2(bar.center().x, bar.top() + 3.0);
        h.hover_at(up);
        h.run();
        press(&mut h, up, true);
        for _ in 0..20 {
            h.step();
        }
        press(&mut h, up, false);
        h.run();
        assert_eq!(offset(&h.state().state), 0.0, "{label}: back at the start");
    }
}

/// A list scrolled to a row shows that row at another UI scale and at
/// another zoom, as a group and a text do: how far it is scrolled is kept
/// in points. (It was kept in the canvas's pixels: scrolled to row 30 at
/// 100%, a list showed row 15 at 200%.)
#[test]
fn a_scrolled_list_shows_the_same_rows_at_another_scale() {
    let mut h = harness(
        json!([{"type":"list","row_template":[[{"type":"label","value":"Entry"},150,true]],
            "row_count":40,"row_height":25,"width":200,"height":120,"scrollbars":2}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.run();
    let track = h.get_by_label("Scroll list /root/children/0").rect();
    click_at(&mut h, track.center());
    let first = |h: &Harness<'_, Case>| {
        let shown =
            |r: &usize| h.query_by_label(&format!("Canvas Label · Entry · row {r}")).is_some();
        (0..40).find(shown).expect("a row in view")
    };
    let row = first(&h);
    assert!((10..30).contains(&row), "scrolled to the middle: row {row}");
    let kept = h.state().state.list_scroll.clone();
    for (scale, zoom) in [(2.0, 1.0), (1.5, 1.0), (1.0, 0.5), (1.0, 1.0)] {
        h.state_mut().state.preview_scale = scale;
        h.state_mut().state.zoom = zoom;
        h.run();
        assert_eq!(first(&h), row, "at UI scale {scale}, zoom {zoom}");
    }
    assert_eq!(h.state().state.list_scroll, kept, "and back as it was");
}

#[test]
fn group_horizontal_scroll_moves_content_with_fixed_viewport_and_resets() {
    // Native Layout: content translates, frame stays fixed. No pixel/extent parity claim.
    let mut h = harness(
        json!([{
            "type":"group", "width":220, "height":150, "scrollbars":1,
            "children":[{"type":"col","children":[
                {"type":"button","label":"Wide content","width":400,"height":30}
            ]}]
        }]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.preview_interactive = true;
    h.run();
    let original = h.state().doc.clone();
    let viewport = h.get_by_label("Canvas Group").rect();
    let content = h.get_by_label("Canvas Button · Wide content").rect();
    let track = h.get_by_label("Scroll group horizontally /root/children/0").rect();
    click_at(&mut h, track.center());
    let offset = *h.state().state.group_scroll_x.values().next().unwrap();
    assert!(offset > 50.0);
    assert_eq!(h.get_by_label("Canvas Group").rect(), viewport);
    let moved = h.get_by_label("Canvas Button · Wide content").rect();
    assert!((content.left() - moved.left() - offset).abs() < 0.1);
    assert_eq!(h.state().doc, original);
    h.get_by_label("Reset").click();
    h.run();
    assert!(h.state().state.group_scroll_x.values().all(|v| *v == 0.0));
    assert_eq!(h.get_by_label("Canvas Button · Wide content").rect(), content);
}

#[test]
fn text_vertical_scroll_moves_galley_with_fixed_clip_and_resets() {
    // Real Creator Text demo in NWN: Y/BOTH/AUTO scroll; NONE stays fixed.
    let message = "FIRST line\n".repeat(30) + "LAST";
    for mode in [2, 3, 4] {
        let mut h = harness(
            json!([{"type":"text","value":message,"width":300,
            "height":100,"scrollbars":mode}]),
            Settings::default(),
        );
        h.state_mut().state.zoom = 1.0;
        h.state_mut().state.preview_interactive = true;
        h.run();
        let before = h.state().doc.clone();
        let text_position = |h: &Harness<'_, Case>| {
            h.output()
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text().starts_with("FIRST line") => {
                        Some((t.pos, s.clip_rect))
                    }
                    _ => None,
                })
                .unwrap()
        };
        let initial = text_position(&h);
        let track = h.get_by_label("Scroll text vertically /root/children/0").rect();
        click_at(&mut h, track.center());
        let moved = text_position(&h);
        assert!(moved.0.y < initial.0.y - 100.0);
        assert_eq!(moved.1, initial.1, "scroll must not move clipping bounds");
        assert_eq!(h.state().doc, before);
        h.get_by_label("Reset").click();
        h.run();
        assert_eq!(text_position(&h), initial);
        assert!(h.state().state.text_scroll_y.values().all(|offset| *offset == 0.0));
    }
    for (mode, message) in [(0, message.as_str()), (1, message.as_str()), (4, "Short")] {
        let mut h = harness(
            json!([{"type":"text","value":message,"width":300,
            "height":100,"scrollbars":mode}]),
            Settings::default(),
        );
        h.run();
        assert!(h.query_by_label("Scroll text vertically /root/children/0").is_none());
    }
}

#[test]
fn group_horizontal_scroll_respects_disabled_and_no_overflow() {
    let mut h = harness(
        json!([{
            "type":"group", "width":220, "height":150, "scrollbars":1, "enabled":false,
            "children":[{"type":"button","label":"Wide","width":400,"height":30}]
        }]),
        Settings::default(),
    );
    h.state_mut().state.preview_interactive = true;
    h.run();
    let track = h.get_by_label("Scroll group horizontally /root/children/0").rect();
    click_at(&mut h, track.center());
    assert!(h.state().state.group_scroll_x.values().all(|v| *v == 0.0));
    h.state_mut().state.group_scroll_x.insert("/root/children/0/None".into(), 100.0);
    h.state_mut().doc["root"]["children"][0]["children"][0]["width"] = json!(100);
    h.run();
    assert!(h.state().state.group_scroll_x.values().all(|v| *v == 0.0));
}

/// NWN EE 8193.37 (np_list2, np_list3): a list scrolled to its end has
/// moved by whole 29-point rows: 10 rows in 100 to row 9, 40 in 200 to row
/// 35, 40 in 300 to row 32.
#[test]
fn list_scrolls_to_the_rows_the_client_ends_on() {
    for (count, height, last_top_row) in [(10, 100.0, 9.0), (40, 200.0, 35.0), (40, 300.0, 32.0)] {
        let rows: Vec<_> = (0..count).map(|i| format!("Row {i}")).collect();
        let mut settings = Settings::default();
        settings
            .bindings
            .insert("rows".into(), Binding { value: json!(rows), ..Default::default() });
        let mut h = harness(
            json!([{"type":"list","row_template":[[{"type":"label","value":{"bind":"rows"}},0.0,true]],
                "row_count":{"bind":"rows"},"row_height":25.0,"border":true,"scrollbars":2,
                "width":200.0,"height":height}]),
            settings,
        );
        h.state_mut().state.zoom = 1.0;
        h.state_mut().state.preview_interactive = true;
        h.run();
        // (The track dragged past its end.)
        let track = h.get_by_label("Scroll list /root/children/0").rect();
        drag(&mut h, track.center(), egui::vec2(0.0, height));
        let offset = *h.state().state.list_scroll.values().next().unwrap();
        assert_eq!(offset, last_top_row * 29.0, "{count} rows in {height}");
    }
}

/// NWN EE 8193.37 (np_chart3): columns as Nuklear's nk_chart_push_column
/// draws them, quirks included. Positions as fractions of the chart's height
/// from its top: [1,2,3] all hang from the top (the first down to the middle),
/// [5,-2,0,4] stand on a zero line at 5/7.
#[test]
fn chart_columns_follow_the_clients_formula() {
    let columns = |data: Value| {
        let mut h = harness(
            json!([{"type":"chart","width":300.0,"height":200.0,"value":[
                {"type":1,"legend":"","color":{"r":10,"g":20,"b":30,"a":255},"data":data}]}]),
            Settings::default(),
        );
        h.state_mut().state.zoom = 1.0;
        h.run();
        let chart = h.get_by_label("Canvas Chart").rect();
        let colour = egui::Color32::from_rgb(10, 20, 30);
        let mut rects: Vec<_> = h
            .output()
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.fill == colour => Some(r.rect),
                _ => None,
            })
            .collect();
        rects.sort_by(|a, b| a.left().total_cmp(&b.left()));
        (chart, rects)
    };
    let (chart, rects) = columns(json!([1.0, 2.0, 3.0]));
    assert_eq!(rects.len(), 3);
    // Inside the chart's own 4-point inset.
    let (top, height) = (chart.top() + 4.0, chart.height() - 8.0);
    let at = |y: f32| (y - top) / height;
    for (r, (t, b)) in rects.iter().zip([(0.0, 0.5), (-0.5, 0.5), (-1.0, 0.5)]) {
        assert!((at(r.top()) - t).abs() < 0.01 && (at(r.bottom()) - b).abs() < 0.01, "{r:?}");
    }
    let (_, rects) = columns(json!([5.0, -2.0, 0.0, 4.0]));
    let zero = 5.0 / 7.0;
    for (r, (t, b)) in rects.iter().zip([(0.0, zero), (zero, 1.0), (zero, zero), (1.0 / 7.0, zero)])
    {
        assert!((at(r.top()) - t).abs() < 0.01 && (at(r.bottom()) - b).abs() < 0.01, "{r:?}");
    }
    // Equal values: no range, nothing drawn.
    assert!(columns(json!([2.0, 2.0, 2.0])).1.is_empty());
}

/// NWN EE 8193.37 (np_margin, np_gap): a margin m moves a control m - 2
/// from where it stands with none (0 and 1 move it back), keeping its width;
/// a button with no height is 50 high.
#[test]
fn margins_move_controls_by_their_excess_over_the_default() {
    let button = |label: &str, margin: Option<f64>| {
        let mut b = json!({"type":"button","label":label,"height":30.0});
        if let Some(m) = margin {
            b["margin"] = json!(m);
        }
        b
    };
    let mut h = harness(
        json!([button("none", None), button("m0", Some(0.0)), button("m1", Some(1.0)),
            button("m3", Some(3.0)), button("m10", Some(10.0)), {"type":"button","label":"auto"}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.run();
    let at =
        |h: &Harness<'_, Case>, l: &str| h.get_by_label(&format!("Canvas Button · {l}")).rect();
    let none = at(&h, "none");
    for (label, shift) in [("m0", -2.0), ("m1", -1.0), ("m3", 1.0), ("m10", 8.0)] {
        let r = at(&h, label);
        assert!((r.left() - none.left() - shift).abs() < 0.1, "{label}: {r:?} vs {none:?}");
        assert!((r.width() - none.width()).abs() < 0.1, "{label}");
    }
    // Between two controls: their default margins (4), or what a margin adds.
    assert!((at(&h, "m0").top() - at(&h, "none").bottom() - 2.0).abs() < 0.1);
    assert!((at(&h, "m10").top() - at(&h, "m3").bottom() - 13.0).abs() < 0.1);
    assert_eq!(at(&h, "auto").height(), 50.0);
}

/// NWN EE 8193.37 (nui_orient_s): the root column fills its window, and a
/// Row with nothing in it takes what the controls leave, pushing those after
/// it to the bottom.
#[test]
fn an_empty_row_takes_the_room_a_column_has_left() {
    let mut h = harness(
        json!([{"type":"button","label":"top","height":30.0},
            {"type":"row","children":[]},
            {"type":"button","label":"bottom","height":30.0}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.run();
    let column = h.get_by_label("Canvas Column").rect();
    let bottom = h.get_by_label("Canvas Button · bottom").rect();
    assert!((column.bottom() - bottom.bottom()).abs() < 4.0, "{column:?} {bottom:?}");
    let row = h.get_by_label("Canvas Row").rect();
    assert!(row.height() > 300.0, "{row:?}");
}

/// NWN EE 8193.37, Text of widths 200, 360 and 560 with X scrolling: its
/// bar moves the text 36 to the left at the end, whatever the text; the
/// lines don't rewrap. A short text has nothing to scroll in Y.
#[test]
fn text_scrolls_its_measured_extents() {
    let message = "FIRST 01 Lorem ipsum dolor sit amet. 02 Long text checks wrapping.";
    for width in [200.0, 360.0] {
        let mut h = harness(
            json!([{"type":"text","value":message,"width":width,"height":90,"scrollbars":1}]),
            Settings::default(),
        );
        h.state_mut().state.zoom = 1.0;
        h.state_mut().state.preview_interactive = true;
        h.run();
        let track = h.get_by_label("Scroll text horizontally /root/children/0").rect();
        // The increment arrow held, until the end.
        hold_at(&mut h, egui::pos2(track.right() - 4.0, track.center().y), 30);
        let offset = *h.state().state.text_scroll_x.values().next().unwrap();
        assert_eq!(offset, 36.0, "{width}");
    }
    let mut h = harness(
        json!([{"type":"text","value":"Short text, one line.","width":360,"height":90,"scrollbars":2}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.preview_interactive = true;
    h.run();
    let track = h.get_by_label("Scroll text vertically /root/children/0").rect();
    click_at(&mut h, egui::pos2(track.center().x, track.bottom() - 20.0));
    assert_eq!(*h.state().state.text_scroll_y.values().next().unwrap(), 0.0);
}

#[test]
fn group_scrolls_to_the_ends_the_client_stops_at() {
    // NWN EE 8193.37, np_group: a 300 × 150 group with both bars, holding a
    // 600-wide label and ten buttons, ends 290 down and 370 across.
    let mut rows = vec![json!({"type":"label","value":"wide","width":600,"height":30})];
    rows.extend((0..10).map(|i| json!({"type":"button","label":format!("row {i}"),"height":30})));
    let mut h = harness(
        json!([{"type":"group","width":300,"height":150,"scrollbars":3,
            "children":[{"type":"col","children":rows}]}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.preview_interactive = true;
    h.run();
    let key = "/root/children/0/None".to_owned();
    h.state_mut().state.group_scroll_y.insert(key.clone(), 1e4);
    h.run();
    assert_eq!(h.state().state.group_scroll_y[&key], 290.0);
    // The client draws row 9 then 56 points below the group's top.
    let group = h.get_by_label("Canvas Group").rect();
    assert_eq!(h.get_by_label("Canvas Button · row 9").rect().top() - group.top(), 56.0);
    h.state_mut().state.group_scroll_x.insert(key.clone(), 1e4);
    h.run();
    assert_eq!(h.state().state.group_scroll_x[&key], 370.0);
    let track = h.get_by_label("Scroll group vertically /root/children/0").rect();
    click_at(&mut h, track.center());
    assert!(h.state().state.group_scroll_y[&key] < 290.0);
    // A group whose content fits shows no bar in AUTO.
    h.state_mut().doc["root"]["children"][0]["scrollbars"] = json!(4);
    h.state_mut().doc["root"]["children"][0]["children"][0]["children"] =
        json!([{"type":"label","value":"fits","height":30}]);
    h.run();
    assert!(h.query_by_label("Scroll group vertically /root/children/0").is_none());
    assert!(h.query_by_label("Scroll group horizontally /root/children/0").is_none());
}

#[test]
fn group_scroll_translates_text_without_rewrapping_at_viewport_edge() {
    let message = "Nested group: this longer sentence must move with its content.";
    let mut h = harness(
        json!([{
            "type":"group", "width":220, "height":150, "scrollbars":1,
            "children":[{"type":"col","children":[
                {"type":"text","value":message,"width":400,"height":90,"scrollbars":0}
            ]}]
        }]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.run();
    let rendered = |h: &Harness<'_, Case>| {
        h.output()
            .shapes
            .iter()
            .find_map(|shape| {
                // Lines break where the client's do: as line breaks in the job.
                if let egui::Shape::Text(text) = &shape.shape
                    && text.galley.job.text.replace('\n', "") == message
                {
                    Some((text.pos, text.galley.size(), shape.clip_rect))
                } else {
                    None
                }
            })
            .expect("Text must be painted")
    };
    let (before, size, clip) = rendered(&h);
    let viewport = h.get_by_label("Canvas Group").rect();
    let track = h.get_by_label("Scroll group horizontally /root/children/0").rect();
    click_at(&mut h, track.center());
    let offset = *h.state().state.group_scroll_x.values().next().unwrap();
    let (after, new_size, new_clip) = rendered(&h);
    assert!(offset > 50.0);
    assert!((before.x - after.x - offset).abs() < 0.1);
    assert_eq!(size, new_size, "Scrolling cannot change text wrapping");
    assert_eq!(h.get_by_label("Canvas Group").rect(), viewport);
    assert_eq!(clip.right(), new_clip.right());
    assert!(viewport.contains_rect(new_clip), "Text cannot paint outside Group");
    // The text's own left padding may scroll out of view; the parent clip cannot.
    assert!(new_clip.left() >= viewport.left());
}

#[test]
fn vertical_tabs_keep_native_natural_width_and_explicit_width_override() {
    // GUI-authored nui_orient_s: two native vertical Toggles span the same
    // 304 units as the horizontal pair; the previous preview narrowed to 150.
    for width in [None, Some(220.0)] {
        let mut node = json!({"type":"tabbar", "elements":["First", "Second"],
            "direction":1, "height":90, "value":0});
        if let Some(width) = width {
            node["width"] = json!(width);
        }
        let mut h = harness(json!([node]), Settings::default());
        h.state_mut().state.zoom = 1.0;
        h.run();
        let tabs = h.get_by_label("Canvas Tabs").rect();
        assert!((tabs.width() - width.unwrap_or(304.0)).abs() < 0.1);
    }
}

#[test]
fn native_choice_rows_do_not_stretch_and_empty_space_is_inert() {
    // Native Orientations height90/150: same39px pitch, unused lower area inert.
    for ty in ["options", "tabbar"] {
        for height in [90, 150] {
            let mut h = harness(
                json!([{"type":ty,"elements":["First","Second"],
                "direction":1,"height":height,"value":0}]),
                Settings::default(),
            );
            h.state_mut().state.zoom = 1.0;
            h.state_mut().state.preview_interactive = true;
            h.run();
            let original = h.state().doc.clone();
            let bounds = h
                .get_by_label(if ty == "options" { "Canvas Options" } else { "Canvas Tabs" })
                .rect();
            let value = |h: &Harness<'_, Case>| {
                h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][0]["value"]
                    .clone()
            };
            click_at(&mut h, bounds.left_top() + egui::vec2(50.0, 85.0));
            assert_eq!(value(&h), 0, "Reserved blank height must not select an entry");
            click_at(&mut h, bounds.left_top() + egui::vec2(50.0, 37.0));
            assert_eq!(value(&h), 0, "The gap between entries is not an option");
            click_at(&mut h, bounds.left_top() + egui::vec2(50.0, 56.0));
            assert_eq!(value(&h), 1, "Native second entry stays at the same vertical position");
            click_at(&mut h, bounds.left_top() + egui::vec2(50.0, 17.0));
            assert_eq!(value(&h), 0);
            assert_eq!(h.state().doc, original);
        }
    }
}

#[test]
fn native_vertical_tabs_remain_visible_and_clickable_past_short_allocation() {
    // Native height30: second tab remains visible below y+39 and changes the bind.
    let mut h = harness(
        json!([{"type":"tabbar","elements":["First","Second"],
        "direction":1,"height":30,"value":0}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.preview_interactive = true;
    h.run();
    let original = h.state().doc.clone();
    let bounds = h.get_by_label("Canvas Tabs").rect();
    let painted_second = h.output().shapes.iter().any(|shape| {
        if let egui::Shape::Text(text) = &shape.shape {
            text.galley.job.text == "Second"
                && text.pos.y > bounds.top() + 39.0
                && shape.clip_rect.bottom() > bounds.top() + 60.0
        } else {
            false
        }
    });
    assert!(painted_second, "Second entry cannot be squeezed or clipped to height30");
    click_at(&mut h, bounds.left_top() + egui::vec2(60.0, 56.0));
    assert_eq!(h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][0]["value"], 1);
    assert_eq!(h.state().doc, original);
}

#[test]
fn native_horizontal_tabs_cap_row_height_and_preserve_reserved_space() {
    let mut h = harness(
        json!([
            {"type":"tabbar","elements":["First","Second"],"height":60,"value":0},
            {"type":"button","label":"After","height":30}
        ]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.preview_interactive = true;
    h.run();
    let tabs = h.get_by_label("Canvas Tabs").rect();
    let after = h.get_by_label("Canvas Button · After").rect();
    assert!(
        (after.top() - tabs.top() - 60.0).abs() < 0.1,
        "Choice block already includes row spacing"
    );
    click_at(&mut h, tabs.left_top() + egui::vec2(200.0, 50.0));
    assert_eq!(h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][0]["value"], 0);
    click_at(&mut h, tabs.left_top() + egui::vec2(200.0, 17.0));
    assert_eq!(h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][0]["value"], 1);
}

#[test]
fn native_short_options_overlap_next_tabs_and_use_full_natural_width() {
    // NWN (370,385) updates BOTH Options and following horizontal Tabs;
    // then (370,354), beyond the old150px width, resets Options only.
    let mut h = harness(
        json!([
            {"type":"options","elements":["V first","V second"],"direction":1,"height":30,"value":0},
            {"type":"tabbar","elements":["H first","H second"],"height":60,"value":0}
        ]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.preview_interactive = true;
    h.run();
    let original = h.state().doc.clone();
    let options = h.get_by_label("Canvas Options").rect();
    assert!((options.width() - 304.0).abs() < 0.1);
    click_at(&mut h, options.left_top() + egui::vec2(227.0, 48.0));
    let rows = &h.state().state.runtime.as_ref().unwrap().doc["root"]["children"];
    assert_eq!(rows[0]["value"], 1);
    assert_eq!(rows[1]["value"], 1);
    click_at(&mut h, options.left_top() + egui::vec2(227.0, 17.0));
    let rows = &h.state().state.runtime.as_ref().unwrap().doc["root"]["children"];
    assert_eq!(rows[0]["value"], 0);
    assert_eq!(rows[1]["value"], 1);
    assert_eq!(h.state().doc, original);
}

#[test]
fn label_alignment_uses_full_native_bounds_and_preserves_rgb() {
    // GUI-authored Alignment demo: top text was 2px too low and bottom
    // text 2-3px too high. Native middle alignment and RGB matched.
    for horizontal in 0..3 {
        let children: Vec<_> = (0..3)
            .map(|vertical| {
                json!({
                    "type":"label", "value":format!("Align {horizontal}/{vertical}"),
                    "width":300, "height":60,
                    "text_halign":horizontal, "text_valign":vertical,
                    "foreground_color":{"r":64,"g":128,"b":255,"a":255}
                })
            })
            .collect();
        let mut h = harness(json!(children), Settings::default());
        h.state_mut().state.zoom = 1.0;
        let source = h.state().doc.clone();
        h.run();
        for vertical in 0..3 {
            let message = format!("Align {horizontal}/{vertical}");
            let rect = h.get_by_label(&format!("Canvas Label · {message}")).rect();
            let (position, size, color) = h
                .output()
                .shapes
                .iter()
                .find_map(|shape| {
                    if let egui::Shape::Text(text) = &shape.shape
                        && text.galley.job.text == message
                    {
                        Some((
                            text.pos,
                            text.galley.size(),
                            text.galley.job.sections[0].format.color,
                        ))
                    } else {
                        None
                    }
                })
                .expect("Label must be painted");
            let x = match horizontal {
                1 => rect.left(),
                2 => rect.right() - size.x,
                _ => rect.center().x - size.x / 2.0,
            };
            let y = match vertical {
                1 => rect.top(),
                2 => rect.bottom() - size.y,
                _ => rect.center().y - size.y / 2.0,
            };
            assert!((position.x - x).abs() < 0.1, "horizontal {horizontal}: {position:?}/{rect:?}");
            assert!((position.y - y).abs() < 0.1, "vertical {vertical}: {position:?}/{rect:?}");
            assert_eq!(color, egui::Color32::from_rgb(64, 128, 255));
        }
        assert_eq!(h.state().doc, source);
    }
}

#[test]
fn interactive_textedit_keeps_native_vertical_alignment() {
    for multiline in [false, true] {
        let mut h = harness(
            json!([{
                "type":"textedit","label":"Alignment","value":"Native alignment",
                "multiline":multiline,"width":360,"height":90
            }]),
            Settings::default(),
        );
        h.state_mut().state.zoom = 1.0;
        h.state_mut().state.preview_interactive = true;
        h.run();
        let rect = h.get_by_label("Canvas Text input · Alignment").rect();
        let (position, size) = h
            .output()
            .shapes
            .iter()
            .find_map(|s| {
                if let egui::Shape::Text(t) = &s.shape
                    && t.galley.job.text == "Native alignment"
                {
                    Some((t.pos, t.galley.size()))
                } else {
                    None
                }
            })
            .unwrap();
        if multiline {
            assert!((position.y - rect.top()).abs() < 8.0);
        } else {
            assert!((position.y + size.y / 2.0 - rect.center().y).abs() < 2.0);
        }
    }
}

#[test]
fn textedit_limit_counts_utf8_bytes_and_rejects_partial_codepoints() {
    // Native nui_edit_s: 127 bytes rejects ą but accepts Q. Both cases must
    // preserve existing text; do not trim the suffix when inserting at Home.
    for multiline in [false, true] {
        let initial = "A".repeat(123) + "Żółć"; // 131 bytes from a server bind
        let mut settings = Settings::default();
        settings.bindings.insert(
            "value".into(),
            Binding { value: initial.clone().into(), ..Default::default() },
        );
        let mut h = harness(
            json!([{
                "type":"textedit", "label":"Byte budget", "value":{"bind":"value"},
                "max":128,"multiline":multiline,"wordwrap":false,"width":400,"height":90
            }]),
            settings,
        );
        h.state_mut().state.preview_interactive = true;
        h.run();
        let source = h.state().doc.clone();
        h.get_by_role(if multiline {
            egui::accesskit::Role::MultilineTextInput
        } else {
            egui::accesskit::Role::TextInput
        })
        .click();
        h.run();
        let value = |h: &Harness<'_, Case>| {
            h.state().state.runtime.as_ref().unwrap().settings.bindings["value"]
                .value
                .as_str()
                .unwrap()
                .to_owned()
        };
        // An oversized existing bind is preserved until edited, never silently truncated.
        assert_eq!(value(&h), initial);
        h.key_press(egui::Key::End);
        h.run();
        h.key_press(egui::Key::Backspace);
        h.run();
        h.key_press(egui::Key::Backspace);
        h.run();
        assert_eq!(value(&h).len(), 127);
        h.key_press(egui::Key::Home);
        h.run();
        let before = value(&h);
        h.event(egui::Event::Text("ą".into()));
        h.run();
        assert_eq!(value(&h), before);
        h.event(egui::Event::Text("Q".into()));
        h.run();
        assert_eq!(value(&h).len(), 128);
        assert!(value(&h).starts_with('Q'));
        assert!(value(&h).ends_with("Żó"));
        assert_eq!(h.state().doc, source);
    }
}

#[test]
fn textedit_wordwrap_preserves_explicit_lines_and_clips_overflow() {
    // GUI-authored Edit demo exposed that wordwrap was ignored. This checks
    // the local property contract, not native NWN pixel/keyboard parity.
    let message = "A long sentence with several words that exceeds the field width.\nSecond line.";
    for interactive in [false, true] {
        for wrap in [false, true] {
            let mut h = harness(
                json!([{
                    "type":"textedit", "label":"Wrapping probe", "value":message,
                    "multiline":true, "wordwrap":wrap, "max":128,
                    "width":160, "height":160
                }]),
                Settings::default(),
            );
            h.state_mut().state.zoom = 1.0;
            h.state_mut().state.preview_interactive = interactive;
            let source = h.state().doc.clone();
            h.run();
            let bounds = h.get_by_label("Canvas Text input · Wrapping probe").rect();
            let (rows, clip) = h
                .output()
                .shapes
                .iter()
                .find_map(|shape| {
                    if let egui::Shape::Text(text) = &shape.shape
                        && text.galley.job.text == message
                    {
                        Some((text.galley.rows.len(), shape.clip_rect))
                    } else {
                        None
                    }
                })
                .expect("The editable text must be painted");
            if wrap {
                assert!(rows > 2, "interactive={interactive}: text must wrap");
            } else {
                assert_eq!(rows, 2, "interactive={interactive}: only explicit newline may wrap");
            }
            assert!(
                bounds.contains_rect(clip),
                "interactive={interactive}: overflow must be clipped to the control: {clip:?}/{bounds:?}"
            );
            assert_eq!(h.state().doc, source, "Preview must not rewrite the authored input");
        }
    }
}

#[test]
fn picker_hue_preserves_brightness_and_writes_opaque_alpha() {
    // A hue-only edit must not progressively darken unmultiplied RGB.
    // Exercise the actual canvas/runtime, including fully transparent colors.
    for alpha in [128, 64, 0, 255] {
        let initial = json!({"r":255,"g":64,"b":64,"a":alpha});
        let mut settings = Settings::default();
        settings
            .bindings
            .insert("color".into(), Binding { value: initial.clone(), ..Default::default() });
        let mut h = harness(
            json!([
                {"type":"color_picker","id":"picker","width":360,"height":100,"value":{"bind":"color"}}
            ]),
            settings,
        );
        h.state_mut().state.preview_interactive = true;
        h.run();
        let source = h.state().doc.clone();
        let source_settings = h.state().settings.clone();
        let hue = h.get_by_label("Color picker hue").rect();
        for fraction in [0.5, 0.25, 0.75] {
            click_at(&mut h, egui::pos2(hue.center().x, hue.top() + fraction * hue.height()));
            let color = &h.state().state.runtime.as_ref().unwrap().settings.bindings["color"].value;
            let rgb = [
                color["r"].as_u64().unwrap(),
                color["g"].as_u64().unwrap(),
                color["b"].as_u64().unwrap(),
            ];
            assert_eq!(
                *rgb.iter().max().unwrap(),
                255,
                "Hue changed brightness: alpha={alpha}, color={color}"
            );
            assert!(rgb.iter().min().unwrap().abs_diff(64) <= 1, "Hue changed saturation: {color}");
            // NWN EE 8193.37: the picker has no alpha and writes 255.
            assert_eq!(color["a"], 255);
        }
        assert_eq!(h.state().doc, source);
        assert_eq!(h.state().settings, source_settings);
        h.get_by_label("Reset").click();
        h.run();
        // Opened anew: the authored colour, made opaque as the client's picker does.
        let mut opaque = initial.clone();
        opaque["a"] = json!(255);
        assert_eq!(
            h.state().state.runtime.as_ref().unwrap().settings.bindings["color"].value,
            opaque
        );
    }
}

#[test]
fn close_button_requires_explicit_action_and_removal_stops_closing() {
    let mut h = harness(
        json!([{"type":"button","id":"mg_close","label":"Close","height":30}]),
        Settings::default(),
    );
    h.state_mut().state.preview_interactive = true;
    h.run();
    h.get_by_label("Canvas Button · Close").click();
    h.run();
    assert!(!h.state().state.runtime.as_ref().unwrap().closed);
    h.state_mut().settings.handlers.push(mg_nui::Handler {
        event: "click".into(),
        element: "mg_close".into(),
        action: mg_nui::Action::Close,
        extra: Default::default(),
    });
    h.run();
    h.get_by_label("Canvas Button · Close").click();
    h.run();
    assert!(h.state().state.runtime.as_ref().unwrap().closed);
    h.state_mut().settings.handlers.clear();
    h.run();
    h.get_by_label("Canvas Button · Close").click();
    h.run();
    assert!(!h.state().state.runtime.as_ref().unwrap().closed);
}

#[test]
fn bound_tooltips_follow_their_binds_and_the_enabled_state() {
    // NWN EE 8193.37, np_tips: a disabled button shows its bound disabled
    // tooltip, a new value shows at once, and enabled it shows its tooltip.
    let mut settings = Settings::default();
    for (name, value) in [("on", json!(false)), ("dtip", json!("first disabled"))] {
        settings.bindings.insert(name.into(), Binding { value, ..Default::default() });
    }
    let mut h = harness(
        json!([{"type":"button","label":"Disabled","height":30,"enabled":{"bind":"on"},
            "tooltip":"normal tooltip","disabled_tooltip":{"bind":"dtip"}}]),
        settings,
    );
    h.state_mut().state.preview_interactive = true;
    h.run();
    let tip = |h: &mut Harness<'_, Case>, text: &str| {
        h.get_by_label("Canvas Button · Disabled").hover();
        h.run();
        assert!(h.query_by_label_contains(text).is_some(), "{text} shown");
    };
    tip(&mut h, "first disabled");
    let runtime = h.state_mut().state.runtime.as_mut().unwrap();
    runtime.settings.bindings.get_mut("dtip").unwrap().value = json!("second disabled");
    h.run();
    tip(&mut h, "second disabled");
    let runtime = h.state_mut().state.runtime.as_mut().unwrap();
    runtime.settings.bindings.get_mut("on").unwrap().value = json!(true);
    h.run();
    tip(&mut h, "normal tooltip");
}

#[test]
fn combo_popup_rows_sit_where_the_clients_do() {
    // NWN EE 8193.37, np_combo: the popup's top meets the combo's bottom
    // bevel, entries 8 in from its left and 23 apart.
    let mut h = harness(
        json!([{"type":"combo","value":0,"height":30,"width":100,
            "elements":[["One",0],["Two",1]]}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.preview_interactive = true;
    h.run();
    let combo = h.get_by_label("Canvas Dropdown").rect();
    h.get_by_label("Canvas Dropdown").click();
    h.run();
    let one = h.get_by_label("One").rect();
    let two = h.get_by_label("Two").rect();
    assert_eq!(one.left() - combo.left(), 8.0);
    assert_eq!(one.top(), combo.bottom());
    assert_eq!(two.top() - one.top(), 23.0);
    h.get_by_label("Two").click();
    h.run();
    assert_eq!(h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][0]["value"], 1);
}

#[test]
fn encouraged_buttons_show_their_hover_look() {
    // NWN EE 8193.37, np_misc: an encouraged button breathes between
    // nui_button_n and nui_button_h; the preview shows the peak.
    let pixel = |rgb: [u8; 3]| {
        let mut b = vec![0u8; 18];
        (b[2], b[12], b[14], b[16]) = (2, 1, 1, 24);
        b.extend_from_slice(&[rgb[2], rgb[1], rgb[0]]);
        b
    };
    let mut module = mg_module::Module::new();
    module.set(
        ResKey::parse("nui_skin", ResType::TML).unwrap(),
        b"[button]
normal = \"btn_n\"
hover = \"btn_h\"
"
        .to_vec(),
    );
    module.set(ResKey::parse("btn_n", ResType::TGA).unwrap(), pixel([0, 0, 255]));
    module.set(ResKey::parse("btn_h", ResType::TGA).unwrap(), pixel([255, 0, 0]));
    let shown = |encouraged: bool| {
        let mut h = harness(
            json!([{"type":"button","label":"Go","height":30,"encouraged":encouraged}]),
            Settings::default(),
        );
        let ctx = h.ctx.clone();
        let case = h.state_mut();
        case.assets.prepare(&ctx, None, &module, 0, &case.doc, &case.settings);
        let hover = case.assets.picture("btn_h").unwrap().texture.id();
        h.run();
        h.output().shapes.iter().any(|s| {
            matches!(&s.shape,
            egui::Shape::Mesh(m) if m.texture_id == hover)
        })
    };
    assert!(shown(true));
    assert!(!shown(false));
}

#[test]
fn missing_images_show_the_clients_gui_error_in_the_middle() {
    // NWN EE 8193.37, np_imgmiss: at every aspect and alignment the client
    // draws gui_error at its own size in the middle of the image.
    let mut tga = vec![0u8; 18];
    (tga[2], tga[12], tga[14], tga[16]) = (2, 4, 2, 24);
    tga.extend([255u8; 4 * 2 * 3]);
    let mut module = mg_module::Module::new();
    module.set(ResKey::parse("gui_error", ResType::TGA).unwrap(), tga);
    let mut h = harness(
        json!([{"type":"image","value":"no_such_image","image_aspect":1,"image_halign":2,
            "width":240,"height":60}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    let ctx = h.ctx.clone();
    let case = h.state_mut();
    case.assets.prepare(&ctx, None, &module, 0, &case.doc, &case.settings);
    let error = case.assets.picture("gui_error").unwrap().texture.id();
    h.run();
    let image = h.get_by_label("Canvas Image · no_such_image").rect();
    let drawn = h
        .output()
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Mesh(m) if m.texture_id == error => {
                Some(egui::Rect::from_points(&m.vertices.iter().map(|v| v.pos).collect::<Vec<_>>()))
            }
            _ => None,
        })
        .expect("gui_error drawn");
    assert_eq!(drawn.size(), egui::vec2(4.0, 2.0));
    assert_eq!(drawn.center(), image.center());
}

#[test]
fn charts_and_progress_bars_stretch_like_labels() {
    // NWN EE 8193.37, np_chartin and np_prog: with no width they take the
    // column's, and a chart in a row takes the room its neighbours leave.
    let series = json!([{"type":1,"legend":"C","color":{"r":240,"g":180,"b":80,"a":255},
        "data":[1.0,2.0,3.0]}]);
    let mut h = harness(
        json!([{"type":"button","label":"w300","width":300,"height":30},
            {"type":"chart","value":series,"height":120},
            {"type":"progress","value":0.5,"height":30},
            {"type":"row","height":130,"children":[{"type":"chart","value":series},
                {"type":"button","label":"b","width":100,"height":30}]}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.run();
    let width = h.get_by_label("Canvas Button · w300").rect().width();
    let charts: Vec<_> = h.get_all_by_label("Canvas Chart").map(|c| c.rect()).collect();
    assert_eq!(charts[0].width(), width);
    assert_eq!(h.get_by_label("Canvas Progress bar").rect().width(), width);
    // In the client its two columns span 16..199: a chart 192 wide.
    assert_eq!(charts[1].width(), 192.0);
    // The client lights the column under the pointer and shows its value.
    h.hover_at(charts[0].center());
    h.run();
    assert!(h.query_by_label("2.00").is_some());
}

#[test]
fn image_buttons_without_their_picture_show_gui_error() {
    // NWN EE 8193.37, np_bimg: drawn across the button like any picture.
    let mut tga = vec![0u8; 18];
    (tga[2], tga[12], tga[14], tga[16]) = (2, 1, 1, 24);
    tga.extend([255u8; 3]);
    let mut module = mg_module::Module::new();
    module.set(ResKey::parse("gui_error", ResType::TGA).unwrap(), tga);
    let mut h = harness(
        json!([{"type":"button_image","label":"no_such_image","width":64,"height":64}]),
        Settings::default(),
    );
    let ctx = h.ctx.clone();
    let case = h.state_mut();
    case.assets.prepare(&ctx, None, &module, 0, &case.doc, &case.settings);
    let error = case.assets.picture("gui_error").unwrap().texture.id();
    h.run();
    assert!(h.output().shapes.iter().any(|s| matches!(&s.shape,
        egui::Shape::Mesh(m) if m.texture_id == error)));
}

#[test]
fn choice_entries_keep_their_150_whatever_the_width() {
    // NWN EE 8193.37, np_opts: in a 200-wide Options the second entry still
    // starts 154 in, and clicking 3/4 across picks the first.
    let mut h = harness(
        json!([{"type":"options","elements":["Narrow","Two"],"value":0,"direction":0,
            "width":200,"height":30}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.preview_interactive = true;
    h.run();
    let options = h.get_by_label("Canvas Options").rect();
    click_at(&mut h, options.left_center() + egui::vec2(150.0, 0.0));
    assert_eq!(h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][0]["value"], 0);
    click_at(&mut h, options.left_center() + egui::vec2(160.0, 0.0));
    assert_eq!(h.state().state.runtime.as_ref().unwrap().doc["root"]["children"][0]["value"], 1);
}

#[test]
fn progress_over_one_draws_past_its_frame_and_long_combo_lists_scroll() {
    // NWN EE 8193.37, np_prog (1.5) and np_combo3 (30 entries, 297 high).
    let entries: Vec<_> = (0..30).map(|i| json!([format!("Entry {i}"), i])).collect();
    let mut h = harness(
        json!([{"type":"progress","value":1.5,"width":300,"height":30,
                "foreground_color":{"r":240,"g":40,"b":40,"a":255}},
            {"type":"combo","value":0,"height":30,"width":200,"elements":entries}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.preview_interactive = true;
    h.run();
    let bar = h.get_by_label("Canvas Progress bar").rect();
    let fill = h
        .output()
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.fill == egui::Color32::from_rgb(240, 40, 40) => Some(r.rect),
            _ => None,
        })
        .unwrap();
    assert_eq!(fill.width(), (bar.width() - 8.0) * 1.5);
    h.get_by_label("Canvas Dropdown").click();
    h.run();
    let first = h.get_by_label("Entry 0").rect();
    assert!(h.query_by_label("Entry 12").is_some());
    assert!(h.query_by_label("Entry 13").is_none(), "past the 297 the client shows");
    h.hover_at(first.center());
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -1000.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    h.run();
    assert!(h.query_by_label("Entry 29").is_some());
}

/// A combo's popup scrolls as a group, a list and a text do: its bar is
/// dragged and clicked (it could not be), and the wheel over it is its
/// own (the last pass's item 15, seen by the NUI drawing fixer).
#[test]
fn a_combo_popup_s_bar_is_dragged_and_clicked() {
    let entries: Vec<_> = (0..30).map(|i| json!([format!("Entry {i}"), i])).collect();
    let mut h = harness(
        json!([{"type":"combo","value":0,"height":30,"width":200,"elements":entries}]),
        Settings::default(),
    );
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.preview_interactive = true;
    h.run();
    h.get_by_label("Canvas Dropdown").click();
    h.run();
    let bar = h.get_by_label("Scroll the list").rect();
    assert!(h.query_by_label("Entry 29").is_none());
    // A click on the lower end button: one entry on.
    click_at(&mut h, bar.center_bottom() - egui::vec2(0.0, 4.0));
    assert!(h.query_by_label("Entry 13").is_some(), "one entry on");
    // The thumb dragged to the track's end: the last entries.
    drag(&mut h, bar.center(), egui::vec2(0.0, bar.height() / 2.0 - 19.0));
    assert!(h.query_by_label("Entry 29").is_some(), "dragged to the end");
    // The wheel over it, back to the start, taken by it.
    let first = h.get_by_label("Entry 29").rect();
    h.hover_at(first.center());
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, 1000.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    h.run();
    assert!(h.query_by_label("Entry 0").is_some());
    assert_eq!(h.ctx.input(|i| i.smooth_scroll_delta.y), 0.0, "the wheel taken");
}

#[test]
fn content_starts_under_the_clients_33_point_title_bar() {
    // NWN EE 8193.37, np_group: a window's first control (margin 2) is 43
    // points under its top: a 33-point title bar, then the body's 8.
    let mut h =
        harness(json!([{"type":"button","label":"First","height":30}]), Settings::default());
    h.state_mut().state.zoom = 1.0;
    h.run();
    let window = h.get_by_label("Canvas window").rect();
    assert_eq!(window.height(), 33.0);
    assert_eq!(h.get_by_label("Canvas Button · First").rect().top() - window.top(), 43.0);
}

#[test]
fn screen_preview_caps_ui_scale_at_the_screen_height_over_720() {
    // NWN EE 8193.37: ui.scale 1.5 on a 993-high client draws at 1.38.
    let mut h =
        harness(json!([{"type":"button","label":"Scaled","height":30}]), Settings::default());
    h.state_mut().state.zoom = 1.0;
    h.state_mut().state.preview_scale = 1.5;
    h.run();
    let width = |h: &Harness<'_, Case>| h.get_by_label("Canvas Button · Scaled").rect().width();
    assert_eq!(width(&h), 225.0);
    h.state_mut().state.screen_preview = true;
    h.state_mut().state.screen_size = egui::vec2(1280.0, 720.0);
    h.run();
    assert_eq!(width(&h), 150.0);
    assert!(h.query_by_label_contains("UI scale 100%").is_some());
}

#[test]
fn bound_slider_values_are_clamped_into_their_bound_range() {
    // NWN EE 8193.37, np_slider: 100 in 0..8 reads back 8; raising min to 5
    // turns 0 into 5. A correction: the source keeps its value.
    let mut settings = Settings::default();
    for (name, value) in [("v", json!(100)), ("lo", json!(0)), ("hi", json!(8))] {
        settings.bindings.insert(name.into(), Binding { value, ..Default::default() });
    }
    let mut h = harness(
        json!([{"type":"slider","value":{"bind":"v"},"min":{"bind":"lo"},"max":{"bind":"hi"},
            "step":1,"height":30,"width":300}]),
        settings,
    );
    h.state_mut().state.preview_interactive = true;
    h.run();
    let value = |h: &Harness<'_, Case>| {
        h.state().state.runtime.as_ref().unwrap().settings.bindings["v"].value.clone()
    };
    assert_eq!(value(&h), json!(8));
    let runtime = h.state_mut().state.runtime.as_mut().unwrap();
    runtime.settings.bindings.get_mut("v").unwrap().value = json!(0);
    runtime.settings.bindings.get_mut("lo").unwrap().value = json!(5);
    h.run();
    assert_eq!(value(&h), json!(5));
    assert_eq!(h.state().settings.bindings["v"].value, json!(100));
}

/// A correction the simulation has nowhere to write (a combo or a slider
/// bound to a bind the settings don't have, as a window imported without
/// its settings; a list's row past what its bind holds) is not asked for:
/// it was tried again every frame, the canvas repainting without end and
/// the event line saying "Missing preview bind" over everything else.
#[test]
fn a_correction_with_nowhere_to_go_is_not_asked_for_every_frame() {
    let mut settings = Settings::default();
    settings.bindings.insert("short".into(), Binding { value: json!([5]), ..Default::default() });
    let entries = json!([["First", 0], ["Second", 1]]);
    for control in [
        json!({"type":"combo","height":30,"elements":entries,"value":{"bind":"choice"}}),
        json!({"type":"slider","height":30,"min":5,"max":9,"value":{"bind":"choice"}}),
        json!({"type":"list","row_count":3,"row_height":30,"height":120,"row_template":[[
            {"type":"combo","elements":entries,"value":{"bind":"short"}},0,true]]}),
        json!({"type":"list","row_count":3,"row_height":30,"height":120,"row_template":[[
            {"type":"slider","min":7,"max":9,"value":{"bind":"short"}},0,true]]}),
    ] {
        let mut h = harness(json!([control]), settings.clone());
        h.state_mut().state.preview_interactive = true;
        // (The first frames: the session made, the skin looked for.)
        for _ in 0..3 {
            h.step();
        }
        let runtime = h.state().state.runtime.as_ref().unwrap();
        // (The row the bind does hold was corrected: 5 is no entry's, and
        // under the slider's 7.)
        let held = &runtime.settings.bindings["short"].value;
        assert!(control["type"] != "list" || *held != json!([5]), "{control}: {held}");
        let before = (runtime.settings.clone(), runtime.doc.clone());
        for frame in 0..3 {
            h.step();
            let runtime = h.state().state.runtime.as_ref().unwrap();
            assert_eq!(runtime.last_event.find("Missing preview"), None, "{control}");
            assert!(before == (runtime.settings.clone(), runtime.doc.clone()));
            let root = h.output().viewport_output.get(&egui::ViewportId::ROOT);
            let again = root.is_some_and(|v| v.repaint_delay.is_zero());
            assert!(!again, "{control}: frame {frame} asks for the next");
        }
    }
}

#[test]
fn native_dropdown_corrects_missing_selection_without_clicking_or_editing_source() {
    // GUI-created nui_choices_s, NWN EE89.8193.37-17: empty retains -1,
    // singleton selects 42, multiple entries select the first ID. Clear/restore
    // retains a valid ID. A correction is not a synthetic click.
    for (entries, expected) in [
        (json!([]), json!(-1)),
        (json!([["Only choice 42", 42]]), json!(42)),
        (json!([["First", 0], ["Second", 1]]), json!(0)),
    ] {
        let mut settings = Settings::default();
        for (name, value) in [("options", entries.clone()), ("choice", json!(-1))] {
            settings.bindings.insert(name.into(), Binding { value, ..Default::default() });
        }
        settings.handlers.push(mg_nui::Handler {
            event: "click".into(),
            element: "dropdown".into(),
            action: mg_nui::Action::Close,
            extra: Default::default(),
        });
        let mut h = harness(
            json!([{
                "type":"combo", "id":"dropdown", "height":30,
                "elements":{"bind":"options"}, "value":{"bind":"choice"}
            }]),
            settings,
        );
        let source = h.state().doc.clone();
        let settings = h.state().settings.clone();
        h.state_mut().state.preview_interactive = true;
        h.run();
        let runtime = h.state().state.runtime.as_ref().unwrap();
        assert_eq!(runtime.settings.bindings["choice"].value, expected);
        assert!(!runtime.closed, "normalization must not run the click handler");
        if entries.as_array().unwrap().len() == 2 {
            let runtime = h.state_mut().state.runtime.as_mut().unwrap();
            runtime.settings.bindings.get_mut("choice").unwrap().value = json!(1);
            runtime.settings.bindings.get_mut("options").unwrap().value = json!([]);
            h.run();
            assert_eq!(
                h.state().state.runtime.as_ref().unwrap().settings.bindings["choice"].value,
                1
            );
            h.state_mut()
                .state
                .runtime
                .as_mut()
                .unwrap()
                .settings
                .bindings
                .get_mut("options")
                .unwrap()
                .value = entries;
            h.run();
            assert_eq!(
                h.state().state.runtime.as_ref().unwrap().settings.bindings["choice"].value,
                1
            );
            h.state_mut()
                .state
                .runtime
                .as_mut()
                .unwrap()
                .settings
                .bindings
                .get_mut("choice")
                .unwrap()
                .value = json!(-1);
            h.run();
            assert_eq!(
                h.state().state.runtime.as_ref().unwrap().settings.bindings["choice"].value,
                0
            );
        }
        assert!(!h.state().state.runtime.as_ref().unwrap().closed);
        assert_eq!(h.state().doc, source);
        assert_eq!(h.state().settings, settings);
    }
}
