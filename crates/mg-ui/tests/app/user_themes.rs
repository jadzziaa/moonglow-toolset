//! User themes (the owner's ruling T4, "Themes: 1A 2A 3A 4A 5A"): Options ›
//! Appearance › Theme lists Dark, Light, and the theme files of the
//! themes folder; one chosen is applied on OK, read again when it changes
//! on disk, and kept to its base where it does not read; its script and
//! conversation editors' colors are used where Options chooses none; the
//! text of a chosen file under 4.5:1 is named under the list; the Light
//! theme switch of older settings files reads as the Light theme.

use crate::common::*;
use mg_uikit::user_theme::UserTheme;
use mg_uikit::{Theme, Tokens};

const SEA: &str = "name = \"Deep Sea\"\nbase = \"dark\"\n[colors]\npanel = \"#101d23\"\n\
                   accent-fill = \"#0f6b63\"\n[script]\ncomment = \"#6fb59a\"\n\
                   [conversation]\nnpc = \"#ff8f7a\"\n";
const PARCHMENT: &str = "name = \"Parchment\"\nbase = \"light\"\n[colors]\n\
                         panel = \"#f3ecdc\"\naccent-fill = \"#9e3324\"\n";

/// A scratch themes folder of `files` (name, text).
fn themes(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = mg_testkit::scratch_dir(name).join("themes");
    std::fs::create_dir_all(&dir).unwrap();
    for (file, text) in files {
        std::fs::write(dir.join(file), text).unwrap();
    }
    dir
}

fn parsed(text: &str) -> UserTheme {
    UserTheme::parse(text).unwrap().theme
}

/// A window with the themes folder `dir`.
fn window(dir: &std::path::Path) -> Harness<'static, Moonglow> {
    let mut app = app_with(Vec::new());
    app.themes_dir = Some(dir.to_owned());
    let mut h = window_harness(app);
    settle(&mut h);
    h
}

fn open_appearance(h: &mut Harness<'_, Moonglow>) {
    h.state_mut().actions.push(mg_ui::Action::OptionsDialog);
    settle(h);
    h.get_by_label("General").click();
    settle(h);
}

fn ok(h: &mut Harness<'_, Moonglow>) {
    h.get_by_label("Options header").get_by_label("OK").click();
    settle(h);
}

/// A file's modified time set later than it was, as an editor's save
/// makes it (the second's look then sees it, whatever the clock's grain).
fn rewrite(path: &std::path::Path, text: &str) {
    let later =
        std::fs::metadata(path).unwrap().modified().unwrap() + std::time::Duration::from_secs(10);
    std::fs::write(path, text).unwrap();
    std::fs::File::options().write(true).open(path).unwrap().set_modified(later).unwrap();
}

/// The list: Dark, Light, then each file by its name; one chosen is
/// applied on OK (not before), with its base; Dark again puts the
/// built-in tokens back.
#[test]
fn the_list_shows_the_files_and_ok_applies_the_one_chosen() {
    let dir = themes("user-themes-list", &[("sea.toml", SEA), ("parchment.toml", PARCHMENT)]);
    let mut h = window(&dir);
    assert_eq!(mg_uikit::tokens(&h.ctx), Tokens::DARK);
    open_appearance(&mut h);
    assert_eq!(theme_dropdown(&mut h).accesskit_node().value().as_deref(), Some("Dark"));
    theme_dropdown(&mut h).click();
    settle(&mut h);
    // In order: the two built-in themes, then the files by name.
    let row =
        |h: &Harness<'_, Moonglow>, name: &str| h.get_all_by_label(name).last().unwrap().rect();
    let tops: Vec<f32> =
        ["Dark", "Light", "Deep Sea", "Parchment"].iter().map(|n| row(&h, n).top()).collect();
    assert!(tops.windows(2).all(|w| w[0] < w[1]), "{tops:?}");
    h.get_all_by_label("Parchment").last().unwrap().click();
    settle(&mut h);
    assert_eq!(mg_uikit::tokens(&h.ctx), Tokens::DARK, "not before OK");
    ok(&mut h);
    let s = &h.state().settings;
    assert_eq!((s.theme_file.as_deref(), s.light_theme), (Some("parchment.toml"), true));
    assert_eq!(mg_uikit::applied(&h.ctx), Some(Theme::Light));
    let want = parsed(PARCHMENT).tokens;
    assert_eq!(mg_uikit::tokens(&h.ctx), want);
    assert_eq!(h.ctx.global_style().visuals.panel_fill, want.panel);
    assert_eq!(h.ctx.global_style().visuals.selection.bg_fill, want.accent_fill);
    // The other file, on the dark base.
    open_appearance(&mut h);
    choose_theme(&mut h, "Deep Sea");
    ok(&mut h);
    assert_eq!(mg_uikit::applied(&h.ctx), Some(Theme::Dark));
    assert_eq!(mg_uikit::tokens(&h.ctx), parsed(SEA).tokens);
    assert!(!h.state().settings.light_theme);
    // Dark: the built-in tokens again, no file kept.
    open_appearance(&mut h);
    choose_theme(&mut h, "Dark");
    ok(&mut h);
    assert_eq!(h.state().settings.theme_file, None);
    assert_eq!(mg_uikit::tokens(&h.ctx), Tokens::DARK);
    assert_eq!(h.ctx.global_style().visuals.panel_fill, Tokens::DARK.panel);
}

