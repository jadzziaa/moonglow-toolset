//! Tileset definitions (`.set`): terrains, crossers, painting rules, tiles
//! with their corner terrains, heights, lights and doors, and tile groups.
//!
//! [`Tileset::parse`] reads the typed model; the underlying [`Ini`] is kept
//! for anything the model does not cover. [`edit`] changes a tileset's text
//! in place.

pub mod edit;
pub mod ini;

use std::collections::HashMap;

use mg_core::{Codepage, StrRef};
use thiserror::Error;

pub use ini::{Ini, Section};

/// Why a file is no tileset at all. Holes in one (a tile's section
/// missing, a tile without a model, a terrain's or a rule's section
/// missing) are not errors: the game reads it tile by tile, and so does
/// [`Tileset::parse`], which lists them in [`Tileset::warnings`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SetError {
    #[error("missing section [{0}]")]
    MissingSection(String),
}

/// `[GENERAL]`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct General {
    pub name: String,
    pub interior: bool,
    pub has_height_transition: bool,
    pub env_map: Option<String>,
    /// Height (in metres) of one height step.
    pub transition: f32,
    pub display_name: StrRef,
    pub unlocalized_name: Option<String>,
    /// Terrain along the area border.
    pub border: String,
    /// Terrain new areas start with.
    pub default: String,
    pub floor: String,
    pub selector_height: Option<f32>,
}

/// `[GRASS]`: grass drawn on tiles' grass faces.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Grass {
    pub enabled: bool,
    /// `GrassTextureName` (the game's default: `grass`).
    pub texture: Option<String>,
    pub density: f32,
    pub height: f32,
    pub ambient: [f32; 3],
    pub diffuse: [f32; 3],
}

/// A terrain or crosser type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedType {
    pub name: String,
    pub strref: StrRef,
    pub unlocalized_name: Option<String>,
}

/// A painting rule: placing `placed` next to `adjacent` turns the adjacent
/// corner into `changed`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub placed: String,
    pub placed_height: i32,
    pub adjacent: String,
    pub adjacent_height: i32,
    pub changed: String,
    pub changed_height: i32,
}

/// A door hook on a tile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TileDoor {
    /// Row of `doortypes.2da`.
    pub door_type: i32,
    pub position: [f32; 3],
    /// Degrees.
    pub orientation: f32,
}

/// Corners in the order the file lists them.
pub const CORNERS: [&str; 4] = ["TopLeft", "TopRight", "BottomLeft", "BottomRight"];
/// Edges in the order the file lists them.
pub const EDGES: [&str; 4] = ["Top", "Right", "Bottom", "Left"];

/// A tile.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tile {
    /// Empty for a hole: a tile whose section is missing or names no
    /// model, which the game draws as nothing and gives no walkmesh.
    pub model: String,
    pub walkmesh: Option<String>,
    /// Terrain and height at each corner, in [`CORNERS`] order.
    pub corners: [(String, i32); 4],
    /// Crosser on each edge (empty for none), in [`EDGES`] order.
    pub edges: [String; 4],
    pub main_lights: [bool; 2],
    pub source_lights: [bool; 2],
    pub anim_loops: [bool; 3],
    pub doors: Vec<TileDoor>,
    pub sounds: i32,
    pub path_node: Option<String>,
    pub orientation: i32,
    pub visibility_node: Option<String>,
    pub visibility_orientation: i32,
    pub door_visibility_node: Option<String>,
    pub door_visibility_orientation: i32,
    pub image_map_2d: Option<String>,
}

impl Tile {
    /// Whether this is a hole: a tile whose section is missing or names
    /// no model.
    pub fn is_hole(&self) -> bool {
        self.model.is_empty()
    }
}

/// A group: a rectangle of tiles placed together (`None` cells are left as
/// they are).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub name: String,
    pub strref: StrRef,
    pub rows: u32,
    pub columns: u32,
    /// Row-major tile indices, `rows * columns` long.
    pub tiles: Vec<Option<u32>>,
}

