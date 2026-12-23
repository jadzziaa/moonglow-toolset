//! Visual effects: the rows of `visualeffects.2da`, the hooks of the
//! object they hang on, the animations each of their models plays, and the
//! light a lighting effect gives (its `progfx.2da` row). No GPU: the area
//! scene loads the models and plays them (`mg_area::AreaScene::apply_effect`),
//! and Moonglow Viewer's stage plays them on its own.
//!
//! A row names a model for each hook: the head (`Imp_HeadCon_Node`), the
//! impact point (`Imp_Impact_Node`) and the ground (`Imp_Root_{S,M,L,H}_Node`,
//! by the target's size: [`VisualEffect::root_for`]). An effect applied to
//! an object for a while (a row of any kind but `F` and `P`) has each model
//! play `impact`, then loop `duration` until it is removed; one fired (an
//! `F` or `P` row, one applied as instant, or any row at a location) plays
//! `impact` once and is gone; at a location a model with no `impact` plays
//! as a lasting one does, and on an object it stands still a while
//! ([`Applied`], [`sequence`], [`lasts`]). At a location only one of a
//! row's models is drawn ([`VisualEffect::model_at_location`]). Removed, a
//! model with a `cessation` plays it
//! once, and the others go at once. Hooks are found by the target's kind
//! (nwn.wiki, Model Special Nodes): creatures' `head` and `impact`, their
//! ground the model's origin; placeables' `<name less its first 4
//! characters>_head_hit`, `_impact` and `_ground`; doors' `hhit`, `impc`
//! and `grnd` ([`hook_node`]). A model whose hook its target lacks is not
//! drawn. Read in the game client (`docs/findings.md`, "Visual effects:
//! sizes, hooks and effects fired"): the size columns, a placeable's exact
//! `_ground`, a creature lacking `impact`, a door's `grnd`, and effects
//! fired at a location. Taken by analogy, not read: a creature's names
//! matched whole rather than by their ending, `head` before
//! `headconjure`, a placeable's `_impact` and `_head_hit`, a door lacking
//! its hook, and `F` rows fired whatever the duration type (the NWN
//! Lexicon's word).
//!
//! Ported from Moonglow Viewer's `mgv-stage` (`vfx.rs`, and the effect
//! branch of `subject.rs`'s `default_sequence`), read through [`GameData`]
//! (`docs/animated-objects-proposal.md`, section 5).

use mg_2da::TwoDa;
use mg_mdl::Model;
use mg_rules::GameData;

use crate::play::{Mode, Play, Then};
use crate::{cell, cell_int};

/// The size an effect takes on a door or a placeable, and on a creature
/// whose `appearance.2da` row gives none: medium (`SIZECATEGORY` 3), as
/// Moonglow Viewer takes it.
pub const OBJECT_SIZE: u32 = 3;

/// How a visual effect lasts (`Type_FD`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `F`: fire and forget, an impact; its models play once and are gone.
    Instant,
    /// `D` (and an empty or unknown cell, which the client keeps on its
    /// object as it keeps a `D`): while the effect lasts, its models' last
    /// animation looped.
    Duration,
    /// `P`: a projectile (a source and a target); fired, as `F`.
    Projectile,
    /// `B`: a beam (a source and a target); lasting, as `D`.
    Beam,
}

impl Kind {
    /// The kind of a `Type_FD` cell (`D` where it is none of the four).
    pub fn of_cell(cell: Option<&str>) -> Kind {
        match cell.and_then(|c| c.chars().next()).map(|c| c.to_ascii_uppercase()) {
            Some('F') => Kind::Instant,
            Some('P') => Kind::Projectile,
            Some('B') => Kind::Beam,
            _ => Kind::Duration,
        }
    }

    /// Whether an effect of this kind applied to an object is fired (plays
    /// once) rather than kept on it: `F` and `P`, as the game takes an
    /// effect's duration type (the NWN Lexicon, `EffectVisualEffect`).
    pub fn fired(self) -> bool {
        matches!(self, Kind::Instant | Kind::Projectile)
    }
}

