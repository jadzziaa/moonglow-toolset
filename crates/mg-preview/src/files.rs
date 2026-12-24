//! The files the game loads to draw something: its models, their
//! walkmeshes, textures and materials, wherever in the load order they
//! are. For handing a placeable (or a door, an item, a creature) on to
//! whoever mends its model, without digging through the haks for them.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};

use mg_core::{ResRef, ResType};
use mg_gff::Struct;
use mg_image::mtr::Mtr;
use mg_image::txi::Txi;
use mg_mdl::{Model, NodeKind};
use mg_resman::{ResKey, ResMan};
use mg_rules::{GameData, ObjectKind};

use crate::Preview;

/// One file of [`files`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentFile {
    pub key: ResKey,
    /// The layer it comes from (`hak:name`, `override`…).
    pub origin: String,
    /// Whether it is the game's own (its KEY archives and patches), not a
    /// hak's, the module's or a folder's.
    pub stock: bool,
}

/// The files the game loads to draw things, gathered over many models and
/// textures, each once (what [`files`] gathers for one preview): for
/// walking a whole module's models without reading one twice.
#[derive(Debug)]
pub struct Gatherer<'a> {
    rm: &'a ResMan,
    cancel: Option<&'a AtomicBool>,
    out: Vec<ContentFile>,
    seen: BTreeSet<ResKey>,
    /// Names given and found nowhere, each once, in the order met.
    missing: Vec<String>,
    /// Those names, to tell one met before.
    missed: HashSet<String>,
    /// Files found in the load order whose references we could not inspect.
    unreadable: BTreeSet<ResKey>,
    /// The textures gathered, each with how deep in a chain of textures
    /// naming textures it was followed from at the shallowest: one met
    /// again no shallower names nothing new.
    textures: BTreeMap<ResRef, u8>,
    /// The models gathered that draw a mesh with `replace_tex`, which a
    /// tile of one draws with its replacement texture.
    replaced: BTreeSet<ResRef>,
    /// The models walked for what they draw with: a model already gathered
    /// as a supermodel's file is still walked when it is drawn itself.
    walked: BTreeSet<ResRef>,
}

impl<'a> Gatherer<'a> {
    pub fn new(rm: &'a ResMan) -> Gatherer<'a> {
        Gatherer {
            rm,
            cancel: None,
            out: Vec::new(),
            seen: BTreeSet::new(),
            missing: Vec::new(),
            missed: HashSet::new(),
            unreadable: BTreeSet::new(),
            textures: BTreeMap::new(),
            replaced: BTreeSet::new(),
            walked: BTreeSet::new(),
        }
    }

    /// Stop following references when the caller cancels its job. Discard
    /// the partial list if the flag is set when the walk returns.
    pub fn with_cancel(mut self, flag: &'a AtomicBool) -> Self {
        self.cancel = Some(flag);
        self
    }

    fn cancelled(&self) -> bool {
        self.cancel.is_some_and(|flag| flag.load(Ordering::Relaxed))
    }

    /// What is gathered so far, in the order it was found.
    pub fn files(&self) -> &[ContentFile] {
        &self.out
    }

    /// The models, shaders and textures named and found nowhere in the load order
    /// (a texture: no MTR, image, PLT or TXI of its name), as
    /// `name.mdl`, `name.shd` and `name` (a texture's type is the one the game would
    /// find), in the order met: what the game draws without, or not at
    /// all.
    pub fn missing(&self) -> &[String] {
        &self.missing
    }

    /// These files are present, but a read or model parse failed. Their
    /// own dependencies can be absent from the list.
    pub fn unreadable(&self) -> impl Iterator<Item = ResKey> + '_ {
        self.unreadable.iter().copied()
    }

    fn miss(&mut self, name: String) {
        if self.missed.insert(name.clone()) {
            self.missing.push(name);
        }
    }

    pub fn into_files(self) -> Vec<ContentFile> {
        self.out
    }

    /// A preview's models and textures, as [`files`] gathers them.
    pub fn preview(&mut self, preview: &Preview) {
        for part in std::iter::once(&preview.base).chain(&preview.parts) {
            self.model(&part.model, 0);
            // (Textures put in place of the model's own, and what it
            // mirrors.)
            for t in part.textures.values().chain(part.replaced.values()) {
                self.texture(mg_image::plt::split_plain(mg_image::plt::split_colors(t).0).0, 0);
            }
            if let Some(env) = &part.env_map {
                self.env_map(mg_image::plt::split_colors(env).0, 0);
            }
        }
    }

