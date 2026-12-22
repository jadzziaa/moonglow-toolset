//! Areas' minimaps written out from the module tree (its Export menus):
//! Export Minimap… one area's to a PNG chosen, Export Minimaps… several
//! areas' into a folder chosen, each `NAME.png` after its ResRef, as the
//! areas are now (unsaved tiles and waypoints included). With Map Notes,
//! each enabled map note is marked as the game's map marks it
//! (`mg_module::minimap::draw`). Files of those names
//! in the folder are asked about once, before they are overwritten
//! ([`crate::dialog_export::ask_window`]).

use mg_core::{ResRef, ResType};
use mg_resman::ResKey;

use crate::{Moonglow, dialogs};

impl Moonglow {
    /// An area's minimap as a PNG, as it is now, its map notes marked when
    /// asked: the PNG, and how many notes were marked.
    pub(crate) fn minimap_png(
        &mut self,
        area: ResRef,
        notes: bool,
    ) -> Result<(Vec<u8>, usize), String> {
        let (Some(ws), Some(game)) = (&mut self.ws, &self.game) else {
            return Err("no module or game data".into());
        };
        let are = ws.doc(&ResKey::new(area, ResType::ARE)).map_err(|e| e.to_string())?.root.clone();
        let git = match notes {
            true => Some(
                ws.doc(&ResKey::new(area, ResType::GIT)).map_err(|e| e.to_string())?.root.clone(),
            ),
            false => None,
        };
        let codepage = crate::text::game_table();
        let drawn = mg_module::minimap::draw(&game.resman, &are, git.as_ref(), None, codepage)?;
        Ok((mg_module::minimap::png(&drawn.image)?, drawn.notes.len()))
    }

    /// Export Minimap…: an area's minimap written to a PNG chosen.
    pub(crate) fn export_minimap(&mut self, area: ResRef, notes: bool) {
        let (data, marked) = match self.minimap_png(area, notes) {
            Ok(d) => d,
            Err(e) => {
                self.log.error(format!("Minimap of {area}: {e}"));
                return;
            }
        };
        let suggested = std::path::PathBuf::from(format!("{area}.png"));
        let Some(path) = self.dialogs.save_file(dialogs::FileKind::Png, Some(&suggested)) else {
            return;
        };
        match mg_module::write_replacing(&path, &data) {
            Ok(()) => self.log.info(format!(
                "Saved the minimap of {area} to {}{}",
                path.display(),
                marked_said(notes, marked)
            )),
            Err(e) => self.log.error(format!("{}: {e}", path.display())),
        }
    }
}

/// What the log adds of the map notes marked, when asked for.
pub(crate) fn marked_said(notes: bool, marked: usize) -> String {
    match (notes, marked) {
        (false, _) => String::new(),
        (true, 1) => " (1 map note marked)".into(),
        (true, n) => format!(" ({n} map notes marked)"),
    }
}