/// A row of `visualeffects.2da`.
#[derive(Debug, Clone, PartialEq)]
pub struct VisualEffect {
    pub row: u32,
    pub label: String,
    pub kind: Kind,
    /// Turns with its hook (`OrientWithObject`), not only placed at it.
    pub orient_with_object: bool,
    /// The head's model (`Imp_HeadCon_Node`), lower case.
    pub head: Option<String>,
    /// The impact point's (`Imp_Impact_Node`).
    pub impact: Option<String>,
    /// The ground's, for small, medium, large and huge targets
    /// (`Imp_Root_S_Node`…).
    pub root: [Option<String>; 4],
    /// `progfx.2da` rows at its impact, while it lasts and at its
    /// cessation (`ProgFX_Impact`, `ProgFX_Duration`, `ProgFX_Cessation`).
    pub progfx: [Option<u32>; 3],
    /// Sounds (resrefs) at its impact, while it lasts and at its cessation
    /// (`SoundImpact`, `SoundDuration`, `SoundCessastion`, as the table
    /// spells it).
    pub sounds: [Option<String>; 3],
}

impl VisualEffect {
    /// Whether it has any model to show.
    pub fn has_model(&self) -> bool {
        self.head.is_some() || self.impact.is_some() || self.root.iter().any(Option::is_some)
    }

    /// The ground model for a target of `size` (`SIZECATEGORY`: 1 tiny,
    /// 2 small, 3 medium, 4 large, 5 huge), as the game client takes it: a
    /// large target's `L`, a huge one's `H`, either the `M` where its own
    /// is empty; any other's the `M` alone. The `S` column is never read
    /// (a tiny or small target with a model there and none in `M` shows
    /// none), and a medium target takes no `L` or `H` (greater stoneskin
    /// has ground models for large and huge targets only; its look on
    /// others is a programmed skin effect).
    pub fn root_for(&self, size: u32) -> Option<&str> {
        let own = match size {
            4 => self.root[2].as_deref(),
            5.. => self.root[3].as_deref(),
            _ => None,
        };
        own.or(self.root[1].as_deref())
    }

    /// Its models on a target of `size`, with the hook each hangs on:
    /// head, impact, then ground.
    pub fn models(&self, size: u32) -> Vec<(Hook, &str)> {
        [
            (Hook::Head, self.head.as_deref()),
            (Hook::Impact, self.impact.as_deref()),
            (Hook::Root, self.root_for(size)),
        ]
        .into_iter()
        .filter_map(|(h, m)| Some((h, m?)))
        .collect()
    }

    /// Its one model fired at a location, as the client draws it there:
    /// the head's, else the impact's, else the ground's of a medium target
    /// (a row of two or three models drew only that one, whatever each
    /// one plays: `client_render`'s `reading_effect_model_pairs`).
    pub fn model_at_location(&self) -> Option<(Hook, &str)> {
        self.models(OBJECT_SIZE).into_iter().next()
    }

    /// Whether its model on `hook` turns with the hook: the head's and
    /// the impact's where the row says so; the ground's stays level,
    /// turned as its target is.
    pub fn follows(&self, hook: Hook) -> bool {
        self.orient_with_object && hook != Hook::Root
    }
}

/// A `progfx.2da` row: a programmed effect, which the engine draws itself
/// (skin overlays, glows, beams, projectiles…). See [`light`] for type 4
/// and [`beam`] for type 7.
#[derive(Debug, Clone, PartialEq)]
pub struct ProgFx {
    pub row: u32,
    pub label: String,
    /// Its kind, 1 to 13 (nwn.wiki, progfx.2da).
    pub kind: u32,
    /// Sounds it names: type 11's start and impact sounds (`Param2`,
    /// `Param3`).
    pub sounds: Vec<String>,
}

/// Row `row` of `progfx.2da`, where it is there and has a type.
pub fn progfx(game: &GameData, row: u32) -> Option<ProgFx> {
    let t = game.table("progfx").ok()?;
    let r = row as usize;
    let kind = u32::try_from(cell_int(&t, r, "Type")?).ok()?;
    let sounds = if kind == 11 {
        ["Param2", "Param3"]
            .iter()
            .filter_map(|c| cell(&t, r, c))
            .map(str::to_ascii_lowercase)
            .collect()
    } else {
        Vec::new()
    };
    let label = cell(&t, r, "Label").unwrap_or_default().to_string();
    Some(ProgFx { row, label, kind, sounds })
}

