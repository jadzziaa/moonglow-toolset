//! Sound Properties (`TdlgSoundEdit`): Basic (sounds, volume), Positioning,
//! Advanced (timing, play style and order, interval, variations),
//! Variables, Comments.

use egui::Ui;
use mg_core::{ResRef, ResType};
use mg_edit::{Command, Edit};
use mg_gff::{FieldType, Struct, Value};
use mg_module::palette::BlueprintKind;
use mg_uikit::Controls as _;

use super::Form;
use crate::Action;
use crate::audio::Channel;

pub(super) const PAGES: [&str; 5] = ["Basic", "Positioning", "Advanced", "Variables", "Comments"];

pub(super) fn page(f: &mut Form<'_>, ui: &mut Ui, page: &str) {
    match page {
        "Basic" => basic(f, ui),
        "Positioning" => positioning(f, ui),
        "Advanced" => advanced(f, ui),
        _ => f.memo(ui, "Comments", "Comment"),
    }
}

fn basic(f: &mut Form<'_>, ui: &mut Ui) {
    super::form_grid(ui, ("uts-basic", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        f.name_and_tag(ui, "LocName");
        crate::widgets::field_label(ui, "Category");
        f.category(ui, BlueprintKind::Sound);
        ui.end_row();
        crate::widgets::field_label(ui, "Volume");
        f.slider(ui, "Volume", "Volume", 0..=127);
        ui.end_row();
    });
    ui.separator();
    crate::widgets::field_label(ui, "List of sounds to play");
    sound_list(f, ui);
}

/// The Sounds list: add (picker), remove, move up and down.
fn sound_list(f: &mut Form<'_>, ui: &mut Ui) {
    let base = f.path.clone();
    let sounds: Vec<ResRef> = f
        .root
        .list("Sounds")
        .unwrap_or(&[])
        .iter()
        .map(|s| s.resref("Sound").unwrap_or(ResRef::EMPTY))
        .collect();
    let sel_id = f.id("uts-selected");
    let mut selected: Option<usize> =
        ui.data(|d| d.get_temp(sel_id)).filter(|&i: &usize| i < sounds.len());
    let id = f.id("uts-list");
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_min_height(120.0);
        // (No wider than the room: the rows fill the list's width.)
        ui.set_min_width(260.0_f32.min(ui.available_width()));
        let texts: Vec<String> = sounds.iter().map(ResRef::to_string).collect();
        let names: Vec<&str> = texts.iter().map(String::as_str).collect();
        let picked = crate::list_keys::choice_list(ui, id, "Sounds", &names, selected, None, None);
        if picked.to.is_some() {
            selected = picked.to;
        }
    });
    let key = f.key;
    let add_id = f.id("uts-add");
    let edit = |what: &str, edits: Vec<Edit>| Action::Apply(Command::new(what, edits));
    let item = |r: ResRef| {
        let mut s = Struct::new(0);
        s.set("Sound", Value::resref(r));
        s
    };
    super::row(ui, |ui| {
        let pick_id = add_id;
        if let Some(r) = f.app.take_pick(pick_id).filter(|r| !r.is_empty()) {
            f.app.actions.push(edit(
                "Add sound",
                vec![Edit::insert_item(key, base.clone(), "Sounds", sounds.len(), item(r))],
            ));
        }
        if ui.button("Add Sounds…").clicked() {
            f.app.open_picker(pick_id, "Add a sound", &[ResType::WAV]);
        }
        let remove = |i: usize| Edit::remove_item(key, base.clone(), "Sounds", i);
        let insert =
            |i: usize, r: ResRef| Edit::insert_item(key, base.clone(), "Sounds", i, item(r));
        if ui.add_enabled(selected.is_some(), egui::Button::new("Remove")).clicked()
            && let Some(i) = selected
        {
            f.app.actions.push(edit("Remove sound", vec![remove(i)]));
            selected = None;
        }
        let up = selected.is_some_and(|i| i > 0);
        if ui.add_enabled(up, egui::Button::new("Move Up")).clicked()
            && let Some(i) = selected
        {
            f.app.actions.push(edit("Move sound up", vec![remove(i), insert(i - 1, sounds[i])]));
            selected = Some(i - 1);
        }
        // Play the selected sound (else the first) at the blueprint's
        // volume; Stop.
        let volume = f.root.integer("Volume").unwrap_or(127).clamp(0, 127) as f32 / 127.0;
        let play = selected.or((!sounds.is_empty()).then_some(0));
        if ui
            .add_enabled(play.is_some(), egui::Button::new("Play"))
            .on_hover_text("Play the selected sound")
            .clicked()
            && let Some(i) = play
        {
            f.app.play_sound(Channel::Preview, sounds[i], volume, false);
        }
        if ui.button("Stop").clicked() {
            f.app.stop_sound(Channel::Preview);
        }
        let down = selected.is_some_and(|i| i + 1 < sounds.len());
        if ui.add_enabled(down, egui::Button::new("Move Down")).clicked()
            && let Some(i) = selected
        {
            f.app.actions.push(edit("Move sound down", vec![remove(i), insert(i + 1, sounds[i])]));
            selected = Some(i + 1);
        }
    });
    ui.data_mut(|d| match selected {
        Some(i) => {
            d.insert_temp(sel_id, i);
        }
        None => d.remove::<usize>(sel_id),
    });
}