/// The file in use changed on disk: taken within a second, with no
/// action of the builder's; a built-in theme's window looks at nothing.
#[test]
fn the_file_in_use_is_read_again_when_it_changes() {
    let dir = themes("user-themes-reload", &[("sea.toml", SEA)]);
    let mut h = window(&dir);
    h.state_mut().settings.theme_file = Some("sea.toml".into());
    settle(&mut h);
    assert_eq!(mg_uikit::tokens(&h.ctx).panel, parsed(SEA).tokens.panel);
    let changed = SEA.replace("#101d23", "#203040");
    rewrite(&dir.join("sea.toml"), &changed);
    advance_clock(&mut h, 1.5);
    settle(&mut h);
    assert_eq!(mg_uikit::tokens(&h.ctx).panel, egui::Color32::from_rgb(0x20, 0x30, 0x40));
    assert_eq!(h.ctx.global_style().visuals.panel_fill, egui::Color32::from_rgb(0x20, 0x30, 0x40));
    // Its base changed too: the window follows it.
    rewrite(&dir.join("sea.toml"), &changed.replace("base = \"dark\"", "base = \"light\""));
    advance_clock(&mut h, 1.5);
    settle(&mut h);
    assert_eq!(mg_uikit::applied(&h.ctx), Some(Theme::Light));
}

/// A file that does not read keeps its base theme (the built-in tokens),
/// and the log names its line; fixed, it is taken.
#[test]
fn a_broken_file_keeps_its_base_and_the_log_names_the_line() {
    let broken = "name = \"Broken\"\nbase = \"light\"\n[colors]\npanel = \"#12345\"\n";
    let dir = themes("user-themes-broken", &[("broken.toml", broken)]);
    let mut h = window(&dir);
    h.state_mut().settings.theme_file = Some("broken.toml".into());
    settle(&mut h);
    assert_eq!(mg_uikit::applied(&h.ctx), Some(Theme::Light), "its base");
    assert_eq!(mg_uikit::tokens(&h.ctx), Tokens::LIGHT);
    let said: Vec<_> = h.state().log.entries.iter().map(|e| e.1.clone()).collect();
    let line = said.iter().find(|m| m.contains("broken.toml")).expect("logged");
    assert!(line.contains("line 4") && line.contains("Light theme"), "{line}");
    assert_eq!(said.iter().filter(|m| m.contains("broken.toml")).count(), 1, "once: {said:?}");
    // Looked at again, unchanged: not logged again.
    advance_clock(&mut h, 1.5);
    settle(&mut h);
    assert_eq!(h.state().log.entries.iter().filter(|e| e.1.contains("broken.toml")).count(), 1);
    // A name that is no token's: a warning with its line, the rest taken.
    rewrite(
        &dir.join("broken.toml"),
        &broken.replace("#12345\"", "#123456\"\npanle = \"#000000\""),
    );
    advance_clock(&mut h, 1.5);
    settle(&mut h);
    assert_eq!(mg_uikit::tokens(&h.ctx).panel, egui::Color32::from_rgb(0x12, 0x34, 0x56));
    let warned =
        h.state().log.entries.iter().any(|e| {
            e.0 == mg_ui::Level::Warning && e.1.contains("line 5") && e.1.contains("panle")
        });
    assert!(warned, "{:?}", h.state().log.entries);
}