/// The model and optional animation of a beam. A `B` row names a type 7
/// programmed effect in `ProgFX_Duration`. Its `Param1` names the model
/// and `Param2` can name a clip absent from that model.
pub fn beam(game: &GameData, effect: &VisualEffect) -> Option<(String, Option<String>)> {
    (effect.kind == Kind::Beam).then_some(())?;
    let row = effect.progfx[1]? as usize;
    let t = game.table("progfx").ok()?;
    (cell_int(&t, row, "Type") == Some(7)).then_some(())?;
    Some((
        cell(&t, row, "Param1")?.to_ascii_lowercase(),
        cell(&t, row, "Param2").map(str::to_ascii_lowercase),
    ))
}

/// The travel model of a spell (`spells.2da`, `ProjModel`). The caller
/// decides whether to launch it, its flight time and whether to show an
/// impact separately.
pub fn projectile(game: &GameData, spell: u32) -> Option<String> {
    let t = game.table("spells").ok()?;
    cell(&t, spell as usize, "ProjModel").map(str::to_ascii_lowercase)
}

/// The light a lighting effect gives while it lasts: its
/// `ProgFX_Duration` a `progfx.2da` row of type 4, its model (`Param7`,
/// `fx_light_clr`), the animation of it that keys the light (`Param1`,
/// `Yello_20m`) and whether it casts shadows (`Param3`), as a held
/// item's Light property gives one ([`crate::item_light`]); where it is
/// on its target is the caller's.
pub fn light(game: &GameData, effect: &VisualEffect) -> Option<(String, String, bool)> {
    progfx_light(game, effect.progfx[1]? as usize)
}

/// [`light`] of `progfx.2da` row `row`: its model, its animation and
/// whether it casts shadows, where the row is a light (type 4).
pub(crate) fn progfx_light(game: &GameData, row: usize) -> Option<(String, String, bool)> {
    let t = game.table("progfx").ok()?;
    (cell_int(&t, row, "Type") == Some(4)).then_some(())?;
    Some((
        cell(&t, row, "Param7")?.to_ascii_lowercase(),
        cell(&t, row, "Param1")?.to_string(),
        cell_int(&t, row, "Param3").is_some_and(|v| v != 0),
    ))
}

/// Every row of `visualeffects.2da` with a model.
pub fn table(game: &GameData) -> Vec<VisualEffect> {
    let Ok(t) = game.table("visualeffects") else { return Vec::new() };
    (0..t.len() as u32).filter_map(|r| row_of(&t, r)).filter(VisualEffect::has_model).collect()
}

/// Row `row` of `visualeffects.2da`, where it is there and has a label.
pub fn row(game: &GameData, row: u32) -> Option<VisualEffect> {
    row_of(&*game.table("visualeffects").ok()?, row)
}

fn row_of(t: &TwoDa, row: u32) -> Option<VisualEffect> {
    let r = row as usize;
    let label = cell(t, r, "Label")?.to_string();
    let model = |c: &str| cell(t, r, c).map(str::to_ascii_lowercase);
    let int = |c: &str| cell_int(t, r, c).and_then(|v| u32::try_from(v).ok());
    Some(VisualEffect {
        row,
        label,
        kind: Kind::of_cell(cell(t, r, "Type_FD")),
        orient_with_object: int("OrientWithObject").is_some_and(|v| v != 0),
        head: model("Imp_HeadCon_Node"),
        impact: model("Imp_Impact_Node"),
        root: ["S", "M", "L", "H"].map(|s| model(&format!("Imp_Root_{s}_Node"))),
        progfx: [int("ProgFX_Impact"), int("ProgFX_Duration"), int("ProgFX_Cessation")],
        sounds: [
            model("SoundImpact"),
            model("SoundDuration"),
            model("SoundCessastion").or_else(|| model("SoundCessation")),
        ],
    })
}

/// The size category of `appearance.2da` row `appearance` (`SIZECATEGORY`),
/// where it gives one.
pub fn size_of(game: &GameData, appearance: u32) -> Option<u32> {
    let t = game.table("appearance").ok()?;
    u32::try_from(cell_int(&t, appearance as usize, "SIZECATEGORY")?).ok()
}

/// Which hook of its target an effect's model hangs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Hook {
    Head,
    Impact,
    Root,
}

/// What an effect hangs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Creature,
    Placeable,
    Door,
}

