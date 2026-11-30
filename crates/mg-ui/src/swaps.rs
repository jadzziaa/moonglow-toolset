//! Other tiles shown in place of an area's own, as a script's `SetTile`
//! shows them: the view's alone, never in the area's files, its undo or
//! the settings, and gone when Moonglow closes. The tiles are the area's
//! own tileset's. What the view draws is a second model ([`Swaps::shown`]);
//! the area's own stays what everything that edits reads. Copied as the
//! script calls that set them ([`Swaps::script`]).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::num::NonZeroU8;

use mg_area::{AreaModel, AreaTile, values};
use mg_rules::GameData;
use mg_set::Tileset;

/// The tile shown in place of one of the grid's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Swap {
    /// The tileset's tile.
    pub id: i64,
    /// Quarter turns counter-clockwise.
    pub turn: u8,
    /// In height steps.
    pub height: i32,
}

impl Swap {
    /// The tile as it is.
    pub fn of(t: &AreaTile) -> Swap {
        Swap { id: t.id, turn: t.orientation, height: t.height }
    }
}

/// An area's other tiles: one set an area, by the tile's place in the
/// grid, shown or hidden together.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Swaps {
    tiles: BTreeMap<usize, Swap>,
    hidden: bool,
}

impl Swaps {
    pub fn len(&self) -> usize {
        self.tiles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<Swap> {
        self.tiles.get(&index).copied()
    }

    /// Whether the view shows them now: the tile tools are refused while
    /// it does.
    pub fn showing(&self) -> bool {
        !self.hidden && !self.is_empty()
    }

    /// Shows or hides the set, which is kept either way.
    pub fn show(&mut self, on: bool) {
        self.hidden = !on;
    }

    /// Shows `swap` at `index`, the set with it. A swap that is the tile
    /// there (`real`) shows nothing and is taken out.
    pub fn set(&mut self, index: usize, real: Swap, swap: Swap) {
        let swap = Swap { turn: swap.turn % 4, height: swap.height.clamp(-1024, 1024), ..swap };
        if swap == real {
            self.remove(index);
        } else {
            self.tiles.insert(index, swap);
            self.hidden = false;
        }
    }

    /// The tile at `index` shown as it is again.
    pub fn remove(&mut self, index: usize) {
        self.tiles.remove(&index);
        if self.is_empty() {
            self.hidden = false;
        }
    }

    pub fn clear(&mut self) {
        *self = Swaps::default();
    }

    /// `area` with the other tiles in it, and the indexes of those that
    /// differ from it (what the scene is to load again); `None` while none
    /// is shown. A tile keeps its lights, loops and replacement texture
    /// (`SetTile` sets none of them).
    pub fn shown(
        &self,
        area: &AreaModel,
        game: &GameData,
        tileset: Option<&Tileset>,
    ) -> Option<(AreaModel, Vec<usize>)> {
        if !self.showing() {
            return None;
        }
        let mut shown = area.clone();
        let tiles: Vec<(usize, values::Tile)> = (self.tiles.iter())
            .filter_map(|(&i, s)| Some((i, with(game, area.tiles.get(i)?, *s))))
            .collect();
        let changed = shown.set_tiles(game, tileset, &tiles);
        Some((shown, changed))
    }

    /// The script that sets them in the game: `SetTile` for one,
    /// `SetTileJson` for several. `shown` is the area with them
    /// ([`Swaps::shown`]); `grows` whether a tile grows grass.
    pub fn script(
        &self,
        area: &AreaModel,
        shown: &AreaModel,
        grows: &dyn Fn(&AreaTile) -> bool,
    ) -> String {
        let there: Vec<(usize, Swap, &AreaTile)> =
            (self.tiles.iter()).filter_map(|(&i, s)| Some((i, *s, area.tiles.get(i)?))).collect();
        let grass =
            (there.iter()).any(|(i, _, t)| grows(t) || shown.tiles.get(*i).is_some_and(grows));
        let edge = |t: &AreaTile| {
            t.column == 0 || t.row == 0 || t.column + 1 == area.width || t.row + 1 == area.height
        };
        let border = (!area.border.is_empty() || !shown.border.is_empty())
            && there.iter().any(|(_, _, t)| edge(t));
        let mut flags = String::from("SETTILE_FLAG_RECOMPUTE_LIGHTING");
        if grass {
            flags += " | SETTILE_FLAG_RELOAD_GRASS";
        }
        if border {
            flags += " | SETTILE_FLAG_RELOAD_BORDER";
        }
        let mut out = String::new();
        if there.is_empty() {
            return out;
        }
        out += "object oArea = GetArea(OBJECT_SELF); // the area to change\n";
        if let [(_, s, t)] = there[..] {
            let (x, y) = (t.position.x, t.position.y);
            let _ = writeln!(out, "location lTile = Location(oArea, Vector({x:.1}, {y:.1}), 0.0);");
            let _ = writeln!(out, "SetTile(lTile, {}, {}, {}, {flags});", s.id, s.turn, s.height);
            return out;
        }
        out += "json jTiles = JsonArray();\n";
        for (i, s, _) in &there {
            out += "jTiles = JsonArrayInsert(jTiles, ";
            let keys = [("index", *i as i64), ("tileid", s.id), ("orientation", i64::from(s.turn))];
            let keys = keys.into_iter().chain([("height", i64::from(s.height))]);
            let object = keys.fold("JsonObject()".to_string(), |o, (k, n)| {
                format!("JsonObjectSet({o}, \"{k}\", JsonInt({n}))")
            });
            let _ = writeln!(out, "{object});");
        }
        let _ = writeln!(out, "SetTileJson(oArea, jTiles, {flags});");
        out
    }
}

/// Tile `t`'s values with `s` in place of its id, turn and height.
fn with(game: &GameData, t: &AreaTile, s: Swap) -> values::Tile {
    let replace_texture = t.replace_texture.as_deref().and_then(|name| {
        let table = game.table("replacetexture").ok()?;
        let is =
            |r: &usize| table.get(*r, "TEXTURENAME").is_some_and(|n| n.eq_ignore_ascii_case(name));
        u32::try_from((0..table.len()).find(is)?).ok()
    });
    values::Tile {
        orientation: s.turn,
        height: s.height,
        main_lights: t.main_lights,
        source_lights: t.source_lights.map(NonZeroU8::new),
        anim_loops: t.anim_loops,
        replace_texture,
        ..values::Tile::new(s.id)
    }
}

#[cfg(test)]
mod tests {
    use mg_area::values::{Area, Tile};

