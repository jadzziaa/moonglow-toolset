//! PLT: layered textures coloured from palettes (creature bodies, armour,
//! helmets, cloaks). Each pixel is a grey level and a layer (skin, hair,
//! metal 1–2, cloth 1–2, leather 1–2, tattoo 1–2); its colour is the
//! layer's palette at column = grey and row = the chosen colour index,
//! counted from the palette's top (stored row height − 1 − index), alpha included.

use mg_core::bin::Reader;

use crate::{ImageError, Rgba, check_size};

/// The ten layers, in PLT order. (Named by Moonglow Viewer, which builds on
/// this crate; nothing in this workspace does.)
pub const LAYERS: [&str; 10] = [
    "Skin",
    "Hair",
    "Metal 1",
    "Metal 2",
    "Cloth 1",
    "Cloth 2",
    "Leather 1",
    "Leather 2",
    "Tattoo 1",
    "Tattoo 2",
];

/// Each layer's palette (`pal_*.tga`). Metal 2's is Metal 1's: the game
/// has a `pal_armor02.tga`, lighter, and never reads it (seen in the
/// client, `creatures_look` with `pal_armor01` green and `pal_armor02` red
/// in the user folder's override: the armor's Metal 2 drawn green), and
/// Aurora's picker shows the one palette for both (Troubletcat's report:
/// Moonglow's Metal 2 colors were neither the game's nor the picker's).
pub const PALETTES: [&str; 10] = [
    "pal_skin01",
    "pal_hair01",
    "pal_armor01",
    "pal_armor01",
    "pal_cloth01",
    "pal_cloth01",
    "pal_leath01",
    "pal_leath01",
    "pal_tattoo01",
    "pal_tattoo01",
];

/// A texture name drawn without the material (MTR) of that name, as the
/// renderer's assets take it (`mg_render::Assets::texture`): `name!`,
/// before any colours ([`colored_name`]). The game draws a body part's
/// own name so on the part's meshes that name another texture
/// (`part_textures_look` in mg-corpus-tests' `client_render`, row J),
/// where a texture replacement's new name is drawn through its MTR.
pub fn plain_name(name: &str) -> String {
    format!("{name}!")
}

/// A texture name, and whether it is to be drawn without its material
/// ([`plain_name`]).
pub fn split_plain(name: &str) -> (&str, bool) {
    match name.strip_suffix('!') {
        Some(n) => (n, true),
        None => (name, false),
    }
}

/// A texture name with PLT colours (layer order), as the renderer's
/// assets take it (`mg_render::Assets::texture`): `name#c0,c1,…,c9`.
pub fn colored_name(name: &str, colors: [u8; 10]) -> String {
    let c: Vec<String> = colors.iter().map(u8::to_string).collect();
    format!("{name}#{}", c.join(","))
}

/// A texture name and the PLT colours it carries, if any
/// ([`colored_name`]).
pub fn split_colors(name: &str) -> (&str, Option<[u8; 10]>) {
    let Some((base, list)) = name.split_once('#') else { return (name, None) };
    let values: Vec<u8> = list.split(',').filter_map(|v| v.parse().ok()).collect();
    (base, <[u8; 10]>::try_from(values).ok())
}

/// A PLT: per pixel a grey level and a layer, rows bottom first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plt {
    pub width: u32,
    pub height: u32,
    /// (grey, layer) per pixel.
    pub pixels: Vec<[u8; 2]>,
    /// The header's bytes 8 to 15, which nwn.wiki calls unused: 10 and 0
    /// in most of the game's files, another from 1 to 11 in some (62 of
    /// its 500 `pmh0_` parts), not their layer count. Kept as read,
    /// so a file written back is the same bytes.
    pub header: [u8; 8],
}

/// The header bytes 8 to 15 that [`Plt::new`] writes, as most of the
/// game's files have them.
pub const HEADER: [u8; 8] = [10, 0, 0, 0, 0, 0, 0, 0];

impl Plt {
    /// A PLT of `width`×`height` (shade, layer) pixels, rows bottom first,
    /// with the usual header ([`HEADER`]).
    pub fn new(width: u32, height: u32, pixels: Vec<[u8; 2]>) -> Plt {
        Plt { width, height, pixels, header: HEADER }
    }

    /// The file: its header (`PLT V1  `, [`header`](Self::header), width,
    /// height) and two bytes a pixel.
    pub fn write(&self) -> Vec<u8> {
        let mut out = b"PLT V1  ".to_vec();
        out.extend_from_slice(&self.header);
        out.extend_from_slice(&self.width.to_le_bytes());
        out.extend_from_slice(&self.height.to_le_bytes());
        self.pixels.iter().for_each(|p| out.extend_from_slice(p));
        out
    }

    pub fn read(data: &[u8]) -> Result<Plt, ImageError> {
        if !data.starts_with(b"PLT V1  ") {
            return Err(ImageError::NotPlt);
        }
        let mut r = Reader::at(data, 8)?;
        let header = r.array::<8>()?;
        let width = r.u32()?;
        let height = r.u32()?;
        check_size(width, height)?;
        let bytes = r.bytes(width as usize * height as usize * 2)?;
        let pixels = bytes.as_chunks::<2>().0.to_vec();
        Ok(Plt { width, height, pixels, header })
    }