/// Where on `model`, the model of a `target`, an effect's model on
/// `hook` hangs: `Some(Some(node))` on that node, `Some(None)` at the
/// model's origin (a creature's ground), `None` nowhere (the hook missing:
/// the client draws no model there). By the target's kind, not the model's
/// classification (nwn.wiki, Model Special Nodes; names in any case):
/// creatures' `head` (else `headconjure`, `head_g`) and `impact`, by
/// their names alone; placeables' `<name less its first 4
/// characters>_head_hit`, `_impact` and `_ground`, by those names alone
/// (`plc_a01`'s `a01_ground`; `mgp_bbb`'s `mgp_bbb_ground` is not
/// one); doors' a node whose name ends `hhit`, `impc` or `grnd`.
pub fn hook_node(model: &Model, target: Target, hook: Hook) -> Option<Option<usize>> {
    let short = model.name.get(4..).unwrap_or("").to_ascii_lowercase();
    let names: Vec<String> = match (target, hook) {
        (Target::Creature, Hook::Root) => return Some(None),
        (Target::Creature, Hook::Head) => {
            vec!["head".into(), "headconjure".into(), "head_g".into()]
        }
        (Target::Creature, Hook::Impact) => vec!["impact".into()],
        (Target::Placeable, Hook::Head) => vec![format!("{short}_head_hit")],
        (Target::Placeable, Hook::Impact) => vec![format!("{short}_impact")],
        (Target::Placeable, Hook::Root) => vec![format!("{short}_ground")],
        (Target::Door, Hook::Head) => vec!["hhit".into()],
        (Target::Door, Hook::Impact) => vec!["impc".into()],
        (Target::Door, Hook::Root) => vec!["grnd".into()],
    };
    let lower: Vec<String> = model.nodes.iter().map(|n| n.name.to_ascii_lowercase()).collect();
    let fits = |n: &str, want: &str| n == want || (target == Target::Door && n.ends_with(want));
    names.iter().find_map(|want| lower.iter().position(|n| fits(n, want))).map(Some)
}

/// How an effect is applied, which decides what its models play and
/// how long they stand ([`sequence`], [`lasts`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applied {
    /// Kept on its object for a while (`DURATION_TYPE_TEMPORARY` or
    /// `PERMANENT`) as a row of a lasting kind (all but `F` and `P`).
    Kept,
    /// Fired on an object: `DURATION_TYPE_INSTANT`, or a row of `F` or
    /// `P` however it is applied.
    Instant,
    /// Fired at a location, whatever its duration type.
    AtLocation,
}

impl Applied {
    /// How a row of `kind` applied to an object is, `instant` or not:
    /// an `F` or `P` row is fired whatever the duration type (the NWN
    /// Lexicon, `EffectVisualEffect`).
    pub fn on_object(kind: Kind, instant: bool) -> Applied {
        if instant || kind.fired() { Applied::Instant } else { Applied::Kept }
    }
}

/// What an effect's model plays, in order, for an effect of `kind`
/// applied as `applied` (`has` looks a name up in the model and its
/// supermodels). Fired (on an object or at a location), a model with an
/// `impact` plays it once and holds its end ([`Then::Hold`]), and is gone
/// once it does (the area scene, `mg-area`, lets it stand so a while
/// first, as the client does). Fired on an object with no `impact`, its
/// `duration` is not played (a stick sliding in its `duration` stood
/// still in the client, whatever the duration's length:
/// `client_render`'s `reading_effect_model_pairs`): the first it has of
/// `conjure01`, `cast01`, `travel01` and `default` once (taken by
/// analogy, not read), else nothing, and the model stands as it is made.
/// Otherwise (kept, or at a location with no `impact`) its `impact` then
/// its `duration` where it has both, else the first it has of
/// `duration`, `impact`, `conjure01`, `cast01`, `travel01` and
/// `default`; every one but the last once. A duration effect's last loops;
/// any other's plays once and holds its end, and the model is gone once it
/// does. Nothing where it has none of them: a duration effect's model then
/// stands as it is made until it is removed, and any other's is gone at
/// once ([`lasts`]).
pub fn sequence(has: &dyn Fn(&str) -> bool, kind: Kind, applied: Applied) -> Vec<Play> {
    let fired = applied != Applied::Kept;
    if fired && has("impact") {
        return vec![Play::new("impact", Mode::Once(Then::Hold))];
    }
    if applied == Applied::Instant {
        return ["conjure01", "cast01", "travel01", "default"]
            .into_iter()
            .find(|n| has(n))
            .map(|n| Play::new(n, Mode::Once(Then::Hold)))
            .into_iter()
            .collect();
    }
    let names: Vec<&str> = if has("impact") && has("duration") {
        vec!["impact", "duration"]
    } else {
        ["duration", "impact", "conjure01", "cast01", "travel01", "default"]
            .into_iter()
            .find(|n| has(n))
            .into_iter()
            .collect()
    };
    let last = names.len().saturating_sub(1);
    (names.iter().enumerate())
        .map(|(i, n)| {
            let mode = match (i == last, kind) {
                (false, _) => Mode::Once(Then::Hold),
                (true, Kind::Duration) => Mode::Loop,
                (true, _) => Mode::Once(Then::Hold),
            };
            Play::new(*n, mode)
        })
        .collect()
}

