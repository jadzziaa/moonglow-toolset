//! Terrain editing: the tileset's palette (`<tileset>palstd.itp`), the
//! brushes in it, and painted tiles as workspace edits of the ARE.
//!
//! The palette has a Features and a Groups branch (tile groups, named by
//! their first tile's model) and a Terrain branch: the tileset's terrains
//! and crossers by lower-case name, the Eraser (chooses one tile again)
//! and Raise/Lower (wherever the palette lists it, as Aurora offers it,
//! whatever the set's HasHeightTransition says).
//! Aurora shows each branch's entries sorted by name.

use mg_core::{ResRef, ResType, StrRef};
use mg_gff::{Gff, Struct};
use mg_rules::GameData;
use mg_set::Tileset;
use mg_tiles::{Crosser, Terrain, TileIndex};

/// What a palette entry paints with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Brush {
    Terrain(Terrain),
    Crosser(Crosser),
    /// Chooses the tile under the pointer again, its terrain as it is
    /// (captured: not the tileset's `Default` terrain, as the ITP
    /// documentation says).
    Eraser,
    /// Raises a corner a height step (the right button lowers it).
    RaiseLower,
    /// Steps the tile under the pointer through the tiles that fit there
    /// (the Eraser with Shift), whatever it holds; paints nothing.
    /// Moonglow's own: no tileset's palette has it.
    Refine,
    /// Gives the tile under the pointer its next appearance (with `back`,
    /// its previous): another tile of the same kind (its terrain and
    /// crossers), turned as it was where that fits
    /// (`mg_tiles::paint::step_appearance`). Moonglow's own.
    Appearance {
        back: bool,
    },
    /// Turns the tile under the pointer a quarter where it still fits its
    /// neighbours (`mg_tiles::paint::turn_fit`). Moonglow's own.
    Rotate,
    /// The tileset's group of this index.
    Group(usize),
    /// One tile of the tileset (its index), chosen from a terrain's or a
    /// crosser's pictures in the palette's Gallery: placed as it is,
    /// turned as a group is, the tiles around fitted to it. Moonglow's
    /// own.
    Tile(u32),
}

/// An entry of the tileset palette: a brush, or a folder of entries.
#[derive(Debug, Clone, PartialEq)]
pub enum PaletteItem {
    Brush { label: String, brush: Brush },
    Folder { label: String, items: Vec<PaletteItem> },
}

impl PaletteItem {
    pub fn label(&self) -> &str {
        match self {
            PaletteItem::Brush { label, .. } | PaletteItem::Folder { label, .. } => label,
        }
    }
}

/// A tileset's palette: its top-level branches (Features, Groups, Terrain),
/// each a folder.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TilesetPalette {
    pub branches: Vec<PaletteItem>,
}

impl TilesetPalette {
    /// The palette of `tileset` (`<tileset>palstd.itp`); empty when the game
    /// has none.
    pub fn read(game: &GameData, tileset: ResRef, set: &Tileset, index: &TileIndex) -> Self {
        let name = format!("{tileset}palstd");
        let Ok(data) = game.resman.get_named(&name, ResType::ITP) else {
            return TilesetPalette::default();
        };
        let Ok(gff) = Gff::read(&data) else {
            return TilesetPalette::default();
        };
        Self::from_itp(&gff.root, &|s| game.string(s).unwrap_or_default(), set, index)
    }

    /// The palette an ITP's root describes; `string` looks talk-table
    /// strings up.
    pub fn from_itp(
        root: &Struct,
        string: &dyn Fn(StrRef) -> String,
        set: &Tileset,
        index: &TileIndex,
    ) -> Self {
        let mut branches: Vec<PaletteItem> = root
            .list("MAIN")
            .unwrap_or(&[])
            .iter()
            .map(|branch| {
                let terrain = branch.integer("ID") == Some(2);
                let items = items(branch, terrain, string, set, index);
                PaletteItem::Folder { label: label(branch, string), items }
            })
            .collect();
        sort(&mut branches);
        TilesetPalette { branches }
    }

