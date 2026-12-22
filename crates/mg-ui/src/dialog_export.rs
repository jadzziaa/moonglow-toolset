//! Conversations written out from the module tree (its Export menu's
//! Export as Ink…, Twine…, Text… and CSV…): each one a file of its own in a
//! folder asked for, `NAME.ink` after its ResRef, as the conversation
//! editor's Export writes it (the same text: what the editor shows, its
//! changes not saved yet included). Files of those names in the folder are
//! asked about once, all of them named, before they are overwritten; one
//! that can't be written is named with why, and the rest are written.
//! (Several areas' minimaps ask the same question: [`Exported`].)

use std::path::{Path, PathBuf};

use mg_core::ResType;
use mg_gff::Gff;
use mg_module::dialog_io::Format;
use mg_resman::ResKey;

use crate::Moonglow;

/// The formats in the order the tree's menu offers them, with the word
/// its items name each by ("Export as Ink…").
pub(crate) const FORMATS: [(Format, &str); 4] =
    [(Format::Ink, "Ink"), (Format::Twine, "Twine"), (Format::Text, "Text"), (Format::Csv, "CSV")];

/// The word the menu names `format` by.
pub(crate) fn word(format: Format) -> &'static str {
    FORMATS.iter().find(|(f, _)| *f == format).map_or("", |(_, w)| w)
}

/// What the conversation editor's Export writes of the conversation `g`
/// (`key`) as `format`: its lines as the module's own talk table reads
/// them, and a CSV with a column for the language edited (Options ›
/// Language), to translate into.
pub(crate) fn text_of(g: &Gff, key: ResKey, format: Format) -> String {
    let edited = crate::text::edit_language();
    let to = if edited == mg_core::Language::ENGLISH { vec![] } else { vec![edited] };
    format.write_in(g, &key.resref.to_string(), crate::text::game_table(), &to)
}

/// The file a conversation is written to: its ResRef, with the format's
/// extension.
pub(crate) fn file_name(key: ResKey, format: Format) -> String {
    format!("{}.{}", key.resref, format.extensions()[0])
}

/// Whether each of `keys` is a conversation (and there is one): the tree's
/// Export menu offers the four then.
pub(crate) fn all_conversations(keys: &[ResKey]) -> bool {
    !keys.is_empty() && keys.iter().all(|k| k.restype == ResType::DLG)
}

/// What a question before writing over files is about: conversations
/// written as `format`, or areas' minimaps (`minimap_export`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exported {
    Conversations(Format),
    Minimaps { notes: bool },
}

/// The question asked before files in the folder are written over.
#[derive(Debug, Clone)]
pub struct Ask {
    pub keys: Vec<ResKey>,
    pub what: Exported,
    pub dir: PathBuf,
    /// The files of those names in the folder.
    pub existing: Vec<String>,
}

impl Exported {
    fn extension(self) -> &'static str {
        match self {
            Self::Conversations(format) => format.extensions()[0],
            Self::Minimaps { .. } => "png",
        }
    }
}

impl Moonglow {
    /// Export a group from the module tree, asking once about collisions.
    pub(crate) fn export_group(&mut self, keys: Vec<ResKey>, what: Exported) {
        use crate::settings::FilesThere;
        if self.ws.is_none() || keys.is_empty() {
            return;
        }
        let start = (self.export_dir.clone())
            .or_else(|| self.module_path().and_then(|p| p.parent().map(Path::to_path_buf)));
        let title = match what {
            Exported::Conversations(format) => {
                format!("Export conversations as {} into", word(format))
            }
            Exported::Minimaps { .. } => "Export minimaps into".into(),
        };
        let Some(dir) = self.dialogs.pick_folder(&title, start.as_deref()) else { return };
        self.export_dir = Some(dir.clone());
        let existing = keys
            .iter()
            .filter_map(|k| crate::transfer::named_in(&dir, &k.resref, what.extension()).ok())
            .filter(|p| p.exists())
            .filter_map(|p| Some(p.file_name()?.to_str()?.to_owned()))
            .collect();
        let ask = Ask { keys, what, dir, existing };
        if !ask.existing.is_empty() && self.settings.files_there == FilesThere::Ask {
            self.dialog_export_ask = Some(ask);
        } else {
            self.write_exported(&ask, self.settings.files_there == FilesThere::Replace);
        }
    }

