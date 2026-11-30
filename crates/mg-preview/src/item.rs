//! Items by baseitems.2da `ModelType`: simple (one model), layered (a
//! helmet with PLT colours, or a cloak), composite (bottom, middle and top
//! parts) and armour (worn by a human body, as the toolset shows it).

use mg_gff::Struct;
use mg_rules::GameData;
use mg_rules::models;

use crate::look::{DressedLook, ItemLook};
use crate::{Lookup, Part, Preview, PreviewError, cell, cell_int, env_map, item_colors};

/// Whose body an armor or a cloak is shown on: a human man of phenotype 0
/// ([`Wearer::default`]), unless chosen otherwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Wearer {
    /// An appearance.2da row, one of a body of parts.
    pub appearance: u16,
    pub female: bool,
    /// A phenotype.2da row.
    pub phenotype: u8,
}

impl Wearer {
    pub fn new(appearance: u16, female: bool, phenotype: u8) -> Wearer {
        Wearer { appearance, female, phenotype }
    }

    /// A human of phenotype 0.
    pub fn human(female: bool) -> Wearer {
        Wearer::new(mg_rules::bodies::HUMAN, female, 0)
    }

    /// The skeletons its parts are looked for on, in order
    /// ([`models::skeletons`]); none for an appearance that is no body of
    /// parts.
    fn skeletons(&self, game: &GameData) -> Option<[String; 2]> {
        let appearance = game.table("appearance").ok()?;
        let (genders, phenotypes) = (game.table("gender").ok(), game.table("phenotype").ok());
        let look = DressedLook::from(self.look()).rules_fields();
        models::skeletons(&look, &appearance, genders.as_deref(), phenotypes.as_deref())
    }

    /// The bare body.
    fn look(&self) -> crate::CreatureLook {
        crate::CreatureLook {
            gender: u8::from(self.female),
            phenotype: self.phenotype,
            ..crate::CreatureLook::new(self.appearance)
        }
    }

    /// The model cloak `number` (cloakmodel.2da's `MODEL`) is worn as: a
    /// human's of phenotype 0, the woman's where she has one, else the
    /// man's; another body's on its own skeleton, else its phenotype's
    /// default's. None where there is none.
    fn cloak(&self, game: &GameData, number: i64) -> Option<String> {
        let lk = Lookup::of(game);
        let names: Vec<String> = if *self == Wearer::human(self.female) {
            let hers = self.female.then(|| models::cloak_model(true, number));
            hers.into_iter().chain([models::cloak_model(false, number)]).collect()
        } else {
            let on = self.skeletons(game)?;
            on.iter().map(|s| models::body_cloak_model(s, number)).collect()
        };
        names.into_iter().find(|m| lk.has_model(m))
    }
}

impl Default for Wearer {
    fn default() -> Wearer {
        Wearer::human(false)
    }
}

/// A model an item names that is not there for the body it is shown on
/// ([`missing_models`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingModel {
    /// The part's name in its models' (`chest`, `legl`, `robe`; `cloak`).
    pub piece: &'static str,
    pub number: i64,
    /// A human woman's cloak, shown as the man's is.
    pub as_a_man_s: bool,
}

/// The models `uti`, an armor or a cloak, names that the game has not for
/// `wearer`'s body: a fact of the files alone (what the game draws in
/// their place is not said). An armor's parts 0 and 1 are the wearer's own
/// and are none of them, nor are those its robe hides.
pub fn missing_models(game: &GameData, uti: &Struct, wearer: &Wearer) -> Vec<MissingModel> {
    let lk = Lookup::of(game);
    let it = ItemLook::from_uti(uti);
    let Ok(baseitems) = game.table("baseitems") else { return Vec::new() };
    let row = it.base_item as usize;
    let cloak = cell(&baseitems, row, "ItemClass").is_some_and(|c| c.eq_ignore_ascii_case("cloak"));
    let mut out = Vec::new();
    if cell_int(&baseitems, row, "ModelType") == Some(3) {
        let Some(skeletons) = wearer.skeletons(game) else { return out };
        let mut missing = |piece: &'static str, n: i64| {
            let there =
                skeletons.iter().any(|s| lk.has_model(&models::body_part_model(s, piece, n)));
            if !there {
                out.push(MissingModel { piece, number: n, as_a_man_s: false });
            }
        };
        let robe = i64::from(it.armor_parts[crate::creature::ROBE]);
        let robes = game.table("parts_robe").ok();
        for (piece, _, field) in models::BODY_PARTS {
            let n = i64::from(it.armor_part(field));
            let hidden =
                (robes.as_ref()).is_some_and(|t| crate::creature::robe_hides(t, robe, piece));
            if n > 1 && !hidden {
                missing(piece, n);
            }
        }
        if robe > 0 {
            missing("robe", robe);
        }
    } else if cloak && let Ok(cloaks) = game.table("cloakmodel") {
        let number = cell_int(&cloaks, it.model_parts[0] as usize, "MODEL").unwrap_or(1);
        let worn = wearer.cloak(game, number);
        let hers = Wearer::human(true);
        let as_a_man_s = *wearer == hers && worn == Some(models::cloak_model(false, number));
        if worn.is_none() || as_a_man_s {
            out.push(MissingModel { piece: "cloak", number, as_a_man_s });
        }
    }
    out
}