fn positioning(f: &mut Form<'_>, ui: &mut Ui) {
    let positional = f.int("Positional") != 0;
    let random = f.int("RandomPosition") != 0;
    // (label, Positional, RandomPosition)
    let choices = [
        ("Plays everywhere in area", false, false),
        ("Plays from a random position each time it is played", true, true),
        ("Plays from a specific position", true, false),
    ];
    let looping = f.int("Looping") != 0;
    f.mark_mixed_inline(ui, &["Positional", "RandomPosition"]);
    for (text, p, r) in choices {
        let on = positional == p && (!p || random == r);
        if ui.radio_button(on, text).clicked() && !on {
            // Aurora sets the priority group with it.
            let priority = i64::from(mg_module::blueprints::sound_priority(looping, p));
            f.set_many(
                "Positioning",
                &[
                    ("Positional", i64::from(p), FieldType::Byte),
                    ("RandomPosition", i64::from(r), FieldType::Byte),
                    ("Priority", priority, FieldType::Byte),
                ],
            );
        }
    }
    ui.separator();
    super::form_grid(ui, ("uts-pos", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        ui.add_enabled_ui(positional, |ui| crate::widgets::field_label(ui, "Cutoff distance (m)"));
        ui.add_enabled_ui(positional, |ui| {
            f.spin_float(ui, "Cutoff distance", "MaxDistance", 0.0..=32000.0, 0.5, 10.0)
        });
        ui.end_row();
        ui.add_enabled_ui(positional, |ui| {
            crate::widgets::field_label(ui, "Max volume distance (m)")
        });
        ui.add_enabled_ui(positional, |ui| {
            f.float(ui, "Max volume distance", "MinDistance", 0.0..=32000.0, 0.5)
        });
        ui.end_row();
        let rand = positional && random;
        ui.add_enabled_ui(rand, |ui| crate::widgets::field_label(ui, "West-East random range (m)"));
        ui.add_enabled_ui(rand, |ui| {
            f.spin_float(ui, "West-east random range", "RandomRangeX", 0.0..=32000.0, 0.5, 1.0)
        });
        ui.end_row();
        ui.add_enabled_ui(rand, |ui| {
            crate::widgets::field_label(ui, "North-South random range (m)")
        });
        ui.add_enabled_ui(rand, |ui| {
            f.spin_float(ui, "North-south random range", "RandomRangeY", 0.0..=32000.0, 0.5, 1.0)
        });
        ui.end_row();
        crate::widgets::field_label(ui, "Height (m)");
        f.float(ui, "Height", "Elevation", -10.0..=10.0, 0.1);
        ui.end_row();
    });
}

const HOURS: [&str; 24] = [
    "12 AM", "1 AM", "2 AM", "3 AM", "4 AM", "5 AM", "6 AM", "7 AM", "8 AM", "9 AM", "10 AM",
    "11 AM", "12 PM", "1 PM", "2 PM", "3 PM", "4 PM", "5 PM", "6 PM", "7 PM", "8 PM", "9 PM",
    "10 PM", "11 PM",
];