/// The colors of the text drawn that contains `words`.
fn colors_of(h: &Harness<'_, Moonglow>, words: &str) -> Vec<egui::Color32> {
    let mut found = Vec::new();
    for s in drawn(h) {
        if let egui::Shape::Text(t) = s {
            let job = &t.galley.job;
            for section in &job.sections {
                if job.text[section.byte_range.start.0..section.byte_range.end.0].contains(words) {
                    found.push(section.format.color);
                }
            }
            if job.text.contains(words) {
                found.extend(t.override_text_color);
                found.push(t.fallback_color);
            }
        }
    }
    found
}

/// The script editor's comment color and the conversation editor's NPC
/// color: the theme file's where Options sets none; Options' own where it
/// does.
#[test]
fn the_editors_colors_follow_the_theme_and_options_win() {
    use mg_core::ResType;
    use mg_module::dialog::{Parent, add_node, new_dialog};
    let dir = themes("user-themes-editors", &[("sea.toml", SEA)]);
    let scratch = mg_testkit::scratch_dir("user-themes-editors-module");
    let path = sample_module(&scratch);
    let mut m = mg_module::Module::open(&path).unwrap();
    let script = ResKey::parse("noted", ResType::NSS).unwrap();
    m.set(script, b"// a quiet note\nvoid main() { }\n".to_vec());
    let talk = ResKey::parse("greet", ResType::DLG).unwrap();
    let mut g = new_dialog();
    add_node(&mut g, Parent::Root, "Well met, traveler.");
    m.set_gff(talk, &g).unwrap();
    m.save().unwrap();
    let mut app = app_with(Vec::new());
    app.themes_dir = Some(dir.clone());
    app.settings.no_last_area = true;
    app.settings.dialog_no_backup = true;
    app.settings.theme_file = Some("sea.toml".into());
    app.open_module(&path);
    let mut h = harness(app, 1400.0, 900.0);
    settle(&mut h);
    h.state_mut().actions.push(mg_ui::Action::OpenResource(script));
    settle(&mut h);
    let comment = egui::Color32::from_rgb(0x6f, 0xb5, 0x9a);
    assert!(
        colors_of(&h, "a quiet note").contains(&comment),
        "{:?}",
        colors_of(&h, "a quiet note")
    );
    h.state_mut().settings.script_style.colors[1] = Some([1, 2, 3]);
    settle(&mut h);
    let mine = colors_of(&h, "a quiet note");
    assert!(
        mine.contains(&egui::Color32::from_rgb(1, 2, 3)) && !mine.contains(&comment),
        "{mine:?}"
    );
    // The conversation's NPC line.
    h.state_mut().actions.push(mg_ui::Action::OpenTab(mg_ui::Tab::Dialog(talk)));
    settle(&mut h);
    let npc = egui::Color32::from_rgb(0xff, 0x8f, 0x7a);
    assert!(colors_of(&h, "Well met").contains(&npc), "{:?}", colors_of(&h, "Well met"));
    h.state_mut().settings.dialog_npc_color = Some([9, 8, 7]);
    settle(&mut h);
    let mine = colors_of(&h, "Well met");
    assert!(mine.contains(&egui::Color32::from_rgb(9, 8, 7)) && !mine.contains(&npc), "{mine:?}");
    // A built-in theme: Moonglow's own red for the NPC again.
    h.state_mut().settings.dialog_npc_color = None;
    h.state_mut().settings.theme_file = None;
    settle(&mut h);
    let own = egui::Color32::from_rgb(245, 110, 114);
    assert!(colors_of(&h, "Well met").contains(&own), "{:?}", colors_of(&h, "Well met"));
}

/// Under the list, the chosen file's text under 4.5:1, by token and
/// surface (the file is used all the same); none for a file that meets
/// it; why a broken file does not read.
#[test]
fn the_contrast_warning_names_the_text_under_four_and_a_half_to_one() {
    let faint = "name = \"Faint\"\nbase = \"dark\"\n[colors]\ntext-3 = \"#404448\"\n";
    let broken = "name = \"Broken\"\nbase = \"dark\"\n[colors\n";
    let dir = themes(
        "user-themes-contrast",
        &[("faint.toml", faint), ("sea.toml", SEA), ("broken.toml", broken)],
    );
    let mut h = window(&dir);
    open_appearance(&mut h);
    assert!(h.query_by_label_contains("under 4.5:1").is_none(), "Dark: no warning");
    choose_theme(&mut h, "Faint");
    assert!(h.query_by_label_contains("under 4.5:1").is_some(), "the warning");
    for pair in ["text-3 on panel", "text-3 on bar", "text-3 on base", "text-3 on inset"] {
        assert!(h.query_by_label_contains(pair).is_some(), "{pair}");
    }
    assert!(h.query_by_label_contains("text-off").is_none(), "disabled text is exempt");
    choose_theme(&mut h, "Deep Sea");
    assert!(h.query_by_label_contains("under 4.5:1").is_none(), "Deep Sea meets it");
    choose_theme(&mut h, "broken");
    assert!(h.query_by_label_contains("does not read (line 3").is_some(), "why");
    // Used all the same: OK takes the faint one.
    choose_theme(&mut h, "Faint");
    ok(&mut h);
    assert_eq!(mg_uikit::tokens(&h.ctx).text_3, egui::Color32::from_rgb(0x40, 0x44, 0x48));
}