/// A tileset.
#[derive(Debug, Clone, PartialEq)]
pub struct Tileset {
    pub general: General,
    pub grass: Grass,
    pub terrains: Vec<NamedType>,
    pub crossers: Vec<NamedType>,
    pub primary_rules: Vec<Rule>,
    pub secondary_rules: Vec<Rule>,
    pub tiles: Vec<Tile>,
    pub groups: Vec<Group>,
    pub ini: Ini,
    /// Inconsistencies found while parsing, which shipped tilesets have
    /// (tiles using undeclared terrains or crossers, missing door sections).
    pub warnings: Vec<String>,
    /// The sections the counts call for that are missing (`TILE20`,
    /// `TERRAIN1`), in the order the lists are read.
    pub missing_sections: Vec<String>,
}

/// The most rows or columns a group may have: an area's (32 tiles a side).
const GROUP_SIDE: u32 = 32;

/// A file's sections by name (upper case; of two with a name, the first),
/// and each tile's door sections (`[TILE<n>DOOR<d>]`) by door number: what
/// is there, whatever the counts in the file say.
struct Sections<'a> {
    named: HashMap<String, &'a Section>,
    doors: HashMap<usize, Vec<(usize, &'a Section)>>,
    /// The most items a list is read with, see [`Sections::items`].
    most: usize,
}

impl<'a> Sections<'a> {
    fn new(ini: &'a Ini) -> Sections<'a> {
        let mut named = HashMap::new();
        let mut doors: HashMap<usize, Vec<(usize, &Section)>> = HashMap::new();
        for s in &ini.sections {
            let name = s.name.to_ascii_uppercase();
            if let Some((tile, door)) = name
                .strip_prefix("TILE")
                .and_then(|n| n.split_once("DOOR"))
                .and_then(|(t, d)| Some((t.parse().ok()?, d.parse().ok()?)))
            {
                doors.entry(tile).or_default().push((door, s));
            }
            named.entry(name).or_insert(s);
        }
        for of_tile in doors.values_mut() {
            // The first section of each number wins, even across case changes.
            of_tile.sort_by_key(|(d, _)| *d);
            of_tile.dedup_by_key(|(d, _)| *d);
        }
        Sections { named, doors, most: ini.sections.len() * 8 + 4096 }
    }

    fn find(&self, name: &str) -> Option<&'a Section> {
        // Callers form names from the uppercase section prefixes.
        debug_assert!(!name.bytes().any(|b| b.is_ascii_lowercase()));
        self.named.get(name).copied()
    }

    fn get(&self, name: &str) -> Result<&'a Section, SetError> {
        self.find(name).ok_or_else(|| SetError::MissingSection(name.to_string()))
    }

    fn count(&self, name: &str) -> usize {
        self.find(name).and_then(|s| s.int("Count")).unwrap_or(0).max(0) as usize
    }

    /// The items of list `name` (`Count=`) whose sections are `item<i>`:
    /// as many as the count says, up to the last one there is (a count
    /// that is no count, `Count=1869573190`, costs nothing), and holes
    /// among them as `None`, with a warning and their names in `gone`.
    /// The file's size bounds the list (eight items a section it has, and
    /// 4,096): one far section, `[TILE2147483646]`, is no list of billions
    /// of holes, and what lies past the bound is left out with a warning.
    fn items(
        &self,
        list: &str,
        item: &str,
        warnings: &mut Vec<String>,
        gone: &mut Vec<String>,
    ) -> Vec<Option<&'a Section>> {
        let count = self.count(list);
        let last = self
            .named
            .keys()
            .filter_map(|n| n.strip_prefix(item)?.parse::<usize>().ok())
            .filter(|&i| i < count)
            .max();
        let n = last.map_or(0, |i| i + 1);
        if n < count {
            warnings.push(match last {
                Some(i) => format!("[{list}] Count={count}, but the last [{item}n] is [{item}{i}]"),
                None => format!("[{list}] Count={count}, but there is no [{item}n]"),
            });
        }
        if n > self.most {
            warnings.push(format!(
                "[{item}{}] is too far past the file's other sections: read up to [{item}{}]",
                n - 1,
                self.most - 1
            ));
        }
        let n = n.min(self.most);
        let mut missing = Vec::new();
        let items = (0..n)
            .map(|i| {
                let s = self.find(&format!("{item}{i}"));
                if s.is_none() {
                    missing.push(i);
                    gone.push(format!("{item}{i}"));
                }
                s
            })
            .collect();
        if !missing.is_empty() {
            let named: Vec<String> =
                missing.iter().take(8).map(|i| format!("[{item}{i}]")).collect();
            let more = missing.len().saturating_sub(8);
            warnings.push(format!(
                "no {}{} section{}",
                named.join(", "),
                if more > 0 { format!(" and {more} more") } else { String::new() },
                if missing.len() == 1 { "" } else { "s" },
            ));
        }
        items
    }
}