fn advanced(f: &mut Form<'_>, ui: &mut Ui) {
    super::form_grid(ui, ("uts-adv", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
        crate::widgets::field_label(ui, "Blueprint ResRef");
        f.blueprint_resref(ui);
        ui.end_row();
        crate::widgets::field_label(ui, "Active");
        f.check(ui, "", "Active");
        ui.end_row();
        crate::widgets::field_label(ui, "Pitch variation (octaves)");
        f.float(ui, "Pitch variation", "PitchVariation", 0.0..=1.0, 0.01);
        ui.end_row();
        crate::widgets::field_label(ui, "Volume variation");
        f.slider(ui, "Volume variation", "VolumeVrtn", 0..=127);
        ui.end_row();
        crate::widgets::field_label(ui, "Variables");
        f.variables(ui);
        ui.end_row();
    });
    f.update_instances(ui);
    ui.separator();

    crate::widgets::field_label(ui, "When to play");
    let times = f.int("Times");
    super::row(ui, |ui| {
        f.mark_mixed_inline(ui, &["Times"]);
        for (text, v) in [("Always", 3), ("Day", 1), ("Night", 2), ("Specific hours", 0)] {
            if ui.radio_button(times == v, text).clicked() && times != v {
                f.set_int("When to play", "Times", v, FieldType::Byte);
            }
        }
    });
    let hours = f.int("Hours");
    ui.add_enabled_ui(times == 0, |ui| {
        f.mark_mixed_inline(ui, &["Hours"]);
        // (Four to a row in a narrow room, the Properties panel's.)
        let per = if super::narrow(ui) { 4 } else { 6 };
        egui::Grid::new(("uts-hours", f.key, per)).num_columns(per).show(ui, |ui| {
            for (bit, text) in HOURS.iter().enumerate() {
                let mut on = hours & (1 << bit) != 0;
                if ui.check_box(&mut on, *text).changed() {
                    let v = if on { hours | (1 << bit) } else { hours & !(1 << bit) };
                    f.set_int("Hours", "Hours", v, FieldType::Dword);
                }
                if bit % per == per - 1 {
                    ui.end_row();
                }
            }
        });
    });
    ui.separator();

    let looping = f.int("Looping") != 0;
    let continuous = f.int("Continuous") != 0;
    let positional = f.int("Positional") != 0;
    let single = f.root.list("Sounds").is_some_and(|l| l.len() == 1);
    crate::widgets::field_label(ui, "Play style");
    super::row(ui, |ui| {
        f.mark_mixed_inline(ui, &["Looping", "Continuous"]);
        // (label, Looping, Continuous), as Aurora writes them; seamless
        // looping takes a single sound, played in order.
        for (text, l, c) in mg_module::blueprints::SOUND_PLAY_STYLES {
            let on = if l { looping } else { !looping && continuous == c };
            let enabled = !l || single || looping;
            if ui
                .add_enabled(enabled, mg_uikit::RadioButton::new(on, text))
                .on_disabled_hover_text("Seamless looping plays a single sound")
                .clicked()
                && !on
            {
                let priority = i64::from(mg_module::blueprints::sound_priority(l, positional));
                let mut fields = vec![
                    ("Looping", i64::from(l), FieldType::Byte),
                    ("Continuous", i64::from(c), FieldType::Byte),
                    ("Priority", priority, FieldType::Byte),
                ];
                if l {
                    fields.push(("Random", 0, FieldType::Byte));
                }
                f.set_many("Play style", &fields);
            }
        }
    });
    crate::widgets::field_label(ui, "Play order");
    let random = f.int("Random") != 0;
    ui.add_enabled_ui(!looping, |ui| {
        super::row(ui, |ui| {
            f.mark_mixed_inline(ui, &["Random"]);
            for (text, v) in [("Sequential", false), ("Random", true)] {
                if ui.radio_button(random == v, text).clicked() && random != v {
                    f.set_int("Play order", "Random", i64::from(v), FieldType::Byte);
                }
            }
        });
    });
    ui.add_enabled_ui(!looping, |ui| {
        super::form_grid(ui, ("uts-interval", f.key)).spacing([12.0, 6.0]).show(ui, |ui| {
            crate::widgets::field_label(ui, "Interval between playing sounds (seconds)");
            f.millis(ui, "Interval", "Interval", 0.0..=60.0, 10.0);
            ui.end_row();
            crate::widgets::field_label(ui, "Interval variation (seconds)");
            f.millis(ui, "Interval variation", "IntervalVrtn", 0.0..=60.0, 10.0);
            ui.end_row();
        });
    });
}