/// An item blueprint (UTI fields); armour as a man wears it.
pub fn item(game: &GameData, uti: &Struct) -> Result<Preview, PreviewError> {
    item_on(game, uti, false)
}

/// [`item`], armour and cloaks as a woman wears them where `female` (the
/// game has a model of each armour part and cloak for either).
pub fn item_on(game: &GameData, uti: &Struct, female: bool) -> Result<Preview, PreviewError> {
    item_worn(game, uti, &Wearer::human(female))
}

/// [`item`], armor and cloaks as `wearer` wears them: a part or a cloak
/// the game has no model of for that body is left out
/// ([`missing_models`] names them).
pub fn item_worn(game: &GameData, uti: &Struct, wearer: &Wearer) -> Result<Preview, PreviewError> {
    if uti.get("BaseItem").is_some() {
        crate::appearance(game, mg_rules::ObjectKind::Item, uti)?;
    }
    let baseitems = game.table("baseitems")?;
    let base = uti.integer("BaseItem").unwrap_or(0);
    let row =
        usize::try_from(base).map_err(|_| PreviewError::NoRow { table: "baseitems", row: base })?;
    if cell_int(&baseitems, row, "ModelType") == Some(3) {
        return armor(game, uti, wearer);
    }
    let mut parts = item_parts(game, &ItemLook::from_uti(uti), [0; 10], wearer)?.into_iter();
    let first = parts.next().ok_or_else(|| PreviewError::NoModel(format!("item {base}")))?;
    Ok(Preview {
        base: first,
        parts: parts.collect(),
        idle: None,
        overlay: None,
        lights: Vec::new(),
        effect_lights: Vec::new(),
        animation_replace: Vec::new(),
        size: None,
    })
}

/// One of an armor's parts alone, as [`item_on`] has it worn (its model
/// for the body, man's or woman's, in its colors, on the bones of the
/// body, which has no mesh of its own): `pieces`, the part's name in its
/// models' (`chest` of `pmh0_chest012`; both legs' `legl` and `legr`).
/// For choosing among a part's models by their pictures. An armor's part
/// 0 is the wearer's own there, as the game has it.
pub fn armor_part(
    game: &GameData,
    uti: &Struct,
    female: bool,
    pieces: &[&str],
) -> Result<Preview, PreviewError> {
    armor_part_worn(game, uti, &Wearer::human(female), pieces)
}

/// [`armor_part`], as `wearer` wears it.
pub fn armor_part_worn(
    game: &GameData,
    uti: &Struct,
    wearer: &Wearer,
    pieces: &[&str],
) -> Result<Preview, PreviewError> {
    let mut p = item_worn(game, uti, wearer)?;
    let of = |model: &str| {
        let after = model.split_once('_').map_or("", |(_, rest)| rest);
        after.trim_end_matches(|c: char| c.is_ascii_digit()).to_string()
    };
    p.parts.retain(|part| pieces.contains(&of(&part.model).as_str()));
    if p.parts.is_empty() {
        return Err(PreviewError::NoModel(pieces.join(", ")));
    }
    Ok(p)
}

