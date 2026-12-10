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

use crate::Moonglow;
use crate::area_view::AreaView;

/// Why the tile tools change nothing while other tiles show.
pub const HELD: &str = "Other tiles are shown here. Hide them to paint.";

/// What the view draws for its [`Swaps`]: the area's model with them in,
/// and what it was made for.
#[derive(Debug, Default)]
pub(crate) struct Swapped {
    model: Option<AreaModel>,
    made_for: Option<(u64, Swaps)>,
    /// The tiles the scene has otherwise than the area.
    tiles: Vec<usize>,
    pick: Option<Pick>,
}

impl Swapped {
    /// What the view draws of an area `model`.
    pub(crate) fn over<'a>(&'a self, model: &'a Option<AreaModel>) -> Option<&'a AreaModel> {
        self.model.as_ref().or(model.as_ref())
    }
}

/// The tile being chosen for a cell (Show Another Tile).
#[derive(Debug)]
struct Pick {
    index: usize,
    cell: (u32, u32),
    find: String,
    /// The tiles found, for the search, the turn and the tileset they were
    /// found by.
    list: Vec<(mg_tiles::Placement, String)>,
    found_by: Option<(String, u8, mg_core::ResRef)>,
}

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

/// Puts the tiles `view` shows into its scene, where they or the area
/// changed since: the area's own model stays as it is.
pub(crate) fn follow(app: &mut Moonglow, view: &mut AreaView) {
    if view.swaps.is_empty() && view.swapped.made_for.is_none() {
        return;
    }
    let same = |(at, swaps): &(u64, Swaps)| *at == view.model_gen && *swaps == view.swaps;
    if view.swapped.made_for.as_ref().is_some_and(same) {
        return;
    }
    let (Some(model), Some(scene), Some(vp), Some(game)) =
        (&view.model, view.scene.as_mut(), app.viewport.as_ref(), app.game.as_deref())
    else {
        return;
    };
    let tileset = view.tileset.as_ref().and_then(|(_, t)| t.as_ref().ok());
    let (shown, tiles) = view.swaps.shown(model, game, tileset).unzip();
    let tiles = tiles.unwrap_or_default();
    let mut at = std::mem::replace(&mut view.swapped.tiles, tiles);
    at.extend(&view.swapped.tiles);
    at.sort_unstable();
    at.dedup();
    scene.update_tiles(&vp.gpu, game, shown.as_ref().unwrap_or(model), &at);
    view.swapped.model = shown;
    let now = (view.model_gen, view.swaps.clone());
    view.swapped.made_for = (!view.swaps.is_empty()).then_some(now);
    view.redraw_all();
}

/// The area's tiles laid out anew, or read again: none is shown any more,
/// and the log says so.
pub(crate) fn drop_all(app: &mut Moonglow, view: &mut AreaView) {
    view.swapped.pick = None;
    if view.swaps.is_empty() {
        return;
    }
    view.swaps.clear();
    app.log.info(format!(
        "Area {}: its tiles were read again, so the other tiles shown in it were cleared",
        view.area
    ));
}

/// The tile menu's items, in its View group: another tile shown at
/// `cell`, and no longer. Whether there were any.
pub(crate) fn menu_items(view: &mut AreaView, ui: &mut egui::Ui, cell: (u32, u32)) -> bool {
    let Some(index) = index_of(view, cell).filter(|_| view.terrain.is_some()) else {
        return false;
    };
    let tip = "See another tile here, as a script's SetTile shows it. The area doesn't change.";
    if ui.button(SHOW_ITEM).on_hover_text(tip).clicked() {
        view.swapped.pick =
            Some(Pick { index, cell, find: String::new(), list: Vec::new(), found_by: None });
        ui.close();
    }
    if view.swaps.get(index).is_some()
        && ui.button(STOP_ITEM).on_hover_text("Show the area's own tile here again").clicked()
    {
        view.swaps.remove(index);
        ui.close();
    }
    true
}

pub(crate) const SHOW_ITEM: &str = "Show Another Tile…";
pub(crate) const STOP_ITEM: &str = "Stop Showing";

fn index_of(view: &AreaView, (x, y): (u32, u32)) -> Option<usize> {
    let model = view.model.as_ref()?;
    (model.tiles.iter()).position(|t| (t.column, t.row) == (x, y))
}

/// The bar over the view while the area has other tiles, shown or hidden,
/// or plugins' layers add to it; and the window that chooses a tile.
pub(crate) fn bar(app: &mut Moonglow, ui: &mut egui::Ui, view: &mut AreaView) {
    pick_window(app, ui.ctx(), view);
    if view.swaps.is_empty() && !crate::layers::has_lines(view) {
        return;
    }
    egui::Frame::group(ui.style()).show(ui, |ui| {
        if !view.swaps.is_empty() {
            swaps_row(app, ui, view);
        }
        crate::layers::rows(ui, view);
    });
}