/// The Light theme switch of an older settings file: the Light theme in
/// the list, applied; with a theme file that is not there, the base kept
/// with it; the file chosen kept in the settings' text.
#[test]
fn the_old_light_theme_setting_reads_as_the_light_theme() {
    let (old, unread) = mg_ui::Settings::read_fields("(light_theme:true)").unwrap();
    assert!(unread.is_empty() && old.light_theme && old.theme_file.is_none());
    let dir = themes("user-themes-old", &[]);
    let mut app = app_with(Vec::new());
    app.themes_dir = Some(dir.clone());
    app.settings = old;
    let mut h = window_harness(app);
    settle(&mut h);
    assert_eq!(mg_uikit::tokens(&h.ctx), Tokens::LIGHT);
    open_appearance(&mut h);
    assert_eq!(theme_dropdown(&mut h).accesskit_node().value().as_deref(), Some("Light"));
    h.get_by_label("Options header").get_by_label("Cancel").click();
    settle(&mut h);
    // A file chosen, kept in the text (and an older Moonglow reads the
    // base it keeps beside it).
    let mut s = mg_ui::Settings { theme_file: Some("gone.toml".into()), ..Default::default() };
    s.light_theme = true;
    let text = s.saved_text();
    assert!(text.contains("theme_file:Some(\"gone.toml\")") && text.contains("light_theme:true"));
    let (back, unread) = mg_ui::Settings::read_fields(&text).unwrap();
    assert!(unread.is_empty());
    assert_eq!(back.theme_file.as_deref(), Some("gone.toml"));
    // Not there: the base kept with it, and the log says so.
    h.state_mut().settings = back;
    settle(&mut h);
    assert_eq!(mg_uikit::tokens(&h.ctx), Tokens::LIGHT);
    assert!(h.state().log.entries.iter().any(|e| e.1.contains("gone.toml")));
    // Without a file, nothing kept: as before.
    assert!(!mg_ui::Settings::default().saved_text().contains("theme_file"));
}

/// Save Theme As writes the theme in use (a file's, or the built-in one)
/// with all 89 tokens, named after its file, in the themes folder; the
/// list shows it at once. Open Themes Folder opens the folder.
#[test]
fn save_theme_as_writes_the_theme_in_use_and_open_themes_folder_shows_it() {
    let dir = themes("user-themes-save", &[("sea.toml", SEA)]);
    let mut app = app_with(Vec::new());
    app.themes_dir = Some(dir.clone());
    app.settings.theme_file = Some("sea.toml".into());
    let out = dir.join("my-sea.toml");
    app.dialogs = Box::new(mg_ui::NoDialogs { save: vec![out.clone()], ..Default::default() });
    let mut h = window_harness(app);
    settle(&mut h);
    open_appearance(&mut h);
    click_in_sight(&mut h, "Save Theme As…");
    settle(&mut h);
    let text = std::fs::read_to_string(&out).expect("written");
    let back = UserTheme::parse(&text).unwrap().theme;
    let mut want = parsed(SEA);
    want.name = "my-sea".into();
    assert_eq!(back, want);
    theme_dropdown(&mut h).click();
    settle(&mut h);
    assert!(h.query_by_label("my-sea").is_some(), "listed at once");
    h.key_press(egui::Key::Escape);
    settle(&mut h);
    click_in_sight(&mut h, "Open Themes Folder");
    // (Step by step: a frame's commands are that frame's.)
    let mut opened = Vec::new();
    for _ in 0..4 {
        h.step();
        for c in &h.output().platform_output.commands {
            if let egui::OutputCommand::OpenUrl(u) = c {
                opened.push(u.url.clone());
            }
        }
    }
    assert!(opened.iter().any(|u| u.contains("themes")), "{opened:?}");
}
