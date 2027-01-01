//! Shortcuts for a link's condition. The scripts are ordinary, editable
//! module resources. Compile all of them before offering a single edit.

use super::{Action, Command, Edit, GffPath, Moonglow, ResKey, ResRef, ResType, Struct, Ui, Value};
use mg_module::dialog::END_SCRIPT;
use mg_uikit::{KitButton, PopupMenu as _};

const ENDS: [&str; 2] = ["EndConversation", "EndConverAbort"];

pub(super) fn button(ui: &Ui) -> KitButton {
    KitButton::new(None, "Quick Scripts")
        .opens(false)
        .text_size(egui::TextStyle::Button.resolve(ui.style()).size)
}

fn empty(link: &Struct) -> bool {
    link.get("Active").is_none_or(|v| matches!(v, Value::ResRef(s) if s.is_empty()))
        && link.get("ConditionParams").is_none_or(|v| matches!(v, Value::List(l) if l.is_empty()))
}

pub(super) fn menu(
    app: &mut Moonglow,
    ui: &mut Ui,
    key: ResKey,
    root: &Struct,
    path: &GffPath,
    viewed: bool,
) -> Option<Action> {
    let why = if viewed {
        Some("This conversation is read-only")
    } else if app.game.is_none() {
        Some("Set the game folder in Options first")
    } else if !path.get(root).is_some_and(empty) {
        Some("Clear the condition script and its parameters first")
    } else {
        None
    };
    let id = egui::Id::unique(("quick-scripts", key, &path.0));
    let open = egui::Popup::is_id_open(ui.ctx(), id);
    let button = button(ui).opens(open).tip("Write and compile a condition for this line");
    let response = ui.add_enabled(why.is_none(), button);
    if let Some(why) = why {
        response.on_disabled_hover_text(why);
        return None;
    }
    let popup = egui::Popup::menu(&response).id(id).style(mg_uikit::menu_style);
    let picked = popup
        .show_menu(|ui| {
            mg_uikit::menu_rows(ui);
            let mut pick = None;
            let ends = endings(app, key, root);
            ui.set_min_width(186.0);
            let first = ui.add_enabled(ends.is_some(), egui::Button::new("First Conversation"));
            let clicked = first
                .on_hover_text("Put the first greeting above other one-line greetings")
                .on_disabled_hover_text("This conversation already has a custom end script")
                .clicked();
            match &ends {
                None => {
                    mg_uikit::menu_note(ui, "Custom end scripts in use");
                }
                Some(First { ends: [End::Installed(_), End::Installed(_)], .. }) => {}
                Some(_) => {
                    mg_uikit::menu_note(ui, "Sets normal and aborted end scripts");
                }
            }
            if clicked {
                pick = ends.map(When::First);
                ui.close();
            }
            mg_uikit::menu_separator(ui);
            mg_uikit::menu_heading(ui, "Player Race");
            let game = app.game.as_ref()?;
            let names = mg_rules::ChoiceColumns { name: Some("Name"), label: Some("Label") };
            let mut any = false;
            if let (Ok(table), Ok(choices)) =
                (game.table("racialtypes"), game.choice_list("racialtypes", names))
            {
                for race in choices.iter().filter(|c| mg_rules::bodies::player_race(&table, c.row))
                {
                    any = true;
                    if ui
                        .button(&race.text)
                        .on_hover_text(format!("Use row {} of racialtypes.2da", race.row))
                        .clicked()
                    {
                        pick = Some(When::Race(race.row));
                        ui.close();
                    }
                }
            }
            if !any {
                mg_uikit::menu_note(ui, "No player races found in racialtypes.2da");
            }
            pick
        })?
        .inner?;
    match command(app, key, path, picked) {
        Ok(cmd) => {
            let made = crate::plugin_events::Made::new_in(app.ws.as_ref()?, &cmd, "wizard");
            Some(Action::Apply(crate::plugin_events::with_plugins(app, cmd, &made)))
        }
        Err(e) => {
            app.log.error(format!("Quick Scripts: {e}"));
            None
        }
    }
}

enum When {
    First(First),
    Race(usize),
}

#[derive(Clone, Copy)]
enum End {
    Empty,
    Walk,
    Installed(ResRef),
}

struct First {
    id: String,
    ends: [End; 2],
}

/// The local is specific to the conversation. Encode the name's bytes
/// so even an unusual ResRef cannot become part of the script syntax.
fn local(key: ResKey) -> String {
    format!("MG_TALK_{}", mg_core::sha1::hex(&key.resref.as_bytes().to_ascii_lowercase()))
}

/// A second line in the same conversation can use the same end scripts.
/// An edited or unfamiliar one stays entirely under the builder's control.
fn endings(app: &Moonglow, key: ResKey, root: &Struct) -> Option<First> {
    let module = &app.ws.as_ref()?.module;
    let mut marker = None;
    let mut ends = [End::Empty; 2];
    for (end, field) in ends.iter_mut().zip(ENDS) {
        if root.get(field).is_none() {
            continue;
        }
        let name = root.resref(field)?;
        if name.is_empty() {
            continue;
        }
        if name.as_bytes().eq_ignore_ascii_case(END_SCRIPT.as_bytes()) {
            *end = End::Walk;
            continue;
        }
        let nss = ResKey::new(name, ResType::NSS);
        let source = std::str::from_utf8(module.get(&nss)?).ok()?;
        // A renamed or copied dialogue still calls its original scripts.
        // Accept only a whole generated script with a well-formed marker.
        let id = source.split('"').nth(1)?;
        let hex = id.strip_prefix("MG_TALK_")?;
        if hex.is_empty()
            || hex.len() > ResRef::MAX_LEN * 2
            || !hex.len().is_multiple_of(2)
            || !hex.bytes().all(|c| c.is_ascii_hexdigit())
            || marker.is_some_and(|other| other != id)
            || app.scripts.get(&nss).is_some_and(|s| s.is_dirty())
            || ![false, true].into_iter().any(|walk| source.lines().eq(finish(id, walk).lines()))
        {
            return None;
        }
        marker = Some(id);
        *end = End::Installed(name);
    }
    Some(First { id: marker.map(str::to_owned).unwrap_or_else(|| local(key)), ends })
}