    fn write_exported(&mut self, ask: &Ask, replace: bool) {
        let dir = &ask.dir;
        if let Err(e) = std::fs::create_dir_all(dir) {
            self.log.error(format!("{}: {e}", dir.display()));
            return;
        }
        let listed: std::collections::HashSet<_> = ask.existing.iter().collect();
        let (mut written, mut failed, mut marked) = (Vec::new(), Vec::new(), 0);
        for &key in &ask.keys {
            let name = format!("{}.{}", key.resref, ask.what.extension());
            let existing = listed.contains(&name);
            if existing && !replace {
                continue;
            }
            let wrote = crate::transfer::named_in(dir, &key.resref, ask.what.extension()).and_then(
                |path| {
                    let (data, n) = match ask.what {
                        Exported::Conversations(format) => {
                            let g = self
                                .ws
                                .as_mut()
                                .ok_or("no module")?
                                .doc(&key)
                                .map_err(|e| e.to_string())?;
                            (text_of(g, key, format).into_bytes(), 0)
                        }
                        Exported::Minimaps { notes } => self.minimap_png(key.resref, notes)?,
                    };
                    mg_module::write_export_file(&path, &data, existing)
                        .map_err(|e| format!("{}: {e}", path.display()))?;
                    Ok(n)
                },
            );
            match wrote {
                Ok(n) => {
                    marked += n;
                    written.push(name);
                }
                Err(e) => failed.push(match ask.what {
                    Exported::Conversations(_) => format!("Not written: {key}: {e}"),
                    Exported::Minimaps { .. } => {
                        format!("Minimap not written: {}: {e}", key.resref)
                    }
                }),
            }
        }
        let n = written.len();
        if n > 0 {
            let (what, extra) = match ask.what {
                Exported::Conversations(format) => (
                    format!("{} as {}", crate::text::count(n, "conversation"), word(format)),
                    String::new(),
                ),
                Exported::Minimaps { notes } => (
                    crate::text::count(n, "minimap"),
                    crate::minimap_export::marked_said(notes, marked),
                ),
            };
            self.log.info(format!(
                "Wrote {what} to {}{extra}: {}",
                dir.display(),
                crate::text::some_of(&written, 8)
            ));
        }

        for f in failed {
            self.log.error(f);
        }
    }
}

/// The question, while there is one: the files named, Replace, Skip
/// Those (the others written) or Cancel, and Always do this. The one
/// every "files there already" question is (`widgets::files_already`):
/// this was a second copy of it, with other buttons.
pub(crate) fn ask_window(app: &mut Moonglow, ctx: &egui::Context) {
    use crate::widgets::Already;
    let Some(ask) = &app.dialog_export_ask else { return };
    let Some(answer) = crate::widgets::folder_conflicts(
        ctx,
        &mut app.settings.files_there,
        &ask.dir,
        ask.keys.len(),
        &ask.existing,
    ) else {
        return;
    };

    let Some(ask) = app.dialog_export_ask.take() else { return };
    if answer != Already::Cancel {
        app.write_exported(&ask, answer == Already::Replace);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mg_core::{ResRef, ResType};
    use mg_module::{Module, ModuleLocation};

    /// A module from elsewhere may name a resource `../x`: the exports
    /// that name a file after a resource wrote it outside the folder
    /// chosen (the review of November 2026: A2, D4, S8).
    #[test]
    fn a_resource_named_like_a_path_is_not_exported_out_of_the_folder() {
        let dir = mg_testkit::scratch_dir("ui-export-names");
        let hostile = ResKey::new(ResRef::from_str("../x").unwrap(), ResType::DLG);
        let plain = ResKey::new(ResRef::from_str("plain").unwrap(), ResType::DLG);
        let mut m = Module::new();
        for key in [hostile, plain] {
            m.set(key, mg_module::dialog::new_dialog().to_bytes().unwrap());
        }
        m.save_as(&ModuleLocation::Archive(dir.join("m.mod"))).unwrap();
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.open_module(&dir.join("m.mod"));
        let out = dir.join("out");
        app.write_exported(
            &Ask {
                keys: vec![hostile, plain],
                what: Exported::Conversations(Format::Csv),
                dir: out.clone(),
                existing: vec![],
            },
            false,
        );
        let files: Vec<_> =
            std::fs::read_dir(&out).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(files, ["plain.csv"]);
        assert!(!dir.join("x.csv").exists());
        let said =
            |app: &Moonglow, what: &str| app.log.entries.iter().any(|(_, l)| l.contains(what));
        assert!(said(&app, "not a name a file can have"), "{:?}", app.log.entries);

        // The names themselves.
        let name = |n: &str| ResRef::from_str(n).unwrap();
        for bad in ["../x", "a/b", "a\\b", "c:x", ""] {
            assert!(crate::transfer::named_in(&out, &name(bad), "png").is_err(), "{bad:?}");
        }
        assert_eq!(
            crate::transfer::named_in(&out, &name("area001"), "png"),
            Ok(out.join("area001.png"))
        );

        // A conversation's backup, the same.
        app.conversation_backups = Some(dir.join("backups"));
        app.actions.push(crate::Action::OpenTab(crate::Tab::Dialog(hostile)));
        app.run_actions();
        let e = mg_edit::Edit::SetResource { key: plain, data: m.get(&plain).map(<[u8]>::to_vec) };
        app.ws.as_mut().unwrap().apply(mg_edit::Command::new("Touch", vec![e])).unwrap();
        app.ws.as_mut().unwrap().mark_modified();
        assert!(app.backup_conversations().is_empty());
        assert!(!dir.join("x.bak").exists() && !dir.join("backups").join("x.bak").exists());
    }
}