/// Whether an effect's model of [`sequence`] stays until it is removed:
/// kept on its object, a model of a lasting kind (all but `F` and `P`);
/// fired on an object, none (a duration row's model applied as instant
/// went, with an `impact` or not); fired at a location, one of a duration
/// (or beam) row with no `impact`, which the client keeps where it was
/// fired (a stick with only a `duration` fired at a location stayed, one
/// with an `impact` went as it ended).
pub fn lasts(has: &dyn Fn(&str) -> bool, kind: Kind, applied: Applied) -> bool {
    match applied {
        Applied::Kept => !kind.fired(),
        Applied::Instant => false,
        Applied::AtLocation => !kind.fired() && !has("impact"),
    }
}

/// The animation a model plays as its effect is removed, where it has one.
pub const CESSATION: &str = "cessation";

#[cfg(test)]
mod tests {
    use super::*;
    use mg_resman::{LayerClass, MemContainer, ResKey, ResMan, priority};

    fn effect() -> VisualEffect {
        VisualEffect {
            row: 2,
            label: "VFX_DUR_ENTANGLE".into(),
            kind: Kind::Duration,
            orient_with_object: false,
            head: None,
            impact: None,
            root: [None, Some("m".into()), Some("l".into()), Some("h".into())],
            progfx: [None; 3],
            sounds: [None, None, None],
        }
    }

    #[test]
    fn sizes_take_their_column_else_medium_s() {
        let e = effect();
        assert_eq!(e.root_for(3), Some("m"));
        assert_eq!(e.root_for(4), Some("l"));
        assert_eq!(e.root_for(5), Some("h"));
        let s = |root: [Option<&str>; 4]| VisualEffect {
            root: root.map(|r| r.map(String::from)),
            ..effect()
        };
        let all = s([Some("s"), Some("m"), Some("l"), Some("h")]);
        assert_eq!([1, 2].map(|z| all.root_for(z)), [Some("m"); 2], "S is never read");
        assert_eq!(s([Some("s"), None, None, None]).root_for(2), None);
        let only_m = s([None, Some("m"), None, None]);
        assert_eq!(
            [1, 3, 4, 5].map(|z| only_m.root_for(z)),
            [Some("m"); 4],
            "M where its own is empty"
        );
        let stoneskin = s([None, None, Some("l"), Some("h")]);
        assert_eq!([2, 3].map(|z| stoneskin.root_for(z)), [None; 2], "no L or H below large");
        assert!(e.has_model());
        assert_eq!(e.models(OBJECT_SIZE), [(Hook::Root, "m")]);
        let head = VisualEffect { head: Some("hd".into()), orient_with_object: true, ..effect() };
        assert_eq!(head.models(2), [(Hook::Head, "hd"), (Hook::Root, "m")]);
        assert!(head.follows(Hook::Head) && !head.follows(Hook::Root));
        // At a location, one model: the head's, else the impact's, else
        // the ground's of a medium target.
        let impact = VisualEffect { impact: Some("im".into()), ..effect() };
        assert_eq!(head.model_at_location(), Some((Hook::Head, "hd")));
        assert_eq!(impact.model_at_location(), Some((Hook::Impact, "im")));
        assert_eq!(VisualEffect { head: Some("hd".into()), ..impact }.model_at_location(), {
            Some((Hook::Head, "hd"))
        });
        assert_eq!(e.model_at_location(), Some((Hook::Root, "m")));
        let large_only = s([None, None, Some("l"), None]);
        assert_eq!(large_only.model_at_location(), None, "medium: no L");
    }