fn strref(s: &Section, key: &str) -> StrRef {
    s.int(key).map_or(StrRef::NONE, |v| StrRef(v as u32))
}

fn owned(v: Option<&str>) -> Option<String> {
    v.map(str::to_string)
}

fn flag(s: &Section, key: &str) -> bool {
    s.int(key).unwrap_or(0) != 0
}

impl Tileset {
    /// Parses a tileset; text is decoded with `codepage`.
    pub fn parse(data: &[u8], codepage: Codepage) -> Result<Tileset, SetError> {
        let ini = Ini::parse(&codepage.decode(data));
        let sections = Sections::new(&ini);
        let g = sections.get("GENERAL")?;
        let general = General {
            name: g.get("Name").unwrap_or_default().to_string(),
            interior: flag(g, "Interior"),
            has_height_transition: flag(g, "HasHeightTransition"),
            env_map: owned(g.text("EnvMap")),
            transition: g.float("Transition").unwrap_or(0.0),
            display_name: strref(g, "DisplayName"),
            unlocalized_name: owned(g.text("UnlocalizedName")),
            border: g.get("Border").unwrap_or_default().to_string(),
            default: g.get("Default").unwrap_or_default().to_string(),
            floor: g.get("Floor").unwrap_or_default().to_string(),
            selector_height: g.float("SelectorHeight"),
        };
        let grass = sections.find("GRASS").map_or(Grass::default(), |s| {
            let rgb = |p: &str| {
                ["Red", "Green", "Blue"].map(|c| s.float(&format!("{p}{c}")).unwrap_or(0.0))
            };
            Grass {
                enabled: flag(s, "Grass"),
                texture: s.get("GrassTextureName").map(str::to_string).filter(|t| !t.is_empty()),
                density: s.float("Density").unwrap_or(0.0),
                height: s.float("Height").unwrap_or(0.0),
                ambient: rgb("Ambient"),
                diffuse: rgb("Diffuse"),
            }
        });
        let (mut warnings, mut gone) = (Vec::new(), Vec::new());
        // A terrain's, a crosser's or a rule's section missing: it is left
        // out (they are named, not counted, where they are used).
        let named = |list: &str, item: &str, w: &mut Vec<String>, g: &mut Vec<String>| {
            (sections.items(list, item, w, g).into_iter().flatten())
                .map(|s| NamedType {
                    name: s.get("Name").unwrap_or_default().to_string(),
                    strref: strref(s, "StrRef"),
                    unlocalized_name: owned(s.text("UnlocalizedName")),
                })
                .collect::<Vec<_>>()
        };
        let rules = |list: &str, item: &str, w: &mut Vec<String>, g: &mut Vec<String>| {
            (sections.items(list, item, w, g).into_iter().flatten())
                .map(|s| {
                    let t = |k: &str| s.get(k).unwrap_or_default().to_string();
                    let h = |k: &str| s.int(k).unwrap_or(0);
                    Rule {
                        placed: t("Placed"),
                        placed_height: h("PlacedHeight"),
                        adjacent: t("Adjacent"),
                        adjacent_height: h("AdjacentHeight"),
                        changed: t("Changed"),
                        changed_height: h("ChangedHeight"),
                    }
                })
                .collect::<Vec<_>>()
        };
        let terrains = named("TERRAIN TYPES", "TERRAIN", &mut warnings, &mut gone);
        let crossers = named("CROSSER TYPES", "CROSSER", &mut warnings, &mut gone);
        let primary_rules = rules("PRIMARY RULES", "PRIMARY RULE", &mut warnings, &mut gone);
        let secondary_rules = rules("SECONDARY RULES", "SECONDARY RULE", &mut warnings, &mut gone);
        // A tile's section missing, or a tile without a model: a hole (a
        // tile with no model) in its place, the tiles after it keeping
        // their numbers, as the game reads it.
        let mut modelless = Vec::new();
        let tiles = (sections.items("TILES", "TILE", &mut warnings, &mut gone).into_iter())
            .enumerate()
            .map(|(i, s)| {
                let Some(s) = s else { return Tile::default() };
                let Some(model) = s.text("Model") else {
                    modelless.push(i);
                    return Tile::default();
                };
                // The door sections that are there, up to the count: some
                // shipped tiles declare doors without a section, and custom
                // tilesets have counts that are no counts at all (`Doors=`
                // 1869573190: whatever was in their editor's memory).
                let declared = s.int("Doors").unwrap_or(0).max(0) as usize;
                let doors: Vec<TileDoor> = sections
                    .doors
                    .get(&i)
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                    .iter()
                    .filter(|(d, _)| *d < declared)
                    .map(|(_, ds)| {
                        let f = |k: &str| ds.float(k).unwrap_or(0.0);
                        TileDoor {
                            door_type: ds.int("Type").unwrap_or(0),
                            position: [f("X"), f("Y"), f("Z")],
                            orientation: f("Orientation"),
                        }
                    })
                    .collect();
                if doors.len() < declared {
                    warnings.push(format!(
                        "tile {i}: Doors={declared}, but {} [TILE{i}DOOR…] sections",
                        doors.len()
                    ));
                }
                Tile {
                    model: model.to_string(),
                    walkmesh: owned(s.text("WalkMesh")),
                    corners: CORNERS.map(|c| {
                        (
                            s.get(c).unwrap_or_default().to_string(),
                            s.int(&format!("{c}Height")).unwrap_or(0),
                        )
                    }),
                    edges: EDGES.map(|e| s.get(e).unwrap_or_default().to_string()),
                    main_lights: [flag(s, "MainLight1"), flag(s, "MainLight2")],
                    source_lights: [flag(s, "SourceLight1"), flag(s, "SourceLight2")],
                    anim_loops: [flag(s, "AnimLoop1"), flag(s, "AnimLoop2"), flag(s, "AnimLoop3")],
                    doors,
                    sounds: s.int("Sounds").unwrap_or(0),
                    path_node: owned(s.text("PathNode")),
                    orientation: s.int("Orientation").unwrap_or(0),
                    visibility_node: owned(s.text("VisibilityNode")),
                    visibility_orientation: s.int("VisibilityOrientation").unwrap_or(0),
                    door_visibility_node: owned(s.text("DoorVisibilityNode")),
                    door_visibility_orientation: s.int("DoorVisibilityOrientation").unwrap_or(0),
                    image_map_2d: owned(s.text("ImageMap2D")),
                }
            })
            .collect::<Vec<_>>();
        if !modelless.is_empty() {
            let named: Vec<String> =
                modelless.iter().take(8).map(|i| format!("[TILE{i}]")).collect();
            let more = modelless.len().saturating_sub(8);
            warnings.push(format!(
                "no Model= in {}{}",
                named.join(", "),
                if more > 0 { format!(" and {more} more") } else { String::new() },
            ));
        }
        // A group whose section is missing is left out (custom tilesets
        // have such holes, and work in the game).
        let mut groups = Vec::new();
        for i in 0..sections.count("GROUPS").min(ini.sections.len()) {
            let Some(s) = sections.find(&format!("GROUP{i}")) else {
                warnings.push(format!("group {i}: no [GROUP{i}] section"));
                continue;
            };
            let name = s.get("Name").unwrap_or_default().to_string();
            let mut rows = s.int("Rows").unwrap_or(0).max(0) as u32;
            let mut columns = s.int("Columns").unwrap_or(0).max(0) as u32;
            if rows > GROUP_SIDE || columns > GROUP_SIDE {
                warnings.push(format!(
                    "group {name:?}: {rows} rows by {columns} columns is no size (an area has at most {GROUP_SIDE})"
                ));
                (rows, columns) = (0, 0);
            }
            let tiles = (0..rows * columns)
                .map(|t| s.int(&format!("Tile{t}")).and_then(|v| u32::try_from(v).ok()))
                .collect();
            groups.push(Group { name, strref: strref(s, "StrRef"), rows, columns, tiles });
        }
        let mut t = Tileset {
            general,
            grass,
            terrains,
            crossers,
            primary_rules,
            secondary_rules,
            tiles,
            groups,
            ini,
            warnings,
            missing_sections: gone,
        };
        t.check();
        Ok(t)
    }