    use super::*;

    /// Two tiles of models (the second with a door hook) and a hole, a
    /// height step of 5 m.
    fn tileset() -> Tileset {
        let text = "[GENERAL]\nName=TST01\nInterior=0\nTransition=5\nDisplayName=-1\n\
Border=A\nDefault=A\nFloor=A\n[TERRAIN TYPES]\nCount=1\n[TERRAIN0]\nName=A\n\
[CROSSER TYPES]\nCount=0\n[PRIMARY RULES]\nCount=0\n[SECONDARY RULES]\nCount=0\n\
[TILES]\nCount=3\n\
[TILE0]\nModel=tst_tile\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\n\
[TILE1]\nModel=TST_Tile2\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\nDoors=1\n\
[TILE1DOOR0]\nType=1\nX=5\nY=0\nZ=0\nOrientation=90\n\
[TILE2]\nTopLeft=A\nTopRight=A\nBottomLeft=A\nBottomRight=A\n\
[GROUPS]\nCount=0\n";
        Tileset::parse(text.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap()
    }

    fn game() -> GameData {
        let replace = "2DA V2.0\n\nLABEL TEXTURENAME\n0 a tex_a\n1 b tex_b\n";
        let mut files = mg_resman::MemContainer::new();
        let key =
            mg_resman::ResKey::new("replacetexture".parse().unwrap(), mg_core::ResType::TWODA);
        files.insert(key, replace.as_bytes());
        let mut res = mg_resman::ResMan::new();
        res.add(mg_resman::priority::KEY, "game", mg_resman::LayerClass::Key, files);
        GameData::new(res, mg_tlk::Tlk::new(mg_core::Language::ENGLISH))
    }

    /// A 3 by 3 area of tile 0, its middle lit, looped and retextured.
    fn values() -> Area {
        let mut tiles = vec![Tile::new(0); 9];
        tiles[4] = Tile {
            main_lights: [3, 4],
            source_lights: [NonZeroU8::new(2), None],
            anim_loops: [true, false, true],
            replace_texture: Some(1),
            ..Tile::new(0)
        };
        Area { width: 3, height: 3, tiles, ..Area::default() }
    }

    const REAL: Swap = Swap { id: 0, turn: 0, height: 0 };
    const DOOR: Swap = Swap { id: 1, turn: 3, height: 2 };

    /// The model shown is the one the area would have with those tiles,
    /// each keeping its lights, loops and texture; the area's own stays.
    #[test]
    fn the_model_shown_is_the_area_s_with_those_tiles() {
        let (game, set) = (game(), tileset());
        let area = AreaModel::from_values(&game, values(), Some(&set));
        let was = area.clone();
        let mut swaps = Swaps::default();
        assert!(swaps.shown(&area, &game, Some(&set)).is_none());
        swaps.set(4, REAL, DOOR);
        swaps.set(8, REAL, Swap { turn: 1, ..REAL });
        let (shown, changed) = swaps.shown(&area, &game, Some(&set)).unwrap();
        assert_eq!(changed, [4, 8]);
        let mut painted = values();
        painted.tiles[4] = Tile { id: 1, orientation: 3, height: 2, ..painted.tiles[4] };
        painted.tiles[8].orientation = 1;
        assert_eq!(shown, AreaModel::from_values(&game, painted, Some(&set)));
        assert_eq!(shown.tiles[4].replace_texture.as_deref(), Some("tex_b"));
        assert_eq!(shown.hooks.len(), 1, "the door hook follows");
        assert_eq!(area, was);
        swaps.show(false);
        assert!(swaps.shown(&area, &game, Some(&set)).is_none(), "hidden");
        // A place the area has not (made smaller since) shows nothing.
        let mut past = Swaps::default();
        past.set(40, REAL, DOOR);
        assert_eq!(past.shown(&area, &game, Some(&set)).unwrap(), (was, Vec::new()));
    }

    /// The set: a swap shows it, one that is the tile itself takes it out,
    /// hiding keeps it, and the last one out leaves it as new.
    #[test]
    fn a_set_is_shown_hidden_and_cleared() {
        let mut s = Swaps::default();
        assert!(!s.showing() && s.is_empty());
        s.set(4, REAL, DOOR);
        assert!(s.showing());
        s.show(false);
        assert!(!s.showing());
        assert_eq!((s.len(), s.get(4)), (1, Some(DOOR)));
        s.set(5, REAL, Swap { turn: 7, height: 5000, ..DOOR });
        assert!(s.showing(), "another is shown with the set");
        assert_eq!(s.get(5), Some(Swap { turn: 3, height: 1024, ..DOOR }));
        s.set(5, REAL, Swap { turn: 4, ..REAL });
        assert_eq!(s.get(5), None, "the tile as it is");
        s.show(false);
        s.remove(4);
        assert_eq!(s, Swaps::default());
        s.set(4, REAL, DOOR);
        s.clear();
        assert_eq!(s, Swaps::default());
    }

    /// The script: `SetTile` at the tile's middle for one, `SetTileJson`
    /// for several, with grass's flag where either tile grows it and the
    /// border's at the edge of an area that has one.
    #[test]
    fn the_script_copied_sets_the_tiles() {
        let (game, set) = (game(), tileset());
        let mut area = AreaModel::from_values(&game, values(), Some(&set));
        let script = |area: &AreaModel, s: &Swaps, grass: i64| {
            let (shown, _) = s.shown(area, &game, Some(&set)).unwrap();
            s.script(area, &shown, &|t| t.id == grass)
        };
        let mut s = Swaps::default();
        assert_eq!(s.script(&area, &area, &|_| true), "");
        s.set(5, REAL, DOOR);
        let one = script(&area, &s, 9);
        assert_eq!(
            one,
            "object oArea = GetArea(OBJECT_SELF); // the area to change\n\
             location lTile = Location(oArea, Vector(25.0, 15.0), 0.0);\n\
             SetTile(lTile, 1, 3, 2, SETTILE_FLAG_RECOMPUTE_LIGHTING);\n"
        );
        let grass = |text: &str| text.contains("| SETTILE_FLAG_RELOAD_GRASS");
        let border = |text: &str| text.contains("| SETTILE_FLAG_RELOAD_BORDER");
        assert!(!grass(&one) && !border(&one));
        assert!(grass(&script(&area, &s, 0)), "the tile there grows it");
        assert!(grass(&script(&area, &s, 1)), "the tile shown grows it");
        // (An area with a border: tile 5 is at its edge, tile 4 is not.)
        area.border.push(mg_area::border::BorderTile {
            model: "tst_tile".into(),
            transform: glam::Mat4::IDENTITY,
        });
        assert!(border(&script(&area, &s, 9)));
        let mut middle = Swaps::default();
        middle.set(4, REAL, DOOR);
        assert!(!border(&middle.script(&area, &area, &|_| false)));
        s.set(4, REAL, DOOR);
        let several = script(&area, &s, 1);
        assert_eq!(several.matches("JsonArrayInsert").count(), 2);
        assert!(several.contains("SetTileJson(oArea, jTiles, SETTILE_FLAG_RECOMPUTE_LIGHTING"));
        assert!(several.contains("\"index\", JsonInt(4)") && several.contains("JsonInt(5)"));
        assert!(!several.contains("SetTile("), "{several}");
        for text in [one, several] {
            compiles(&text);
        }
    }

    /// `body` as a script's, compiled with the game's nwscript.nss.
    fn compiles(body: &str) {
        let Some(root) = mg_testkit::nwn_root() else { return };
        let game = GameData::open(&mg_resman::GameInstall::new(&root, None, "en")).unwrap();
        let res = &game.resman;
        let source = format!("void main()\n{{\n{body}}}\n");
        let mut compiler = mg_script::compiler::Compiler::new(|name, t| {
            if name == "mg_swaps" {
                return Some(source.clone().into_bytes());
            }
            Some(res.get(&mg_resman::ResKey::new(name.parse().ok()?, t)).ok()?.into_owned())
        });
        if let Err(e) = compiler.compile("mg_swaps") {
            panic!("{source}\n{e:?}");
        }
    }
}