    /// What the game draws an area with (`are`, its ARE fields; `git`, its
    /// GIT's, for what is placed in it): its tileset (`.set`), each tile's
    /// model with its walkmesh and minimap picture, and the texture a
    /// tile's `Tile_ReplaceTex` puts in place of its model's `replace_tex`
    /// (replacetexture.2da); the tileset's environment map and grass, and
    /// its edge tiles' models (`<tileset>_edge.2da`: the tile border past
    /// the area's edge is drawn with those that fit its edge tiles, and
    /// all of the table's are gathered); the skybox's models and the
    /// loading screen; and every creature, door, placeable and item placed
    /// in it,
    /// as [`Gatherer::preview`] gathers a blueprint's (the items a
    /// creature wears read from the load order). `set` is the area's
    /// tileset where the caller has it read already (else it is read).
    pub fn area(
        &mut self,
        game: &GameData,
        are: &Struct,
        set: Option<&mg_set::Tileset>,
        git: Option<&Struct>,
    ) {
        let read = |g: &mut Gatherer<'_>, name: ResRef| {
            let data = g.data(name, ResType::SET)?;
            mg_set::Tileset::parse(&data, game.codepage()).ok()
        };
        let name = are.resref("Tileset").filter(|n| self.add(*n, ResType::SET));
        let owned = name.filter(|_| set.is_none()).and_then(|n| read(self, n));
        if let Some(set) = set.or(owned.as_ref()) {
            if let Some(env) = &set.general.env_map {
                self.env_map(env, 0);
            }
            if let Some(grass) = &set.grass.texture {
                self.texture(grass, 0);
            }
            let replacements = game.table("replacetexture").ok();
            for tile in are.list("Tile_List").unwrap_or_default() {
                let id = usize::try_from(tile.integer("Tile_ID").unwrap_or(-1)).ok();
                let Some(t) = id.and_then(|i| set.tiles.get(i)) else { continue };
                self.model(&t.model, 0);
                if let Some(map) = &t.image_map_2d {
                    self.texture(map, 0);
                }
                // (As the area view: where the model has a `replace_tex`.)
                let replaced = ResRef::cut(&t.model).is_some_and(|m| self.replaced.contains(&m));
                let texture = replacements.as_ref().filter(|_| replaced).and_then(|table| {
                    mg_rules::rows::replacement_texture(table, tile.integer("Tile_ReplaceTex"))
                });
                if let Some(texture) = texture {
                    self.texture(&texture, 0);
                }
            }
            // The tile border's models: the tileset's edge tiles.
            let edges =
                name.and_then(|n| game.table(&mg_rules::rows::edge_table(&n.to_string())).ok());
            for row in edges.as_deref().map(mg_rules::rows::edge_rows).unwrap_or_default() {
                self.model(&row.model, 0);
            }
        }
        let cell = |table: &str, row: i64, column: &str| {
            let t = game.table(table).ok()?;
            let value = t.get(usize::try_from(row).ok()?, column)?;
            Some(value.to_string())
        };
        let sky = are.integer("SkyBox").unwrap_or(0);
        for c in ["DAWN", "DAY", "DUSK", "NIGHT"] {
            if let Some(m) = cell("skyboxes", sky, c).filter(|_| sky > 0) {
                self.model(&m, 0);
            }
        }
        let screen = are.integer("LoadScreenID").unwrap_or(0);
        if let Some(image) = cell("loadscreens", screen, "BMPResRef").filter(|_| screen > 0) {
            self.texture(&image, 0);
        }
        let Some(git) = git else { return };
        let items = |r: ResRef| -> Option<mg_gff::Gff> {
            mg_gff::Gff::read(&game.resman.get(&ResKey::new(r, ResType::UTI)).ok()?).ok()
        };
        // (The game draws no waypoint, store or sound: those are Aurora's.)
        use ObjectKind as K;
        // (What the part models read say, kept for the area: a body's
        // parts are the same few models on every creature placed, and
        // each was read and parsed again for each.)
        let kept = crate::Remembered::default();
        let shown = crate::Shown::Placed;
        for kind in [K::Creature, K::Placeable, K::Door, K::Item] {
            for s in git.list(kind.list()).unwrap_or_default() {
                let preview = crate::of_object_with(game, kind, s, &items, shown, Some(&kept));
                if let Some(Ok(p)) = preview {
                    self.preview(&p);
                }
            }
        }
    }

    /// A model by name and what it names.
    pub fn add_model(&mut self, name: &str) {
        self.model(name, 0);
    }

    /// A model already read (a file opened from disk, which need not be in
    /// the load order under its name): what it names, as [`Self::add_model`]
    /// walks a model by its name (its textures, its emitters' chunk models,
    /// what their materials and TXI files name, and its supermodel chain's
    /// files, not their textures), but not
    /// the model's own file, which is the caller's.
    pub fn add_read_model(&mut self, model: &Model) {
        self.walk(model, ResRef::cut(&model.name), 0);
    }

    /// Follow the references in one specific copy of a model, material
    /// or TXI. The caller keeps that file. Its bytes can come from a
    /// lower layer, but every reference uses the active load order.
    /// Walkmeshes follow the file name, even for a renamed model.
    pub fn add_dependencies(&mut self, key: ResKey, data: &[u8]) -> Result<(), mg_mdl::MdlError> {
        if self.cancelled() {
            return Ok(());
        }
        match key.restype {
            ResType::MDL => {
                let model = Model::read(data)?;
                self.walkmeshes(key.resref);
                self.walk(&model, Some(key.resref), 0);
            }
            ResType::MTR => {
                // A slot with this material's own name asks for its
                // image, not a higher layer's material of the same name.
                let name = key.resref.to_string();
                if self.material(&name, data, 0) && !self.images(key.resref, 0) {
                    self.miss(name);
                }
            }
            ResType::TXI => self.txi(data, 0),
            _ => {}
        }
        Ok(())
    }

    /// Every texture named so far, found or not, each once, in lower case
    /// and by name; with whether it is found nowhere (no material, image,
    /// PLT or TXI of the name in the load order).
    pub fn texture_names(&self) -> Vec<(String, bool)> {
        let names = self.textures.keys().map(|r| r.to_string());
        let mut out: Vec<(String, bool)> =
            names.map(|r| (r.to_ascii_lowercase(), self.missed.contains(&r))).collect();
        out.sort();
        out
    }

    /// A texture by the name something gives it, and what it names.
    pub fn add_texture(&mut self, name: &str) {
        self.texture(name, 0);
    }

    /// One resource the load order has (a tile's walkmesh, say); whether
    /// it has it.
    pub fn add_file(&mut self, resref: ResRef, restype: ResType) -> bool {
        self.add(resref, restype)
    }

    /// Adds a resource the load order has; whether it has it.
    fn add(&mut self, resref: ResRef, restype: ResType) -> bool {
        let key = ResKey::new(resref, restype);
        let Some(i) = self.rm.find(&key) else { return false };
        if self.seen.insert(key) {
            let layer = &self.rm.layers()[i];
            self.out.push(ContentFile {
                key,
                origin: layer.label.clone(),
                stock: layer.is_stock(),
            });
        }
        true
    }

    fn data(&mut self, resref: ResRef, restype: ResType) -> Option<Cow<'a, [u8]>> {
        if self.cancelled() {
            return None;
        }
        let key = ResKey::new(resref, restype);
        self.rm
            .get(&key)
            .inspect_err(|_| {
                self.unreadable.insert(key);
            })
            .ok()
    }

    fn read_model(&mut self, resref: ResRef) -> Option<Model> {
        let data = self.data(resref, ResType::MDL)?;
        Model::read(&data)
            .inspect_err(|_| {
                self.unreadable.insert(ResKey::new(resref, ResType::MDL));
            })
            .ok()
    }

    /// An environment map by the name a model or a material gives it, as
    /// [`Self::texture`]: none for `default`, which names no file.
    fn env_map(&mut self, name: &str, depth: u8) {
        if !name.eq_ignore_ascii_case("default") {
            self.texture(name, depth);
        }
    }

    /// A texture by the name a model, a material or a TXI gives it: its
    /// MTR and what that names, its image (as the game picks it, and a PLT
    /// of the name), its TXI and what that names.
    fn texture(&mut self, name: &str, depth: u8) {
        let Some(resref) = ResRef::cut(name) else { return };
        let ignored = ["null", DEFAULT_MATERIAL].iter().any(|n| name.eq_ignore_ascii_case(n));
        if ignored || depth > 4 || self.cancelled() {
            return;
        }
        // (Once: every model of a tileset names the same few textures,
        // and each was looked up, its MTR and TXI read, for each.)
        match self.textures.get(&resref) {
            Some(&done) if done <= depth => return,
            _ => self.textures.insert(resref, depth),
        };
        let material = self.add(resref, ResType::MTR);
        if material && let Some(data) = self.data(resref, ResType::MTR) {
            self.material(name, &data, depth);
        }
        if !self.images(resref, depth) && !material {
            self.miss(resref.to_string());
        }
    }

    /// Follow the slots and named shaders. Return whether a slot names
    /// the material itself so a selected material can include that image.
    fn material(&mut self, name: &str, data: &[u8], depth: u8) -> bool {
        let mtr = Mtr::parse(data);
        let mut own = false;
        for t in mtr.textures.iter().flatten() {
            if t.eq_ignore_ascii_case(name) {
                own = true;
            } else {
                self.texture(t, depth + 1);
            }
        }
        for shader in [&mtr.shader_vs, &mtr.shader_fs, &mtr.shader_gs].into_iter().flatten() {
            if let Some(s) = ResRef::cut(shader)
                && !self.add(s, ResType::SHD)
            {
                self.miss(ResKey::new(s, ResType::SHD).to_string());
            }
        }
        own
    }

    fn images(&mut self, resref: ResRef, depth: u8) -> bool {
        // (A rippling texture's TGA wherever it is, as the game reads it.)
        let image = mg_rules::drawn_texture_layer(self.rm, resref)
            .is_some_and(|(t, _)| self.add(resref, t));
        let plt = self.add(resref, ResType::PLT);
        let txi = self.add(resref, ResType::TXI);
        if txi && let Some(data) = self.data(resref, ResType::TXI) {
            self.txi(&data, depth);
        }
        image || plt || txi
    }

    fn txi(&mut self, data: &[u8], depth: u8) {
        for e in Txi::parse(data).entries {
            if self.cancelled() {
                break;
            }
            let key = e.key.to_ascii_lowercase();
            for v in &e.values {
                if key.contains("envmap") {
                    self.env_map(v, depth + 1);
                } else if key.ends_with("texture") {
                    self.texture(v, depth + 1);
                }
            }
        }
    }

    /// A model: its file, its walkmeshes (a placeable's `.pwk`, a door's
    /// `.dwk`, a tile's `.wok`), its textures, the models its emitters
    /// throw, and the files of the models its animations come from
    /// ([`Self::supermodel`]): each once, so a
    /// chain that loops ends, however long a chain of supermodels is (a
    /// builder's skeleton has 23; the walk stopped at 9, leaving out the
    /// rest), to [`mg_mdl::SUPERMODEL_CHAIN_LIMIT`].
    fn model(&mut self, name: &str, depth: usize) {
        let Some(resref) = ResRef::cut(name) else { return };
        if self.cancelled() || depth > mg_mdl::SUPERMODEL_CHAIN_LIMIT || !self.walked.insert(resref)
        {
            return;
        }
        if !self.add(resref, ResType::MDL) {
            self.miss(ResKey::new(resref, ResType::MDL).to_string());
            return;
        }
        self.walkmeshes(resref);
        if let Some(model) = self.read_model(resref) {
            self.walk(&model, Some(resref), depth);
        }
    }

    fn walkmeshes(&mut self, resref: ResRef) {
        for t in [ResType::PWK, ResType::DWK, ResType::WOK] {
            self.add(resref, t);
        }
    }

    /// What a model read names: its meshes', emitters' and lights'
    /// textures and its emitters' chunk models, each walked in turn, and
    /// its supermodel chain's files. `resref`: the model's own, where it has one in the
    /// load order (for `replace_tex`).
    fn walk(&mut self, model: &Model, resref: Option<ResRef>, depth: usize) {
        for n in &model.nodes {
            if self.cancelled() {
                return;
            }
            match &n.kind {
                NodeKind::Mesh(m) => {
                    for t in m.textures.iter().flatten().chain(&m.material) {
                        self.texture(t, 0);
                    }
                    let first = m.textures[0].as_deref();
                    let replace =
                        first.is_some_and(|t| t.eq_ignore_ascii_case(mg_rules::rows::REPLACE_TEX));
                    if let Some(resref) = resref.filter(|_| replace) {
                        self.replaced.insert(resref);
                    }
                }
                NodeKind::Emitter(e) => {
                    if let Some(t) = &e.texture {
                        self.texture(t, 0);
                    }
                    if let Some(chunk) = &e.chunk {
                        self.model(chunk, depth + 1);
                    }
                }
                NodeKind::Light(l) => {
                    for t in &l.flare_textures {
                        self.texture(t, 0);
                    }
                }
                _ => {}
            }
        }
        self.supermodel(model, depth + 1);
    }

    /// The model's supermodel chain: each link's file, and nothing it
    /// names. The engine takes a supermodel's animations and skeleton, not
    /// its meshes (stock `a_ba` names 39 textures, 37 of them in no game
    /// file), so a link's textures, emitters' models and walkmeshes are no
    /// file the model draws with.
    fn supermodel(&mut self, model: &Model, depth: usize) {
        let Some(sup) = model.supermodel.as_deref().filter(|s| !s.eq_ignore_ascii_case("null"))
        else {
            return;
        };
        let Some(resref) = ResRef::cut(sup) else { return };
        let key = ResKey::new(resref, ResType::MDL);
        if self.cancelled() || depth > mg_mdl::SUPERMODEL_CHAIN_LIMIT || self.seen.contains(&key) {
            return;
        }
        if !self.add(resref, ResType::MDL) {
            self.miss(key.to_string());
            return;
        }
        if let Some(link) = self.read_model(resref) {
            self.supermodel(&link, depth + 1);
        }
    }
}