    /// Records references to undeclared terrains, crossers and tiles.
    fn check(&mut self) {
        let mut w = Vec::new();
        // (A hole has no corners to speak of.)
        for (i, tile) in self.tiles.iter().enumerate().filter(|(_, t)| !t.is_hole()) {
            for (terrain, _) in &tile.corners {
                if self.terrain(terrain).is_none() {
                    w.push(format!("tile {i}: corner terrain {terrain:?} is not declared"));
                }
            }
            for crosser in tile.edges.iter().filter(|e| !e.is_empty()) {
                if self.crosser(crosser).is_none() {
                    w.push(format!("tile {i}: edge crosser {crosser:?} is not declared"));
                }
            }
        }
        for g in &self.groups {
            if let Some(bad) = g.tiles.iter().flatten().find(|&&i| i as usize >= self.tiles.len()) {
                w.push(format!("group {:?}: tile {bad} does not exist", g.name));
            }
        }
        for r in self.primary_rules.iter().chain(&self.secondary_rules) {
            for n in [&r.placed, &r.adjacent, &r.changed] {
                if self.terrain(n).is_none() {
                    w.push(format!("rule: terrain {n:?} is not declared"));
                }
            }
        }
        self.warnings.extend(w);
    }

    /// The index of a terrain by name (case-insensitive).
    pub fn terrain(&self, name: &str) -> Option<usize> {
        self.terrains.iter().position(|t| t.name.eq_ignore_ascii_case(name))
    }