fn swaps_row(app: &Moonglow, ui: &mut egui::Ui, view: &mut AreaView) {
    let n = view.swaps.len();
    let mut on = view.swaps.showing();
    let tiles = if n == 1 { "1 other tile".into() } else { format!("{n} other tiles") };
    let text = match on {
        true => format!("Showing {tiles}: not saved"),
        false => format!("{tiles} hidden: not saved"),
    };
    ui.horizontal_wrapped(|ui| {
        let warn = ui.visuals().warn_fg_color;
        ui.colored_label(warn, text);
        let r = ui.add(mg_uikit::Checkbox::new(&mut on, "Show them"));
        if r.on_hover_text("Off, the view has the area's own tiles").changed() {
            view.swaps.show(on);
        }
        let copy = if n == 1 { "Copy as SetTile" } else { "Copy as SetTileJson" };
        let tip = "Copy the script lines that set these tiles in the game";
        if ui.button(copy).on_hover_text(tip).clicked()
            && let Some(text) = script_of(app, view)
        {
            ui.ctx().copy_text(text);
        }
        let tip = "Show the area's own tiles again and forget the others";
        if ui.button("Clear").on_hover_text(tip).clicked() {
            view.swaps.clear();
            view.swapped.pick = None;
        }
    });
}

/// The script lines that set `view`'s other tiles, shown or not.
fn script_of(app: &Moonglow, view: &AreaView) -> Option<String> {
    let (model, game) = (view.model.as_ref()?, app.game.as_deref()?);
    let tileset = view.tileset.as_ref().and_then(|(_, t)| t.as_ref().ok());
    let mut all = view.swaps.clone();
    all.show(true);
    let (shown, _) = all.shown(model, game, tileset)?;
    let grows = |t: &AreaTile| {
        let walk = t.model.as_deref().and_then(|m| mg_area::walk::Walkmesh::of_tile(game, m));
        walk.is_some_and(|w| {
            w.faces.iter().any(|f| model.grass.iter().any(|(m, _)| *m == f.material))
        })
    };
    Some(all.script(model, &shown, &grows))
}

/// Show Another Tile: every tile of the area's tileset, one clicked shown
/// in the cell at once, with its turn and height.
fn pick_window(app: &mut Moonglow, ctx: &egui::Context, view: &mut AreaView) {
    let Some(mut pick) = view.swapped.pick.take() else { return };
    let real = view.model.as_ref().and_then(|m| m.tiles.get(pick.index)).map(Swap::of);
    let set = view.terrain.as_ref().map(|t| (t.tileset, t.set.clone()));
    let (Some(real), Some((resref, set))) = (real, set) else { return };
    let mut now = view.swaps.get(pick.index).unwrap_or(real);
    let was = now;
    let mut open = true;
    let mut stop = false;
    let (x, y) = pick.cell;
    crate::widgets::dialog(ctx, "Show Another Tile", &mut open)
        .default_size([420.0, 480.0])
        .show_bare(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Tile ({x}, {y})"));
                crate::widgets::field_label(ui, "Turn");
                for (k, name) in crate::tile_select::TURN_NAMES.iter().enumerate() {
                    ui.selectable_value(&mut now.turn, k as u8, *name)
                        .on_hover_text("Quarter turns counter-clockwise");
                }
                crate::widgets::field_label(ui, "Height");
                let range = -crate::tile_select::HEIGHT_RANGE..=crate::tile_select::HEIGHT_RANGE;
                ui.add(egui::DragValue::new(&mut now.height).range(range).speed(0.1))
                    .on_hover_text("In the tileset's height steps");
                let shown = view.swaps.get(pick.index).is_some();
                stop = ui
                    .add_enabled(shown, egui::Button::new(STOP_ITEM))
                    .on_hover_text("Show the area's own tile here again")
                    .clicked();
            });
            let id = egui::Id::unique(("swap-search", view.area));
            let room = ui.available_width() - 30.0;
            crate::widgets::SearchField::new(id, &mut pick.find)
                .hint("Search name, number")
                .clear_tip("Show every tile")
                .find_over()
                .width(room)
                .show(ui);
            let by = (pick.find.clone(), now.turn, resref);
            if pick.found_by.as_ref() != Some(&by) {
                let needle = mg_core::text::Needle::new(&pick.find);
                pick.list = (set.tiles.iter().enumerate())
                    .map(|(i, t)| (i as u32, t.model.to_string()))
                    .filter(|(i, m)| needle.finds_in(&[m, &i.to_string()]))
                    .map(|(tile, m)| {
                        (mg_tiles::Placement { tile, orientation: now.turn, height: 0 }, m)
                    })
                    .collect();
                pick.found_by = Some(by);
            }
            if pick.list.is_empty() {
                ui.weak("No tile's model or number has that in it.");
            }
            let current = u32::try_from(now.id).ok().map(|tile| mg_tiles::Placement {
                tile,
                orientation: now.turn,
                height: 0,
            });
            let side = crate::tile_select::variant_side(app);
            let id = egui::Id::unique(("swap-pictures", view.area));
            egui::ScrollArea::vertical().id_salt("swap-tiles").auto_shrink([false, false]).show(
                ui,
                |ui| {
                    let list = &pick.list;
                    if let Some(p) =
                        crate::tile_select::variant_pictures(app, ui, id, list, current, side)
                    {
                        now.id = p.tile.into();
                    }
                },
            );
        });
    if stop {
        view.swaps.remove(pick.index);
    } else if now != was {
        view.swaps.set(pick.index, real, now);
    }
    if open {
        view.swapped.pick = Some(pick);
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