/// The default material name that 3D tools (3ds Max, Blender's exporters)
/// write into a model's texture slots; the game ignores it, so it is no
/// texture: never counted, nor said missing (the owner's ruling, 5.17).
pub const DEFAULT_MATERIAL: &str = "standardmaterial";

/// The files the game loads to draw `preview`, each once, a model first
/// and what it names after it: those the load order has (what is named
/// and found nowhere is [`Gatherer::missing`]'s).
pub fn files(game: &GameData, preview: &Preview) -> Vec<ContentFile> {
    let mut g = Gatherer::new(&game.resman);
    g.preview(preview);
    g.out
}

/// One texture of [`textures`]: a name the walk met, and where the load
/// order finds what the game draws for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatheredTexture {
    /// The name as the game reads it (cut to 16 characters, lower case).
    pub name: String,
    /// The image the game draws for the name (DDS or TGA as the game
    /// picks it, else a PLT), and the label of its layer.
    pub image: Option<(ResType, String)>,
    /// The label of the layer of its material (`name.mtr`), where it has
    /// one.
    pub material: Option<String>,
    /// Found nowhere: no MTR, image, PLT or TXI of the name.
    pub missing: bool,
}

/// What [`textures`] lists of a preview.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Textures {
    /// Every texture the preview's models draw with (theirs, the models
    /// their emitters throw, and a creature's parts; not their
    /// supermodels', which the engine does not draw), and the
    /// textures their materials and TXIs name, by name.
    pub textures: Vec<GatheredTexture>,
    /// The models named and found nowhere (`name.mdl`).
    pub missing_models: Vec<String>,
}

