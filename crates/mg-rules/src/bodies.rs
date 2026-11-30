//! The bodies armor and cloaks may be shown on: the appearances of the
//! player races, and the phenotypes each has a skeleton of.

use mg_2da::TwoDa;
use mg_core::ResType;
use mg_resman::ResKey;

use crate::{Choice, ChoiceColumns, GameData, models};

/// The appearance.2da row of a human.
pub const HUMAN: u16 = 6;

/// Whether row `row` of racialtypes.2da is a race players choose
/// (`PlayerRace` 1).
pub fn player_race(races: &TwoDa, row: usize) -> bool {
    races.get(row, "PlayerRace").and_then(mg_2da::parse_int) == Some(1)
}

impl GameData {
    /// The bodies of the player races, by the appearance.2da row each has
    /// (racialtypes.2da's `Appearance`), in the races' order, named by the
    /// first race of that appearance: bodies of parts alone (`MODELTYPE`
    /// P), which an armor is drawn on. A human's is always there, first
    /// where no player race has it.
    pub fn player_bodies(&self) -> Vec<Choice> {
        let mut out: Vec<Choice> = Vec::new();
        let names = ChoiceColumns { name: Some("Name"), label: Some("Label") };
        if let (Ok(races), Ok(looks), Ok(named)) = (
            self.table("racialtypes"),
            self.table("appearance"),
            self.choice_list("racialtypes", names),
        ) {
            for c in named.iter().filter(|c| player_race(&races, c.row)) {
                let look = races.get(c.row, "Appearance").and_then(mg_2da::parse_int);
                let Some(row) = look.and_then(|r| u16::try_from(r).ok()).map(usize::from) else {
                    continue;
                };
                let parts = looks
                    .get(row, "MODELTYPE")
                    .is_some_and(|t| t.trim().to_ascii_uppercase().starts_with('P'));
                let raced = looks.get(row, "RACE").is_some_and(|r| !r.trim().is_empty());
                if parts && raced && !out.iter().any(|o| o.row == row) {
                    out.push(Choice { row, text: c.text.clone() });
                }
            }
        }
        if !out.iter().any(|c| c.row == usize::from(HUMAN)) {
            out.insert(0, Choice { row: usize::from(HUMAN), text: "Human".into() });
        }
        out
    }

    /// The phenotypes (phenotype.2da rows) a body of appearance
    /// `appearance`, a woman's where `female`, has a skeleton of its own
    /// of, with the first, 0, which is always there.
    pub fn body_phenotypes(&self, appearance: u16, female: bool) -> Vec<Choice> {
        let names = ChoiceColumns { name: Some("Name"), label: Some("Label") };
        let race = self
            .table("appearance")
            .ok()
            .and_then(|t| t.get(usize::from(appearance), "RACE").map(|r| r.trim().to_string()));
        let skeleton = |row: usize| {
            let gender = if female { "f" } else { "m" };
            let name = models::skeleton(gender, race.as_deref()?, row as i64);
            let key = ResKey::parse(&name, ResType::MDL)?;
            self.resman.contains(&key).then_some(())
        };
        let mut out: Vec<Choice> = self
            .choice_list("phenotype", names)
            .map(|all| {
                let own = |c: &&Choice| c.row <= 255 && (c.row == 0 || skeleton(c.row).is_some());
                all.iter().filter(own).cloned().collect()
            })
            .unwrap_or_default();
        if !out.iter().any(|c| c.row == 0) {
            out.insert(0, Choice { row: 0, text: "Normal".into() });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use mg_resman::{LayerClass, MemContainer, ResMan, priority};
    use mg_tlk::Tlk;

    use super::*;

    fn game(files: &[(&str, ResType, &str)]) -> GameData {
        let mut mem = MemContainer::new();
        for (name, t, text) in files {
            mem.insert(ResKey::parse(name, *t).unwrap(), text.as_bytes().to_vec());
        }
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "mem", LayerClass::Key, mem);
        GameData::new(rm, Tlk::new(mg_core::Language::ENGLISH))
    }

    fn rows(choices: &[Choice]) -> Vec<(usize, &str)> {
        choices.iter().map(|c| (c.row, c.text.as_str())).collect()
    }

    const APPEARANCE: &str = "2DA V2.0\n\n  LABEL RACE MODELTYPE\n0 Dwarf D P\n1 Elf E P\n\
        2 Beast c_beast S\n3 None **** P\n4 x X P\n5 x X P\n6 Human H P\n7 Own Q p\n";

    /// The players' races, by appearance: a hak's own too, one entry an
    /// appearance (the first race's name), none that is no body of parts
    /// or is out of the table; a human where no race is one.
    #[test]
    fn the_players_bodies_are_the_player_races_appearances() {
        let races = "2DA V2.0\n\n  Label Name Appearance PlayerRace\n0 Elf **** 1 1\n\
            1 Dwarf **** 0 1\n2 Drow **** 1 1\n3 Ogre **** 6 0\n4 Beast **** 2 1\n\
            5 Bare **** 3 1\n6 Far **** 900 1\n7 Below **** -1 1\n8 Own **** 7 1\n\
            9 Unset **** **** 1\n";
        let files =
            [("racialtypes", ResType::TWODA, races), ("appearance", ResType::TWODA, APPEARANCE)];
        assert_eq!(
            rows(&game(&files).player_bodies()),
            [(6, "Human"), (1, "Elf"), (0, "Dwarf"), (7, "Own")]
        );
        // A human among the races is where the table has it.
        let races = races.replace("3 Ogre **** 6 0", "3 Man **** 6 1");
        let files = [
            ("racialtypes", ResType::TWODA, races.as_str()),
            ("appearance", ResType::TWODA, APPEARANCE),
        ];
        let got = game(&files).player_bodies();
        assert_eq!(rows(&got), [(1, "Elf"), (0, "Dwarf"), (6, "Man"), (7, "Own")]);
        // No tables: a human.
        assert_eq!(rows(&game(&[]).player_bodies()), [(6, "Human")]);
    }

    /// The phenotypes of a body: those it has a skeleton of, by gender,
    /// and 0 always.
    #[test]
    fn a_body_s_phenotypes_are_those_it_has_a_skeleton_of() {
        let files = [
            ("appearance", ResType::TWODA, APPEARANCE),
            (
                "phenotype",
                ResType::TWODA,
                "2DA V2.0\n\n  Label Name DefaultPhenoType\n0 Normal **** 0\n\
                 1 Skinny **** 0\n2 Large **** 0\n",
            ),
            ("pme2", ResType::MDL, ""),
            ("pfd2", ResType::MDL, ""),
        ];
        let game = game(&files);
        let all = [(0, "Normal"), (2, "Large")];
        assert_eq!(rows(&game.body_phenotypes(1, false)), all);
        assert_eq!(rows(&game.body_phenotypes(1, true)), [(0, "Normal")], "a man's alone");
        assert_eq!(rows(&game.body_phenotypes(0, true)), all);
        assert_eq!(rows(&game.body_phenotypes(900, false)), [(0, "Normal")], "no such row");
        assert_eq!(rows(&super::tests::game(&[]).body_phenotypes(6, false)), [(0, "Normal")]);
    }
}