/// An item as it lies in an area, as Aurora draws it there. Armour,
/// which is its wearer's body parts, is the game's model of armour
/// dropped (`gi_armor01`…`04`, by its weight); the game's cloak, which
/// hangs from shoulders, is the game's model of a cloak dropped
/// (`gi_cloak01`, folded, in the cloak's colors), a cloak of a base item
/// of a module's own its `DefaultModel`; every other item is its own model, as [`item`]
/// shows it. Where the game's model is not there, the base item's
/// `DefaultModel`, then the bag the game drops things as (`it_bag`). How
/// each is turned there: [`ground_turn`].
pub fn item_placed(game: &GameData, uti: &Struct) -> Result<Preview, PreviewError> {
    let lk = Lookup::of(game);
    let baseitems = game.table("baseitems")?;
    let base = uti.integer("BaseItem").unwrap_or(0);
    let row =
        usize::try_from(base).map_err(|_| PreviewError::NoRow { table: "baseitems", row: base })?;
    let class = cell(&baseitems, row, "ItemClass").unwrap_or_default().to_ascii_lowercase();
    let armor = cell_int(&baseitems, row, "ModelType") == Some(3);
    if !armor && class != "cloak" {
        // Its own models reflect the area's map (the tileset's `EnvMap`),
        // lying and held alike: a small shield lying in `tin01` shows its
        // copper map in the client (`batch6_item_env_map_own_model`,
        // 2026-11-01), as one held does (`chrome1_helmet_reflection_look`).
        return item(game, uti);
    }
    let one = |mut part: Part, env: Option<String>| {
        // (A model with a PLT texture takes the item's colors.)
        part.colors = Some(item_colors(uti, [0; 10]));
        // An environment map, as the item's own models have (a cloak's,
        // its cloakmodel.2da row's, as it has worn): a palette's alpha is
        // how much of it shows, a shiny color's about half. Without one
        // the alpha was drawn see-through (a builder's report: a cloak on
        // the ground showed the floor through it, solid and shiny in
        // Aurora).
        part.env_map = env.or_else(|| Some("chrome1".into()));
        Preview { base: part, ..Preview::model("") }
    };
    let default = cell(&baseitems, row, "DefaultModel").map(str::to_ascii_lowercase);
    if armor {
        // The game's own models of armor lying on the ground, by how
        // heavy it is (its torso's parts_chest.2da `ACBONUS`): cloth (0
        // and 1), leather (2 and 3), chain (4 and 5), plate, as Aurora
        // lays the game's armors of each (captured 2026-10-30,
        // `captures/wave2/before.mod`); the base item's `DefaultModel`
        // where one is not there.
        // (Its armor class by the one working of it, rounded: the one its
        // cost and its proficiency go by.)
        game.table("parts_chest")?;
        let by_weight = match game.armor_class(mg_rules::items::torso(uti)) {
            ..=1 => "gi_armor01",
            2..=3 => "gi_armor04",
            4..=5 => "gi_armor03",
            _ => "gi_armor02",
        };
        let model =
            std::iter::once(by_weight.to_string()).chain(default.clone()).find(|m| lk.has_model(m));
        if let Some(model) = model {
            return Ok(one(Part::new(model), None));
        }
    }
    if !armor {
        // The game's cloak (base item 80) lies as its model of a cloak
        // dropped; a base item of cloaks of a module's own as its
        // `DefaultModel` (seen in the client: one naming a torch lay as
        // the torch, one naming the bag as the bag:
        // `reading_custom_cloak_base_item` in `client_render.rs`).
        let game_s = (base == CLOAK_BASE).then(|| CLOAK.to_string());
        let model = game_s.into_iter().chain(default).find(|m| lk.has_model(m));
        if let Some(model) = model {
            let env = if model == CLOAK {
                let row =
                    mg_rules::items::part_number(uti, "ModelPart1").unwrap_or(0).max(0) as usize;
                game.table("cloakmodel").ok().and_then(|t| env_map(cell(&t, row, "ENVMAP")))
            } else {
                None
            };
            return Ok(one(Part::new(model), env));
        }
    }
    if !lk.has_model(BAG) {
        return Err(PreviewError::NoModel(format!("{class} on the ground")));
    }
    Ok(one(Part::new(BAG), None))
}

/// How an item is turned where it lies in an area: baseitems.2da's
/// `RotateOnGround` (0 as its model is, 1 a quarter turn about the model's
/// Y axis, a sword or a shield on its flat; 2 about its X axis, a potion
/// stood up; the game's own cloaks and armor have 0).
pub fn ground_turn(game: &GameData, uti: &Struct) -> u8 {
    let Ok(baseitems) = game.table("baseitems") else { return 0 };
    let Ok(row) = usize::try_from(uti.integer("BaseItem").unwrap_or(0)) else { return 0 };
    cell_int(&baseitems, row, "RotateOnGround").and_then(|v| u8::try_from(v).ok()).unwrap_or(0)
}

/// The bag an item with no model of its own lies in an area as.
const BAG: &str = "it_bag";

/// The game's model of a cloak lying on the ground.
const CLOAK: &str = "gi_cloak01";

/// The game's base item of cloaks (baseitems.2da), which alone lies as
/// [`CLOAK`].
const CLOAK_BASE: i64 = 80;