/// The textures the game loads to draw `preview`, as [`files`] walks it
/// (`mg model-files`), each once.
pub fn textures(game: &GameData, preview: &Preview) -> Textures {
    let mut g = Gatherer::new(&game.resman);
    g.preview(preview);
    let rm = &game.resman;
    let label = |i: usize| rm.layers()[i].label.clone();
    let textures = g
        .textures
        .keys()
        .map(|&r| {
            let plt = || rm.find(&ResKey::new(r, ResType::PLT)).map(|i| (ResType::PLT, label(i)));
            let image =
                mg_rules::drawn_texture_layer(rm, r).map(|(t, i)| (t, label(i))).or_else(plt);
            let name = r.to_string().to_ascii_lowercase();
            GatheredTexture {
                image,
                material: rm.origin(&ResKey::new(r, ResType::MTR)).map(str::to_string),
                missing: g.missed.contains(&r.to_string()),
                name,
            }
        })
        .collect();
    let missing_models = g.missing.iter().filter(|m| m.ends_with(".mdl")).cloned().collect();
    Textures { textures, missing_models }
}

/// The row of a table an object's look is chosen by (a placeable's of
/// placeables.2da, a door's of genericdoors.2da or doortypes.2da, a
/// creature's of appearance.2da, an item's of baseitems.2da), as a 2DA of
/// that one row: whoever mends a model needs the row that names it, and a
/// hak's table has thousands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookRow {
    /// The table's name (`placeables`).
    pub table: &'static str,
    pub row: usize,
    /// Where the game reads the table from (`hak:name`, `override`…).
    pub origin: String,
    /// The table's columns and that row, numbered as it is there: a 2DA
    /// to read or take the line from, not to put in a hak in place of the
    /// table.
    pub text: String,
}

impl LookRow {
    /// The file it is written as: `placeables.2da-row-12.txt`, which no
    /// hak takes for the table.
    pub fn file_name(&self) -> String {
        format!("{}.2da-row-{}.txt", self.table, self.row)
    }
}

/// The row `object` (a blueprint's fields, or a placed object's) of
/// `kind` has its look from, as the game reads the table; `None` for one
/// of no table's, or a row the table lacks.
pub fn look_row(game: &GameData, kind: ObjectKind, object: &Struct) -> Option<LookRow> {
    let at = mg_rules::appearance::AppearanceRow::of(kind, object)?;
    let row = usize::try_from(at.row).ok()?;
    let table = game.table(at.table).ok()?;
    if row >= table.len() {
        return None;
    }
    let key = ResKey::new(ResRef::from_str(at.table).ok()?, ResType::TWODA);
    let origin = game.resman.origin(&key).unwrap_or("the game").to_string();
    let cell = |c: Option<&str>| match c {
        None => "****".to_string(),
        Some(v) if v.is_empty() || v.contains([' ', '\t']) => format!("\"{v}\""),
        Some(v) => v.to_string(),
    };
    let columns = table.columns();
    let mut text = String::from("2DA V2.0\n\n");
    // (The columns' line begins with a space, as the row with its number.)
    for c in columns {
        text.push(' ');
        text += c;
    }
    text += &format!("\n{row}");
    for c in 0..columns.len() {
        text.push(' ');
        text += &cell(table.cell(row, c));
    }
    text.push('\n');
    Some(LookRow { table: at.table, row, origin, text })
}

#[cfg(test)]
mod tests {
    use mg_resman::{LayerClass, MemContainer, priority};

    use super::*;

    const MODEL: &str = "newmodel mg_fog\nsetsupermodel mg_fog NULL\nclassification Character\n\
        setanimationscale 1\nbeginmodelgeom mg_fog\nnode dummy mg_fog\n  parent NULL\nendnode\n\
        node trimesh box\n  parent mg_fog\n  bitmap mg_wood\n  verts 3\n    0 0 0\n    1 0 0\n    \
        0 1 0\n  faces 1\n    0 1 2 1 0 0 0 0\nendnode\n\
        node emitter mist\n  parent mg_fog\n  update Fountain\n  render Normal\n  blend Normal\n  \
        texture fxpa_smoke\n  chunkName mg_chunk\nendnode\n\
        endmodelgeom mg_fog\ndonemodel mg_fog\n";

