//! The suite's fonts: egui's own (Ubuntu Light for text, Hack for
//! monospace) and Ubuntu Bold as a family of its own, [`BOLD`], for
//! section headings (the only bold there is). The font and its license
//! (`fonts/UFL.txt`) are in this crate.

/// The bold font family's name (Ubuntu Bold, the bold of egui's own
/// Ubuntu): `egui::FontFamily::Name(BOLD.into())`, or [`bold`].
pub const BOLD: &str = "bold";

/// The bold font family, for section headings.
pub fn bold() -> egui::FontFamily {
    egui::FontFamily::Name(BOLD.into())
}

/// egui's default fonts and the bold family: Ubuntu Bold, then egui's
/// emoji fonts for the glyphs it lacks. (Start from these to install
/// fonts of one's own: a family a text style names must stay bound.)
pub fn definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "Ubuntu-Bold".into(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../fonts/Ubuntu-Bold.ttf"
        ))),
    );
    let fallbacks = fonts.families.get(&egui::FontFamily::Proportional).cloned();
    let mut bold = vec!["Ubuntu-Bold".to_string()];
    bold.extend(fallbacks.unwrap_or_default().into_iter().skip(1));
    fonts.families.insert(egui::FontFamily::Name(BOLD.into()), bold);
    fonts
}

/// Adds the bold font family to `ctx`'s fonts (once a context; it is there
/// from the next frame): Ubuntu Bold, then egui's emoji fonts for the
/// glyphs it lacks.
pub fn install_fonts(ctx: &egui::Context) {
    let done = egui::Id::unique("moonglow-fonts");
    if ctx.data(|d| d.get_temp::<bool>(done)).is_some() {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(done, true));
    ctx.set_fonts(definitions());
}

/// Whether `ctx`'s fonts have the bold family yet ([`install_fonts`]
/// takes effect a frame later). False before the context's first frame
/// has ended, when egui has no fonts to ask.
pub fn has_bold(ctx: &egui::Context) -> bool {
    ctx.cumulative_pass_nr() > 0 && ctx.fonts(|f| f.families().contains(&bold()))
}

/// The id of what [`watch_fonts`] keeps.
fn fonts_id() -> egui::Id {
    egui::Id::unique("script-layout-fonts")
}

/// Numbers each font atlas egui makes: a galley laid out before is drawn
/// from the old atlas's places, wrong, and what keeps galleys lays them out
/// again. egui makes its fonts again when its atlas is full or the text
/// options change, and another context (a test's next harness, given the
/// same window) has fonts of its own. The numbers are the process's, never
/// a context's count, so two contexts never share one.
/// Called once a frame (a tiny text egui keeps laid out while it is asked
/// for: another galley for it is another font atlas).
pub fn watch_fonts(ctx: &egui::Context) {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let fresh = || NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let probe = ctx.fonts_mut(|f| {
        f.layout_no_wrap("0".into(), egui::FontId::monospace(10.0), egui::Color32::WHITE)
    });
    ctx.data_mut(|d| {
        let (held, made) = d.get_temp_mut_or_insert_with(fonts_id(), || (probe.clone(), fresh()));
        if !std::sync::Arc::ptr_eq(held, &probe) {
            *held = probe;
            *made = fresh();
        }
    });
}

/// The number of the font atlas that galleys are laid out in now
/// ([`watch_fonts`]; 0 before it first runs).
pub fn fonts_made(ctx: &egui::Context) -> u64 {
    ctx.data(|d| {
        d.get_temp::<(std::sync::Arc<egui::Galley>, u64)>(fonts_id()).map_or(0, |(_, made)| made)
    })
}