    /// The layers the image uses.
    pub fn layers(&self) -> [bool; 10] {
        let mut used = [false; 10];
        for p in &self.pixels {
            if let Some(u) = used.get_mut(p[1] as usize) {
                *u = true;
            }
        }
        used
    }

    /// The image coloured with a colour index per layer, from each layer's
    /// palette (`palettes[layer]`, e.g. from [`PALETTES`]). Missing palettes
    /// and indices past a palette's rows give opaque grey.
    pub fn colorize(&self, palettes: &[Option<&Rgba>; 10], colors: [u8; 10]) -> Rgba {
        let mut out = Rgba::new(self.width, self.height);
        for (p, px) in self.pixels.iter().zip(out.data.as_chunks_mut::<4>().0) {
            let [grey, layer] = *p;
            let layer = (layer as usize).min(9);
            let c = palettes[layer]
                .filter(|pal| u32::from(colors[layer]) < pal.height && pal.width > 0)
                .map(|pal| {
                    let row = pal.height - 1 - u32::from(colors[layer]);
                    let x = (u32::from(grey) * pal.width / 256).min(pal.width - 1);
                    pal.pixel(x, row)
                })
                .unwrap_or([grey, grey, grey, 255]);
            px.copy_from_slice(&c);
        }
        out
    }

    /// [`colorize`](Self::colorize) with the ten palettes [`PALETTES`]
    /// names, each as `palette` finds it by that name (none: grey): what a
    /// creature's or an item's part looks like in its colors, in the
    /// renderer and in the window's pictures alike.
    pub fn colorize_by<P: std::borrow::Borrow<Rgba>>(
        &self,
        mut palette: impl FnMut(&'static str) -> Option<P>,
        colors: [u8; 10],
    ) -> Rgba {
        let palettes: [Option<P>; 10] = PALETTES.map(&mut palette);
        let refs: [Option<&Rgba>; 10] =
            std::array::from_fn(|i| palettes[i].as_ref().map(P::borrow));
        self.colorize(&refs, colors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_come_from_the_palette_row_counted_from_the_top() {
        let mut f = b"PLT V1  ".to_vec();
        for v in [10u32, 0, 2, 1] {
            f.extend_from_slice(&v.to_le_bytes());
        }
        f.extend_from_slice(&[0, 0, 255, 1]); // skin grey 0, hair grey 255
        let plt = Plt::read(&f).unwrap();
        assert_eq!(plt.layers()[..3], [true, true, false]);
        // A 256×2 palette: stored row 0 (bottom) red, row 1 (top) green.
        let mut pal = Rgba::new(256, 2);
        for x in 0..256 {
            pal.data[x * 4..x * 4 + 4].copy_from_slice(&[255, 0, 0, 255]);
            pal.data[(256 + x) * 4..(256 + x) * 4 + 4].copy_from_slice(&[0, x as u8, 0, 255]);
        }
        let mut pals = [None; 10];
        pals[0] = Some(&pal);
        pals[1] = Some(&pal);
        let mut colors = [0u8; 10];
        colors[1] = 1;
        let img = plt.colorize(&pals, colors);
        // Skin, index 0 = the top row: green at column 0.
        assert_eq!(img.pixel(0, 0), [0, 0, 0, 255]);
        // Hair, index 1 = the bottom row: red.
        assert_eq!(img.pixel(1, 0), [255, 0, 0, 255]);
        // The palettes by their names: the same, and one not found grey.
        let mut asked = Vec::new();
        let by = plt.colorize_by(
            |name| {
                asked.push(name);
                matches!(name, "pal_skin01" | "pal_hair01").then(|| pal.clone())
            },
            colors,
        );
        assert_eq!(by, img);
        assert_eq!(asked, PALETTES);
        // (Metal 2 in Metal 1's palette, as the game draws it.)
        assert_eq!(PALETTES[3], PALETTES[2]);
        let grey = plt.colorize_by(|_| None::<Rgba>, colors);
        assert_eq!((grey.pixel(0, 0), grey.pixel(1, 0)), ([0, 0, 0, 255], [255, 255, 255, 255]));
    }

    /// What is written reads back, its header word kept.
    #[test]
    fn a_plt_written_reads_back() {
        let pixels: Vec<[u8; 2]> = (0..12u8).map(|i| [i * 20, i % 10]).collect();
        let mut plt = Plt::new(4, 3, pixels);
        assert_eq!(Plt::read(&plt.write()).unwrap(), plt);
        plt.header[0] = 6;
        let f = plt.write();
        assert_eq!(&f[..12], b"PLT V1  \x06\0\0\0");
        assert_eq!(Plt::read(&f).unwrap().header[0], 6);
    }

    /// Every prefix of a PLT is an error (and never a panic); the whole
    /// file reads.
    #[test]
    fn truncated_input_is_an_error_not_a_panic() {
        let mut f = b"PLT V1  ".to_vec();
        for v in [10u32, 0, 3, 2] {
            f.extend_from_slice(&v.to_le_bytes());
        }
        f.extend((0..12u8).map(|i| i % 10));
        let plt = Plt::read(&f).unwrap();
        assert_eq!(plt.pixels.len(), 6);
        assert_eq!(plt.write(), f, "written back the same bytes");
        for len in 0..f.len() {
            assert!(Plt::read(&f[..len]).is_err(), "{len}");
        }
    }
}