    #[test]
    fn selected_files_use_their_own_bytes_and_the_active_references() {
        let key = |name| ResKey::from_filename(name).unwrap();
        let mut active = MemContainer::new();
        for name in [
            "renamed.pwk",
            "renamed.dwk",
            "renamed.wok",
            "mg_fog.pwk",
            "mg_wood.dds",
            "coat.dds",
            "normal.tga",
            "sky.tga",
            "active.tga",
            "wrong.tga",
            "v.shd",
            "g.shd",
            "unused.shd",
            "fxpa_smoke.tga",
        ] {
            active.insert(key(name), name.as_bytes());
        }
        active.insert(key("renamed.mdl"), MODEL.replace("mg_wood", "wrong").as_bytes());
        active.insert(key("coat.mtr"), b"texture0 wrong\n".as_slice());
        active.insert(key("env.txi"), b"envmaptexture wrong\n".as_slice());
        active.insert(key("mg_wood.txi"), b"bumpmaptexture normal\n".as_slice());
        active.insert(key("mg_chunk.mdl"), MODEL.replace("mg_wood", "active").as_bytes());
        active.insert(key("f.shd"), b"#include \"unused\"\n".as_slice());
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:active", LayerClass::Erf, active);
        let mut gather = Gatherer::new(&rm);
        gather.add_dependencies(key("renamed.mdl"), MODEL.as_bytes()).unwrap();
        let material = b"texture0 coat\ntexture1 normal\ntexture2 missing\n\
            customshadervs v\ncustomshaderfs f\ncustomshadergs g\n";
        gather.add_dependencies(key("coat.mtr"), material).unwrap();
        gather
            .add_dependencies(key("env.txi"), b"envmaptexture sky\nbumpmaptexture missing\n")
            .unwrap();
        gather.add_dependencies(key("more.mtr"), b"customshaderfs absent\n").unwrap();
        // Files with no typed walk stay with the caller.
        gather.add_dependencies(key("tiles.set"), b"Model=renamed").unwrap();
        gather.add_dependencies(key("table.2da"), b"2DA V2.0\n\n Model\n0 renamed\n").unwrap();
        let expected = [
            "renamed.pwk",
            "renamed.dwk",
            "renamed.wok",
            "mg_wood.dds",
            "mg_wood.txi",
            "normal.tga",
            "fxpa_smoke.tga",
            "mg_chunk.mdl",
            "active.tga",
            "coat.dds",
            "v.shd",
            "f.shd",
            "g.shd",
            "sky.tga",
        ]
        .map(key);
        assert_eq!(gather.files().len(), expected.len());
        assert_eq!(gather.files().iter().map(|f| f.key).collect::<BTreeSet<_>>(), expected.into());
        assert_eq!(gather.missing(), ["missing", "absent.shd"]);
        assert_eq!(gather.unreadable().count(), 0);
    }

    #[test]
    fn unreadable_chunk_and_supermodel_are_found_but_not_walked() {
        let names = ["mg_chunk.mdl", "mg_parent.mdl"].map(|s| ResKey::from_filename(s).unwrap());
        let mut files = MemContainer::new();
        for key in names {
            files.insert(key, vec![0; 16]);
        }
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:broken", LayerClass::Erf, files);
        let mut gather = Gatherer::new(&rm);
        let model = MODEL.replace("setsupermodel mg_fog NULL", "setsupermodel mg_fog mg_parent");
        gather
            .add_dependencies(ResKey::from_filename("mg_fog.mdl").unwrap(), model.as_bytes())
            .unwrap();
        assert_eq!(gather.unreadable().collect::<Vec<_>>(), names);
        assert_eq!(gather.files().iter().map(|f| f.key).collect::<Vec<_>>(), names);
        assert_eq!(gather.missing(), ["mg_wood", "fxpa_smoke"]);
    }

    #[test]
    fn cancelling_a_shared_walk_stops_following_references() {
        let rm = ResMan::new();
        let cancel = AtomicBool::new(false);
        let mut g = Gatherer::new(&rm).with_cancel(&cancel);
        g.add_model("before");
        cancel.store(true, Ordering::Relaxed);
        g.add_model("after");
        g.add_read_model(&Model::read(MODEL.as_bytes()).unwrap());
        g.add_texture("ignored");
        g.add_dependencies(ResKey::from_filename("unused.mtr").unwrap(), b"customshaderfs f")
            .unwrap();
        assert_eq!(g.missing(), ["before.mdl"]);
    }

    /// A hak's placeable: its model, walkmesh and the textures it names
    /// come from the hak, the model its emitter throws too; the game's own
    /// smoke is told apart, and a texture found nowhere is not listed.
    #[test]
    fn a_hak_s_model_brings_its_files() {
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let mut hak = MemContainer::new();
        hak.insert(key("mg_fog.mdl"), MODEL.as_bytes());
        hak.insert(key("mg_fog.pwk"), &b"pwk"[..]);
        hak.insert(key("mg_wood.mtr"), &b"texture0 mg_wood_d\ntexture1 mg_wood_n\n"[..]);
        hak.insert(key("mg_wood_d.dds"), &b"dds"[..]);
        hak.insert(key("mg_wood_d.txi"), &b"envmaptexture mg_sky\n"[..]);
        hak.insert(key("mg_sky.tga"), &b"tga"[..]);
        hak.insert(key("mg_chunk.mdl"), MODEL.replace("mg_fog", "mg_chunk").as_bytes());
        hak.insert(key("unrelated.tga"), &b"tga"[..]);
        let mut stock = MemContainer::new();
        stock.insert(key("fxpa_smoke.tga"), &b"tga"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:mg", LayerClass::Erf, hak);
        rm.add(priority::KEY, "nwn_base.key", LayerClass::Key, stock);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));