    #[test]
    fn hooks_by_the_target_s_kind_by_their_names_alone() {
        let node = |n: &str| mg_mdl::Node::new(n, mg_mdl::NodeKind::Dummy);
        let model = |name: &str, nodes: &[&str]| Model {
            name: name.into(),
            nodes: nodes.iter().map(|n| node(n)).collect(),
            ..Default::default()
        };
        let creature = model("c_rat", &["c_rat", "Head", "impact", "rootdummy"]);
        assert_eq!(hook_node(&creature, Target::Creature, Hook::Head), Some(Some(1)));
        assert_eq!(hook_node(&creature, Target::Creature, Hook::Impact), Some(Some(2)));
        assert_eq!(hook_node(&creature, Target::Creature, Hook::Root), Some(None), "the origin");
        // (A parrot has a `headconjure` and no `impact`: its impact
        // effects are not drawn.)
        let parrot = model("c_a_parrot", &["c_a_parrot", "headconjure", "parot_head"]);
        assert_eq!(hook_node(&parrot, Target::Creature, Hook::Head), Some(Some(1)));
        assert_eq!(hook_node(&parrot, Target::Creature, Hook::Impact), None);
        let placeable = model("plc_a01", &["plc_a01", "a01_head_hit", "a01_impact", "a01_ground"]);
        assert_eq!(hook_node(&placeable, Target::Placeable, Hook::Head), Some(Some(1)));
        assert_eq!(hook_node(&placeable, Target::Placeable, Hook::Impact), Some(Some(2)));
        assert_eq!(hook_node(&placeable, Target::Placeable, Hook::Root), Some(Some(3)));
        let whole = model("mgp_bbb", &["mgp_bbb", "mgp_bbb_ground", "impact"]);
        assert_eq!(hook_node(&whole, Target::Placeable, Hook::Root), None, "the short name alone");
        assert_eq!(hook_node(&whole, Target::Placeable, Hook::Impact), None, "no creature's names");
        assert_eq!(hook_node(&model("mgp_ccc", &["mgp_ccc"]), Target::Placeable, Hook::Root), None);
        let door = model("t_door09", &["t_door09", "t_door09hhit", "t_door09impc", "door09grnd"]);
        assert_eq!(hook_node(&door, Target::Door, Hook::Head), Some(Some(1)), "door hooks end so");
        assert_eq!(hook_node(&door, Target::Door, Hook::Impact), Some(Some(2)));
        assert_eq!(hook_node(&door, Target::Door, Hook::Root), Some(Some(3)));
        assert_eq!(hook_node(&model("t_door10", &["t_door10"]), Target::Door, Hook::Root), None);
    }

