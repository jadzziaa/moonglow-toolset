//! Where textures come from: the resource manager, with the game's order.
//! A mesh's texture name may name an MTR (which wins and may point to other
//! textures), else a DDS or TGA (DDS first within each layer class), else a
//! PLT (colored with the default palette rows); in colors, a PLT over a
//! gray TGA of its name ([`Assets::texture_kept`]).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use mg_core::{ResRef, ResType};
use mg_image::mtr::Mtr;
use mg_image::plt::Plt;
use mg_image::tga;
use mg_image::txi::Txi;
use mg_image::{Rgba, Texture};
use mg_resman::{LayerClass, ResKey, ResMan};

/// A texture with its settings.
#[derive(Debug, Clone)]
pub struct LoadedTexture {
    pub texture: Texture,
    pub txi: Txi,
}

/// The palettes PLT textures are colored with (`pal_skin01` …), as
/// pixels: kept for the textures of one load order (the renderer keeps
/// one while its textures stay, [`Assets::texture_kept`]; the window's
/// pictures one while the module's are the same), so that each is read
/// and decoded once, not ten times a PLT.
#[derive(Debug, Default)]
pub struct Palettes(Mutex<HashMap<&'static str, Option<Arc<Rgba>>>>);

impl Palettes {
    /// The palette `name`, as kept; else as `read` reads it (none: kept as
    /// none), kept from now on.
    pub fn get(
        &self,
        name: &'static str,
        read: impl FnOnce(&'static str) -> Option<Rgba>,
    ) -> Option<Arc<Rgba>> {
        if let Some(kept) = self.0.lock().ok().and_then(|k| k.get(name).cloned()) {
            return kept;
        }
        // (Read with the lock let go: two threads may read one palette
        // once each, and keep the same.)
        let palette = read(name).map(Arc::new);
        if let Ok(mut kept) = self.0.lock() {
            kept.insert(name, palette.clone());
        }
        palette
    }

    /// Lets go of every palette kept.
    pub fn clear(&self) {
        if let Ok(mut kept) = self.0.lock() {
            kept.clear();
        }
    }

    /// Keeps only the palettes whose names `keep` keeps.
    pub fn retain(&self, mut keep: impl FnMut(&str) -> bool) {
        if let Ok(mut kept) = self.0.lock() {
            kept.retain(|name, _| keep(name));
        }
    }
}

/// A source of textures.
pub trait Assets {
    /// A texture by the name a model uses (lower case).
    fn texture(&self, name: &str) -> Option<LoadedTexture>;

    /// [`Assets::texture`], one of many read from this source while it
    /// stays as it is: what they share (the PLTs' palettes) is kept in
    /// `kept`. By default nothing is.
    fn texture_kept(&self, name: &str, kept: &Palettes) -> Option<LoadedTexture> {
        let _ = kept;
        self.texture(name)
    }

    /// What [`Assets::texture_kept`] reads `name` from, as a name of the
    /// source's own making: two names it gives one answer are the same
    /// image and TXI (two MTRs of one `texture0`), which a renderer then
    /// reads and uploads once for both. `None` (the default): not known,
    /// and `name` shares with no other.
    fn image_name(&self, name: &str) -> Option<String> {
        let _ = name;
        None
    }

    /// Whether the texture `name` (plain: no colors in it) is drawn in an
    /// instance's PLT colors: a PLT. One that is not (a part whose texture
    /// is a plain DDS or TGA: custom heads commonly are) is the same
    /// pixels whatever the colors, and is kept once under its plain name.
    /// By default every texture is taken to be.
    fn takes_colors(&self, name: &str) -> bool {
        let _ = name;
        true
    }

    /// An MTR by name (lower case).
    fn material(&self, name: &str) -> Option<Mtr> {
        let _ = name;
        None
    }

    /// A TXI by name (lower case), also where no image has the name (a
    /// cube map's faces are `name0`…`name5`).
    fn txi(&self, name: &str) -> Option<Txi> {
        let _ = name;
        None
    }

    /// A shader's source by name (lower case): only read for what it
    /// switches off, never run.
    fn shader(&self, name: &str) -> Option<String> {
        let _ = name;
        None
    }

    /// The game's own copy of a shader (its install's, whatever the load
    /// order puts over it: `override/`, `development/`, a hak): what the
    /// lit check ([`crate::probe::probe_lit`]) draws with, as what the
    /// stock programs draw is known. By default the load order's.
    fn game_shader(&self, name: &str) -> Option<String> {
        self.shader(name)
    }

    /// Where the load order's copy of a shader comes from when it isn't
    /// the game's own (the layer: `override`, `development`, `hak:…`);
    /// `None` for the game's own, or where it isn't known.
    fn shader_origin(&self, name: &str) -> Option<String> {
        let _ = name;
        None
    }

    /// Whether the particle vertex program projects the supplied world
    /// positions unchanged. The renderer can then cull off-screen batches.
    /// A replacement program or include may move them into the picture.
    fn projects_particles_in_place(&self) -> bool {
        false
    }

    /// Which source this is: a renderer keeps what it reads of each apart
    /// (a texture, an MTR of one name from two load orders is two), and
    /// lets go of a source's once its identity is let go of. A wrapper
    /// over a source gives the source's. `None` (the default): the one
    /// source of all that give none.
    fn source(&self) -> Option<&mg_resman::Identity> {
        None
    }
}

// (PLT colours in a texture name: mg-image's, as blueprint previews read
// them without a renderer.)
pub use mg_image::plt::{colored_name, plain_name, split_colors, split_plain};

/// Whether a plain texture's file (its start will do) is gray: a TGA of
/// one channel, or a DDS of luminance. The game draws a PLT of its name
/// over it on a colored part.
fn is_gray(t: ResType, data: &[u8]) -> bool {
    match t {
        ResType::TGA => tga::is_gray(data),
        ResType::DDS => mg_image::dds::is_gray(data),
        _ => false,
    }
}

/// Whether the plain texture of `image` the load order draws
/// ([`ResMan::texture`]: by layer class, DDS first in each) is gray, read
/// from the start of that copy (not the highest layer's copy of its type:
/// a hak's gray TGA over `override/`'s true-color one, which is the one
/// drawn); `None` where there is none.
fn drawn_is_gray(rm: &ResMan, image: ResRef) -> Option<bool> {
    let (t, layer) = rm.texture_layer(image)?;
    let start = rm.get_start_in(layer, &ResKey::new(image, t), 128);
    Some(start.is_ok_and(|d| is_gray(t, &d)))
}

/// The MTR a texture name names, if any, and the image it is read from
/// (the MTR's first texture where it names another, else the name's own);
/// a name to be drawn without its material ([`plain_name`]) its own
/// image, with no MTR.
fn image_of(rm: &ResMan, name: &str) -> Option<(Option<Mtr>, ResRef)> {
    let (name, plain) = split_plain(name);
    let resref = ResRef::cut(name)?;
    if plain {
        return Some((None, resref));
    }
    let mtr = rm.get(&ResKey::new(resref, ResType::MTR)).ok().map(|d| Mtr::parse(&d));
    let image = match mtr.as_ref().and_then(|m| m.textures[0].clone()) {
        Some(t) if !t.eq_ignore_ascii_case(name) => ResRef::cut(&t)?,
        _ => resref,
    };
    Some((mtr, image))
}

/// Whether a mesh textured `name` (a texture or an MTR) is the game's
/// water: its image's TXI has `bumpmaptexture shinywater`, as the
/// renderer reads it to draw the mesh as water.
pub fn is_water(rm: &ResMan, name: &str) -> bool {
    let Some((_, image)) = image_of(rm, name) else { return false };
    rm.get(&ResKey::new(image, ResType::TXI)).is_ok_and(|d| Txi::parse(&d).water())
}

impl Assets for ResMan {
    fn source(&self) -> Option<&mg_resman::Identity> {
        Some(self.identity())
    }

    fn texture(&self, name: &str) -> Option<LoadedTexture> {
        self.texture_kept(name, &Palettes::default())
    }

    fn texture_kept(&self, name: &str, kept: &Palettes) -> Option<LoadedTexture> {
        let (name, colors) = split_colors(name);
        let (mtr, image) = image_of(self, name)?;
        let txi =
            self.get(&ResKey::new(image, ResType::TXI)).map(|d| Txi::parse(&d)).unwrap_or_default();
        let plt = || {
            let data = self.get(&ResKey::new(image, ResType::PLT)).ok()?;
            let read = |palette: &'static str| read_palette(self, palette);
            Some(plt_colored(&Plt::read(&data).ok()?, colors.unwrap_or([0; 10]), kept, read))
        };
        // A texture with the rippling procedure (not shiny water) is read
        // from its TGA wherever that is ([`ResMan::texture_tga_first`]).
        let rippling = txi.reads_tga_first();
        let mut loaded = None;
        let mut plain = || {
            let read =
                || if rippling { self.texture_tga_first(image) } else { self.texture(image) };
            let (t, d) = loaded.get_or_insert_with(read).as_ref()?;
            mg_image::read(*t, d).ok()
        };
        // Asked for in colors (a creature's or an item's part) and not
        // through an MTR, a DDS or a true-color TGA of the name first, over
        // a PLT of it, wherever each is in the load order; a gray TGA, or a
        // DDS of one gray channel, after the PLT, which the game colors (a
        // dwarf's head, pmd0_head001, is both). Seen in the client: `part_textures_look` in
        // mg-corpus-tests' `client_render.rs`. Otherwise, and through an
        // MTR, the DDS or TGA first.
        let texture = if colors.is_some()
            && mtr.is_none()
            && self.contains(&ResKey::new(image, ResType::PLT))
        {
            let prefer_plt = drawn_is_gray(self, image).unwrap_or(true);
            if prefer_plt { plt().or_else(&mut plain)? } else { plain().or_else(plt)? }
        } else {
            plain().or_else(plt)?
        };
        Some(LoadedTexture { texture, txi })
    }

    fn image_name(&self, name: &str) -> Option<String> {
        // (All `texture_kept` reads by: the image, the colors, and in
        // colors whether it came through an MTR, which puts the DDS or TGA
        // before the PLT.)
        let (name, colors) = split_colors(name);
        let (mtr, image) = image_of(self, name)?;
        let image = image.to_string_lossy().to_ascii_lowercase();
        Some(match colors {
            Some(c) if mtr.is_some() => colored_name(&image, c) + " mtr",
            Some(c) => colored_name(&image, c),
            None => image,
        })
    }

    fn takes_colors(&self, name: &str) -> bool {
        // (As `texture_kept` reads it in colors: the PLT where there is no
        // DDS or TGA of the name, or, not through an MTR, a gray one.)
        let Some((mtr, image)) = image_of(self, name) else { return false };
        if !self.contains(&ResKey::new(image, ResType::PLT)) {
            return false;
        }
        match drawn_is_gray(self, image) {
            None => true,
            Some(gray) => mtr.is_none() && gray,
        }
    }

    fn material(&self, name: &str) -> Option<Mtr> {
        let resref = ResRef::cut(name)?;
        self.get(&ResKey::new(resref, ResType::MTR)).ok().map(|d| Mtr::parse(&d))
    }

    fn txi(&self, name: &str) -> Option<Txi> {
        let resref = ResRef::cut(name)?;
        self.get(&ResKey::new(resref, ResType::TXI)).ok().map(|d| Txi::parse(&d))
    }

    fn shader(&self, name: &str) -> Option<String> {
        let resref = ResRef::cut(name)?;
        let data = self.get(&ResKey::new(resref, ResType::SHD)).ok()?;
        Some(String::from_utf8_lossy(&data).into_owned())
    }

    fn game_shader(&self, name: &str) -> Option<String> {
        let key = ResKey::new(ResRef::cut(name)?, ResType::SHD);
        let layer = self
            .copies(&key)
            .into_iter()
            .find(|&i| self.layers().get(i).is_some_and(|l| l.class == LayerClass::Key))?;
        let data = self.get_in(layer, &key).ok()?;
        Some(String::from_utf8_lossy(&data).into_owned())
    }

    fn projects_particles_in_place(&self) -> bool {
        // Verify the entire include chain, including inc_transform.
        let vertex = mg_shader::Stage::Vertex;
        mg_shader::assemble("vsparticle", vertex, &Default::default(), self).is_ok_and(|vs| {
            vs.files.iter().skip(1).all(|file| self.shader_origin(&file.name).is_none())
        })
    }

    fn shader_origin(&self, name: &str) -> Option<String> {
        let key = ResKey::new(ResRef::cut(name)?, ResType::SHD);
        let layer = self.layers().get(self.find(&key)?)?;
        (layer.class != LayerClass::Key).then(|| layer.label.clone())
    }
}

/// A palette's image as pixels, read from the load order.
fn read_palette(rm: &ResMan, name: &str) -> Option<Rgba> {
    let (t, data) = rm.texture(ResRef::from_str(name).ok()?)?;
    mg_image::read(t, &data).ok().map(|t| t.to_rgba())
}

/// A PLT coloured with a colour per layer: the palettes of the layers it
/// uses, as `kept` has them, else as `read` reads them (kept from then
/// on).
fn plt_colored(
    plt: &Plt,
    colors: [u8; 10],
    kept: &Palettes,
    mut read: impl FnMut(&'static str) -> Option<Rgba>,
) -> Texture {
    let used = plt.layers();
    let palettes: [Option<Arc<Rgba>>; 10] = std::array::from_fn(|layer| {
        used[layer].then(|| kept.get(mg_image::plt::PALETTES[layer], &mut read)).flatten()
    });
    let refs: [Option<&Rgba>; 10] = std::array::from_fn(|i| palettes[i].as_deref());
    plt.colorize(&refs, colors).into_texture(true)
}

/// No textures (tests, untextured previews).
#[derive(Debug, Default)]
pub struct NoAssets;

impl Assets for NoAssets {
    fn texture(&self, _name: &str) -> Option<LoadedTexture> {
        None
    }
}

#[cfg(test)]
mod tests {
    use mg_resman::{MemContainer, priority};

    use super::*;

    /// A shader the load order replaces (`override/` over the keys): the
    /// load order's copy, the game's own, and where the replacement is;
    /// one the game alone has, and one only `override/` has.
    #[test]
    fn a_shader_s_game_copy_and_where_the_load_order_s_comes_from() {
        let key = |n: &str| ResKey::new(ResRef::from_str(n).unwrap(), ResType::SHD);
        let mut game = MemContainer::new();
        game.insert(key("inc_lighting"), b"game's".to_vec());
        game.insert(key("vsparticle"), b"#include \"inc_lighting\"\n".to_vec());
        game.insert(key("fslit"), b"game's fslit".to_vec());
        let mut over = MemContainer::new();
        over.insert(key("inc_lighting"), b"builder's".to_vec());
        over.insert(key("fhss_skintile"), b"builder's own".to_vec());
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "key:nwn_base", LayerClass::Key, game);
        assert!(rm.projects_particles_in_place());
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, over);
        assert!(!rm.projects_particles_in_place());
        assert_eq!(rm.shader("inc_lighting").as_deref(), Some("builder's"));
        assert_eq!(rm.game_shader("inc_lighting").as_deref(), Some("game's"));
        assert_eq!(rm.shader_origin("inc_lighting").as_deref(), Some("override"));
        assert_eq!(rm.game_shader("fslit").as_deref(), Some("game's fslit"));
        assert_eq!(rm.shader_origin("fslit"), None);
        assert_eq!(rm.game_shader("fhss_skintile"), None);
        assert_eq!(rm.shader_origin("fhss_skintile").as_deref(), Some("override"));
        assert_eq!(rm.shader_origin("nowhere"), None);
    }

    /// A 4 by 4 DXT1 DDS under the standard header, one block of gray `v`.
    fn gray_dxt1(v: u8) -> Vec<u8> {
        let mut h = b"DDS ".to_vec();
        for x in [124u32, 0x1007, 4, 4, 8, 0, 1] {
            h.extend(x.to_le_bytes());
        }
        h.extend([0; 44]);
        h.extend(32u32.to_le_bytes());
        h.extend(4u32.to_le_bytes());
        h.extend(*b"DXT1");
        h.extend([0; 20]);
        h.extend(0x1000u32.to_le_bytes());
        h.extend([0; 16]);
        // (One block, both colors gray `v` in 5:6:5.)
        let c: u16 = u16::from(v >> 3) << 11 | u16::from(v >> 2) << 5 | u16::from(v >> 3);
        h.extend(c.to_le_bytes());
        h.extend(c.to_le_bytes());
        h.extend([0; 4]);
        h
    }

    /// A texture with the rippling procedure is read from its TGA, as the
    /// client reads it (`procedure_dds_beside_tga`): over a DDS of it in
    /// the same layer (the game's `tde01_lava01`, both in the key), and
    /// over a DDS in a higher layer (`override/` over the key); from its
    /// DDS where it has no TGA. Without the procedure, and for shiny water,
    /// the DDS first in each class of layers, as before.
    #[test]
    fn a_rippling_texture_is_read_from_its_tga() {
        let key = |n: &str, t| ResKey::new(ResRef::from_str(n).unwrap(), t);
        let tga = mg_image::write_tga(&palette_of([200, 40, 10, 255]));
        let ripple = b"proceduretype arturo\r\ndistort 1\r\nspeed 5\r\n".to_vec();
        let water = b"bumpmaptexture shinywater\nproceduretype arturo\n".to_vec();
        let mut game = MemContainer::new();
        for name in ["lava", "lava_over", "lava_dds", "plain", "pool"] {
            game.insert(key(name, ResType::DDS), gray_dxt1(60));
            if name != "lava_dds" {
                game.insert(key(name, ResType::TGA), tga.clone());
            }
        }
        for name in ["lava", "lava_over", "lava_dds"] {
            game.insert(key(name, ResType::TXI), ripple.clone());
        }
        game.insert(key("pool", ResType::TXI), water);
        let mut over = MemContainer::new();
        over.insert(key("lava_over", ResType::DDS), gray_dxt1(60));
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "key:nwn_base", LayerClass::Key, game);
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, over);
        let format = |name: &str| Assets::texture(&rm, name).unwrap().texture.format;
        assert_eq!(format("lava"), mg_image::Format::Rgba8, "the TGA beside the DDS");
        assert_eq!(format("lava_over"), mg_image::Format::Rgba8, "the TGA under the DDS");
        assert_eq!(format("lava_dds"), mg_image::Format::Bc1, "the DDS, no TGA");
        assert_eq!(format("plain"), mg_image::Format::Bc1, "no procedure: the DDS");
        assert_eq!(format("pool"), mg_image::Format::Bc1, "shiny water: the DDS");
    }

    /// Which names read one image ([`Assets::image_name`]): the MTRs that
    /// name it (in any case, and cut to a resource's name) and its own; not
    /// a name drawn without its MTR, nor one in other colors; and in colors
    /// an MTR's is not the image's own name's, which puts the PLT first.
    #[test]
    fn names_of_one_image() {
        let mut files = MemContainer::new();
        for (name, text) in [
            ("m1", "texture0 skin\n"),
            ("m2", "texture0 SKIN\ntexture1 bumps\n"),
            ("long", "texture0 c_drgdeep_hed_new\n"),
            ("own", "texture0 OWN\n"),
            ("maps", "texture1 bumps\n"),
            ("chain", "texture0 m1\n"),
        ] {
            let key = ResKey::new(ResRef::from_str(name).unwrap(), ResType::MTR);
            files.insert(key, text.as_bytes().to_vec());
        }
        let mut rm = ResMan::new();
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, files);
        let of = |name: &str| rm.image_name(name).unwrap();
        for (name, image) in [
            ("skin", "skin"),
            ("m1", "skin"),
            ("M2", "skin"),
            ("m1!", "m1"),
            ("long", "c_drgdeep_hed_ne"),
            ("c_drgdeep_hed_new", "c_drgdeep_hed_ne"),
            ("own", "own"),
            ("maps", "maps"),
            ("chain", "m1"),
        ] {
            assert_eq!(of(name), image, "{name}");
        }
        let (red, blue) = ([1; 10], [2; 10]);
        assert_eq!(of(&colored_name("m1", red)), of(&colored_name("m2", red)));
        assert_ne!(of(&colored_name("m1", red)), of(&colored_name("m1", blue)));
        assert_ne!(of(&colored_name("m1", red)), of(&colored_name("skin", red)));
        assert_ne!(of(&colored_name("skin", red)), of("skin"));
        assert_eq!(rm.image_name(""), None);
        assert_eq!(NoAssets.image_name("skin"), None, "a source that doesn't say");
    }

    /// A PLT of `layers`' pixels, one a layer, gray 0.
    fn plt_of(layers: &[u8]) -> Vec<u8> {
        let mut f = b"PLT V1  ".to_vec();
        for v in [10u32, 0, layers.len() as u32, 1] {
            f.extend_from_slice(&v.to_le_bytes());
        }
        f.extend(layers.iter().flat_map(|&l| [0, l]));
        f
    }

    /// A palette of two rows: `top` (color 0) and black.
    fn palette_of(top: [u8; 4]) -> Rgba {
        let mut pal = Rgba::new(4, 2);
        for x in 0..4 {
            pal.data[(4 + x) * 4..(4 + x) * 4 + 4].copy_from_slice(&top);
        }
        pal
    }

    /// The palettes are read once for the PLTs of one load order, and only
    /// those of the layers a PLT uses: a second PLT of the same layers
    /// asks for none (each PLT read and decoded all ten, six files, again:
    /// fifty NPCs of twenty parts came to ten thousand reads).
    #[test]
    fn a_second_plt_asks_for_no_palette() {
        let kept = Palettes::default();
        let mut asked: Vec<&'static str> = Vec::new();
        let mut read = |name: &'static str| {
            asked.push(name);
            match name {
                "pal_skin01" => Some(palette_of([200, 150, 100, 255])),
                "pal_armor01" => Some(palette_of([10, 20, 30, 255])),
                _ => None,
            }
        };
        let colored =
            |layers: &[u8], read: &mut dyn FnMut(&'static str) -> Option<Rgba>| -> Vec<u8> {
                let plt = Plt::read(&plt_of(layers)).unwrap();
                plt_colored(&plt, [0; 10], &kept, read).to_rgba().data
            };
        // Skin and metal 1.
        let first = colored(&[0, 2], &mut read);
        assert_eq!(first, [200, 150, 100, 255, 10, 20, 30, 255]);
        // Skin, and metal 2 (metal 1's palette): no palette read.
        let second = colored(&[0, 3], &mut read);
        assert_eq!(second, first);
        // Hair (a palette not found, gray, asked for once) with them.
        let third = colored(&[1, 0], &mut read);
        assert_eq!(third, [0, 0, 0, 255, 200, 150, 100, 255]);
        let _ = colored(&[1, 2, 3, 0], &mut read);
        assert_eq!(asked, ["pal_skin01", "pal_armor01", "pal_hair01"]);
    }

    /// A texture is drawn in an instance's colors where it is a PLT: not a
    /// plain DDS or TGA (the same pixels whatever the colors), nor one
    /// read through an MTR that has a TGA; and the load order's `texture`
    /// colors with palettes it reads once a call.
    #[test]
    fn only_a_plt_takes_an_instance_s_colors() {
        let key = |n: &str, t| ResKey::new(ResRef::from_str(n).unwrap(), t);
        let tga = |rgba: Rgba| mg_image::write_tga(&rgba);
        let mut game = MemContainer::new();
        game.insert(key("pmh0_head001", ResType::PLT), plt_of(&[0, 0]));
        game.insert(key("pal_skin01", ResType::TGA), tga(palette_of([200, 150, 100, 255])));
        game.insert(key("custom_head", ResType::TGA), tga(palette_of([1, 2, 3, 255])));
        // (A part with a PLT and a gray TGA of its name, 8 bits of one
        // channel as the game's: the PLT, colored.)
        let gray =
            |v: u8| [&[0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0, 8, 8][..], &[v, v]].concat();
        game.insert(key("pmd0_head001", ResType::PLT), plt_of(&[0]));
        game.insert(key("pmd0_head001", ResType::TGA), gray(9));
        // (A PLT and a true-color TGA of its name: the TGA, in colors too.
        // Seen in the client, a builder's part: `part_textures_look`.)
        game.insert(key("pmh0_chest201", ResType::PLT), plt_of(&[0]));
        game.insert(key("pmh0_chest201", ResType::TGA), tga(palette_of([9, 8, 7, 255])));
        // (A PLT beside a DDS of one gray channel, luminance: the PLT; beside
        // a DXT1 of gray texels: the DDS. `part_textures_look`, rows Q, P.)
        let luminance = |v: u8| {
            let mut h = b"DDS ".to_vec();
            for x in [124u32, 0x100F, 1, 2, 2, 0, 0] {
                h.extend(x.to_le_bytes());
            }
            h.extend([0; 44]);
            for x in [32u32, 0x2_0000, 0, 8, 0xFF, 0, 0, 0, 0x1000, 0, 0, 0, 0] {
                h.extend(x.to_le_bytes());
            }
            h.extend([v, v]);
            h
        };
        game.insert(key("pmh0_chest234", ResType::PLT), plt_of(&[0]));
        game.insert(key("pmh0_chest234", ResType::DDS), luminance(60));
        game.insert(key("pmh0_chest235", ResType::PLT), plt_of(&[0]));
        game.insert(key("pmh0_chest235", ResType::DDS), gray_dxt1(60));
        // (An MTR over a PLT that has a TGA too: the TGA.)
        game.insert(key("with_mtr", ResType::MTR), b"renderhint NormalAndSpecMapped\n".to_vec());
        game.insert(key("with_mtr", ResType::PLT), plt_of(&[0]));
        game.insert(key("with_mtr", ResType::TGA), tga(palette_of([9, 9, 9, 255])));
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "key:nwn_base", LayerClass::Key, game);
        assert!(rm.takes_colors("pmh0_head001") && rm.takes_colors("pmd0_head001"));
        assert!(!rm.takes_colors("custom_head") && !rm.takes_colors("with_mtr"));
        assert!(!rm.takes_colors("pmh0_chest201"));
        assert!(rm.takes_colors("pmh0_chest234") && !rm.takes_colors("pmh0_chest235"));
        assert!(!rm.takes_colors("nowhere"));
        let colored = Assets::texture(&rm, &colored_name("pmh0_head001", [0; 10])).unwrap();
        assert_eq!(colored.texture.to_rgba().data, [200, 150, 100, 255, 200, 150, 100, 255]);
        // (What does not take them is the same texture with and without.)
        let plain = Assets::texture(&rm, "custom_head").unwrap().texture;
        let in_colors =
            Assets::texture(&rm, &colored_name("custom_head", [7; 10])).unwrap().texture;
        assert_eq!(plain.to_rgba(), in_colors.to_rgba());
        let drawn = |name: &str| {
            let t = Assets::texture(&rm, &colored_name(name, [0; 10])).unwrap().texture;
            t.to_rgba().data
        };
        // (Its top row: `palette_of`'s color, the last of the stored rows.)
        assert_eq!(drawn("pmh0_chest201")[28..], [9, 8, 7, 255], "the true-color TGA");
        assert_eq!(drawn("pmd0_head001")[..4], [200, 150, 100, 255], "the PLT over the gray");
        assert_eq!(drawn("pmh0_chest234")[..4], [200, 150, 100, 255], "the PLT over luminance");
        assert_ne!(drawn("pmh0_chest235")[..4], [200, 150, 100, 255], "a gray DXT1 over the PLT");
    }

    /// A name drawn without its material (`plain_name`: a body part's own
    /// name on its meshes, `part_textures_look`'s row J): its PLT in
    /// colors, where through the material it is the MTR's `texture0`.
    #[test]
    fn a_plain_name_is_drawn_without_its_material() {
        let key = |n: &str, t| ResKey::new(ResRef::from_str(n).unwrap(), t);
        let tga = |rgba: Rgba| mg_image::write_tga(&rgba);
        let mut game = MemContainer::new();
        game.insert(key("pal_skin01", ResType::TGA), tga(palette_of([200, 150, 100, 255])));
        game.insert(key("pmh0_chest301", ResType::PLT), plt_of(&[0]));
        game.insert(key("pmh0_chest301", ResType::MTR), b"texture0 mg_pink\n".to_vec());
        game.insert(key("mg_pink", ResType::TGA), tga(palette_of([250, 120, 200, 255])));
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "key:nwn_base", LayerClass::Key, game);
        let drawn = |name: &str| {
            let t = Assets::texture(&rm, &colored_name(name, [0; 10])).unwrap().texture;
            t.to_rgba().data
        };
        assert_eq!(drawn("pmh0_chest301")[28..], [250, 120, 200, 255], "through the MTR");
        assert!(rm.takes_colors(&plain_name("pmh0_chest301")));
        assert_eq!(drawn(&plain_name("pmh0_chest301"))[..4], [200, 150, 100, 255], "the PLT");
    }

    /// Whether the PLT is drawn over a part's TGA is told by the TGA that
    /// is drawn: `override/`'s true-color one, which a hak's gray copy
    /// does not override (textures go by layer class, directories first),
    /// so the TGA, and no colors taken. (The highest layer's copy was read:
    /// the hak's gray one, and the PLT drawn.) And the other way round.
    #[test]
    fn the_drawn_tga_tells_whether_the_plt_is_drawn_over_it() {
        let key = |n: &str, t| ResKey::new(ResRef::from_str(n).unwrap(), t);
        let tga = |rgba: Rgba| mg_image::write_tga(&rgba);
        let gray =
            |v: u8| [&[0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 1, 0, 8, 8][..], &[v, v]].concat();
        let mut game = MemContainer::new();
        game.insert(key("pal_skin01", ResType::TGA), tga(palette_of([200, 150, 100, 255])));
        let (mut hak, mut over) = (MemContainer::new(), MemContainer::new());
        hak.insert(key("pmh0_chest201", ResType::PLT), plt_of(&[0]));
        hak.insert(key("pmh0_chest201", ResType::TGA), gray(9));
        over.insert(key("pmh0_chest201", ResType::TGA), tga(palette_of([9, 8, 7, 255])));
        hak.insert(key("pmh0_chest202", ResType::PLT), plt_of(&[0]));
        hak.insert(key("pmh0_chest202", ResType::TGA), tga(palette_of([9, 8, 7, 255])));
        over.insert(key("pmh0_chest202", ResType::TGA), gray(9));
        let mut rm = ResMan::new();
        rm.add(priority::KEY, "key:nwn_base", LayerClass::Key, game);
        rm.add(priority::OVERRIDE, "override", LayerClass::Directory, over);
        rm.add(priority::HAK, "hak:parts", LayerClass::Erf, hak);
        let drawn = |name: &str| {
            let t = Assets::texture(&rm, &colored_name(name, [0; 10])).unwrap().texture;
            t.to_rgba().data
        };
        assert!(!rm.takes_colors("pmh0_chest201"));
        assert_eq!(drawn("pmh0_chest201")[28..], [9, 8, 7, 255], "override's true-color TGA");
        assert!(rm.takes_colors("pmh0_chest202"));
        assert_eq!(
            drawn("pmh0_chest202")[..4],
            [200, 150, 100, 255],
            "the PLT over override's gray"
        );
    }
}