        let found = files(&game, &Preview::model("mg_fog"));
        let names: Vec<String> = found.iter().map(|f| f.key.to_string()).collect();
        assert_eq!(
            names,
            [
                "mg_fog.mdl",
                "mg_fog.pwk",
                "mg_wood.mtr",
                "mg_wood_d.dds",
                "mg_wood_d.txi",
                "mg_sky.tga",
                "fxpa_smoke.tga",
                "mg_chunk.mdl",
            ]
        );
        let stock: Vec<&ContentFile> = found.iter().filter(|f| f.stock).collect();
        assert_eq!(stock.len(), 1);
        assert_eq!(
            (stock[0].key, stock[0].origin.as_str()),
            (key("fxpa_smoke.tga"), "nwn_base.key")
        );
        assert!(found.iter().filter(|f| !f.stock).all(|f| f.origin == "hak:mg"));
        // What is named and found nowhere is said: the material's normal
        // map, once though the chunk's model names it again.
        let mut g = Gatherer::new(&game.resman);
        g.preview(&Preview::model("mg_fog"));
        assert_eq!(g.missing(), ["mg_wood_n"]);
        // No model, nothing; and the model is found nowhere.
        assert!(files(&game, &Preview::model("nothing")).is_empty());
        let mut g = Gatherer::new(&game.resman);
        g.preview(&Preview::model("nothing"));
        assert_eq!(g.missing(), ["nothing.mdl"]);
    }

    /// A model's textures, as the Appearance Gallery lists them: those of
    /// the model its emitter throws too, not its supermodel's, each with
    /// the layer of its image and of its material, those found nowhere
    /// marked missing, and a model found nowhere (a link of its supermodel
    /// chain) said apart.
    #[test]
    fn a_model_s_textures_say_where_each_loads_from() {
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let model = MODEL.replace("setsupermodel mg_fog NULL", "setsupermodel mg_fog mg_base");
        let base = MODEL
            .replace("mg_fog", "mg_base")
            .replace("bitmap mg_wood", "bitmap mg_stone")
            .replace("chunkName mg_chunk", "chunkName mg_gone")
            .replace("setsupermodel mg_base NULL", "setsupermodel mg_base mg_lost");
        let mut hak = MemContainer::new();
        hak.insert(key("mg_fog.mdl"), model.as_bytes());
        hak.insert(key("mg_wood.mtr"), &b"texture0 mg_wood_d\ntexture1 mg_wood_n\n"[..]);
        hak.insert(key("mg_wood_d.dds"), &b"dds"[..]);
        hak.insert(key("mg_chunk.mdl"), MODEL.replace("mg_fog", "mg_chunk").as_bytes());
        let mut stock = MemContainer::new();
        stock.insert(key("mg_base.mdl"), base.as_bytes());
        stock.insert(key("mg_stone.tga"), &b"tga"[..]);
        stock.insert(key("fxpa_smoke.tga"), &b"tga"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:mg", LayerClass::Erf, hak);
        rm.add(priority::KEY, "key:nwn_base", LayerClass::Key, stock);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));

        let t = textures(&game, &Preview::model("mg_fog"));
        let rows: Vec<_> = t
            .textures
            .iter()
            .map(|t| {
                let image = t.image.as_ref().map(|(r, l)| (*r, l.as_str()));
                (t.name.as_str(), image, t.material.as_deref(), t.missing)
            })
            .collect();
        assert_eq!(
            rows,
            [
                ("fxpa_smoke", Some((ResType::TGA, "key:nwn_base")), None, false),
                ("mg_wood", None, Some("hak:mg"), false),
                ("mg_wood_d", Some((ResType::DDS, "hak:mg")), None, false),
                ("mg_wood_n", None, None, true),
            ]
        );
        assert_eq!(t.missing_models, ["mg_lost.mdl"]);
    }

    /// A supermodel chain brings its links' files and nothing they name:
    /// the engine takes a supermodel's animations, not its meshes, so its
    /// textures, its emitters' models and its walkmesh are left out. A
    /// model met first as a supermodel and then drawn itself (a creature
    /// beside the one whose supermodel it is) still brings what it draws
    /// with.
    #[test]
    fn a_supermodel_brings_its_file_and_not_its_textures() {
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let model = MODEL.replace("setsupermodel mg_fog NULL", "setsupermodel mg_fog mg_base");
        let base = MODEL
            .replace("mg_fog", "mg_base")
            .replace("bitmap mg_wood", "bitmap mg_stone")
            .replace("texture fxpa_smoke", "texture mg_spark")
            .replace("chunkName mg_chunk", "chunkName mg_rock");
        let mut hak = MemContainer::new();
        hak.insert(key("mg_fog.mdl"), model.as_bytes());
        hak.insert(key("mg_base.mdl"), base.as_bytes());
        hak.insert(key("mg_base.pwk"), &b"pwk"[..]);
        hak.insert(key("mg_stone.tga"), &b"tga"[..]);
        hak.insert(key("mg_rock.mdl"), MODEL.replace("mg_fog", "mg_rock").as_bytes());
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:mg", LayerClass::Erf, hak);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));

        let mut g = Gatherer::new(&game.resman);
        g.add_model("mg_fog");
        let names: Vec<_> = g.texture_names().into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["fxpa_smoke", "mg_wood"]);
        let files: Vec<_> = g.out.iter().map(|f| f.key.to_string()).collect();
        assert_eq!(files, ["mg_fog.mdl", "mg_base.mdl"]);

        g.add_model("mg_base");
        let names: Vec<_> = g.texture_names().into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["fxpa_smoke", "mg_spark", "mg_stone", "mg_wood"]);
        let files: Vec<_> = g.out.iter().map(|f| f.key.to_string()).collect();
        assert!(files.contains(&"mg_base.pwk".to_string()), "{files:?}");
        assert!(files.contains(&"mg_rock.mdl".to_string()), "{files:?}");
    }

    /// Every model of a long chain of supermodels comes with the model (a
    /// builder's skeleton has 23; ten were left out), and a chain that
    /// loops back ends.
    #[test]
    fn a_long_chain_of_supermodels_brings_every_link() {
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let link = |i: usize, sup: &str| {
            format!(
                "newmodel s{i}\nsetsupermodel s{i} {sup}\nclassification Character\n\
                 beginmodelgeom s{i}\nnode dummy s{i}\n  parent NULL\nendnode\n\
                 endmodelgeom s{i}\ndonemodel s{i}\n"
            )
        };
        let mut hak = MemContainer::new();
        for i in 0..25 {
            // (The last back to the first.)
            let text = link(i, &format!("s{}", (i + 1) % 25));
            hak.insert(key(&format!("s{i}.mdl")), text.as_bytes());
        }
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:mg", LayerClass::Erf, hak);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let found = files(&game, &Preview::model("s0"));
        assert_eq!(found.len(), 25);
    }

    /// An area's files: its tileset, its tiles' models with their
    /// walkmeshes and the textures they name, once however many tiles
    /// are of one model; a tile model found nowhere is said.
    #[test]
    fn an_area_brings_its_tileset_and_tiles() {
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let tile = |name: &str| MODEL.replace("mg_fog", name).replace("mg_chunk", "null");
        let mut hak = MemContainer::new();
        let set = "[GENERAL]\nName=TST01\nEnvMap=mg_sky\n[TILES]\nCount=2\n[TILE0]\n\
                   Model=tst01_a01\nTopLeft=Grass\n[TILE1]\nModel=tst01_gone\nTopLeft=Grass\n";
        hak.insert(key("tst01.set"), set.as_bytes());
        hak.insert(key("tst01_a01.mdl"), tile("tst01_a01").as_bytes());
        hak.insert(key("tst01_a01.wok"), &b"wok"[..]);
        hak.insert(key("mg_wood.tga"), &b"tga"[..]);
        hak.insert(key("mg_sky.tga"), &b"tga"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:tiles", LayerClass::Erf, hak);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let mut are = Struct::default();
        are.set("Tileset", mg_gff::Value::resref(ResRef::from_str("tst01").unwrap()));
        let tiles = [0, 0, 1].map(|id| {
            let mut t = Struct::default();
            t.set("Tile_ID", mg_gff::Value::Int(id));
            t
        });
        are.set("Tile_List", mg_gff::Value::List(tiles.to_vec()));
        let mut g = Gatherer::new(&game.resman);
        g.area(&game, &are, None, None);
        let names: Vec<String> = g.files().iter().map(|f| f.key.to_string()).collect();
        assert_eq!(
            names,
            ["tst01.set", "mg_sky.tga", "tst01_a01.mdl", "tst01_a01.wok", "mg_wood.tga"]
        );
        assert!(g.missing().contains(&"tst01_gone.mdl".to_string()), "{:?}", g.missing());
    }

    /// An area's files have what is placed in it, each object's as its
    /// blueprint's preview alone gathers them, however many are placed
    /// (what their models say is read once for the area).
    #[test]
    fn an_area_brings_what_is_placed_in_it() {
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let mut hak = MemContainer::new();
        hak.insert(key("mg_fog.mdl"), MODEL.as_bytes());
        hak.insert(key("mg_chunk.mdl"), MODEL.replace("mg_fog", "mg_chunk").as_bytes());
        for n in ["mg_wood.tga", "fxpa_smoke.tga"] {
            hak.insert(key(n), &b"tga"[..]);
        }
        let table = "2DA V2.0\n\n Label ModelName\n0 Chest plc_c01\n1 Fog mg_fog\n";
        hak.insert(key("placeables.2da"), table.as_bytes());
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:mg", LayerClass::Erf, hak);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let placed = |row: u32| {
            let mut s = Struct::default();
            s.set("Appearance", mg_gff::Value::Dword(row));
            s
        };
        let items = |_: ResRef| -> Option<mg_gff::Gff> { None };
        let alone = |row: u32| {
            let kind = ObjectKind::Placeable;
            let p = crate::of_object(&game, kind, &placed(row), &items, crate::Shown::Placed);
            let mut g = Gatherer::new(&game.resman);
            g.preview(&p.expect("a placeable").expect("its preview"));
            g.files().iter().map(|f| f.key.to_string()).collect::<Vec<_>>()
        };
        let mut git = Struct::default();
        let list = ObjectKind::Placeable.list();
        git.set(list, mg_gff::Value::List(vec![placed(1), placed(1), placed(1)]));
        let mut g = Gatherer::new(&game.resman);
        g.area(&game, &Struct::default(), None, Some(&git));
        let names: Vec<String> = g.files().iter().map(|f| f.key.to_string()).collect();
        assert_eq!(names, alone(1));
        assert!(names.contains(&"mg_fog.mdl".to_string()), "{names:?}");
    }

    /// An area's files have what the area view draws past its edge and on
    /// a tile whose texture is replaced: the models of the tileset's edge
    /// table with their textures, and the replacement texture of a tile
    /// whose model has a `replace_tex` (the review's M4).
    #[test]
    fn an_area_brings_its_tile_border_and_replacement_textures() {
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let tile = |name: &str, texture: &str| {
            MODEL.replace("mg_fog", name).replace("mg_chunk", "null").replace("mg_wood", texture)
        };
        let mut hak = MemContainer::new();
        let set = "[GENERAL]\nName=TST01\n[TILES]\nCount=2\n[TILE0]\nModel=tst01_a01\n\
                   [TILE1]\nModel=tst01_a02\n";
        hak.insert(key("tst01.set"), set.as_bytes());
        hak.insert(key("tst01_a01.mdl"), tile("tst01_a01", "replace_tex").as_bytes());
        hak.insert(key("tst01_a02.mdl"), tile("tst01_a02", "mg_wood").as_bytes());
        hak.insert(key("tst01_z01.mdl"), tile("tst01_z01", "mg_edge").as_bytes());
        for n in ["mg_wood.tga", "mg_edge.tga", "mg_flag0.tga", "mg_flag1.tga", "fxpa_smoke.tga"] {
            hak.insert(key(n), &b"tga"[..]);
        }
        let edge = "2DA V2.0\n\n Corner1 Edge Corner2 Model\n0 Grass **** Grass TST01_Z01\n\
                    1 Grass Road Grass tst01_gone\n2 Water **** **** ****\n";
        hak.insert(key("tst01_edge.2da"), edge.as_bytes());
        let replace = "2DA V2.0\n\n TEXTURENAME\n0 mg_flag0\n1 MG_Flag1\n2 mg_flag2\n";
        hak.insert(key("replacetexture.2da"), replace.as_bytes());
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:tiles", LayerClass::Erf, hak);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let mut are = Struct::default();
        are.set("Tileset", mg_gff::Value::resref(ResRef::from_str("tst01").unwrap()));
        // The plain tile with a replacement set (nothing of it is drawn),
        // the flag tile with row 1's (value 2).
        let tiles = [(1, 1), (0, 2)].map(|(id, replace)| {
            let mut t = Struct::default();
            t.set("Tile_ID", mg_gff::Value::Int(id));
            t.set("Tile_ReplaceTex", mg_gff::Value::Byte(replace));
            t
        });
        are.set("Tile_List", mg_gff::Value::List(tiles.to_vec()));
        let mut g = Gatherer::new(&game.resman);
        g.area(&game, &are, None, None);
        let names: Vec<String> = g.files().iter().map(|f| f.key.to_string()).collect();
        assert_eq!(
            names,
            [
                "tst01.set",
                "tst01_a02.mdl",
                "mg_wood.tga",
                "fxpa_smoke.tga",
                "tst01_a01.mdl",
                "mg_flag1.tga",
                "tst01_z01.mdl",
                "mg_edge.tga",
            ]
        );
        assert_eq!(g.missing(), ["replace_tex", "tst01_gone.mdl"]);
    }

    /// A placeable's row of placeables.2da, as a 2DA of that row numbered
    /// as it is in the table (from the hak that has the table), its empty
    /// cells as the table writes them; none for a row the table lacks.
    #[test]
    fn a_placeable_s_row_is_written_as_a_2da_of_it() {
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let mut hak = MemContainer::new();
        let table = "2DA V2.0\n\n   Label   ModelName  LightColor\n0  Chest   plc_c01    ****\n\
                     1  \"My Fog\"  mg_fog  3\n";
        hak.insert(key("placeables.2da"), table.as_bytes());
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:mg", LayerClass::Erf, hak);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let mut utp = Struct::default();
        utp.set("Appearance", mg_gff::Value::Dword(1));
        let row = look_row(&game, ObjectKind::Placeable, &utp).unwrap();
        assert_eq!((row.table, row.row, row.origin.as_str()), ("placeables", 1, "hak:mg"));
        assert_eq!(row.file_name(), "placeables.2da-row-1.txt");
        assert_eq!(row.text, "2DA V2.0\n\n Label ModelName LightColor\n1 \"My Fog\" mg_fog 3\n");
        let back = mg_2da::TwoDa::parse(row.text.as_bytes(), mg_core::Codepage::WINDOWS_1252);
        assert_eq!(back.unwrap().get(0, "ModelName"), Some("mg_fog"));
        utp.set("Appearance", mg_gff::Value::Dword(0));
        let chest = look_row(&game, ObjectKind::Placeable, &utp).unwrap();
        assert!(chest.text.ends_with("\n0 Chest plc_c01 ****\n"), "{}", chest.text);
        utp.set("Appearance", mg_gff::Value::Dword(7));
        assert_eq!(look_row(&game, ObjectKind::Placeable, &utp), None);
    }

    #[test]
    fn default_env_map_sentinel_is_not_reported_missing() {
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let mut hak = MemContainer::new();
        hak.insert(
            key("mg_item.mdl"),
            b"newmodel mg_item\nbeginmodelgeom mg_item\nnode trimesh a\n  parent NULL\n  bitmap mg_mat\nendnode\nendmodelgeom mg_item\ndonemodel mg_item\n"
                .as_slice(),
        );
        hak.insert(key("mg_mat.tga"), &b"tga"[..]);
        hak.insert(key("mg_mat.txi"), b"envmaptexture DEFAULT\n".as_slice());
        let mut missing_env_hak = hak.clone();
        missing_env_hak.insert(key("mg_bad.tga"), &b"tga"[..]);
        missing_env_hak.insert(key("mg_bad.txi"), b"envmaptexture nope_env\n".as_slice());

        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:mg", LayerClass::Erf, missing_env_hak);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let mut g = Gatherer::new(&game.resman);
        let mut p = Preview::model("mg_item");
        p.base.env_map = Some("default".into());
        g.preview(&p);

        let mut set = mg_set::Tileset::parse(
            b"[GENERAL]\nName=Test\nEnvMap=Default\n[GRASS]\nGrass=0\n",
            mg_core::Codepage::default(),
        )
        .unwrap();
        set.general.env_map = Some("default".into());
        g.area(&game, &Struct::default(), Some(&set), None);
        assert!(g.missing().is_empty(), "{:?}", g.missing());

        let mut p_bad = Preview::model("mg_item");
        p_bad.base.textures.insert("mg_mat".into(), "mg_bad".into());
        p_bad.base.env_map = Some("missing_part_env".into());
        g.preview(&p_bad);
        assert_eq!(g.missing(), ["nope_env", "missing_part_env"]);
    }

    /// `standardmaterial`, the default name 3D tools write, in any case,
    /// is no texture: neither found nor said missing; the model's real
    /// texture still is.
    #[test]
    fn the_default_material_name_is_no_texture() {
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let mut hak = MemContainer::new();
        hak.insert(
            key("mg_door.mdl"),
            b"newmodel mg_door\nbeginmodelgeom mg_door\nnode trimesh a\n  parent NULL\n  bitmap StandardMaterial\nendnode\nnode trimesh b\n  parent NULL\n  bitmap mg_wood\nendnode\nnode trimesh c\n  parent NULL\n  bitmap STANDARDMATERIAL\nendnode\nendmodelgeom mg_door\ndonemodel mg_door\n"
                .as_slice(),
        );
        hak.insert(key("mg_wood.tga"), &b"tga"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:mg", LayerClass::Erf, hak);
        let game = GameData::new(rm, mg_tlk::Tlk::new(mg_core::Language::ENGLISH));
        let mut g = Gatherer::new(&game.resman);
        g.preview(&Preview::model("mg_door"));
        assert!(g.missing().is_empty(), "{:?}", g.missing());
        let names: Vec<String> = g.files().iter().map(|f| f.key.to_string()).collect();
        assert!(names.iter().any(|n| n.starts_with("mg_wood.")), "{names:?}");
        assert!(!names.iter().any(|n| n.to_lowercase().contains(DEFAULT_MATERIAL)), "{names:?}");
    }

    /// A model read from a file of its own, in no part of the load order:
    /// its textures, its emitter's chunk model's (from a hak), the default
    /// material left out, one found nowhere said missing, and its file not
    /// gathered (it is not in the load order).
    #[test]
    fn a_model_already_read_is_walked_as_one_by_name() {
        let key = |name: &str| ResKey::from_filename(name).unwrap();
        let mut hak = MemContainer::new();
        hak.insert(
            key("mg_chunk.mdl"),
            b"newmodel mg_chunk\nbeginmodelgeom mg_chunk\nnode trimesh a\n  parent NULL\n  bitmap mg_rock\nendnode\nendmodelgeom mg_chunk\ndonemodel mg_chunk\n"
                .as_slice(),
        );
        hak.insert(key("mg_rock.tga"), &b"tga"[..]);
        hak.insert(key("mg_wood.tga"), &b"tga"[..]);
        let mut rm = ResMan::new();
        rm.add(priority::HAK_USER, "hak:mg", LayerClass::Erf, hak);
        let text = b"newmodel a_door_named_past_sixteen\nbeginmodelgeom a_door_named_past_sixteen\nnode trimesh slab\n  parent NULL\n  bitmap StandardMaterial\nendnode\nnode trimesh frame\n  parent NULL\n  bitmap MG_Wood\nendnode\nnode trimesh hinge\n  parent NULL\n  bitmap mg_gone\nendnode\nnode emitter debris\n  parent NULL\n  texture mg_puff\n  chunkName mg_chunk\nendnode\nendmodelgeom a_door_named_past_sixteen\ndonemodel a_door_named_past_sixteen\n";
        let model = Model::read(text).unwrap();
        let mut g = Gatherer::new(&rm);
        g.add_read_model(&model);
        let names = g.texture_names();
        let want = [("mg_gone", true), ("mg_puff", true), ("mg_rock", false), ("mg_wood", false)];
        let want: Vec<(String, bool)> = want.iter().map(|(n, m)| (n.to_string(), *m)).collect();
        assert_eq!(names, want);
        let files: Vec<String> = g.files().iter().map(|f| f.key.to_string()).collect();
        assert!(files.iter().any(|f| f.starts_with("mg_chunk.")), "the chunk: {files:?}");
        assert!(!files.iter().any(|f| f.starts_with("a_door")), "not its own: {files:?}");
        // As by name: the same textures for the chunk walked by its name.
        let mut by_name = Gatherer::new(&rm);
        by_name.add_model("mg_chunk");
        assert_eq!(by_name.texture_names(), [("mg_rock".to_string(), false)]);
    }
}