/// The models of an item, at its origin (held items hang all of them from
/// the hand). Colours for layered items start from `colors` (the wearer's
/// skin and hair); a cloak is as `wearer` wears it.
pub(crate) fn item_parts(
    game: &GameData,
    it: &ItemLook,
    colors: [u8; 10],
    wearer: &Wearer,
) -> Result<Vec<Part>, PreviewError> {
    let lk = Lookup::of(game);
    let baseitems = game.table("baseitems")?;
    let base = i64::from(it.base_item);
    let row =
        usize::try_from(base).map_err(|_| PreviewError::NoRow { table: "baseitems", row: base })?;
    let class = cell(&baseitems, row, "ItemClass")
        .ok_or(PreviewError::NoRow { table: "baseitems", row: base })?
        .to_ascii_lowercase();
    let n = |part: usize| i64::from(it.model_parts[part]);
    // Item environment maps are the default one whatever baseitems says:
    // the area's, on the ground and in a creature's hand alike (a small
    // shield and a long sword held reflect the area's map in the client,
    // `chrome1_helmet_reflection_look` with `MG_CHROME_HELD`, 2026-11-25;
    // `batch6_item_env_map_own_model` read the ground's).
    let part = |model: String| {
        let mut p = Part::new(model);
        p.env_map = Some("default".into());
        p
    };
    let parts = match cell_int(&baseitems, row, "ModelType").unwrap_or(0) {
        // Composite: bottom, middle, top. A placed item's part scopes
        // transform them as the client does (`client_render.rs`'s
        // `reading_item_part_scopes`: a longsword's 255 the whole sword,
        // 254 its guard, 253 its blade; 252 and 251 nothing).
        // (`ItemLook::scopes`: the whole item, its middle, its top.)
        2 => models::COMPOSITE
            .iter()
            .enumerate()
            .zip([None, Some(1), Some(2)])
            .map(|((i, (p, _)), scope)| (models::composite_model(&class, p, n(i)), scope))
            .filter(|(m, _)| lk.has_model(m))
            .map(|(m, scope)| {
                let mut p = part(m);
                let whole = it.scopes[0].and_then(|t| t.matrix());
                let own = scope.and_then(|s: usize| it.scopes[s].and_then(|t| t.matrix()));
                p.local = match (whole, own) {
                    (Some(w), Some(o)) => Some(w * o),
                    (w, o) => w.or(o),
                };
                p
            })
            .collect(),
        // Layered: helmets; cloaks shown as worn. A body with no model of
        // it is shown none (a human, the base item's default one, as
        // before there was a choice of bodies).
        1 if class == "cloak" => {
            let cloaks = game.table("cloakmodel")?;
            let r = n(0) as usize;
            let number = cell_int(&cloaks, r, "MODEL").unwrap_or(1);
            if let Some(model) = wearer.cloak(game, number) {
                let mut p = part(model);
                p.textures = crate::creature::cloak_textures(&lk, &cloaks, r, &p.model);
                p.colors = Some(it.colors_over(colors));
                p.env_map = env_map(cell(&cloaks, r, "ENVMAP"));
                vec![p]
            } else if *wearer != Wearer::human(wearer.female) {
                return Err(PreviewError::NoModel(format!("cloak {number} for this body")));
            } else {
                Vec::new()
            }
        }
        1 => {
            let model = models::item_model(&class, n(0));
            if lk.has_model(&model) {
                let mut p = part(model);
                p.colors = Some(it.colors_over(colors));
                // (Every mesh in its own PLT, where it has one.)
                p.textures = crate::creature::helmet_textures(&lk, &p.model);
                vec![p]
            } else {
                Vec::new()
            }
        }
        _ => {
            let model = models::item_model(&class, n(0));
            if lk.has_model(&model) { vec![part(model)] } else { Vec::new() }
        }
    };
    if !parts.is_empty() {
        return Ok(parts);
    }
    // No model for this part number: the base item's default one.
    let default = models::item_default_model(&baseitems, row, &game.resman)
        .ok_or_else(|| PreviewError::NoModel(format!("{class} {}", n(0))))?;
    Ok(vec![part(default)])
}

/// Armour, worn by `wearer` with head 1 and bare body parts where the
/// armour has none.
fn armor(game: &GameData, uti: &Struct, wearer: &Wearer) -> Result<Preview, PreviewError> {
    // (Bare skin where the armour has no part; no bare shoulders or belt.)
    let armor = Some(ItemLook::from_uti(uti));
    let look = DressedLook { armor, ..DressedLook::from(wearer.look()) };
    crate::creature::dressed_with(game, &look, None)
}