    #[test]
    fn sequences_by_kind_kept_or_fired() {
        let has = |names: &'static [&'static str]| move |n: &str| names.contains(&n);
        let names = |s: &[Play]| {
            s.iter().map(|p| (p.animation.clone(), p.mode.clone())).collect::<Vec<_>>()
        };
        let hold = Mode::Once(Then::Hold);
        let both = has(&["impact", "duration", "cessation"]);
        let (kept, instant, at) = (Applied::Kept, Applied::Instant, Applied::AtLocation);
        assert_eq!(
            names(&sequence(&both, Kind::Duration, kept)),
            [("impact".into(), hold.clone()), ("duration".into(), Mode::Loop)]
        );
        assert!(lasts(&both, Kind::Duration, kept));
        // (Fired, on an object or at a location, a D or an F: its impact
        // once.)
        for (kind, applied) in
            [Kind::Duration, Kind::Instant].into_iter().flat_map(|k| [(k, instant), (k, at)])
        {
            assert_eq!(names(&sequence(&both, kind, applied)), [("impact".into(), hold.clone())]);
            assert!(!lasts(&both, kind, applied));
        }
        let duration = has(&["duration"]);
        assert_eq!(
            names(&sequence(&duration, Kind::Duration, at)),
            [("duration".into(), Mode::Loop)]
        );
        assert!(
            lasts(&duration, Kind::Duration, at),
            "a duration row's model with no impact stays"
        );
        assert!(!lasts(&duration, Kind::Instant, at));
        // (On an object as instant: its duration not played, and gone.)
        for kind in [Kind::Duration, Kind::Instant] {
            assert!(sequence(&duration, kind, instant).is_empty(), "{kind:?}");
            assert!(!lasts(&duration, kind, instant));
        }
        for applied in [instant, at] {
            assert_eq!(
                names(&sequence(&has(&["cast01", "default"]), Kind::Instant, applied)),
                [("cast01".into(), hold.clone())]
            );
        }
        assert_eq!(
            names(&sequence(&has(&["default"]), Kind::Duration, kept)),
            [("default".into(), Mode::Loop)]
        );
        assert!(sequence(&has(&[]), Kind::Duration, kept).is_empty());
        assert_eq!(Applied::on_object(Kind::Duration, false), kept);
        assert_eq!(Applied::on_object(Kind::Beam, false), kept);
        assert_eq!(Applied::on_object(Kind::Duration, true), instant);
        assert_eq!(Applied::on_object(Kind::Projectile, false), instant);
        assert_eq!(Kind::of_cell(None), Kind::Duration, "an empty cell is kept, as D");
        assert_eq!(Kind::of_cell(Some("f")), Kind::Instant);
        assert!(Kind::Projectile.fired() && !Kind::Beam.fired());
    }

    fn table_of(columns: &[&str], rows: &[(u32, &[&str])]) -> String {
        let mut t = format!("2DA V2.0\n\n {}\n", columns.join(" "));
        let last = rows.iter().map(|r| r.0).max().unwrap_or(0);
        for r in 0..=last {
            let cells = rows
                .iter()
                .find(|x| x.0 == r)
                .map_or_else(|| vec!["****"; columns.len()].join(" "), |x| x.1.join(" "));
            t += &format!("{r} {cells}\n");
        }
        t
    }

    fn game() -> GameData {
        let vfx_columns = [
            "Label",
            "Type_FD",
            "OrientWithObject",
            "Imp_HeadCon_Node",
            "Imp_Impact_Node",
            "Imp_Root_S_Node",
            "Imp_Root_M_Node",
            "Imp_Root_L_Node",
            "Imp_Root_H_Node",
            "ProgFX_Duration",
            "SoundImpact",
            "SoundCessastion",
        ];
        let effects = table_of(
            &vfx_columns,
            &[
                (
                    0,
                    &[
                        "VFX_DUR_X",
                        "D",
                        "1",
                        "VHD",
                        "****",
                        "****",
                        "vm",
                        "****",
                        "****",
                        "****",
                        "sim_x",
                        "sce_x",
                    ],
                ),
                (
                    1,
                    &[
                        "VFX_DUR_LIGHT",
                        "D",
                        "0",
                        "****",
                        "****",
                        "****",
                        "****",
                        "****",
                        "****",
                        "7",
                        "****",
                        "****",
                    ],
                ),
                (
                    3,
                    &[
                        "VFX_FNF_Y",
                        "f",
                        "****",
                        "****",
                        "vi",
                        "****",
                        "****",
                        "****",
                        "****",
                        "****",
                        "****",
                        "****",
                    ],
                ),
            ],
        );
        let progfx = table_of(
            &["Label", "Type", "Param1", "Param3", "Param7"],
            &[(7, &["LightWhite", "4", "Whi_10m", "1", "FX_Light_CLR"])],
        );
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let mut c = MemContainer::new();
        c.insert(key("visualeffects.2da"), effects.into_bytes());
        c.insert(key("progfx.2da"), progfx.into_bytes());
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:x", LayerClass::Erf, c);
        GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH))
    }

    #[test]
    fn rows_read_through_the_game_data() {
        let game = game();
        let e = row(&game, 0).unwrap();
        assert_eq!(e.label, "VFX_DUR_X");
        assert_eq!(e.kind, Kind::Duration);
        assert!(e.orient_with_object);
        assert_eq!(e.head.as_deref(), Some("vhd"), "lower case");
        assert_eq!(e.root_for(3), Some("vm"));
        assert_eq!(e.sounds, [Some("sim_x".into()), None, Some("sce_x".into())]);
        assert_eq!(row(&game, 2), None, "a row of no label");
        assert_eq!(row(&game, 9), None, "past the end");
        assert_eq!(row(&game, 3).unwrap().kind, Kind::Instant, "f is F");
        let rows: Vec<u32> = table(&game).iter().map(|e| e.row).collect();
        assert_eq!(rows, [0, 3], "those with a model");
        let lit = row(&game, 1).unwrap();
        assert_eq!(light(&game, &lit), Some(("fx_light_clr".into(), "Whi_10m".into(), true)));
        assert_eq!(light(&game, &e), None);
        assert_eq!(progfx(&game, 7).map(|p| p.kind), Some(4));
    }
}