    /// Every brush, depth first, with its label.
    pub fn brushes(&self) -> Vec<(&str, Brush)> {
        fn walk<'a>(items: &'a [PaletteItem], out: &mut Vec<(&'a str, Brush)>) {
            for item in items {
                match item {
                    PaletteItem::Brush { label, brush } => out.push((label, *brush)),
                    PaletteItem::Folder { items, .. } => walk(items, out),
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.branches, &mut out);
        out
    }

    /// The brush labelled `label` (as the palette shows it).
    pub fn brush(&self, label: &str) -> Option<Brush> {
        self.brushes().into_iter().find(|(l, _)| l.eq_ignore_ascii_case(label)).map(|(_, b)| b)
    }
}

/// A node's label: its name as every palette's is read
/// ([`mg_module::palette::node_name`]), a name written out as UTF-8 (the
/// tileset palettes Moonglow and its builders write).
/// A string the talk tables don't have (a custom one without the
/// module's talk table) falls back to the brush's resref, or the strref.
fn label(s: &Struct, string: &dyn Fn(StrRef) -> String) -> String {
    match mg_module::palette::node_name(s) {
        mg_module::palette::PaletteName::StrRef(r) => {
            let text = string(StrRef(r));
            if !text.is_empty() {
                text
            } else if let Some(resref) = s.resref("RESREF") {
                resref.to_string()
            } else {
                format!("StrRef {r}")
            }
        }
        mg_module::palette::PaletteName::Text(t) => String::from_utf8_lossy(&t).into_owned(),
    }
}

fn sort(items: &mut [PaletteItem]) {
    items.sort_by_key(|i| i.label().to_lowercase());
}

fn items(
    folder: &Struct,
    terrain: bool,
    string: &dyn Fn(StrRef) -> String,
    set: &Tileset,
    index: &TileIndex,
) -> Vec<PaletteItem> {
    let mut out = Vec::new();
    for s in folder.list("LIST").unwrap_or(&[]) {
        let name = label(s, string);
        if s.contains("LIST") {
            let items = items(s, terrain, string, set, index);
            out.push(PaletteItem::Folder { label: name, items });
            continue;
        }
        let Some(resref) = s.resref("RESREF").map(|r| r.to_string()) else { continue };
        let brush = if terrain {
            match resref.as_str() {
                "eraser" => Some(Brush::Eraser),
                "raiselower" => Some(Brush::RaiseLower),
                r => index
                    .terrain(r)
                    .map(Brush::Terrain)
                    .or_else(|| index.crosser(r).map(Brush::Crosser)),
            }
        } else {
            group_of(set, &resref).map(Brush::Group)
        };
        if let Some(brush) = brush {
            out.push(PaletteItem::Brush { label: name, brush });
        }
    }
    sort(&mut out);
    out
}

/// The group whose first tile has model `model`.
fn group_of(set: &Tileset, model: &str) -> Option<usize> {
    set.groups.iter().position(|g| {
        g.tiles
            .first()
            .copied()
            .flatten()
            .and_then(|t| set.tiles.get(t as usize))
            .is_some_and(|t| t.model.eq_ignore_ascii_case(model))
    })
}

pub use mg_edit::terrain::{door_edits, grid, tile_edits, tile_fields, tile_struct, typed_hooks};

#[cfg(test)]
mod tests {
    use super::*;
    use mg_gff::Value;

    /// Raise/Lower comes from the palette, not the set's
    /// HasHeightTransition (0 here, as in dag01 and El Grillo's tdm01,
    /// where Aurora offers it); a string the talk tables lack shows the
    /// resref, or the strref for a folder.
    #[test]
    fn raise_lower_and_missing_strings_from_the_palette() {
        let set = "[GENERAL]\nName=ZZZ01\nHasHeightTransition=0\n[TERRAIN TYPES]\nCount=1\n\
                   [TERRAIN0]\nName=Grass\n[TILES]\nCount=0\n";
        let set = Tileset::parse(set.as_bytes(), mg_core::Codepage::WINDOWS_1252).unwrap();
        let index = TileIndex::new(&set);
        let leaf = |resref: &str, strref: u32| {
            let mut s = Struct::new(0);
            s.set("STRREF", Value::Dword(strref));
            s.set("RESREF", Value::ResRef(resref.as_bytes().to_vec()));
            s
        };
        let mut folder = Struct::new(0);
        folder.set("STRREF", Value::Dword(16_777_300));
        folder.set("LIST", Value::List(vec![]));
        let mut terrain = Struct::new(0);
        terrain.set("ID", Value::Byte(2));
        terrain.set("STRREF", Value::Dword(8282));
        terrain.set(
            "LIST",
            Value::List(vec![
                leaf("eraser", 63291),
                leaf("raiselower", 63292),
                leaf("grass", 16_777_216),
                folder,
            ]),
        );
        let mut root = Struct::new(u32::MAX);
        root.set("MAIN", Value::List(vec![terrain]));
        let string = |r: StrRef| match r.0 {
            63291 => "Eraser".to_string(),
            63292 => "Raise/Lower".to_string(),
            8282 => "Terrain".to_string(),
            _ => String::new(),
        };
        let p = TilesetPalette::from_itp(&root, &string, &set, &index);
        assert_eq!(p.brush("Raise/Lower"), Some(Brush::RaiseLower));
        assert_eq!(p.brush("Eraser"), Some(Brush::Eraser));
        assert!(matches!(p.brush("grass"), Some(Brush::Terrain(_))), "{p:?}");
        let PaletteItem::Folder { items, .. } = &p.branches[0] else { panic!() };
        assert!(items.iter().any(|i| i.label() == "StrRef 16777300"), "{items:?}");
    }
}