fn first(id: &str) -> String {
    format!(
        r#"// First conversation with this speaker.
int StartingConditional()
{{
    object oPC = GetPCSpeaker();
    if (!GetIsPC(oPC)) return FALSE;
    // A one-line greeting loses the PC before its end script runs.
    SetLocalObject(OBJECT_SELF, "{id}", oPC);
    return !GetLocalInt(oPC, "{id}_" + GetObjectUUID(OBJECT_SELF));
}}
"#
    )
}

fn finish(id: &str, walk: bool) -> String {
    let resume = if walk {
        format!("    ExecuteScript(\"{END_SCRIPT}\", OBJECT_SELF);\n")
    } else {
        String::new()
    };
    format!(
        r#"// Count a conversation once, on normal exit or cancellation.
void main()
{{
    object oPC = GetPCSpeaker();
    if (!GetIsObjectValid(oPC))
        oPC = GetLocalObject(OBJECT_SELF, "{id}");
    DeleteLocalObject(OBJECT_SELF, "{id}");
    if (GetIsPC(oPC))
        SetLocalInt(oPC, "{id}_" + GetObjectUUID(OBJECT_SELF), TRUE);
{resume}}}
"#
    )
}

fn command(app: &Moonglow, key: ResKey, path: &GffPath, when: When) -> Result<Command, String> {
    let game = app.game.as_deref().ok_or("No game data")?;
    let module = &app.ws.as_ref().ok_or("No module")?.module;
    let naming = module.project_file.naming_for(ResType::NSS);
    let mut edits: Vec<Edit> = Vec::new();
    let mut make = |prefix: &str, source: String| -> Result<ResRef, String> {
        let taken = |name: &str| {
            // A Script Wizard can still be open over the editor.
            app.script_wizard.as_ref().is_some_and(|w| w.name.trim().eq_ignore_ascii_case(name))
                || [ResType::NSS, ResType::NCS, ResType::NDB].into_iter().any(|ty| {
                    ResKey::parse(name, ty).is_none_or(|k| {
                        module.contains(&k)
                            || game.resman.contains(&k)
                            || app.scripts.contains_key(&k)
                            || edits.iter().any(|e| e.key() == &k)
                    })
                })
        };
        let name = naming.numbered(prefix, 1, &taken).ok_or("No free script name")?;
        let nss = ResKey::new(name, ResType::NSS);
        let ncs = ResKey::new(name, ResType::NCS);
        let bytes = crate::script_view::compile_source(app, nss, &source).map_err(|e| e.message)?;
        edits.push(Edit::SetResource { key: nss, data: Some(crate::text::encode_script(&source)) });
        edits.push(Edit::SetResource { key: ncs, data: Some(bytes) });
        Ok(name)
    };
    let mut set: Vec<Edit> = Vec::new();
    let condition = match when {
        When::Race(row) => make(
            "sc_",
            format!(
                r#"// Player race (racialtypes.2da).
int StartingConditional()
{{
    object oPC = GetPCSpeaker();
    return GetIsPC(oPC) && GetRacialType(oPC) == {row};
}}
"#
            ),
        )?,
        When::First(First { id, ends }) => {
            let condition = make("sc_", first(&id))?;
            let mut handlers = [None; 2];
            for (field, end) in ENDS.into_iter().zip(ends) {
                if let End::Installed(name) = end {
                    // Nasher projects keep source alone. Rebuild a missing
                    // binary once, in the same undo step as the condition.
                    let ncs = ResKey::new(name, ResType::NCS);
                    if !module.contains(&ncs) && !set.iter().any(|e| e.key() == &ncs) {
                        let nss = ResKey::new(name, ResType::NSS);
                        let source = crate::text::decode_script(
                            module.get(&nss).ok_or("Missing end script")?,
                        );
                        let bytes = crate::script_view::compile_source(app, nss, &source)
                            .map_err(|e| e.message)?;
                        set.push(Edit::SetResource { key: ncs, data: Some(bytes) });
                    }
                    continue;
                }
                let walk = matches!(end, End::Walk);
                let slot = &mut handlers[usize::from(walk)];
                let name = match *slot {
                    Some(name) => name,
                    None => *slot.insert(make("at_", finish(&id, walk))?),
                };
                set.push(Edit::SetField {
                    key,
                    path: GffPath::root(),
                    label: field.into(),
                    value: Some(Value::resref(name)),
                });
            }
            condition
        }
    };
    edits.extend(set);
    edits.push(Edit::SetField {
        key,
        path: path.clone(),
        label: "Active".into(),
        value: Some(Value::resref(condition)),
    });
    Ok(Command::new(format!("Quick Scripts: {condition}"), edits))
}