    /// The index of a crosser by name (case-insensitive).
    pub fn crosser(&self, name: &str) -> Option<usize> {
        self.crossers.iter().position(|t| t.name.eq_ignore_ascii_case(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[GENERAL]\nName=TST01\nInterior=0\nHasHeightTransition=1\nTransition=5\nDisplayName=1606\nBorder=Grass\nDefault=Grass\nFloor=Grass\n\
[GRASS]\nGrass=1\nGrassTextureName=tst_grass\nDensity=5.0\nAmbientRed=0.5\n\
[TERRAIN TYPES]\nCount=2\n[TERRAIN0]\nName=Grass\nStrRef=1\n[TERRAIN1]\nName=Water\n\
[CROSSER TYPES]\nCount=1\n[CROSSER0]\nName=Road\n\
[PRIMARY RULES]\nCount=1\n[PRIMARY RULE0]\nPlaced=Water\nPlacedHeight=0\nAdjacent=Grass\nAdjacentHeight=1\nChanged=Grass\nChangedHeight=0\n\
[SECONDARY RULES]\nCount=0\n\
[TILES]\nCount=1\n[TILE0]\nModel=tst01_a01_01\nWalkMesh=msb01\nTopLeft=Grass\nTopLeftHeight=1\nTopRight=Water\nBottomLeft=Grass\nBottomRight=Grass\nTop=Road\nRight=\nMainLight1=1\nDoors=1\nOrientation=90\n[TILE0DOOR0]\nType=6\nX=5.0\nY=0\nOrientation=180\n\
[GROUPS]\nCount=1\n[GROUP0]\nName=Big\nRows=1\nColumns=2\nTile0=0\nTile1=-1\n";

    /// Every prefix of a tileset reads as one or is an error, as text and
    /// as the editable file: never a panic.
    #[test]
    fn truncated_input_is_an_error_or_a_tileset() {
        for len in 0..SAMPLE.len() {
            let _ = Tileset::parse(&SAMPLE.as_bytes()[..len], Codepage::default());
            let _ = edit::SetFile::parse(&SAMPLE[..len]);
        }
    }

    #[test]
    fn parses_a_tileset() {
        let t = Tileset::parse(SAMPLE.as_bytes(), Codepage::default()).unwrap();
        assert_eq!(t.general.name, "TST01");
        assert!(t.general.has_height_transition);
        assert_eq!(t.general.transition, 5.0);
        assert_eq!(t.general.display_name, StrRef(1606));
        assert!(t.grass.enabled);
        assert_eq!(t.grass.ambient, [0.5, 0.0, 0.0]);
        assert_eq!(t.grass.texture.as_deref(), Some("tst_grass"));
        assert_eq!(t.terrain("water"), Some(1));
        assert_eq!(t.terrains[1].strref, StrRef::NONE);
        assert_eq!(t.primary_rules[0].adjacent_height, 1);
        let tile = &t.tiles[0];
        assert_eq!(tile.corners[0], ("Grass".to_string(), 1));
        assert_eq!(tile.corners[1], ("Water".to_string(), 0));
        assert_eq!(tile.edges, ["Road".to_string(), String::new(), String::new(), String::new()]);
        assert_eq!(tile.main_lights, [true, false]);
        assert_eq!(tile.doors[0].position, [5.0, 0.0, 0.0]);
        assert_eq!(tile.doors[0].orientation, 180.0);
        assert_eq!(tile.orientation, 90);
        assert_eq!(t.groups[0].tiles, vec![Some(0), None]);
    }

    /// Custom tilesets have door counts that are no counts (uninitialised
    /// values their editor wrote), sizes likewise, and holes among their
    /// groups: read at once, for what is there.
    #[test]
    fn counts_that_are_no_counts_cost_nothing() {
        let text = "[GENERAL]\nName=x\n[TILES]\nCount=2\n\
[TILE0]\nModel=a\nDoors=1869573190\n[TILE0DOOR0]\nType=3\nX=1.5\n[TILE0DOOR2]\nType=4\n\
[TILE1]\nModel=b\nDoors=2147483647\n\
[GROUPS]\nCount=4\n[GROUP0]\nName=Big\nRows=1869573190\nColumns=1953393015\n\
[GROUP1]\nName=Hut\nRows=1\nColumns=1\nTile0=1\n[GROUP3]\nName=Barn\nRows=1\nColumns=2\nTile0=0\nTile1=1\n";
        let started = std::time::Instant::now();
        let t = Tileset::parse(text.as_bytes(), Codepage::default()).unwrap();
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
        // The doors that have sections.
        let types: Vec<i32> = t.tiles[0].doors.iter().map(|d| d.door_type).collect();
        assert_eq!(types, [3, 4]);
        assert_eq!(t.tiles[0].doors[0].position, [1.5, 0.0, 0.0]);
        assert!(t.tiles[1].doors.is_empty());
        // A group of no size is empty; a missing one is left out.
        let groups: Vec<(&str, usize)> =
            t.groups.iter().map(|g| (g.name.as_str(), g.tiles.len())).collect();
        assert_eq!(groups, [("Big", 0), ("Hut", 1), ("Barn", 2)]);
        // One warning for each, not one per door.
        let about = |what: &str| t.warnings.iter().filter(|w| w.contains(what)).count();
        assert_eq!((about("Doors="), about("is no size"), about("no [GROUP2]")), (2, 1, 1));
        assert!(t.warnings.len() < 20, "{:?}", t.warnings);

        // A count with one far section: the file's size bounds the list.
        let far = "[GENERAL]\nName=x\n[TILES]\nCount=2147483647\n[TILE2147483646]\nModel=a\n\
[TERRAIN TYPES]\nCount=50000000\n[TERRAIN49999999]\nName=t\n";
        let started = std::time::Instant::now();
        let t = Tileset::parse(far.as_bytes(), Codepage::default()).unwrap();
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
        assert!(t.tiles.len() < 10_000 && t.tiles.iter().all(Tile::is_hole));
        assert!(t.terrains.is_empty() && t.missing_sections.len() < 20_000);
        assert!(t.warnings.iter().any(|w| w.contains("[TILE2147483646] is too far")));
        assert!(t.warnings.len() < 20, "{:?}", t.warnings);

        // The tileset editor, on the same file: a tile copied with the
        // doors it has, and taken away with them.
        let mut f = edit::SetFile::parse(text);
        let started = std::time::Instant::now();
        assert_eq!(edit::duplicate_tile(&mut f, 0), Some(2));
        assert!(f.has_section("TILE2DOOR0") && f.has_section("TILE2DOOR2"));
        assert!(edit::remove_last_tile(&mut f));
        assert!(!f.has_section("TILE2DOOR0") && !f.has_section("TILE2DOOR2"));
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
    }

    #[test]
    fn a_file_without_general_is_no_tileset() {
        assert_eq!(
            Tileset::parse(b"[TILES]\nCount=0\n", Codepage::default()).unwrap_err(),
            SetError::MissingSection("GENERAL".into())
        );
        let no_door =
            "[GENERAL]\nName=x\n[TILES]\nCount=1\n[TILE0]\nModel=m\nTopLeft=Nope\nDoors=1\n";
        let t = Tileset::parse(no_door.as_bytes(), Codepage::default()).unwrap();
        assert!(t.tiles[0].doors.is_empty());
        assert_eq!(t.warnings.len(), 5, "{:?}", t.warnings);
    }

    /// Holes, as old tilesets merged by hand have (a builder's drew no
    /// tiles at all): read tile by tile, as the game reads them
    /// (`engine_tileset_holes`). A tile's section missing, or a tile
    /// without `Model=`, is a hole in its place; a terrain's, a crosser's
    /// or a rule's section missing is left out; a count past the last
    /// section stops there. Each is a warning.
    #[test]
    fn holes_are_read_tile_by_tile() {
        let text = "[GENERAL]\nName=x\n\
[TERRAIN TYPES]\nCount=3\n[TERRAIN0]\nName=Grass\n[TERRAIN2]\nName=Water\n\
[CROSSER TYPES]\nCount=1\n\
[PRIMARY RULES]\nCount=2\n[PRIMARY RULE1]\nPlaced=Water\nAdjacent=Grass\nChanged=Grass\n\
[TILES]\nCount=1869573190\n[TILE0]\nModel=a\nTopLeft=Grass\n[TILE2]\nWalkMesh=msb01\n\
[TILE3]\nModel=TCN01_A01_01\nTopLeft=Water\n";
        let started = std::time::Instant::now();
        let t = Tileset::parse(text.as_bytes(), Codepage::default()).unwrap();
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
        let models: Vec<&str> = t.tiles.iter().map(|t| t.model.as_str()).collect();
        assert_eq!(models, ["a", "", "", "TCN01_A01_01"], "tile 3 keeps its number");
        assert!(t.tiles[1].is_hole() && t.tiles[2].is_hole() && !t.tiles[3].is_hole());
        let names: Vec<&str> = t.terrains.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["Grass", "Water"]);
        assert!(t.crossers.is_empty());
        assert_eq!(t.missing_sections, ["TERRAIN1", "PRIMARY RULE0", "TILE1"]);
        assert_eq!(t.primary_rules.len(), 1);
        let has = |what: &str| t.warnings.iter().any(|w| w.contains(what));
        assert!(has("no [TILE1] section"), "{:?}", t.warnings);
        assert!(has("no Model= in [TILE2]"), "{:?}", t.warnings);
        assert!(has("no [TERRAIN1] section") && has("no [PRIMARY RULE0] section"));
        assert!(has("[CROSSER TYPES] Count=1, but there is no [CROSSERn]"));
        assert!(has("[TILES] Count=1869573190, but the last [TILEn] is [TILE3]"));
        // (No warnings about a hole's corners.)
        assert!(!has("tile 1:") && !has("tile 2:"), "{:?}", t.warnings);
    }
}
