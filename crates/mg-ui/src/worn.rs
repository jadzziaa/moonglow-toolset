//! Whose body armor and cloaks are shown on (Options › General, and the
//! item's Appearance page's Shown on): a race and a phenotype, kept in the
//! settings beside Show armor and cloaks on a woman.

use egui::Ui;
use mg_preview::Wearer;
use mg_rules::GameData;
use mg_rules::bodies::HUMAN;

use crate::{Moonglow, Settings};

impl Settings {
    /// The body armor and cloaks are shown on with `game`'s tables: the
    /// one chosen, where they have it, else a human of phenotype 0. (What
    /// is chosen stays in the settings: another module may have it.)
    pub fn wearer(&self, game: Option<&GameData>) -> Wearer {
        chosen(game, self.armor_race, self.armor_phenotype, self.armor_on_woman)
    }
}

impl Moonglow {
    /// The body armor and cloaks are shown on ([`Settings::wearer`]).
    pub fn wearer(&self) -> Wearer {
        self.settings.wearer(self.game.as_deref())
    }
}

fn chosen(game: Option<&GameData>, race: Option<u16>, phenotype: u8, female: bool) -> Wearer {
    let human = Wearer::human(female);
    let race = race.unwrap_or(HUMAN);
    // (Asked for every frame: the default reads no table.)
    let Some(game) = game.filter(|_| race != HUMAN || phenotype != 0) else { return human };
    if race != HUMAN && !game.player_bodies().iter().any(|c| c.row == usize::from(race)) {
        return human;
    }
    let has = phenotype == 0
        || game.body_phenotypes(race, female).iter().any(|c| c.row == usize::from(phenotype));
    Wearer::new(race, female, if has { phenotype } else { 0 })
}

/// The lists of the races and of the phenotypes the race chosen has, as
/// `ui` lays them out; the phenotypes only where there is one to choose. Both show
/// the body drawn, where the one kept is not there.
pub(crate) fn body_lists(
    ui: &mut Ui,
    game: &GameData,
    female: bool,
    (race, phenotype): (&mut Option<u16>, &mut u8),
) {
    let now = chosen(Some(game), *race, *phenotype, female);
    let bodies = game.player_bodies();
    let list = |ui: &mut Ui, name: &str, choices: &[mg_rules::Choice], at: i64, hover: &str| {
        let id = ui.scope_id().with(("worn", name));
        crate::widgets::row_choice(id, choices, at)
            .ordered()
            .width(130.0)
            .name(name)
            .hover_text(hover)
            .show(ui)
    };
    let hover = "The race whose body armor and cloaks are shown on";
    if let Some(row) = list(ui, "Race", &bodies, i64::from(now.appearance), hover) {
        *race = u16::try_from(row).ok().filter(|r| *r != HUMAN);
    }
    let phenotypes = game.body_phenotypes(now.appearance, female);
    if phenotypes.len() > 1 {
        let hover = "The phenotype of that body";
        if let Some(row) = list(ui, "Phenotype", &phenotypes, i64::from(now.phenotype), hover) {
            *phenotype = u8::try_from(row).unwrap_or(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A race or a phenotype the game's tables lack shows a human of
    /// phenotype 0, and stays chosen.
    #[test]
    fn a_body_the_tables_lack_shows_a_human() {
        let game =
            GameData::new(mg_resman::ResMan::new(), mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let s = Settings {
            armor_race: Some(40),
            armor_phenotype: 2,
            armor_on_woman: true,
            ..Settings::default()
        };
        assert_eq!(s.wearer(Some(&game)), Wearer::human(true));
        assert_eq!(s.wearer(None), Wearer::human(true));
        assert_eq!((s.armor_race, s.armor_phenotype), (Some(40), 2));
        let large = Settings { armor_phenotype: 2, ..Settings::default() };
        assert_eq!(large.wearer(Some(&game)), Wearer::default());
        assert_eq!(Settings::default().wearer(Some(&game)), Wearer::default());
    }
}
