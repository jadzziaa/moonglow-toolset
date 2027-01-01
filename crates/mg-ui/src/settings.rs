//! What Moonglow remembers between runs (saved by the desktop app).

use std::path::{Path, PathBuf};

use mg_resman::GameInstall;
use serde::{Deserialize, Serialize};

/// How many recent modules File > Recent Modules keeps.
pub const RECENT_MAX: usize = 10;

/// How many modules' last areas are kept.
const LAST_AREAS_MAX: usize = 50;
/// How many areas a module keeps as opened lately.
const RECENT_AREAS_MAX: usize = 8;

/// The script editor's syntax elements, in the order of
/// [`ScriptStyle::colors`] (Aurora's Options > Script Editor list).
pub const SCRIPT_ELEMENTS: [&str; 8] =
    ["Text", "Comment", "Directive", "Keyword", "Number", "String", "Constant", "Error"];

/// The script editor's look (Options > Script Editor).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScriptStyle {
    /// Font size in points.
    pub font_size: u8,
    /// A colour (sRGB) for each of [`SCRIPT_ELEMENTS`]; `None` follows the
    /// light or dark theme.
    pub colors: [Option<[u8; 3]>; 8],
    /// The editor's background (sRGB); `None` follows the theme (its text
    /// fields' ground).
    pub background: Option<[u8; 3]>,
    /// Tab indents with a tab, rather than spaces (the default).
    pub indent_tabs: bool,
    /// How many spaces a step of indentation is (and the column a tab
    /// counts to): four unless chosen.
    pub indent_width: u8,
}

impl Default for ScriptStyle {
    fn default() -> ScriptStyle {
        ScriptStyle {
            font_size: 13,
            colors: [None; 8],
            background: None,
            indent_tabs: false,
            indent_width: 4,
        }
    }
}

/// A variant's name, read as a name (RON's bare identifier, JSON's
/// string), and a struct's field's.
struct Name(String);

impl<'de> Deserialize<'de> for Name {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Name, D::Error> {
        struct Text;
        impl serde::de::Visitor<'_> for Text {
            type Value = Name;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a name")
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Name, E> {
                Ok(Name(v.to_string()))
            }
        }
        d.deserialize_identifier(Text)
    }
}

/// A setting that is one of a few names (a plain enum), read so that a
/// name this version doesn't know (a newer one's settings, read by an
/// older Moonglow kept beside it) is its default, rather than every
/// setting lost with it: the derived reading fails the whole file on one.
trait Named: Copy + Default + 'static {
    /// The type's name, as it is saved under.
    const TYPE: &'static str;
    /// Each one by the name it is saved as.
    const NAMES: &'static [(&'static str, Self)];
}

/// Reads a [`Named`] setting: the one of that name, else the default.
fn named<'de, D: serde::Deserializer<'de>, T: Named>(d: D) -> Result<T, D::Error> {
    use serde::de::{EnumAccess, VariantAccess};
    struct Of<T>(std::marker::PhantomData<T>);
    impl<'de, T: Named> serde::de::Visitor<'de> for Of<T> {
        type Value = T;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(f, "a {}", T::TYPE)
        }
        fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<T, A::Error> {
            let (Name(name), variant) = data.variant()?;
            variant.unit_variant()?;
            Ok(T::NAMES.iter().find(|(n, _)| *n == name).map_or_else(T::default, |(_, v)| *v))
        }
    }
    d.deserialize_enum(T::TYPE, &[], Of(std::marker::PhantomData))
}

/// Makes a plain enum of the settings [`Named`], and read as one: every
/// variant is named here (one left out does not compile).
macro_rules! named {
    ($type:ident: $($variant:ident),+) => {
        impl Named for $type {
            const TYPE: &'static str = stringify!($type);
            const NAMES: &'static [(&'static str, $type)] =
                &[$((stringify!($variant), $type::$variant)),+];
        }

        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<$type, D::Error> {
                // (Each variant has its name above.)
                let _ = |v: $type| match v {
                    $($type::$variant => {})+
                };
                named(d)
            }
        }
    };
}

named!(ExistingArchive: Ask, Append, Overwrite);
named!(ModuleFolders: Ask, Folder, Module);
named!(TalkReuse: Ask, Use, Add, File);
named!(FilesThere: Ask, Replace, Skip);
named!(MissingFeats: Ask, Add, Refuse);
named!(ShadowQuality: Fast, High);
named!(GraphicsBackend: Automatic, Vulkan, Direct3d12, Metal);
named!(OpenEditors: Tabs, Floating);
named!(TestStarts: Game, Command);

/// Options › Test Module › Test Module starts: the game on the module, as
/// Aurora's F9 does, or a command of the builder's own (a server of
/// theirs with NWNX, in WSL: GitHub issue 52).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum TestStarts {
    #[default]
    Game,
    Command,
}

/// Options › General › Editors › Open editors: where an editor opens
/// when nothing of its kind has a place kept for it
/// ([`Settings::window_places`]). Areas open as tabs either way. The
/// default is the windows every Moonglow before the shell opened (an
/// existing settings file names no value, and keeps them); a new
/// installation starts with tabs ([`Settings::new_installation`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum OpenEditors {
    /// As tabs of the focused editor group.
    Tabs,
    /// As windows of their own over the area.
    #[default]
    Floating,
}

/// How high the Module panel's Areas group is ([`Settings::areas_height`]):
/// its rows in a well that scrolls by itself, fitted so that the groups
/// under it stay in sight or as high as its foot was dragged to, or opened
/// out in the tree.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum AreasHeight {
    /// As high as leaves every other group's row in sight under it.
    Fit,
    /// This many rows high (at least the well's least, five).
    Rows(u16),
    /// Opened out: the areas down to the panel's foot, the groups under
    /// them hidden ([`Settings::areas_hidden`], the owner's ruling of
    /// 2026-12-01), shown again fitted. The default. (Where every area
    /// fits with the groups shown, the tree shows them unless the builder
    /// hid them: `tree::groups_hidden`.)
    #[default]
    Open,
}

impl Settings {
    /// Whether the Module panel's groups under the Areas group are hidden,
    /// the areas down to the panel's foot: by [`Settings::areas_alone`] or
    /// opened out, one state (the owner's ruling of 2026-12-01).
    pub fn areas_hidden(&self) -> bool {
        self.areas_alone || self.areas_height == AreasHeight::Open
    }

    /// Hides the groups under the Areas group (the height kept, for the way
    /// back), or shows them, as high as before: opened out, fitted.
    pub fn set_areas_hidden(&mut self, hidden: bool) {
        self.areas_alone = hidden;
        if !hidden && self.areas_height == AreasHeight::Open {
            self.areas_height = AreasHeight::Fit;
        }
    }
}

impl AreasHeight {
    /// Whether it is the default, [`AreasHeight::Open`] (not written).
    pub fn is_default(&self) -> bool {
        *self == AreasHeight::default()
    }
}

/// Read as the [`Named`] settings are: a name this version doesn't know
/// (without a value) is the default, [`AreasHeight::Open`].
impl<'de> Deserialize<'de> for AreasHeight {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<AreasHeight, D::Error> {
        use serde::de::{EnumAccess, VariantAccess};
        struct Of;
        impl<'de> serde::de::Visitor<'de> for Of {
            type Value = AreasHeight;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an AreasHeight")
            }
            fn visit_enum<A: EnumAccess<'de>>(self, data: A) -> Result<AreasHeight, A::Error> {
                let (Name(name), variant) = data.variant()?;
                match name.as_str() {
                    "Rows" => Ok(AreasHeight::Rows(variant.newtype_variant()?)),
                    "Fit" => variant.unit_variant().map(|()| AreasHeight::Fit),
                    _ => variant.unit_variant().map(|()| AreasHeight::default()),
                }
            }
        }
        d.deserialize_enum("AreasHeight", &[], Of)
    }
}

/// What File › Export… does with an archive that is there already
/// (Options › General): asks, appends to it or overwrites it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum ExistingArchive {
    #[default]
    Ask,
    Append,
    Overwrite,
}

/// What opening a `.mod` with a folder of its name beside it opens
/// (Options › General): Aurora asks, or with its Always open module
/// directories opens the folder.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum ModuleFolders {
    #[default]
    Ask,
    Folder,
    Module,
}

/// Options › Language › When the talk table has the text: what a text
/// typed into a field does where the module's talk table has a line with
/// that text already (`talk_typed`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum TalkReuse {
    /// Asks: use that line, add another, or keep the text in the file.
    #[default]
    Ask,
    /// Uses that line.
    Use,
    /// Adds another line.
    Add,
    /// Keeps the text in the file, as Aurora writes it.
    File,
}

/// What to do with files that are there already where Moonglow writes
/// (Options › General › Questions): a hak's added files, a model's Export
/// Files, conversations or minimaps exported, NUI windows imported.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum FilesThere {
    /// Asks: replace them, skip them, or cancel.
    #[default]
    Ask,
    Replace,
    Skip,
}

/// What equipping a creature with an item it lacks the feats for does
/// (Options › General › Questions; Aurora asks, Yes adding the feats).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum MissingFeats {
    #[default]
    Ask,
    /// Adds the feats and equips it (Aurora's Yes).
    Add,
    /// Leaves it unequipped (Aurora's No).
    Refuse,
}

/// Options › Area › Shadows quality (and the area view's Shadows menu):
/// how the area view draws the game's shadows. Fast, a shadow map (its
/// edges as fine as the map's texels: blocky up close), cheap in every
/// area; High, stencil shadow volumes as the game casts them (edges as
/// sharp as the picture's, anti-aliased with it), dearer in the largest
/// areas.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum ShadowQuality {
    #[default]
    Fast,
    High,
}

/// Options › General › Graphics backend: what Moonglow draws with, read
/// at its start (`apps/moonglow`, before the window has a device;
/// [`mg_render::backend::pick_adapter`]). Automatic is wgpu's choice, but
/// an AMD GPU on Windows through Direct3D 12 rather than Vulkan. (A name
/// this version doesn't know, a newer one's or OpenGL's of old, is
/// Automatic.)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub enum GraphicsBackend {
    #[default]
    Automatic,
    Vulkan,
    Direct3d12,
    Metal,
}

impl GraphicsBackend {
    /// The backend chosen (`None`: Automatic).
    pub fn backend(self) -> Option<wgpu::Backend> {
        match self {
            GraphicsBackend::Automatic => None,
            GraphicsBackend::Vulkan => Some(wgpu::Backend::Vulkan),
            GraphicsBackend::Direct3d12 => Some(wgpu::Backend::Dx12),
            GraphicsBackend::Metal => Some(wgpu::Backend::Metal),
        }
    }

    /// The choice of `backend` (Automatic: one that can't be chosen).
    pub fn of(backend: wgpu::Backend) -> GraphicsBackend {
        match backend {
            wgpu::Backend::Vulkan => GraphicsBackend::Vulkan,
            wgpu::Backend::Dx12 => GraphicsBackend::Direct3d12,
            wgpu::Backend::Metal => GraphicsBackend::Metal,
            _ => GraphicsBackend::Automatic,
        }
    }

    /// Its name in Options.
    pub fn name(self) -> &'static str {
        self.backend().map_or("Automatic", mg_render::backend::backend_name)
    }

    /// The choices on `platform`: Automatic, then the backends wgpu
    /// offers there.
    pub fn offered(platform: mg_render::backend::Platform) -> Vec<GraphicsBackend> {
        let all = [GraphicsBackend::Vulkan, GraphicsBackend::Direct3d12, GraphicsBackend::Metal];
        let here = platform.backends();
        std::iter::once(GraphicsBackend::Automatic)
            .chain(all.into_iter().filter(|c| c.backend().is_some_and(|b| here.contains(&b))))
            .collect()
    }
}

/// A backend that drew wrong on a GPU and driver
/// ([`Settings::graphics_failures`]): the GPU's PCI vendor and device IDs,
/// its driver's name and version, the backend (by its name, as
/// [`mg_render::backend::backend_name`] says it), when (Unix seconds),
/// what found it, and the release of Moonglow that did: another release
/// may have mended what failed, and tries the backend again
/// ([`Settings::failed_backends`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GraphicsFailure {
    pub vendor: u32,
    pub device: u32,
    /// The GPU's name, to show.
    pub adapter: String,
    pub driver: String,
    pub backend: String,
    pub when: u64,
    pub what: String,
    /// Moonglow's version then (empty: a record older than the field).
    pub version: String,
}

impl GraphicsFailure {
    /// The failure of `info`'s adapter, found by `what`, now.
    pub fn of(info: &wgpu::AdapterInfo, what: &str) -> GraphicsFailure {
        GraphicsFailure {
            vendor: info.vendor,
            device: info.device,
            adapter: info.name.clone(),
            driver: mg_render::backend::driver_of(info),
            backend: mg_render::backend::backend_name(info.backend).to_string(),
            when: mg_core::time::unix_now(),
            what: what.to_string(),
            version: mg_core::release::version().to_string(),
        }
    }

    /// A record as one line (the startup check's marker file, written
    /// before an adapter is checked: [`GraphicsFailure::from_line`]).
    pub fn to_line(&self) -> String {
        ron::to_string(self).unwrap_or_default()
    }

    /// The record of [`GraphicsFailure::to_line`] (`None`: not one).
    pub fn from_line(line: &str) -> Option<GraphicsFailure> {
        // (A marker is a line of a few hundred bytes.)
        let record: GraphicsFailure = ron::from_str(line.get(..line.len().min(4096))?).ok()?;
        record.failed().map(|_| record)
    }

    /// As [`mg_render::backend::pick_adapter`] passes it over (`None`: a
    /// backend this version doesn't know).
    pub fn failed(&self) -> Option<mg_render::backend::Failed> {
        use wgpu::Backend::*;
        let backend = [Vulkan, Dx12, Metal, Gl]
            .into_iter()
            .find(|b| mg_render::backend::backend_name(*b) == self.backend)?;
        Some(mg_render::backend::Failed {
            vendor: self.vendor,
            device: self.device,
            driver: self.driver.clone(),
            backend,
        })
    }
}

/// The area view's placeable brush, as its strip of settings has it
/// (`paint_mode`): whole centimeters, percents and degrees, as the snapping
/// settings are kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PaintSettings {
    /// Lays a row (one piece end to end along a drag), rather than
    /// scattering in a circle.
    pub row: bool,
    /// Fills the rectangle dragged with pieces in rows and columns (a
    /// floor), rather than scattering or laying one row.
    pub fill: bool,
    /// The circle's radius, in centimeters.
    pub radius_cm: u16,
    /// How many placeables a tile's ground (10 by 10 meters) holds once
    /// painted: the brush adds until the circle has its share.
    pub density: u16,
    /// The least distance between two placeables it puts down, and
    /// between them and the placeables already there, in centimeters.
    pub spacing_cm: u16,
    /// How much of what the circle lacks each dab adds, in percent.
    pub flow: u8,
    /// How far each placeable's facing strays from the brush's (Q and E
    /// turn that), in degrees: 360 is any way at all.
    pub turn_spread: u16,
    /// Each placeable's scale is picked between these (percent); static
    /// placeables take none.
    pub scale_min: u16,
    pub scale_max: u16,
    /// How far above the ground they stand (below, if less than zero), in
    /// centimeters.
    pub lift_cm: i16,
    /// The room between pieces of a row or a fill (overlap, if less than
    /// zero), in centimeters.
    pub gap_cm: i16,
    /// The circle takes the chosen blueprints' placeables out of the area
    /// (Erase), rather than painting them.
    pub erase: bool,
    /// What it puts down is locked (the area editor's Lock): later clicks
    /// and boxes pass through it.
    pub lock: bool,
    /// Density counts every placeable in the circle, not only the chosen
    /// blueprints'.
    pub count_all: bool,
    /// Spacing is kept between the placeables' sides (each one's size
    /// by its model's box), rather than between their middles.
    pub by_size: bool,
}

impl PaintSettings {
    /// Whether a drag lays the pieces (Row, Fill), rather than a brush
    /// dabbing them (Scatter) or taking them out (Erase).
    pub fn by_drag(&self) -> bool {
        !self.erase && (self.row || self.fill)
    }
}

impl Default for PaintSettings {
    fn default() -> PaintSettings {
        PaintSettings {
            row: false,
            fill: false,
            radius_cm: 500,
            density: 6,
            spacing_cm: 150,
            flow: 25,
            turn_spread: 360,
            scale_min: 100,
            scale_max: 100,
            lift_cm: 0,
            gap_cm: 0,
            erase: false,
            lock: false,
            count_all: false,
            by_size: false,
        }
    }
}

/// The fields of settings saved as RON text, each by its name with its
/// value's text as written, a name written twice once, with its last
/// value; `None` where the text is no struct.
fn fields_of(text: &str) -> Option<Vec<(String, String)>> {
    use ron::value::RawValue;
    struct Fields(Vec<(String, String)>);
    impl<'de> Deserialize<'de> for Fields {
        fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Fields, D::Error> {
            struct Each;
            impl<'de> serde::de::Visitor<'de> for Each {
                type Value = Fields;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("the settings")
                }
                fn visit_map<A: serde::de::MapAccess<'de>>(
                    self,
                    mut map: A,
                ) -> Result<Fields, A::Error> {
                    let mut fields: Vec<(String, String)> = Vec::new();
                    while let Some(Name(name)) = map.next_key()? {
                        let value: Box<RawValue> = map.next_value()?;
                        let value = value.get_ron().trim().to_string();
                        // (A name written twice, by hand or by a sync
                        // conflict: the last copy, as one field.)
                        match fields.iter_mut().find(|(n, _)| *n == name) {
                            Some((_, was)) => *was = value,
                            None => fields.push((name, value)),
                        }
                    }
                    Ok(Fields(fields))
                }
            }
            d.deserialize_struct("Settings", &[], Each)
        }
    }
    ron::from_str::<Fields>(text).ok().map(|f| f.0)
}

/// What reading the saved settings came to ([`Settings::read_eframe`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SettingsRead {
    pub settings: Settings,
    /// The settings this version could not read, now at their defaults:
    /// each one's name, and why.
    pub unread: Vec<String>,
    /// Why none of the file could be read (the settings are the defaults).
    pub unreadable: Option<String>,
    /// The file as it was, kept beside it, where anything did not read.
    pub kept: Option<PathBuf>,
}

impl SettingsRead {
    /// What to say in the log, where anything did not read.
    pub fn problem(&self) -> Option<String> {
        let what = match (&self.unreadable, self.unread.as_slice()) {
            (Some(why), _) => format!(
                "The saved settings could not be read ({why}): every setting is at its default"
            ),
            (None, []) => return None,
            (None, unread) => format!(
                "{} of the saved settings could not be read by this version of Moonglow and \
                 {} at the default: {}",
                unread.len(),
                if unread.len() == 1 { "is" } else { "are" },
                unread.join(", ")
            ),
        };
        Some(match &self.kept {
            Some(kept) => format!("{what}. The file as it was is kept as {}", kept.display()),
            None => format!("{what}. A copy of the file as it was could not be kept"),
        })
    }
}

/// Keeps a copy of the file at `path` beside it, as
/// `<name>.unreadable-<time>` (Unix seconds): where it is. One that is
/// there with the same bytes already is that copy (a Moonglow that can't
/// read the file and is never closed in order makes one copy, not one a
/// start).
fn keep_aside(path: &Path) -> Option<PathBuf> {
    let bytes = std::fs::read(path).ok()?;
    let name = format!("{}.unreadable-", path.file_name()?.to_string_lossy());
    let dir = path.parent()?;
    let kept = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| {
        let is_copy = p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&name));
        is_copy && std::fs::read(p).is_ok_and(|had| had == bytes)
    });
    if kept.is_some() {
        return kept;
    }
    // (Never over another copy: a second one within the second is
    // numbered.)
    let now = mg_core::time::unix_now();
    for n in 1..100 {
        let to = match n {
            1 => dir.join(format!("{name}{now}")),
            n => dir.join(format!("{name}{now}-{n}")),
        };
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&to) {
            Ok(mut file) => {
                use std::io::Write;
                return file.write_all(&bytes).ok().map(|()| to);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return None,
        }
    }
    None
}

/// The docks' layout for one kind of editor ([`Settings::dock_layouts`]),
/// by the panels' names (`shell::Panel::name`): a name this version does
/// not know is passed by, the section's first panel in front. Its
/// `fronts`, `shares`, `column` and `folded` are the kit's
/// [`mg_uikit::stack::KeptLayout`], kept through its `keep_front` and
/// `keep_shares`, beside the toolset's own fields.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DockLayout {
    /// The panel in front of each of the Right Dock's sections, from the
    /// top (`""`: none chosen, its first).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fronts: Vec<String>,
    /// Each section's share of the Right Dock's height, from the top, as
    /// the builder dragged the seams between them: in thousandths of an
    /// equal share (1000 each: equal; none kept, equal).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shares: Vec<u16>,
    /// The Bottom Dock's panel in front, of the kind's own panels.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom: Option<String>,
    /// The Right Dock's first column's width where it stands in two (the
    /// wide layout), as the builder dragged the seam between them (none:
    /// the layout's, 340 or half the dock).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<u16>,
    /// The panel in front of the one tab bar the sections fold into in a
    /// window under 1400, where it was chosen there (none: the first
    /// section's front).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folded: Option<String>,
    /// The Right Dock's width in the wide layout where the kind's dock
    /// holds one panel alone (a form's Preview, M4's U11), as the builder
    /// dragged its edge (none: 549); the two-column dock's is
    /// [`Settings::right_dock_width_wide`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wide_width: Option<u16>,
    /// The width of the right pane of the kind's editor in a window of its
    /// own, as the builder dragged its edge (none: 280), and the height of
    /// its bottom pane (none: 140): each new window of the kind opens with
    /// them (5.2.0, Jasperre's report of a floating script's Reference and
    /// Help, their sizes not kept; kept for every kind of window by the
    /// owner's ruling of 2026-11-25).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_width: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_bottom: Option<u16>,
}

/// An optional value read as present (`Some`), `None` included: an
/// absent field stays at its default, `None`.
fn kept<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Option<u16>>, D::Error> {
    Option::<u16>::deserialize(d).map(Some)
}

/// The area view's snapping ([`Settings::snapping`]): moved and placed
/// objects snap to `grid` (centimeters) while `grid_on`, turned ones
/// to `angle` (degrees) while `angle_on`; Q and E turn by `angle`
/// either way. Ctrl held during a drag flips both for the drag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Snapping {
    pub grid: u16,
    pub grid_on: bool,
    pub angle: u16,
    pub angle_on: bool,
}

impl Snapping {
    /// The Snap list's default, 1 m.
    pub const GRID: u16 = 100;
    /// The Turn list's default, 15°.
    pub const ANGLE: u16 = 15;

    /// Snaps to grid `cm`, or, with `None`, not at all (the grid kept).
    pub fn set_grid(&mut self, cm: Option<u16>) {
        self.grid = cm.unwrap_or(self.grid);
        self.grid_on = cm.is_some();
    }

    /// Snaps to angle `degrees`, or, with `None`, not at all (the angle
    /// kept).
    pub fn set_angle(&mut self, degrees: Option<u16>) {
        self.angle = degrees.unwrap_or(self.angle);
        self.angle_on = degrees.is_some();
    }
}

impl Default for Snapping {
    fn default() -> Snapping {
        Snapping { grid: Snapping::GRID, grid_on: false, angle: Snapping::ANGLE, angle_on: false }
    }
}

/// Build › Build Module's choices ([`Settings::build_module`]): its
/// check boxes and whether Advanced Controls is open. One set for every
/// module, kept as each one is changed, whether the window is then
/// closed or a build started: as Aurora keeps them (its
/// `nwtoolset.ini`'s `[Build Module]`, written at each click).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BuildChoices {
    /// Advanced Controls: the options under each check are shown.
    pub advanced: bool,
    pub unused: bool,
    pub unused_scripts: bool,
    pub unused_conversations: bool,
    pub unused_blueprints: bool,
    pub missing: bool,
    /// Missing Resources' kinds turned off, by name (`Creatures`,
    /// `Doors`...): those not named are on. A name this version does not
    /// know (a newer one's) is kept.
    pub missing_off: std::collections::BTreeSet<String>,
    pub compile: bool,
    pub compile_scripts: bool,
    pub compile_cr: bool,
    pub compile_encounters: bool,
    pub compile_palettes: bool,
}

impl Default for BuildChoices {
    /// Aurora's defaults: Missing Resources and Compile, each with all its
    /// kinds; Unused off (its kinds on); Advanced Controls closed.
    fn default() -> BuildChoices {
        BuildChoices {
            advanced: false,
            unused: false,
            unused_scripts: true,
            unused_conversations: true,
            unused_blueprints: true,
            missing: true,
            missing_off: Default::default(),
            compile: true,
            compile_scripts: true,
            compile_cr: true,
            compile_encounters: true,
            compile_palettes: true,
        }
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

/// One of the three Area Right Dock panes (`Palette`, `Preview`,
/// `Properties`), used in [`AreaRightLayout`] to keep a builder-arranged
/// layout in settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AreaRightPanel {
    Palette,
    Preview,
    Properties,
}

impl AreaRightPanel {
    pub const ALL: [Self; 3] = [Self::Palette, Self::Preview, Self::Properties];
}

/// Custom arrangement of the Area editor's Right Dock columns, stacked
/// sections and tab bars ([`Settings::area_right_layout`]).
///
/// Each outer element is a vertical column (1 column, or 2 columns side by
/// side on ultrawide monitors); each column is a top-to-bottom list of
/// sections; each section is a list of tabbed panes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AreaRightLayout {
    pub columns: Vec<Vec<Vec<AreaRightPanel>>>,
}

impl AreaRightLayout {
    pub fn two_columns() -> Self {
        Self {
            columns: vec![
                vec![vec![AreaRightPanel::Palette, AreaRightPanel::Preview]],
                vec![vec![AreaRightPanel::Properties]],
            ],
        }
    }

    pub fn stacked() -> Self {
        Self {
            columns: vec![vec![
                vec![AreaRightPanel::Palette, AreaRightPanel::Preview],
                vec![AreaRightPanel::Properties],
            ]],
        }
    }

    pub fn one_tab_bar() -> Self {
        Self {
            columns: vec![vec![vec![
                AreaRightPanel::Palette,
                AreaRightPanel::Preview,
                AreaRightPanel::Properties,
            ]]],
        }
    }

    /// The arrangement as the kit's stack ([`mg_uikit::stack`]).
    pub fn stack(&self) -> mg_uikit::stack::StackLayout<AreaRightPanel> {
        mg_uikit::stack::StackLayout { columns: self.columns.clone() }
    }

    /// Deduplicates panes, drops empty sections and columns, caps at two
    /// columns, and ensures every [`AreaRightPanel`] appears once
    /// ([`AREA_RIGHT_RULES`]).
    pub fn normalized(&self) -> Self {
        self.stack().normalized(&AREA_RIGHT_RULES).into()
    }

    /// Returns columns with [`AreaRightPanel::Properties`] removed, dropping
    /// any section or column that becomes empty.
    pub fn without_properties(&self) -> Vec<Vec<Vec<AreaRightPanel>>> {
        self.normalized().stack().without(AreaRightPanel::Properties).columns
    }
}

impl From<mg_uikit::stack::StackLayout<AreaRightPanel>> for AreaRightLayout {
    fn from(stack: mg_uikit::stack::StackLayout<AreaRightPanel>) -> Self {
        AreaRightLayout { columns: stack.columns }
    }
}

/// What the area's Right Dock holds and allows: its three panels, two
/// columns at most, Two Columns where nothing is kept.
pub const AREA_RIGHT_RULES: mg_uikit::stack::StackRules<'static, AreaRightPanel> =
    mg_uikit::stack::StackRules {
        all: &AreaRightPanel::ALL,
        most_columns: 2,
        default: || mg_uikit::stack::StackLayout {
            columns: AreaRightLayout::two_columns().columns,
        },
    };

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Recently opened or saved modules, most recent first.
    pub recent: Vec<PathBuf>,
    /// When each of `recent` was opened last (Unix seconds). Kept apart
    /// from the list so that settings written before it, and an older
    /// Moonglow reading these, keep the list; a module with no time here
    /// shows none.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub recent_opened: std::collections::BTreeMap<PathBuf, u64>,
    /// The area opened last in each module (its path and the area's
    /// ResRef), most recent first: opened again with the module.
    pub last_areas: Vec<(PathBuf, String)>,
    /// The areas opened lately in each module (its path and their
    /// ResRefs, most recent first): offered while no area is open.
    pub recent_areas: Vec<(PathBuf, Vec<String>)>,
    /// The area view's Lighting switch is off (an even working light), in
    /// views opened from now on.
    pub unlit_areas: bool,
    /// The area view's Shadows switch is off (no sun or moon shadows), in
    /// views opened from now on.
    pub no_shadows: bool,
    /// The area view's Creature Shadows (in the Shadows button's menu) are
    /// off, in views opened from now on.
    pub no_creature_shadows: bool,
    /// The area view's Light Shadows (in the Shadows button's menu) are
    /// off, in views opened from now on.
    pub no_light_shadows: bool,
    /// Options › Area › Shadows quality (also in the Shadows button's
    /// menu): every area view's.
    pub shadow_quality: ShadowQuality,
    /// Options › Area › Largest textures: the most pixels a side the 3D
    /// views upload a texture at (its larger levels left out:
    /// [`mg_render::Gpu::set_texture_limit`]); `None`, as it is.
    pub texture_limit: Option<u16>,
    /// Options › Area › Area view resolution: the share of the screen's
    /// pixels the area views draw their pictures at, percent (shown
    /// stretched to the view); `None`, all of them.
    pub area_resolution: Option<u8>,
    /// Options › Area › Anti-aliasing: the samples a pixel the 3D views
    /// draw with (1, off; 2), where the GPU takes them; `None`, four.
    pub anti_aliasing: Option<u8>,
    /// Options › Area › Keep animating behind other windows: the 3D views'
    /// animations go on while another program's window has the focus
    /// (else they hold still there, sparing the GPU).
    pub animate_unfocused: bool,
    /// Options › Area › Middle drag moves the view: a middle drag moves
    /// the area view's camera, as Ctrl + drag does, and Alt + middle drag
    /// turns it (the two swapped). Off, as in Blender: a middle drag
    /// turns it.
    pub middle_drag_moves: bool,
    /// The area view's Sound Ranges switch is on, in views opened from
    /// now on.
    pub sound_ranges: bool,
    /// The area view's Minimap switch is on, in views opened from now on.
    pub area_minimap: bool,
    /// The area header's Walkmesh toggle or rows show the ground's
    /// walkmesh, in views opened from now on.
    pub area_ground_walkmesh: bool,
    /// The same for the object walkmeshes.
    pub area_object_walkmesh: bool,
    /// What a click on the Walkmesh toggle shows (the ground's, the
    /// objects'): the last choice with at least one on. None: the
    /// ground's alone.
    pub walkmesh_choice: Option<[bool; 2]>,
    /// The area header's Grid row is off, in views opened from now on
    /// (on by default).
    pub no_area_grid: bool,
    /// The area header's Subdivide (Overlays): the squares across each
    /// tile's side of the grid (2, 4, 5 or 10), in views opened from now
    /// on. None, or any other number, is one: the tiles alone (10 m).
    /// An older Moonglow ignores it.
    pub grid_squares: Option<u8>,
    /// The area header's Fog switch is on, in views opened from now on.
    pub area_fog: bool,
    /// What a click on the Shadows toggle brings back after it turned
    /// the shadows off (the sun's, the creatures', the lights'). None:
    /// all three.
    pub shadows_before: Option<[bool; 3]>,
    /// The area header's Alignment guides switch is off (Overlays), in
    /// views opened from now on. An older Moonglow ignores it.
    pub no_alignment_guides: bool,
    /// Hide the outlines of unselected Invisible Objects in new area views.
    pub hide_invisible_objects: bool,
    /// The area header's Traps switch is on (Overlays): trapped doors and
    /// placeables outlined in red, in views opened from now on. An older
    /// Moonglow ignores it.
    pub area_traps: bool,
    /// The area header's Overlays switch is off (the grid, the minimap,
    /// the alignment guides, the traps, the walkmeshes and the sound ranges not drawn, each kept as
    /// ticked), in views opened from now on. An older Moonglow ignores it.
    pub hide_overlays: bool,
    /// The area header's Tile Properties toggle is off in Select Tiles:
    /// the Right Dock shows no Tile Properties section (U5). An older
    /// Moonglow ignores it.
    pub hide_tile_properties: bool,
    /// Properties was hidden manually with its close button or View menu /
    /// Area Header switch: only Properties is hidden while Palette and Preview
    /// stay visible. Written only when true.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hide_properties: bool,
    /// Edit Areas Together opens in the Right Dock (its Move to Right
    /// Dock), not in a tab of its own (as it opens at first, and after its
    /// Move to Tab: the owner's ruling BR89 B). Written only when true.
    #[serde(default, skip_serializing_if = "is_false")]
    pub areas_together_in_dock: bool,
    /// A script's Reference and Help hidden (View › Reference Pane, its
    /// header's switch): its window's right pane, or the Right Dock's two
    /// panels. Written only when true.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hide_script_reference: bool,
    /// View › Wrap Lines in the script editor: a line wider than the
    /// editor goes on in rows under it, not past its right edge (BR98).
    /// Written only when true; older settings files load with it off.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap_script_lines: bool,
    /// View › Wrap Lines in a NUI window's source (JUI Source, Binding
    /// JSON), apart from the script editor's (BR98). Written only when
    /// true.
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap_nui_source_lines: bool,
    /// The area view's Animations switch is off: creatures and other
    /// placed objects hold still.
    pub still_objects: bool,
    /// The area view's Grass switch is off: no grass is drawn (in every
    /// area view).
    pub no_grass: bool,
    /// The area view's Tile Border switch is on: past the area's edge, the
    /// tileset's edge tiles five deep, darkened, as the game client draws
    /// them (in every area view). Off by default, as Aurora draws nothing
    /// there and the area's edge shows plainest so.
    pub tile_border: bool,
    /// The area view's Sky switch is off: the area's skybox is not drawn
    /// around the view (in every area view) unless the Tile Border brings
    /// it. On by default (the owner's ruling of 5 December 2026: the view
    /// had always drawn it), though Aurora draws no sky.
    pub no_sky: bool,
    /// The area view's Player's Light switch is on: in a dim area, the
    /// game's player's vision light at the start location
    /// ([`mg_area::player_light`]), in every area view. Off by default (the
    /// owner's ruling). Written only when true: an older Moonglow ignores it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub player_light: bool,
    /// The 3D views' Shaders switch (the area header's Lighting popover, the
    /// model view's): the game's own shaders draw what they can, a material's
    /// custom ones among them (`docs/shaders-proposal.md`). `None`: as
    /// [`GAME_SHADERS_BY_DEFAULT`] has it, until the switch is used.
    pub game_shaders: Option<bool>,
    /// The model viewer's Shadow switch: the model casts the sun's shadow
    /// on a ground under it that takes only shadows. `None`: on, until
    /// the switch is used.
    pub model_shadows: Option<bool>,
    /// The kinds of objects the area header's Show toggles hide (`Triggers`,
    /// `Encounters`…, as [`mg_area::ObjectKind::label`] names them, and
    /// `Start` for the start location's marker; `Merchants`, as 1.35 and
    /// earlier wrote it, is read as `Stores`): every area view, the open
    /// ones and those opened from now on, hides them, as in Aurora. For
    /// this run only, as Aurora's (it shows every kind again when it
    /// starts: captured 2026-10-29), so an area never opens looking empty.
    #[serde(skip)]
    pub hidden_in_areas: Vec<String>,
    /// Options › Verify: what Verify Module leaves out of its report, by
    /// the words [`mg_module::doctor::Skip`] reads (groups, checks,
    /// categories of missing references, haks, folders, resources).
    pub verify_skip: Vec<String>,
    /// The folder each hak was built from (the hak's path, the folder's),
    /// most recent first: Update from Folder reads it again.
    pub hak_folders: Vec<(PathBuf, PathBuf)>,
    /// Options > General: Open a module on the area opened last is off.
    pub no_last_area: bool,
    /// Options > General: Open a module with the tabs it had when it was
    /// closed is off (`open_tabs`).
    pub no_reopen_tabs: bool,
    /// Options > General: Ask before the window is closed is off.
    pub close_without_asking: bool,
    /// Options > General: Next Tab and Previous Tab (Ctrl+Tab) go through
    /// a pane's tabs in the order they were last used, not as they lie.
    pub tabs_by_recent: bool,
    /// Options > General: Write a debug log (`trace`) is off. (It is
    /// written unless switched off: what was done before a crash is there
    /// to send without having asked for it beforehand.)
    pub no_debug_log: bool,
    /// The size each kind of editor window was last left at (its
    /// `Tab::kind`, width and height in points): the next one opens so.
    pub window_sizes: Vec<(String, [u32; 2])>,
    /// Whether [`Settings::window_sizes`] were taken with the theme's
    /// rows (22 points): false in a file from before the theme (a missing
    /// field reads false), whose heights [`Settings::scale_window_sizes`]
    /// makes as much taller as the theme made their windows, once; true
    /// in a new installation and once scaled.
    pub window_sizes_scaled: bool,
    /// Where each kind of window was last dragged to, when not a window
    /// of its own: `middle` (a tab of the main pane) or `split left 300`
    /// (a pane split off a side of the middle). The next of its kind opens
    /// there. (`palettes`, a tab of the palettes' pane before they were
    /// the Right Dock's panel, is dropped by [`Settings::shell_migrate`].)
    /// `window` (a window of its own) is kept where editors open as tabs
    /// ([`Settings::open_editors`]): there it is not where one opens
    /// anyway. View › Reset Layout forgets them all.
    pub window_places: Vec<(String, String)>,
    /// Options › General › Editors › Open editors: as tabs of the focused
    /// editor group, or as windows of their own (the default, which an
    /// existing settings file without the field reads).
    pub open_editors: OpenEditors,
    /// The 2DA columns given a width of their own by dragging the edge of
    /// their name: each table's (by name, lowercase; the last changed
    /// first) columns and widths in points. The 2DA editor and the
    /// resource browser's read-only view show the table so.
    pub table_widths: Vec<(String, Vec<(String, u32)>)>,
    /// The plugins enabled, by id (one installed is off until it is here).
    pub plugins_enabled: Vec<String>,
    /// Plugins whose preview values the builder switched off, by ID across projects.
    pub disabled_plugin_previews: Vec<String>,
    /// What each plugin's events were allowed, kept between runs: the
    /// plugin (its id, its code's digest and its folder; an installed
    /// plugin's id and version before 4.0.0, carried over to its code once),
    /// the question as it was asked, and the answer (`yes`, or `path:` and
    /// the folder chosen). Forgotten when the plugin is disabled, removed
    /// or installed anew.
    pub plugin_grants: Vec<(String, String, String)>,
    /// The projects' commands (moonglow.toml's `[commands]`) allowed to
    /// run: the project's folder (its canonical path), the command's name
    /// and its text as allowed (another text asks again). Kept here, not
    /// in the project's files, which a repository could carry.
    pub allowed_commands: Vec<(String, String, String)>,
    /// The values of plugins' settings of scope `user` (theirs for every
    /// module), by plugin id and setting: text, a whole number, true or
    /// false. Those of a project's scopes are in its files.
    pub plugin_settings:
        std::collections::BTreeMap<String, std::collections::BTreeMap<String, serde_json::Value>>,
    /// How long, in seconds, the handlers of an event that runs at once
    /// (a save, a paste, a wizard's Finish) may take, each plugin's
    /// together; 0: [`mg_plugin::EVENT_BUDGET`].
    pub plugin_event_seconds: u32,
    /// The game install, when not the detected one.
    pub game_root: Option<PathBuf>,
    /// The NWN user folder (haks, override, modules), when not the detected
    /// one.
    pub user_dir: Option<PathBuf>,
    /// The user folder given on the command line (`moonglow --user-dir
    /// DIR`): for this run only, chosen over [`Settings::user_dir`] and
    /// never saved.
    #[serde(skip)]
    pub user_dir_this_run: Option<PathBuf>,
    pub script_style: ScriptStyle,
    /// Options > General: Build module on save (Aurora's `Verify On Save`).
    pub build_on_save: bool,
    /// Options › General: saving a module that is a folder does not write
    /// it as a `.mod` beside the folder too (it does unless switched off,
    /// as Aurora does for a module directory).
    pub no_mod_beside_folder: bool,
    /// Options › General: a `.mod` opened with a folder of its name
    /// beside it (as Aurora keeps a module directory): which is opened.
    pub module_folders: ModuleFolders,
    /// Options › General: what Export does with an archive that is there
    /// already (its question's "Always do this" sets it too).
    pub export_existing: ExistingArchive,
    /// Leave optional dependencies unchecked when opening the regular Export window.
    #[serde(default, skip_serializing_if = "is_false")]
    pub no_export_dependencies: bool,
    /// Options › General › Questions: files there already where Moonglow
    /// writes (the question's "Always do this" sets it too).
    pub files_there: FilesThere,
    /// Options › General › Questions: equipping an item a creature lacks
    /// the feats for.
    pub missing_feats: MissingFeats,
    /// Options › General › Questions: Ask before deleting from the
    /// module, unticked: what nothing else names is deleted at once (what
    /// something names is still asked about, the window saying what).
    pub delete_without_asking: bool,
    /// View: the docks folded away: the Left Dock folded to its strip
    /// (`hide_tree`), the Bottom Dock closed (`hide_log`), the Right Dock
    /// (the palettes) folded to its strip (`hide_palettes`). As the builder
    /// left them: a narrow window folds a side dock without writing them,
    /// and a dock unfolded by hand there is not written either
    /// (`shell::set_dock_open`).
    pub hide_tree: bool,
    pub hide_log: bool,
    pub hide_palettes: bool,
    /// The docks' sizes as the builder chose them, in points: the Left
    /// and Right Docks' widths and the Bottom Dock's height, as their edge
    /// was dragged to. Each is drawn held to what the window allows, and
    /// kept as chosen while the window is too small for it, so that the
    /// dock is as large again when the window is. `None`: not chosen (View
    /// › Reset Layout puts them back so), the size the window's layout
    /// gives (`mg_uikit::shell::Yields`: the Left Dock 260, 320 in a wide
    /// window; the Right Dock 320, 741 in a wide window, 280 in a narrow
    /// one whatever is chosen; `shell::chosen_size`); a size kept by an
    /// older version taken once ([`Settings::dock_sizes_taken`]). Whole
    /// points, as the windows' sizes are kept.
    pub left_dock_width: Option<u32>,
    pub right_dock_width: Option<u32>,
    pub bottom_dock_height: Option<u32>,
    /// The Right Dock's width as dragged to in the wide layout (a window
    /// from 2560, where it stands in two columns once wider than 560),
    /// kept apart from `right_dock_width` (the one dragged to in a
    /// narrower window), each the width of its own layout. `None`: not
    /// chosen there, 741.
    pub right_dock_width_wide: Option<u32>,
    /// The Right Dock's width dragged to in the wide layout (`>= 2560`)
    /// when the Area Right Dock stands in a single column (stacked
    /// half-height, one tab bar, or with Properties closed). Kept apart from
    /// `right_dock_width_wide` (two columns). Written only when chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right_dock_width_wide_one: Option<u32>,
    /// Custom arrangement of the Area Right Dock panes (`Palette`,
    /// `Preview`, `Properties`). `None`: the shell's default (two columns
    /// when wide, stacked otherwise). Written only when customized.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area_right_layout: Option<AreaRightLayout>,
    /// The docks' layout for each kind of editor (by `Tab::kind`: "area",
    /// "script"…), as the builder left it (M4's U2): which panel is in
    /// front of each of the Right Dock's sections and of the Bottom Dock,
    /// and the sections' shares of the dock's height; kept per kind, not
    /// per document, as the docks' sizes are. Nothing is written until
    /// something is chosen (a file with none reads empty), and kinds and
    /// panels are kept by their names, so that a newer Moonglow's kind or
    /// panel reads here, is kept, and is passed by (`DockLayout`). The
    /// area's sections keep no front here: its Right Dock is on the tab
    /// chosen last for the run, and on the Palette as a module opens.
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub dock_layouts: std::collections::BTreeMap<String, DockLayout>,
    /// The Left Dock's seam over the Outliner, as the builder dragged it:
    /// the height of the panel above it (Module or Resources, its tab bar
    /// included), in whole points, kept as the docks' sizes are (drawn held
    /// to what the dock's height allows, kept as chosen). `None`: not
    /// chosen, the board's split (`mg_uikit::metrics::MODULE_PANEL`).
    pub module_panel_height: Option<u32>,
    /// The same seam beside a conversation, where the Outliner lists its
    /// bookmarks (M4's U15 review: the coordinator's ruling, a seam per
    /// what the Outliner lists, so a drag beside a conversation never moves
    /// the areas' and theirs never loses the bookmarks' 166). `None`: not
    /// chosen, the Conversation board's (the Outliner 166 high). Written
    /// only once chosen, so files stay as they were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bookmarks_panel_height: Option<u32>,
    /// The height of the Left Dock's panel over the Outliner beside a
    /// table, its columns (M4's U16: a seam per what the Outliner lists,
    /// as the bookmarks'). `None`: not chosen, the Table board's (254).
    /// Written only once chosen, so files stay as they were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns_panel_height: Option<u32>,
    /// The height of the Left Dock's panel over the Outliner beside a NUI
    /// designer, its Layers (M4's U18: a seam of its own, as the columns').
    /// `None`: not chosen, the NUI board's (416). Written only once chosen,
    /// so files stay as they were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layers_panel_height: Option<u32>,
    /// How high the Module panel's Areas group is (`tree::areas_well`):
    /// opened out (the default since 5.11): down to the panel's foot, the
    /// groups under it hidden, as [`Settings::areas_alone`] (one state since
    /// the owner's ruling of 2026-12-01; 5.11's opened out laid the areas
    /// out in the tree); fitted, in a well of its own that leaves every
    /// other group's row in sight; or a height in rows its foot was dragged
    /// to. Per installation, not per module. Not written while it is the
    /// default: a file from before 5.11 without it (Fit was the default
    /// then, and not written) is read as opened out.
    #[serde(skip_serializing_if = "AreasHeight::is_default")]
    pub areas_height: AreasHeight,
    /// The Left Dock's Outliner folded to its header by its chevron
    /// (Taro49's report, the owner's ruling of 2026-11-28, option B): the
    /// panel over it takes the dock's height, and the seam kept comes back
    /// as it is unfolded. One for every editor that brings the Outliner,
    /// per installation as the seams are; View › Reset Layout unfolds it.
    /// Written only when true, so files stay as they were.
    #[serde(default, skip_serializing_if = "is_false")]
    pub outliner_folded: bool,
    /// The Module panel's groups under the Areas group hidden by a double
    /// click on the grip at the areas' foot or its drag to the panel's (the
    /// owner's rulings on 5.7.0's fixes and of 2026-12-01, for a builder
    /// who wants the areas and the Outliner alone): the areas take the room
    /// down to the panel's foot, and a double click or a drag up there
    /// brings the groups back. Per installation; View › Reset Layout shows them.
    /// Written only when true, so files stay as they were.
    #[serde(default, skip_serializing_if = "is_false")]
    pub areas_alone: bool,
    /// The height of the Left Dock's panel over the Outliner beside a
    /// tileset, its parts (M4's U20: a seam of its own, as the Layers').
    /// `None`: not chosen, the Tileset board's (394). Written only once
    /// chosen, so files stay as they were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts_panel_height: Option<u32>,
    /// The height of the Left Dock's panel over the Outliner beside a hak,
    /// its types (M4's U21: a seam of its own, as the parts'). `None`: not
    /// chosen, the Hak board's (412). Written only once chosen, so files
    /// stay as they were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types_panel_height: Option<u32>,
    /// The Left Dock's panel over the Outliner beside the faction editor,
    /// listing the factions (M4's U22: a seam of its own, as the types').
    /// `None`: not chosen, the Factions board's (452). Written only once
    /// chosen, so files stay as they were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub factions_panel_height: Option<u32>,
    /// The docks' sizes were looked at once in this version's way
    /// (`shell::take_dock_sizes`, on the first frame): a size egui kept for
    /// a dock's panel in a version before the chosen sizes were kept apart
    /// (4.2.0 and older) taken as chosen, and a size that is only a size at
    /// first (4.2.0's 240 and 120, this branch's 260, 320 and 180, which it
    /// stored before anything was chosen) taken as not chosen, so that the
    /// dock takes the width the window's layout gives it (320 in a wide
    /// window). Marked done for good: from then on a size is chosen only
    /// as an edge is dragged. A new installation has nothing to take.
    pub dock_sizes_taken: bool,
    /// The area view's Fade Geometry (0 never, 1 in object mode only,
    /// 2 always), in views opened from now on.
    pub fade_geometry: u8,
    /// The palettes show pictures (their Gallery switch), as last left.
    pub palette_gallery: bool,
    /// The tiles palette's Exact tile switch, as last left (off: a tile
    /// chosen in the Gallery is painted with the tiles around fitted to
    /// it; on, it goes in alone, nothing around it changed: #29; a group
    /// chosen goes in as it is too).
    pub exact_tiles: bool,
    /// The palette shown last: `tiles`, `prefabs`, or a blueprint type's
    /// extension (`utc`); and whether it showed the module's blueprints.
    /// `None`: none chosen yet (a module opens on its tiles).
    pub palette_type: Option<String>,
    pub palette_custom: bool,
    /// What was typed in the palettes' search, as last left.
    pub palette_search: String,
    /// The palettes' categories left open: each a blueprint type's
    /// extension, `custom` or `standard`, and the category's place in its
    /// palette (`utc/standard/2.0`). They open so at the next start.
    pub palette_open: Vec<String>,
    /// Each palette type's Group by, by its extension (`utp`): the id of
    /// one of the project's groupings (`[palette.<id>]` in moonglow.toml).
    /// None, or one the project doesn't offer there: by Category.
    pub palette_group_by: std::collections::BTreeMap<String, String>,
    /// The palette types (extensions) whose groups list their blueprints
    /// in one list, Then by Category off (on unless said).
    pub palette_flat: Vec<String>,
    /// Each palette type's Filter, by its extension (`utp`): the groups
    /// chosen, each a grouping and a group (`kind/Tables`, `kind/Other`;
    /// `mg_module::palette_groups::Chosen`). One that names no group now
    /// stays, and matches nothing. Written only where a type has one.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub palette_filter: std::collections::BTreeMap<String, Vec<String>>,
    /// How large the galleries' pictures are, points (their slider's;
    /// `None`: the usual size).
    pub gallery_tile: Option<u16>,
    /// The Appearance Gallery's Hide rows with no model is off: the gallery
    /// and the Properties' appearance lists show the rows whose model the
    /// game, the haks and the module lack (RulesOfOverwatch's request).
    /// Hidden by default. Written only when true: an older Moonglow
    /// ignores it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub show_rows_without_model: bool,
    /// How large Tile Properties' variants' pictures are, points (their
    /// slider's; `None`: the usual size).
    pub tile_variant_side: Option<u16>,
    /// Tile Properties with All Tiles on shows All Tiles alone, its Expand
    /// pressed: the switch and what is under it, the lights, the height
    /// and the textures hidden. Kept while All Tiles is off; View › Reset
    /// Layout ends it. Written only when true, so files stay as they were.
    #[serde(default, skip_serializing_if = "is_false")]
    pub all_tiles_expanded: bool,
    /// Options > General: Show ResRefs beside names: `Name (resref)` in
    /// the palettes, and in the module tree (where it lists by name) the
    /// ResRef dimmed after the name (`tree::RowWords`).
    pub name_resrefs: bool,
    /// Options > General: Show tags beside names: in the module tree, the
    /// tags of blueprints and placed objects dimmed after their names (a
    /// waypoint's name, then its tag), as the Outliner's. A builder's ask.
    pub tree_tags: bool,
    /// Options > General: Show file extensions in the module tree:
    /// blueprints, NUI windows, the journal and factions listed by their
    /// file names (`guard.utc`), rather than their ResRefs alone (off, the
    /// board's; the owner's ruling 7 of M5).
    pub tree_extensions: bool,
    /// Options > General: Set the portrait with the appearance: a
    /// creature given another appearance takes the portrait its
    /// appearance.2da row names (`PORTRAIT`), where portraits.2da has
    /// it. Off by default (the portrait kept, as Moonglow kept it). A
    /// builder's ask.
    pub appearance_portrait: bool,
    /// Options > General: Show challenge ratings in the creature palette,
    /// off (the default: shown).
    pub palette_no_cr: bool,
    /// Options > General: Show armor and cloaks on a woman (the item's
    /// Appearance page's Shown on chooses it too): their models, and the
    /// inventory icons of armor in inventories, the palette and the item's
    /// page, are a woman's rather than a man's.
    pub armor_on_woman: bool,
    /// Options > General: the body armor and cloaks are shown on (the
    /// item's Appearance page's Shown on chooses it too), an appearance.2da
    /// row; none: a human's. Kept as chosen where the module open has no
    /// such body, which then shows a human ([`Settings::wearer`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub armor_race: Option<u16>,
    /// That body's phenotype (a phenotype.2da row), kept as the race is.
    #[serde(skip_serializing_if = "is_zero")]
    pub armor_phenotype: u8,
    /// Options > Appearance > Theme: Light (the default: Dark). With a
    /// theme file ([`Settings::theme_file`]), the file's base: what an
    /// older Moonglow shows, and the theme kept where the file is not
    /// there. (The Light theme switch of earlier versions, read as it was.)
    pub light_theme: bool,
    /// Options > Appearance > Theme: the theme file in use, by its name in
    /// the themes folder (`Moonglow::themes_dir`); none: Dark or Light,
    /// as [`Settings::light_theme`] says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme_file: Option<String>,
    /// Options > General: Graphics backend (from the next start).
    pub graphics_backend: GraphicsBackend,
    /// The backends that drew wrong on this machine's GPU and driver (the
    /// startup check, or the area view's watch and the builder's restart):
    /// Automatic passes over them until the driver changes
    /// ([`mg_render::backend::pick_adapter`]). Options › General forgets
    /// them.
    pub graphics_failures: Vec<GraphicsFailure>,
    /// The lit check's notice that the game's shaders draw wrong, hidden
    /// (Don't Show Again) on a GPU, driver and backend: Moonglow draws with
    /// its own there without saying so under the Top Bar, until the driver
    /// changes ([`crate::renderer_check::lit_found`]). Options › General
    /// shows it again.
    pub graphics_notices_hidden: Vec<GraphicsFailure>,
    /// Options › Area › Header: the area header's controls left
    /// out, by name ([`crate::area_view::controls::CONTROLS`]; an objects'
    /// filter as "Show Creatures"; the retired names read as today's as
    /// the settings are read). A builder's ask: a header of what is used.
    pub hidden_area_tools: Vec<String>,
    /// The area view's first-run card was shown (the toolbar rework's
    /// TB-8): it shows by itself once, the first time an area opens in
    /// the desktop app; Help › Area View Tour shows it again.
    pub area_tour_seen: bool,
    /// Options > General: Interface size, per cent of the usual (`None`:
    /// 100): the whole interface, text and all, larger. View › Interface
    /// Size and its keys set it too.
    pub ui_scale: Option<u16>,
    /// Options > General: Smooth scrolling unticked: a mouse wheel's notch
    /// and a jump to a line or a row land at once, not eased over a few
    /// frames (`mg_uikit::scrolling`). Named for the change, so that a file
    /// without it (all before 5.2.0) scrolls smoothly, as it did.
    pub no_smooth_scrolling: bool,
    /// Options > General: Colored icons: each object kind's icon in a hue
    /// of its own in the module tree, the Outliner and the palette
    /// (`mg_uikit::hues`); off, all in one gray, as the redesign drew them
    /// (5.2.0, a builder's ask).
    pub colored_icons: bool,
    /// Options > General: List areas by name: the module tree lists areas
    /// (and their tabs and the area lists are titled) by their names
    /// rather than their ResRefs.
    pub area_names: bool,
    /// Options > General: List blueprints by name: the module tree lists
    /// blueprints by their names rather than their ResRefs. Split from
    /// [`Settings::area_names`] (GitHub issue 61): unset (a file saved
    /// before, or the defaults), it follows that, so a builder who listed
    /// both by name still does ([`Settings::blueprints_by_name`]). Options
    /// saves it only where it differs from that.
    pub blueprint_names: Option<bool>,
    /// Options > General: a blueprint's Category list is in alphabetical
    /// order, rather than in the palette's (Palette › Categories…).
    pub categories_by_name: bool,
    /// Options > General: a window of tabs (Properties, conversations,
    /// scripts… dragged or opened out of the main window) moves when
    /// dragged anywhere in it; off, only by its tab bar.
    pub drag_windows_anywhere: bool,
    /// Options > General: Minimize Toolset on test module.
    pub minimize_on_test: bool,
    /// Options › Test Module: what Test Module starts.
    pub test_starts: TestStarts,
    /// Options › Test Module: the command run in place of the game
    /// ([`TestStarts::Command`]), `{module_path}` and `{module_name}`
    /// filled in (`test_module::fill_in`), by the system's shell.
    pub test_command: String,
    /// Options › Test Module: Then start the game: once a server answers
    /// at [`Settings::test_address`], the game joins it.
    pub test_joins: bool,
    /// The server's address the game joins; empty:
    /// `test_module::DEFAULT_ADDRESS`.
    pub test_address: String,
    /// The server's player password, if it has one (kept as typed, in
    /// these settings: a test server's).
    pub test_password: String,
    /// Options › Test Module: Quick start: a project whose module a local
    /// server tests (with NWNX) is joined with the project's character in
    /// [`Settings::test_characters`], alone in the server's vault (the
    /// player still confirms it once on the list).
    pub test_quick_start: bool,
    /// The character each project's quick start takes, by the project's
    /// folder: the `.bic` chosen last (only read).
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub test_characters: std::collections::BTreeMap<PathBuf, PathBuf>,
    // (`test_without_steam`, Options > General's Start a Steam copy of the
    // game through Steam for a test, unticked, was retired in 5.1.0: a
    // test follows Read Steam Workshop content,
    // [`Settings::test_through_steam`]. An older file's is read and
    // dropped, as any field this version does not have.)
    /// Options > General: Create backups of modules off (Aurora's default:
    /// on; the module as it was kept as `<name>.BackupMod` at each save).
    pub no_backups: bool,
    /// Options > General: Keep recovery copies of unsaved work, off (on by
    /// default; Moonglow's, Aurora has none).
    pub no_autosave: bool,
    /// Every so many minutes (`None`: [`AUTOSAVE_MINUTES`]).
    pub autosave_minutes: Option<u32>,
    /// Options > Folders: Reload haks, override and development when they
    /// change, off (on by default; Moonglow's).
    #[serde(default)]
    pub no_auto_reload: bool,
    /// Options > General: Show reserved Blueprint ResRef namespace warning,
    /// off.
    pub no_namespace_warning: bool,
    /// Options > General: Show invalid creature spell assignment warning,
    /// off (Aurora's on closing a creature's properties; Moonglow's on its
    /// Spells page).
    pub no_spell_warning: bool,
    /// Options > General: Show creature inventory warning, off (Aurora's
    /// notice on opening a creature's inventory; Moonglow's on its
    /// Inventory page).
    pub no_inventory_warning: bool,
    /// Options > General: Show resource in Hak Pak warning, off.
    pub no_hak_warning: bool,
    /// Options > General: Show standard resource overwrite warning, off.
    pub no_standard_warning: bool,
    /// Options > General: Show duplicate tags warning (after a paste or an
    /// area's Copy…), on. Off by default: Aurora has none, and builders
    /// share tags on purpose (a spawn system's waypoints). A project
    /// whose moonglow.toml sets `[tags] paste_warning` follows that.
    pub warn_duplicate_tags: bool,
    /// Options > Script Editor: Automatically Compile Scripts on Save.
    pub auto_compile: bool,
    /// Options › Script Editor: Check for errors as you type, off (on by
    /// default).
    pub no_live_check: bool,
    /// Options › Script Editor: Show declarations in tips unticked: no tip
    /// over a function's or constant's name under the pointer or reached
    /// by the arrow keys (5.2.0, on by default: Jasperre's ask for more
    /// of a name's context as you write). Named for the change, so that an
    /// older file shows them.
    pub no_symbol_tips: bool,
    /// Options > Script Editor: Generate Debug Information When Compiling
    /// Scripts (`.ndb` next to the `.ncs`).
    pub debug_info: bool,
    /// Options > Script Editor: a script opened from the module tree opens
    /// in the external script editor as well.
    pub scripts_external: bool,
    /// Options > General: an area left closed in the module tree stays
    /// closed when an object in it is selected (off, as Aurora: the
    /// selection opens it out to show the object).
    pub tree_keeps_areas_closed: bool,
    /// Options > General: the module tree stays where it is when a tab is
    /// chosen, the area's row alone marked as the one in front (on, as
    /// Aurora: its tree follows nothing else); off, it goes to the tab's
    /// resource, whatever kind.
    pub tree_stays: bool,
    /// Options > General: the module tree leaves out its groups with
    /// nothing in them (Scripts (0)) and an area's kinds with nothing
    /// placed (Doors (0)); off, as Aurora lists them all.
    pub tree_hides_empty: bool,
    /// Options > General: the palettes leave out the categories with no
    /// blueprint in them or under them; off, as Aurora lists them all.
    pub palette_hides_empty: bool,
    /// Options > General: each Properties window (a blueprint's, a placed
    /// object's) opens in a window of its own (off: as a tab of the
    /// window one is open in already).
    pub properties_own_windows: bool,
    /// Options > General: Closing a window cancels its changes. A window
    /// with OK and Cancel closed other than by them (its tab's ×, Close,
    /// Close All, Ctrl+W) sets back what it changed, as its Cancel and
    /// Aurora's close button do (`blueprint::closing`). Off by default:
    /// closing keeps the changes, as OK does.
    pub close_cancels: bool,
    /// Options > General: Open a new blueprint's Properties. On, every
    /// wizard's Launch Properties box starts checked, and the box decides
    /// for its run. Off by default, each box starts as it always has
    /// (the Sound Wizard's alone checked), which is what Aurora's forms
    /// have (form data: only the Item Wizard's box, unchecked, was seen in
    /// Aurora 89.8193.37 running, `edit-copy-cancel/e6.png`). Edit Copy
    /// and Add to Palette open the new blueprint either way, and an import
    /// or a plugin's command never does. Written only when on.
    #[serde(default, skip_serializing_if = "is_false")]
    pub open_new_blueprints: bool,
    /// Options > Conversation Editor: each conversation opens in a window
    /// of its own (off: as a tab of the window one is open in already).
    pub dialogs_own_windows: bool,
    /// Options > Conversation Editor: its text's size in points (`None`:
    /// the window's own).
    pub dialog_font_size: Option<u8>,
    /// Options > Script Editor: Open each script in a window of its own
    /// (off: a script opens as a tab of the window scripts are open in).
    pub scripts_own_windows: bool,
    /// Options > Script Editor: Warn before editing a game script off
    /// (Never warn again in the warning): Edit beside a game's or a hak's
    /// script opens it to be edited at once.
    pub no_game_script_warning: bool,
    /// Options > Script Editor: and not in Moonglow's own editor, where
    /// the script has a file of its own (a project's, a module folder's).
    pub scripts_external_only: bool,
    /// Options > Script Editor: Code Templates Directory, listed with the
    /// game's (`data/scr`) and the user's `scripttemplates`.
    pub script_templates: Option<PathBuf>,
    /// Options > Folders: the scratch folder, where To Scratch copies a
    /// script (with its compiled script) or an area as loose files (`None`:
    /// asked for the first time).
    pub scratch_dir: Option<PathBuf>,
    /// Options > Script Editor: External Script Editor, a program given the
    /// script's file.
    pub external_editor: Option<PathBuf>,
    /// Options > Folders: Moonglow Viewer, the program Open in Moonglow
    /// Viewer starts (`None`: looked for where it installs).
    pub moonglow_viewer: Option<PathBuf>,
    /// Options > Folders: Read Steam Workshop content, as the game
    /// started through Steam reads it. Off by default, as Aurora: an item
    /// subscribed to for play is not the module's (builders' asks; the
    /// setting was `no_workshop`, on by default, until 1.38, and is read
    /// anew, so it is off for everyone until turned on). It also decides
    /// whether a test starts a Steam copy of the game through Steam
    /// ([`Settings::test_through_steam`]).
    pub read_workshop: bool,
    /// Options > Folders: Read userpatch.ini's haks, as the game reads
    /// them. Off by default, as Aurora (the same reason).
    pub read_userpatch: bool,
    /// Options > Folders: Follow nwn.ini's folder aliases, unticked (a
    /// builder whose user folder's nwn.ini names another install's
    /// folders). Followed by default, as the game follows them.
    pub no_nwn_aliases: bool,
    /// Options > Script Editor: External Script Compiler, a program that
    /// compiles scripts in place of the built-in compiler (`None`: the
    /// built-in one), and its line of arguments (empty: the program's own).
    pub external_compiler: Option<PathBuf>,
    pub external_compiler_args: String,
    /// Options > Area: the area view's background colour (sRGB); `None`:
    /// the area's fog colour, as the game shows it (Aurora: silver grey,
    /// 0xC0C0C0).
    pub area_background: Option<[u8; 3]>,
    /// Options > Area: the spawn point markers' Height and Width, in
    /// tenths of a metre (`None`: Aurora's 12 and 4).
    pub spawn_marker_size: Option<(u8, u8)>,
    /// Options > Area: Show Encounter Spawnpoint Markers off (Aurora's
    /// default: on, height 12 and width 4).
    pub no_spawn_markers: bool,
    /// Options > Area: Show Door Orientation Arrows off (Aurora's default:
    /// on).
    pub no_door_arrows: bool,
    /// Options > Area: Show stores as the game's $ sign (its marker
    /// model, as Aurora shows them) rather than as Moonglow's arrow.
    /// (Named for Aurora's merchants: kept, so saved settings load.)
    pub merchant_signs: bool,
    /// Options > Area: ordinary drags of existing placeables can cross the area edge.
    #[serde(default, skip_serializing_if = "is_false")]
    pub drag_outside_area: bool,
    /// Options > Area: Allow editing tiles of groups and features (off: a
    /// group or feature is one thing, its tiles changed only with it, and
    /// no group goes over another; Jasperre's ask).
    pub edit_group_tiles: bool,
    /// Shift Height's Keep connections, as it was last left (off at
    /// first: the owner's ruling KC-3 A).
    #[serde(default, skip_serializing_if = "is_false")]
    pub keep_connections: bool,
    /// Options > Area: Show the turning and tilt rings around selected
    /// objects is off.
    pub no_turn_ring: bool,
    /// Options > Area: Lights of any color and reach, as content written
    /// into a hak ([`mg_module::lights`]); off by default (the project
    /// file's `[lights] generated` wins).
    pub generated_lights: bool,
    /// Options > Language: the language text is shown and edited in
    /// (language.2da row); `None`: the default, English.
    pub edit_language: Option<u32>,
    /// Options > Conversation Editor: Show speaker name before text
    /// (Aurora's default: shown).
    pub dialog_hide_names: bool,
    /// The conversation editor's Scripts toggle off: lines don't show the
    /// names of their conditions, actions, journal updates and sounds.
    pub dialog_hide_scripts: bool,
    /// The palettes' favorites (`utp:plc_chest1`), in the order added.
    pub palette_favorites: Vec<String>,
    /// The blueprints placed most recently, the last first.
    pub palette_recent: Vec<String>,
    /// Options › Keyboard: the keys chosen for commands, by command id
    /// ([`crate::keys::Cmd::id`]), where they aren't Moonglow's.
    pub key_bindings: std::collections::BTreeMap<String, Vec<String>>,
    /// Build › Publish to NWSync: the repository folder last written.
    pub nwsync_repository: Option<PathBuf>,
    /// File › Export… and Import…: the folder of the archive last written
    /// or read, where their file dialogs open next (before one: the user
    /// folder's `erf`, as Aurora's open).
    pub erf_folder: Option<PathBuf>,
    /// Options › Folders: the command that sends the NWSync repository to
    /// the web server, once for each part (`{folder}`, `{part}`), where
    /// the project names none (`[nwsync] upload`).
    pub nwsync_upload: Option<String>,
    /// It reads what the builder types (as a project command's `input`).
    pub nwsync_upload_input: bool,
    /// Publish to NWSync: upload after publishing and after Remove Unused
    /// Data.
    pub nwsync_upload_after: bool,
    /// Options > Conversation Editor: NPC and player text colours (sRGB);
    /// `None`: Moonglow's red and blue.
    pub dialog_npc_color: Option<[u8; 3]>,
    pub dialog_pc_color: Option<[u8; 3]>,
    /// Options > Sounds: Play placed sound objects in area, off (Aurora's
    /// default: on).
    pub no_placed_sounds: bool,
    /// Options > Sounds: Play ambient sound in area (Aurora's default: off).
    pub ambient_sound: bool,
    /// Options > Sounds: Play ambient music in area (Aurora's default: off).
    pub ambient_music: bool,
    /// The area view's snapping: the Snap grid and the Turn angle, and
    /// whether each is on.
    pub snapping: Snapping,
    /// An older Moonglow's snapping grid (centimeters, `None` off), read
    /// and never written: reading settings' text takes it into
    /// [`Settings::snapping`] (`Settings::old_snapping`). (Absent, `None`; a saved `None`,
    /// `Some(None)`.)
    #[serde(deserialize_with = "kept", skip_serializing)]
    pub snap_grid: Option<Option<u16>>,
    /// An older Moonglow's snapping angle (degrees, `None` free), as
    /// [`Settings::snap_grid`].
    #[serde(deserialize_with = "kept", skip_serializing)]
    pub snap_angle: Option<Option<u16>>,
    /// The area view: several objects selected turn about their middle
    /// as one, keeping their places among themselves, not each about
    /// itself.
    #[serde(default)]
    pub turn_together: bool,
    /// The area view: what is placed goes onto the top of a placeable or
    /// door under the pointer (the area header's Onto Objects), as Drop onto
    /// Object sets it after; off, on the ground.
    #[serde(default)]
    pub place_onto_objects: bool,
    /// The area view: a drag sets each placeable, door, item and store it
    /// moves on the floor under it (the area header's Stick to Ground; with
    /// Onto Objects on too, on the placeable or door under it), as Drop to
    /// Ground does; off, each keeps its height above the floor (a builder's
    /// request of 12 December 2026).
    #[serde(default)]
    pub stick_to_ground: bool,
    /// The area view's placeable brush (Paint): its strip's settings.
    #[serde(default)]
    pub paint: PaintSettings,
    /// Build › Build Module's check boxes and Advanced Controls, for every
    /// module (settings from before it: Aurora's defaults).
    #[serde(default)]
    pub build_module: BuildChoices,
    /// Options > Sounds: Ambient music volume, of 127 (`None`: Aurora's 92).
    pub music_volume: Option<u8>,
    /// Options > Conversation Editor: Show popup when creating a new text
    /// entry, off (Aurora's default: on; Add asks for the new line's text).
    pub dialog_no_text_popup: bool,
    /// Options › Language › Put text typed into the talk table: a name, a
    /// description or a conversation line typed becomes a line of the
    /// module's custom talk table (`talk_typed`); off, Aurora's way, the
    /// text is the file's.
    pub talk_typed: bool,
    /// Options › Language › When the talk table has the text.
    pub talk_reuse: TalkReuse,
    /// Options > Conversation Editor › Paste Link Options: Link Source To
    /// Destination (the copied line gets a link to the selected one); off:
    /// Aurora's default, Link Destination To Source (the selected line gets
    /// a link to the copied one).
    pub dialog_paste_source_to_dest: bool,
    /// Options > Conversation Editor › Drag Link Options: Link Destination
    /// To Source (the line dropped on gets a link to the dragged one); off:
    /// Aurora's default, Link Source To Destination.
    pub dialog_drag_dest_to_source: bool,
    /// Options > Conversation Editor: Automatically backup the conversation
    /// files, off (Aurora's default: on).
    pub dialog_no_backup: bool,
    /// The backup interval in minutes (`None`: [`DIALOG_BACKUP_MINUTES`], Aurora's).
    pub dialog_backup_minutes: Option<u32>,
    /// Options › Updates: Check for updates automatically, off (on by
    /// default: GitHub is asked for the latest release at each start and once a day).
    pub no_update_check: bool,
    /// When the automatic check last asked GitHub, UNIX seconds.
    pub update_checked: Option<u64>,
    /// Options › Updates: Install updates automatically (off): a newer
    /// release the automatic check finds is downloaded, verified and
    /// installed as Moonglow closes.
    pub update_auto_install: bool,
    /// Options › Updates: Include pre-releases (off): the check offers a
    /// newer pre-release too.
    pub update_prereleases: bool,
    /// The version the update notice is not to tell of again (Don't remind
    /// me about this version); a later one is told.
    pub update_skipped: Option<String>,
}

/// Whether the game's shaders draw the 3D views where the Shaders switch
/// was never used: on, by the owner's decision once the shaders
/// proposal's M3 kept a large area at the frame budget (its values in
/// arrays drawn as instances, its programs compiled off the UI thread and
/// kept on disk). A builder's own choice is kept whatever this says.
pub const GAME_SHADERS_BY_DEFAULT: bool = true;

/// Recovery copies of unsaved work every so many minutes, where
/// `autosave_minutes` is unset.
pub const AUTOSAVE_MINUTES: u32 = 5;

/// A conversation's backup every so many minutes, where
/// `dialog_backup_minutes` is unset (Aurora's 5).
pub const DIALOG_BACKUP_MINUTES: u32 = 5;

impl Settings {
    /// The settings of a new installation (no settings file yet: the
    /// desktop app's first start, [`Settings::read_eframe`]): the shell as
    /// the redesign has it, the Bottom Dock closed (the log's last line in
    /// the Status Bar) and editors opening as tabs. [`Settings::default`]
    /// keeps the meaning it had before the shell (the log open, editors in
    /// windows of their own), which an existing file that does not name a
    /// setting, or does not read, takes: an existing user's window stays as
    /// it was.
    pub fn new_installation() -> Settings {
        Settings {
            hide_log: true,
            open_editors: OpenEditors::Tabs,
            window_sizes_scaled: true,
            dock_sizes_taken: true,
            ..Settings::default()
        }
    }

    /// The minutes between recovery copies ([`AUTOSAVE_MINUTES`] unset).
    pub fn autosave_every(&self) -> u32 {
        self.autosave_minutes.unwrap_or(AUTOSAVE_MINUTES)
    }

    /// The minutes between a conversation's backups
    /// ([`DIALOG_BACKUP_MINUTES`] unset).
    pub fn dialog_backup_every(&self) -> u32 {
        self.dialog_backup_minutes.unwrap_or(DIALOG_BACKUP_MINUTES)
    }

    /// The settings kept under `key` in eframe's settings file (`app.ron`:
    /// a RON map of keys to RON text), read before eframe opens it, or
    /// `None` without the file or the key, or where they can't be read.
    /// ([`Settings::read_eframe`] is what the desktop app starts with:
    /// this is its strict reading, all or nothing.)
    pub fn read_eframe_file(path: &Path, key: &str) -> Option<Settings> {
        let text = std::fs::read_to_string(path).ok()?;
        let kv: std::collections::HashMap<String, String> = ron::from_str(&text).ok()?;
        ron::from_str(kv.get(key)?).ok().map(Settings::old_snapping)
    }

    /// Settings read with an older Moonglow's snapping (one value each,
    /// `None` for off) taken into [`Settings::snapping`]: a value saved
    /// is on at it, `None` off at the default value.
    /// Whether the module tree lists blueprints by name
    /// ([`Settings::blueprint_names`]; unset, as areas are).
    pub fn blueprints_by_name(&self) -> bool {
        self.blueprint_names.unwrap_or(self.area_names)
    }

    fn old_snapping(mut self) -> Settings {
        if let Some(grid) = self.snap_grid.take() {
            self.snapping.set_grid(grid);
        }
        if let Some(angle) = self.snap_angle.take() {
            self.snapping.set_angle(angle);
        }
        // (And the area header's hidden controls by today's names: the
        // retired toolbar's "Sounds", "Night", "Walkmesh…"... of 5.21 and
        // before, read as Play Placed Sounds, Day and Night, Walkmesh.)
        crate::area_view::controls::read_hidden(&mut self.hidden_area_tools);
        self
    }

    /// The settings from their saved text (RON): as they are, or, where
    /// the whole does not read (a field of another type, a value this
    /// version can't hold: a newer Moonglow's, or a file changed by
    /// hand), each field that reads by itself, with the names of those
    /// that do not (and why), which are at their defaults. An error where
    /// the text is no settings at all (cut short, not RON).
    pub fn read_fields(text: &str) -> Result<(Settings, Vec<String>), String> {
        let whole = match ron::from_str::<Settings>(text) {
            Ok(settings) => return Ok((settings.old_snapping(), Vec::new())),
            Err(e) => e,
        };
        // (Why the whole did not read says more than why its fields can't
        // be told apart.)
        let Some(fields) = fields_of(text) else { return Err(whole.to_string()) };
        let (mut read, mut unread) = (Vec::new(), Vec::new());
        for (name, value) in fields {
            let one = format!("{name}:{value}");
            match ron::from_str::<Settings>(&format!("({one})")) {
                Ok(_) => read.push(one),
                Err(e) => unread.push(format!("{name} ({})", e.code)),
            }
        }
        match ron::from_str::<Settings>(&format!("({})", read.join(","))) {
            Ok(settings) => Ok((settings.old_snapping(), unread)),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Settings an older Moonglow kept, made the shell's (the redesign's
    /// M3): what a panel of the docks took the place of is dropped, the
    /// place and size kept for the resource browser's window (kind
    /// `resources`), now the Left Dock's Resources panel, and for the
    /// palettes' (kind `palette`: `split left 300` where their pane was
    /// split off the middle's left), now the Right Dock's Palette panel,
    /// which neither moves nor has a window; Tile Properties' place and
    /// size (kind `tile-properties`), a window or tab before it was the
    /// Right Dock's panel (M4's U5); and every kind kept in the
    /// palettes' pane (place `palettes`), which then opens where its kind
    /// opens. Nothing else changes, and run again it changes nothing
    /// more. ([`crate::Moonglow::with_settings`] runs it.)
    pub fn shell_migrate(&mut self) {
        // (The kinds of window that are panels now.)
        const PANELS: [&str; 3] = ["resources", "palette", "tile-properties"];
        let panel = |kind: &String| PANELS.contains(&kind.as_str());
        self.window_places.retain(|(kind, place)| !panel(kind) && place.trim() != "palettes");
        self.window_sizes.retain(|(kind, _)| !panel(kind));
    }

    /// The remembered window sizes ([`Settings::window_sizes`]) of a file
    /// from before the theme, taken when rows were 18 points with 3
    /// between: each height made as much taller as its kind's window is
    /// now (`Tab::taller`, by the kind's name; a kind this version does
    /// not know, or one with no window, as it was), the widths as they
    /// were; then marked done ([`Settings::window_sizes_scaled`]), so
    /// that run again it changes nothing. A size taller than the window
    /// it opens in is fitted to it as the window opens, as any is.
    /// ([`crate::Moonglow::with_settings`] runs it.)
    pub fn scale_window_sizes(&mut self) {
        if self.window_sizes_scaled {
            return;
        }
        for (kind, [_, h]) in &mut self.window_sizes {
            if let Some(taller) = crate::tabs::Tab::taller_of_kind(kind) {
                *h = (*h as f32 * taller).round() as u32;
            }
        }
        self.window_sizes_scaled = true;
    }

    /// The settings as they are saved: RON text.
    pub fn saved_text(&self) -> String {
        ron::to_string(self).unwrap_or_default()
    }

    /// The settings' text as it is kept under `key` in eframe's settings
    /// file now, if it is there.
    pub fn text_in_eframe_file(path: &Path, key: &str) -> Option<String> {
        let text = std::fs::read_to_string(path).ok()?;
        ron::from_str::<std::collections::HashMap<String, String>>(&text).ok()?.remove(key)
    }

    /// These settings as this window saves them over what is in the file
    /// now (`saved`, another Moonglow's since this one last read or wrote
    /// it): each setting this window changed since `was` (its own, when
    /// it last read or saved them) is this window's, every other is as it
    /// was saved. Two Moonglows share one settings file, each writing it
    /// whole every half minute: without this, an option changed in one
    /// window is put back by the other's next save. Where `saved` does not
    /// read, these settings as they are.
    pub fn saved_over(&self, was: &Settings, saved: &str) -> String {
        let mine = self.saved_text();
        let by_name = |text: &str| -> Option<std::collections::HashMap<String, String>> {
            Some(fields_of(text)?.into_iter().collect())
        };
        let (Some(now), Some(was), Some(theirs)) =
            (fields_of(&mine), by_name(&was.saved_text()), by_name(saved))
        else {
            return mine;
        };
        // (A setting written only where it is not empty, `dock_layouts`, is
        // missing from a text that has none: missing is a value too, so
        // that this window untouched takes theirs, and their Reset Layout
        // is not undone by this window's unchanged one.)
        let names: Vec<String> = (now.iter().map(|(n, _)| n.clone()))
            .chain(was.keys().cloned())
            .chain(theirs.keys().cloned())
            .fold(Vec::new(), |mut all, n| {
                if !all.contains(&n) {
                    all.push(n);
                }
                all
            });
        let now: std::collections::HashMap<String, String> = now.into_iter().collect();
        let merged: Vec<String> = names
            .into_iter()
            .filter_map(|name| {
                let value = now.get(&name);
                let changed = was.get(&name) != value;
                let kept = match changed {
                    false => theirs.get(&name),
                    true => value,
                };
                kept.map(|kept| format!("{name}:{kept}"))
            })
            .collect();
        // (What this version reads of it: a setting of theirs it can't
        // read is this window's own.)
        match Settings::read_fields(&format!("({})", merged.join(","))) {
            Ok((settings, unread)) if unread.is_empty() => settings.saved_text(),
            _ => mine,
        }
    }

    /// What a window holds once it takes in what another Moonglow saved
    /// (`there`, the settings' text in the file now; `was`, this window's
    /// settings as it last read or saved them): each option (a setting of
    /// Tools › Options) it did not change since `was` is the file's, so an
    /// option changed in one window shows at once in the others (the
    /// owner's ruling on review 5.16's SH1). Everything else (the docks'
    /// and panels' sizes, the panels shown, the windows' sizes, what is
    /// open, this run's own) stays this window's. `None` where that changes
    /// nothing here.
    pub fn taking(&self, was: &Settings, there: &str) -> Option<Settings> {
        let merged = self.saved_over(was, there);
        let (merged, _) = Settings::read_fields(&merged).ok()?;
        // (The options alone, as Options › OK takes those changed.)
        let mut draft = crate::options::OptionsDraft::from_settings(&merged);
        draft.opened = Some(Box::new(self.clone()));
        let taken = draft.apply(self);
        (taken != *self).then_some(taken)
    }

    /// What a window that took settings in ([`Settings::taking`]) counts
    /// its own changes from: `was` for each setting it had changed
    /// (`before`, what it held then), what it holds now (`held`) for every
    /// other, so its next save keeps what it took and still writes its
    /// own changes.
    pub fn was_after_taking(was: &Settings, before: &Settings, held: &Settings) -> Settings {
        let text = was.saved_over(before, &held.saved_text());
        Settings::read_fields(&text).map_or_else(|_| held.clone(), |(s, _)| s)
    }

    /// The text a window saves for these settings: `saved` is what it
    /// last saved (the settings and their text), `there` what is in the
    /// settings file now, if anything is. Where the file is there, what
    /// changed here since then goes over it ([`Settings::saved_over`]),
    /// even where the file is as this window wrote it: what it took into
    /// the file from another window at its last save is not in its own
    /// settings, and would be put back otherwise.
    pub fn text_to_save(&self, saved: &(Settings, String), there: Option<&str>) -> String {
        match there {
            Some(there) => self.saved_over(&saved.0, there),
            None => self.saved_text(),
        }
    }

    /// The settings the desktop app starts with: those kept under `key`
    /// in eframe's settings file (`app.ron`: a RON map of keys to RON
    /// text), read before eframe opens it (the graphics backend is needed
    /// before the window has a device). Without the file, a new
    /// installation's ([`Settings::new_installation`]); with the file and
    /// without the key, the defaults (an existing user's). Where the file is there and does not read, or some of
    /// its settings do not ([`Settings::read_fields`]), the file as it is
    /// is kept beside it first (`app.ron.unreadable-<time>`): eframe saves
    /// over it half a minute on, and what could not be read would be gone.
    pub fn read_eframe(path: &Path, key: &str) -> SettingsRead {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return SettingsRead {
                    settings: Settings::new_installation(),
                    ..Default::default()
                };
            }
            Err(e) => {
                let (unreadable, kept) = (Some(e.to_string()), keep_aside(path));
                return SettingsRead { unreadable, kept, ..Default::default() };
            }
        };
        let saved = match ron::from_str::<std::collections::HashMap<String, String>>(&text) {
            Ok(mut kv) => kv.remove(key),
            Err(e) => {
                let (unreadable, kept) = (Some(e.to_string()), keep_aside(path));
                return SettingsRead { unreadable, kept, ..Default::default() };
            }
        };
        let Some(saved) = saved else { return SettingsRead::default() };
        match Settings::read_fields(&saved) {
            Ok((settings, unread)) if unread.is_empty() => {
                SettingsRead { settings, ..Default::default() }
            }
            Ok((settings, unread)) => {
                SettingsRead { settings, unread, unreadable: None, kept: keep_aside(path) }
            }
            Err(e) => {
                SettingsRead { unreadable: Some(e), kept: keep_aside(path), ..Default::default() }
            }
        }
    }

    /// The backends recorded as failing ([`Settings::graphics_failures`]),
    /// as Automatic passes them over: those this release of Moonglow
    /// recorded (another's are tried again: what failed may be mended).
    pub fn failed_backends(&self) -> Vec<mg_render::backend::Failed> {
        let release = mg_core::release::version();
        let ours = self.graphics_failures.iter().filter(|f| f.version == release);
        ours.filter_map(GraphicsFailure::failed).collect()
    }

    /// Drops the failures another release of Moonglow recorded, as
    /// Moonglow starts: how many.
    pub fn forget_other_releases_graphics_failures(&mut self) -> usize {
        let (before, release) = (self.graphics_failures.len(), mg_core::release::version());
        self.graphics_failures.retain(|f| f.version == release);
        before - self.graphics_failures.len()
    }

    /// Records a backend's failure, in place of one of the same GPU,
    /// driver and backend.
    pub fn record_graphics_failure(&mut self, failure: GraphicsFailure) {
        let key = failure.failed();
        self.graphics_failures.retain(|f| f.failed() != key);
        self.graphics_failures.push(failure);
    }

    /// Hides the lit check's notice on a GPU, driver and backend
    /// ([`Settings::graphics_notices_hidden`]), in place of one of the same.
    pub fn hide_graphics_notice(&mut self, hidden: GraphicsFailure) {
        let key = hidden.failed();
        self.graphics_notices_hidden.retain(|f| f.failed() != key);
        self.graphics_notices_hidden.push(hidden);
    }

    /// Whether the lit check's notice is hidden on `info`'s GPU, driver and
    /// backend.
    pub fn graphics_notice_hidden(&self, info: &wgpu::AdapterInfo) -> bool {
        let here = mg_render::backend::Failed::of(info);
        self.graphics_notices_hidden.iter().any(|f| f.failed().as_ref() == Some(&here))
    }

    /// The Shaders switch: the game's own shaders draw the 3D views.
    pub fn game_shaders(&self) -> bool {
        self.game_shaders.unwrap_or(GAME_SHADERS_BY_DEFAULT)
    }

    /// Whether Test Module starts a Steam copy of the game through Steam,
    /// so that it loads the Workshop items subscribed to: where Moonglow
    /// reads them too (Read Steam Workshop content), and only there, so
    /// that the test and Moonglow's views show the same content (the
    /// owner's ruling of 2026-11-22; a separate option, on by default,
    /// had the test load what the views left out).
    pub fn test_through_steam(&self) -> bool {
        self.read_workshop
    }

    /// The model viewer's Shadow switch ([`Settings::model_shadows`]).
    pub fn model_shadows(&self) -> bool {
        self.model_shadows.unwrap_or(true)
    }

    /// Puts a module at the top of the recent list.
    pub fn remember(&mut self, path: &Path) {
        self.remember_at(path, mg_core::time::unix_now());
    }

    /// Puts a module at the top of the recent list after it was saved:
    /// "last opened" means opened, so a time already kept stays, and a
    /// module the list did not have yet (a first save) gets the time now.
    pub fn remember_saved(&mut self, path: &Path) {
        let kept = self.recent_opened.get(path).copied();
        self.remember_at(path, kept.unwrap_or_else(mg_core::time::unix_now));
    }

    fn remember_at(&mut self, path: &Path, time: u64) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_path_buf());
        self.recent.truncate(RECENT_MAX);
        self.recent_opened.insert(path.to_path_buf(), time);
        let list = &self.recent;
        self.recent_opened.retain(|p, _| list.contains(p));
    }

    /// Notes `area` as the one opened last in the module at `module`.
    pub fn remember_area(&mut self, module: &Path, area: &str) {
        if self.last_area(module) == Some(area) {
            return;
        }
        let at = self.recent_areas.iter().position(|(m, _)| m == module);
        let mut areas = at.map(|at| self.recent_areas.remove(at).1).unwrap_or_default();
        areas.retain(|a| a != area);
        areas.insert(0, area.to_owned());
        areas.truncate(RECENT_AREAS_MAX);
        self.recent_areas.insert(0, (module.to_path_buf(), areas));
        self.recent_areas.truncate(LAST_AREAS_MAX);
        self.last_areas.retain(|(m, _)| m != module);
        self.last_areas.insert(0, (module.to_path_buf(), area.to_owned()));
        self.last_areas.truncate(LAST_AREAS_MAX);
    }

    /// Takes a module off the recent list, with what was kept beside it:
    /// when it was opened and its areas opened lately. Its files stay, and
    /// opening or saving it again puts it back.
    pub fn forget(&mut self, module: &Path) {
        self.recent.retain(|p| p != module);
        self.recent_opened.remove(module);
        self.recent_areas.retain(|(m, _)| m != module);
        self.last_areas.retain(|(m, _)| m != module);
    }

    /// Notes `folder` as what the hak at `hak` was built from.
    pub fn remember_hak_folder(&mut self, hak: &Path, folder: &Path) {
        self.hak_folders.retain(|(h, _)| h != hak);
        self.hak_folders.insert(0, (hak.to_path_buf(), folder.to_path_buf()));
        self.hak_folders.truncate(LAST_AREAS_MAX);
    }

    /// The folder the hak at `hak` was built from.
    pub fn hak_folder(&self, hak: &Path) -> Option<&Path> {
        self.hak_folders.iter().find(|(h, _)| h == hak).map(|(_, f)| f.as_path())
    }

    /// The areas opened lately in the module at `module`, most recent
    /// first.
    pub fn recent_areas(&self, module: &Path) -> &[String] {
        self.recent_areas.iter().find(|(m, _)| m == module).map_or(&[], |(_, a)| a.as_slice())
    }

    /// The area opened last in the module at `module`.
    pub fn last_area(&self, module: &Path) -> Option<&str> {
        self.last_areas.iter().find(|(m, _)| m == module).map(|(_, a)| a.as_str())
    }

    /// The game install these settings choose: the configured folders, or
    /// what is detected. A folder kept with a leading `~` (typed so before
    /// Options expanded it) is the home folder's.
    pub fn install(&self) -> Option<GameInstall> {
        let detected = GameInstall::detect();
        let root = match &self.game_root {
            Some(r) => expand_home(r),
            None => detected.as_ref()?.root.clone(),
        };
        let user_dir = (self.user_dir_this_run.clone())
            .or_else(|| self.user_dir.as_deref().map(expand_home))
            .or_else(|| detected.and_then(|d| d.user_dir));
        // The game's own text (names and descriptions by StrRef, the
        // rules' names) in the language edited, where the install has it:
        // its talk table and the rest of its `lang/` folder. Else English.
        let code = mg_core::Language(self.edit_language.unwrap_or(0))
            .short_code()
            .filter(|c| root.join("lang").join(c).join("data/dialog.tlk").is_file())
            .unwrap_or("en");
        let mut install = GameInstall::new(root, user_dir, code);
        install.workshop = self.read_workshop;
        install.userpatch = self.read_userpatch;
        install.aliases = !self.no_nwn_aliases;
        Some(install)
    }
}

/// A folder typed with a leading `~` (`~/.local/share/Neverwinter
/// Nights`, as a shell takes it): the home folder's. Others as they are.
/// (A builder's report: kept as typed, every hak was "not found".)
pub fn expand_home(path: &Path) -> PathBuf {
    let home =
        || std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
    match path.strip_prefix("~") {
        Ok(rest) => home().map_or_else(|| path.to_path_buf(), |h| h.join(rest)),
        Err(_) => path.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shell's migration drops the resource browser's window place and
    /// size (kind `resources`: the Left Dock's panel now), keeps every
    /// other, and run again changes nothing more.
    #[test]
    fn shell_migrate_drops_the_browser_s_window_once() {
        let mut s = Settings {
            window_places: vec![
                ("resources".into(), "split below 330".into()),
                ("script".into(), "middle".into()),
                ("palette".into(), "split left 300".into()),
            ],
            window_sizes: vec![("resources".into(), [920, 700]), ("dialog".into(), [900, 680])],
            hide_tree: true,
            ..Default::default()
        };
        let mut want = s.clone();
        // (The palettes' own place goes too, since M3 T5.)
        want.window_places = vec![("script".into(), "middle".into())];
        want.window_sizes.remove(0);
        s.shell_migrate();
        assert_eq!(s, want);
        s.shell_migrate();
        assert_eq!(s, want, "run again: nothing more");
        let mut new = Settings::default();
        new.shell_migrate();
        assert_eq!(new, Settings::default());
    }

    /// The area header's Alignment guides: on in a settings file from
    /// before the switch (no field), in RON and JSON; turned off, kept and
    /// read back with nothing unread.
    #[test]
    fn alignment_guides_read_on_from_an_old_file_and_off_back() {
        let old: Settings = ron::from_str("(light_theme:true)").unwrap();
        assert!(!old.no_alignment_guides);
        let old: Settings = serde_json::from_str(r#"{"light_theme":true}"#).unwrap();
        assert!(!old.no_alignment_guides);
        let off = Settings { no_alignment_guides: true, ..Default::default() };
        let text = off.saved_text();
        assert!(text.contains("no_alignment_guides:true"), "{text}");
        assert_eq!(Settings::read_fields(&text).unwrap(), (off.clone(), Vec::new()));
        let json = serde_json::to_string(&off).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), off);
    }

    /// An older Moonglow's snapping, one value each with `None` for off:
    /// a value saved is on at it, `None` off at the default value, a
    /// field not saved leaves the default. Written back, only the new
    /// form, which reads the same.
    #[test]
    fn the_old_snapping_reads_as_a_value_and_an_on_flag() {
        let cases = [
            ("(snap_grid:Some(25),snap_angle:None)", (25, true, Snapping::ANGLE, false)),
            ("(snap_grid:None,snap_angle:Some(45))", (Snapping::GRID, false, 45, true)),
            ("(snap_angle:Some(30))", (Snapping::GRID, false, 30, true)),
            ("()", (Snapping::GRID, false, Snapping::ANGLE, false)),
        ];
        for (old, want) in cases {
            let (read, unread) = Settings::read_fields(old).expect("an older file reads");
            assert!(unread.is_empty(), "{old}: {unread:?}");
            let s = read.snapping;
            assert_eq!((s.grid, s.grid_on, s.angle, s.angle_on), want, "{old}");
            assert_eq!((read.snap_grid, read.snap_angle), (None, None), "{old}: taken");
            let saved = read.saved_text();
            assert!(!saved.contains("snap_grid") && !saved.contains("snap_angle"), "{saved}");
            let (back, _) = Settings::read_fields(&saved).unwrap();
            assert_eq!(back, read, "{old}: written and read back");
        }
        // (Field by field too, with a field this version can't read.)
        let (read, unread) = Settings::read_fields("(snap_grid:Some(50),ui_scale:\"x\")").unwrap();
        assert_eq!(unread.len(), 1, "{unread:?}");
        assert_eq!((read.snapping.grid, read.snapping.grid_on), (50, true));
    }

    /// List areas and blueprints by name, split in two (GitHub issue 61): a
    /// file saved before keeps what it asked for, both by name or both by
    /// ResRef; one saved after reads each as saved.
    #[test]
    fn the_old_names_option_carries_over_to_both() {
        let cases = [
            ("(area_names:true)", (true, true)),
            ("(area_names:false)", (false, false)),
            ("()", (false, false)),
            ("(area_names:true,blueprint_names:Some(false))", (true, false)),
            ("(area_names:false,blueprint_names:Some(true))", (false, true)),
        ];
        for (saved, want) in cases {
            let (read, unread) = Settings::read_fields(saved).expect("reads");
            assert!(unread.is_empty(), "{saved}: {unread:?}");
            assert_eq!((read.area_names, read.blueprints_by_name()), want, "{saved}");
            let (back, _) = Settings::read_fields(&read.saved_text()).unwrap();
            assert_eq!(back, read, "{saved}: written and read back");
        }
    }

    /// Legacy Tile Properties window placement and size: read from an older
    /// file without error and dropped, leaving the other entries intact.
    /// Idempotent when run again.
    #[test]
    fn shell_migrate_drops_tile_properties_window_once() {
        let old = r#"(window_places:[("tile-properties","split right 316"),("script","middle")],window_sizes:[("tile-properties",(560,640)),("dialog",(900,680))])"#;
        let mut read: Settings = ron::from_str(old).expect("an older file reads");
        read.shell_migrate();
        assert_eq!(read.window_places, [("script".to_string(), "middle".to_string())]);
        assert_eq!(read.window_sizes, [("dialog".to_string(), [900, 680])]);
        let once = read.clone();
        read.shell_migrate();
        assert_eq!(read, once, "run again: nothing more");
    }

    /// Legacy palette places before the Right Dock: drops legacy `"palette"`
    /// entries and `"palettes"` dock places while keeping other places,
    /// sizes, and `hide_palettes`. Idempotent when run again.
    #[test]
    fn shell_migrate_drops_the_palettes_places_once() {
        let mut s = Settings {
            window_places: vec![
                ("palette".into(), "split left 300".into()),
                ("factions".into(), "palettes".into()),
                ("manual".into(), "split below 330".into()),
                ("journal".into(), "palettes".into()),
                ("script".into(), "window".into()),
            ],
            window_sizes: vec![("palette".into(), [400, 700]), ("factions".into(), [900, 680])],
            hide_palettes: true,
            ..Default::default()
        };
        let mut want = s.clone();
        want.window_places =
            vec![("manual".into(), "split below 330".into()), ("script".into(), "window".into())];
        want.window_sizes = vec![("factions".into(), [900, 680])];
        s.shell_migrate();
        assert_eq!(s, want);
        assert!(s.hide_palettes, "the Right Dock folded, as the palettes were");
        s.shell_migrate();
        assert_eq!(s, want, "run again: nothing more");
        // (Read from an older file's text, the same.)
        let old = r#"(window_places:[("palette","split left 300"),("factions","palettes")],hide_palettes:true)"#;
        let mut read: Settings = ron::from_str(old).unwrap();
        read.shell_migrate();
        assert!(read.window_places.is_empty() && read.hide_palettes);
    }

    /// A leading `~` is the home folder; `~name` and a `~` further in are
    /// left as they are.
    #[test]
    fn a_folder_typed_with_a_tilde_is_the_home_folder_s() {
        let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
        let Some(home) = home.map(PathBuf::from) else { return };
        let nwn = Path::new("~").join(".local").join("share").join("Neverwinter Nights");
        assert_eq!(expand_home(&nwn), home.join(".local/share/Neverwinter Nights"));
        assert_eq!(expand_home(Path::new("~")), home);
        for kept in ["~other/nwn", "/games/~nwn", "relative"] {
            assert_eq!(expand_home(Path::new(kept)), PathBuf::from(kept));
        }
        let s = Settings { user_dir: Some(nwn), ..Default::default() };
        let user = s.install().and_then(|i| i.user_dir);
        assert!(user.as_ref().is_none_or(|u| u.starts_with(&home)), "{user:?}");
    }

    /// Workshop items and userpatch.ini's haks are not read unless asked
    /// for, as in Aurora (builders' asks); settings saved when the
    /// Workshop was read by default (`no_workshop: false`) don't read it.
    /// The area view's shadows by default (and for settings saved before
    /// they were): all three kinds on; each kept as chosen.
    #[test]
    fn the_shadow_kinds_default_and_are_kept() {
        let old: Settings = serde_json::from_str(r#"{"no_shadows":false}"#).unwrap();
        assert!(!old.no_shadows && !old.no_creature_shadows && !old.no_light_shadows);
        // (Fast, the shadow map, unless High is chosen.)
        assert_eq!(old.shadow_quality, ShadowQuality::Fast);
        let chosen = Settings {
            no_shadows: true,
            no_creature_shadows: true,
            no_light_shadows: true,
            shadow_quality: ShadowQuality::High,
            ..Settings::default()
        };
        let back: Settings =
            serde_json::from_str(&serde_json::to_string(&chosen).unwrap()).unwrap();
        assert!(back.no_shadows && back.no_creature_shadows && back.no_light_shadows);
        assert_eq!(back.shadow_quality, ShadowQuality::High);
    }

    /// The area header's kept choices: walkmeshes, grid, fog and the
    /// Shadows toggle's memory read their defaults from an older file and
    /// come back as saved.
    #[test]
    fn the_area_header_s_view_choices_are_kept() {
        let d = Settings::default();
        assert!(!d.area_ground_walkmesh && !d.area_object_walkmesh && !d.area_fog);
        assert!(!d.no_area_grid, "the grid is on by default");
        assert_eq!(d.grid_squares, None, "and not subdivided");
        assert_eq!((d.walkmesh_choice, d.shadows_before), (None, None));
        let old: Settings = serde_json::from_str(r#"{"no_grass":true}"#).unwrap();
        assert!(old.no_grass);
        assert!(!old.area_ground_walkmesh && !old.area_object_walkmesh && !old.area_fog);
        assert!(!old.no_area_grid);
        assert_eq!(old.grid_squares, None);
        // (A file from before Subdivide, written in the RON a window saves.)
        let ron_old: Settings = ron::from_str("(no_grass:true,no_area_grid:false)").unwrap();
        assert!(!ron_old.no_area_grid && ron_old.grid_squares.is_none());
        assert_eq!((old.walkmesh_choice, old.shadows_before), (None, None));
        let set = Settings {
            area_ground_walkmesh: true,
            area_object_walkmesh: true,
            walkmesh_choice: Some([false, true]),
            no_area_grid: true,
            grid_squares: Some(4),
            area_fog: true,
            shadows_before: Some([true, false, true]),
            ..Settings::default()
        };
        let json: Settings = serde_json::from_str(&serde_json::to_string(&set).unwrap()).unwrap();
        assert_eq!(json, set);
        let ron: Settings = ron::from_str(&set.saved_text()).unwrap();
        assert_eq!(ron, set);
    }

    /// The area view's Sky: on by default and for settings saved before
    /// it was; off, kept.
    #[test]
    fn the_sky_is_on_by_default_and_off_is_kept() {
        assert!(!Settings::default().no_sky);
        let old: Settings = serde_json::from_str(r#"{"tile_border":true}"#).unwrap();
        assert!(!old.no_sky);
        let off = Settings { no_sky: true, ..Settings::default() };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&off).unwrap()).unwrap();
        assert!(back.no_sky);
    }

    /// The area view's Tile Border: off by default and for settings saved
    /// before it was; on, kept.
    #[test]
    fn the_tile_border_is_off_by_default_and_kept() {
        assert!(!Settings::default().tile_border);
        let old: Settings = serde_json::from_str(r#"{"no_grass":true}"#).unwrap();
        assert!(!old.tile_border);
        let on = Settings { tile_border: true, ..Settings::default() };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&on).unwrap()).unwrap();
        assert!(back.tile_border);
    }

    /// The area view's Player's Light: off by default and for settings
    /// saved before it was (and not written while off); on, kept.
    #[test]
    fn the_player_s_light_is_off_by_default_and_kept() {
        assert!(!Settings::default().player_light);
        let old: Settings = serde_json::from_str(r#"{"no_grass":true}"#).unwrap();
        assert!(!old.player_light);
        assert!(!serde_json::to_string(&Settings::default()).unwrap().contains("player_light"));
        let on = Settings { player_light: true, ..Settings::default() };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&on).unwrap()).unwrap();
        assert!(back.player_light);
        let back = Settings::read_fields(&on.saved_text()).expect("it reads").0;
        assert!(back.player_light);
    }

    /// Smooth scrolling: on by default and for settings saved before it
    /// was an option (5.2.0); off, kept, in RON and JSON. And the
    /// interface sizes 250% and 300% (5.2.0) are kept as chosen.
    #[test]
    fn smooth_scrolling_is_on_by_default_and_off_is_kept() {
        assert!(!Settings::default().no_smooth_scrolling);
        let old: Settings = ron::from_str("(light_theme:true,ui_scale:Some(150))").unwrap();
        assert!(!old.no_smooth_scrolling && old.light_theme, "an older file scrolls smoothly");
        let old: Settings = serde_json::from_str(r#"{"no_grass":true}"#).unwrap();
        assert!(!old.no_smooth_scrolling);
        for scale in [250, 300] {
            let s =
                Settings { no_smooth_scrolling: true, ui_scale: Some(scale), ..Default::default() };
            let text = s.saved_text();
            assert_eq!(ron::from_str::<Settings>(&text).unwrap(), s, "{text}");
            assert_eq!(Settings::read_fields(&text).unwrap(), (s.clone(), Vec::new()));
            let json = serde_json::to_string(&s).unwrap();
            assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
        }
    }

    /// Colored icons: off by default and for settings saved before it was
    /// an option (5.2.0); on, kept, in RON and JSON.
    #[test]
    fn colored_icons_are_off_by_default_and_on_is_kept() {
        assert!(!Settings::default().colored_icons);
        let old: Settings = ron::from_str("(light_theme:true,ui_scale:Some(150))").unwrap();
        assert!(!old.colored_icons && old.light_theme, "an older file's icons are gray");
        let s = Settings { colored_icons: true, light_theme: true, ..Default::default() };
        let text = s.saved_text();
        assert!(text.contains("colored_icons:true"), "{text}");
        assert_eq!(ron::from_str::<Settings>(&text).unwrap(), s, "{text}");
        assert_eq!(Settings::read_fields(&text).unwrap(), (s.clone(), Vec::new()));
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
    }

    /// The largest textures are as they are unless a limit is chosen, and
    /// a limit chosen is kept.
    #[test]
    fn the_texture_limit_is_none_until_chosen_and_kept() {
        let old: Settings = serde_json::from_str(r#"{"no_shadows":false}"#).unwrap();
        assert_eq!(old.texture_limit, None);
        assert_eq!(old.area_resolution, None, "every pixel unless chosen");
        assert_eq!(old.anti_aliasing, None, "four samples unless chosen");
        let chosen = Settings {
            texture_limit: Some(512),
            area_resolution: Some(50),
            anti_aliasing: Some(1),
            ..Settings::default()
        };
        let back: Settings =
            serde_json::from_str(&serde_json::to_string(&chosen).unwrap()).unwrap();
        assert_eq!((back.texture_limit, back.area_resolution), (Some(512), Some(50)));
        assert_eq!(back.anti_aliasing, Some(1));
        // Animations hold still behind other windows unless kept going.
        assert!(!old.animate_unfocused);
        // A middle drag turns the area view unless asked to move it.
        assert!(!old.middle_drag_moves);
        let kept = Settings { animate_unfocused: true, ..Settings::default() };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
        assert!(back.animate_unfocused);
    }

    /// Closing a window cancels its changes: off by default and for
    /// settings saved before it was; on, kept.
    #[test]
    fn closing_a_window_cancels_is_off_by_default_and_kept() {
        assert!(!Settings::default().close_cancels);
        let old: Settings = serde_json::from_str(r#"{"properties_own_windows":true}"#).unwrap();
        assert!(!old.close_cancels);
        let on = Settings { close_cancels: true, ..Settings::default() };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&on).unwrap()).unwrap();
        assert!(back.close_cancels);
    }

    /// Open a new blueprint's Properties: off by default and for settings
    /// saved before it was; on, kept.
    #[test]
    fn opening_a_new_blueprint_is_off_by_default_and_kept() {
        assert!(!Settings::default().open_new_blueprints);
        let old: Settings = serde_json::from_str(r#"{"close_cancels":true}"#).unwrap();
        assert!(!old.open_new_blueprints);
        let on = Settings { open_new_blueprints: true, ..Settings::default() };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&on).unwrap()).unwrap();
        assert!(back.open_new_blueprints);
    }

    /// A 5.0.0 file with `test_without_steam` either way, and Read Steam
    /// Workshop content either way, reads without an error, nothing
    /// unread or kept aside, and is written back without the field: a
    /// builder who reads the Workshop keeps tests through Steam, one who
    /// doesn't (the default) gets them without Steam, whatever the old
    /// field said (the owner's ruling of 2026-11-22).
    #[test]
    fn an_old_file_with_test_without_steam_reads_and_tests_follow_the_workshop() {
        let tip = include_str!("../tests/fixtures/settings-tip-icons-only-false.ron").trim_end();
        assert!(tip.contains("test_without_steam:false,") && tip.contains("read_workshop:false,"));
        let dir = mg_testkit::scratch_dir("settings-old-test-without-steam");
        let key = "moonglow-settings";
        for without in [false, true] {
            for workshop in [false, true] {
                let text = tip
                    .replace("test_without_steam:false,", &format!("test_without_steam:{without},"))
                    .replace("read_workshop:false,", &format!("read_workshop:{workshop},"));
                let (read, unread) = Settings::read_fields(&text).expect("it reads");
                assert!(unread.is_empty(), "{unread:?}");
                assert_eq!(read.read_workshop, workshop, "the Workshop as it was");
                assert_eq!(read.test_through_steam(), workshop, "{without} {workshop}");
                assert!(!read.saved_text().contains("test_without_steam"), "written without it");
                let path = dir.join(format!("app-{without}-{workshop}.ron"));
                let kv = std::collections::HashMap::from([(key.to_string(), text.clone())]);
                std::fs::write(&path, ron::to_string(&kv).unwrap()).unwrap();
                let r = Settings::read_eframe(&path, key);
                assert!(r.unread.is_empty() && r.problem().is_none(), "{:?}", r.problem());
                assert_eq!(r.kept, None, "nothing kept aside");
                assert_eq!(r.settings, read);
                let json =
                    format!("{{\"test_without_steam\":{without},\"read_workshop\":{workshop}}}");
                let from_json: Settings = serde_json::from_str(&json).unwrap();
                assert_eq!(from_json.test_through_steam(), workshop, "{json}");
            }
        }
        // Never touched: no Steam for a test.
        assert!(!Settings::default().test_through_steam());
    }

    #[test]
    fn workshop_and_userpatch_are_off_until_asked_for() {
        let s = Settings::default();
        assert!(!s.read_workshop && !s.read_userpatch);
        let old: Settings = serde_json::from_str(r#"{"no_workshop":false}"#).unwrap();
        assert!(!old.read_workshop);
    }

    /// The game's text is read in the language edited, where the install
    /// has that language.
    #[test]
    fn the_install_s_language_is_the_one_edited() {
        let Some(root) = mg_testkit::nwn_root() else {
            eprintln!("skipped: no game install");
            return;
        };
        let language = |edit: Option<u32>| {
            let s = Settings {
                game_root: Some(root.clone()),
                edit_language: edit,
                ..Default::default()
            };
            s.install().unwrap().language
        };
        assert_eq!(language(None), "en");
        // (A language the game has no folder for.)
        assert_eq!(language(Some(131)), "en");
        // A description named by StrRef reads in the language then (the
        // drow's, string 64101), and the language's own archives
        // (`lang/<code>/data/nwn_base_loc.key`: its voices and
        // conversations) are read: each of the EE's languages installed.
        let game = |edit: Option<u32>| {
            let s = Settings {
                game_root: Some(root.clone()),
                edit_language: edit,
                ..Default::default()
            };
            mg_rules::GameData::open(&s.install().unwrap()).unwrap()
        };
        let english = game(None).string(mg_core::StrRef(64101)).unwrap();
        assert!(english.contains("drow"), "{english}");
        let mut seen = 0;
        for id in 1..=5 {
            let code = mg_core::Language(id).short_code().unwrap();
            if !root.join("lang").join(code).join("data/dialog.tlk").is_file() {
                continue;
            }
            seen += 1;
            assert_eq!(language(Some(id)), code);
            let game = game(Some(id));
            let text = game.string(mg_core::StrRef(64101)).unwrap();
            assert_ne!(english, text, "{code}: another language's text");
            let localized = game.resman.layers().iter().any(|l| l.label == "key:nwn_base_loc");
            let lang_key = root.join("lang").join(code).join("data/nwn_base_loc.key");
            assert_eq!(localized, lang_key.is_file(), "{code}: its own archives");
        }
        eprintln!("{seen} languages besides English");
    }

    /// `moonglow --user-dir DIR` chooses this run's user folder, over the
    /// one Options names, and is not saved with the settings.
    #[test]
    fn the_run_s_user_folder_is_chosen_and_not_saved() {
        let Some(root) = mg_testkit::nwn_root() else {
            eprintln!("skipped: no game install");
            return;
        };
        let dir = mg_testkit::test_output();
        let s = Settings {
            game_root: Some(root),
            user_dir: Some(dir.join("options-folder")),
            user_dir_this_run: Some(dir.clone()),
            ..Default::default()
        };
        assert_eq!(s.install().unwrap().user_dir, Some(dir));
        let saved = serde_json::to_string(&s).unwrap();
        assert!(!saved.contains("user_dir_this_run"), "{saved}");
        let back: Settings = serde_json::from_str(&saved).unwrap();
        assert_eq!(back.user_dir_this_run, None);
        assert_eq!(back.user_dir, s.user_dir);
    }

    /// The graphics backend is read from eframe's file before the window
    /// opens: kept as eframe keeps the settings (RON text under a key of
    /// a RON map), Automatic where it isn't there or can't be read, and a
    /// name this version doesn't know is Automatic, the rest kept.
    #[test]
    fn the_graphics_backend_is_read_from_eframes_file() {
        let dir = mg_testkit::scratch_dir("settings-eframe-file");
        let path = dir.join("app.ron");
        let key = "moonglow-settings";
        let write = |settings: &str| {
            let kv = std::collections::HashMap::from([
                ("egui".to_string(), "(options:())".to_string()),
                (key.to_string(), settings.to_string()),
            ]);
            let pretty = ron::ser::PrettyConfig::default();
            std::fs::write(&path, ron::ser::to_string_pretty(&kv, pretty).unwrap()).unwrap();
        };
        let s = Settings {
            graphics_backend: GraphicsBackend::Direct3d12,
            light_theme: true,
            ..Default::default()
        };
        write(&ron::to_string(&s).unwrap());
        assert_eq!(Settings::read_eframe_file(&path, key), Some(s));
        assert_eq!(Settings::read_eframe_file(&path, "other"), None);
        assert_eq!(Settings::read_eframe_file(&dir.join("none.ron"), key), None);
        write("(graphics_backend:WebGpu,light_theme:true)");
        let newer = Settings::read_eframe_file(&path, key).unwrap();
        assert_eq!((newer.graphics_backend, newer.light_theme), (GraphicsBackend::Automatic, true));
        let json: Settings = serde_json::from_str(r#"{"graphics_backend":"WebGpu"}"#).unwrap();
        assert_eq!(json.graphics_backend, GraphicsBackend::Automatic);
        let json: Settings = serde_json::from_str(r#"{"graphics_backend":"Metal"}"#).unwrap();
        assert_eq!(json.graphics_backend, GraphicsBackend::Metal);
        // (OpenGL, no longer offered, reads as Automatic.)
        let gl: Settings = serde_json::from_str(r#"{"graphics_backend":"OpenGl"}"#).unwrap();
        assert_eq!(gl.graphics_backend, GraphicsBackend::Automatic);
        write("(graphics_backend:");
        assert_eq!(Settings::read_eframe_file(&path, key), None);
        std::fs::write(&path, "not ron").unwrap();
        assert_eq!(Settings::read_eframe_file(&path, key), None);
    }

    /// A plain enum's name this version doesn't know (a newer Moonglow's
    /// settings read by an older one) is that setting's default, and every
    /// other setting is kept: the derived reading lost them all.
    #[test]
    fn a_name_this_version_does_not_know_is_the_default() {
        let read = |text: &str| ron::from_str::<Settings>(text).unwrap();
        let s = read("(shadow_quality:Ultra,light_theme:true)");
        assert_eq!((s.shadow_quality, s.light_theme), (ShadowQuality::Fast, true));
        let newer = "(export_existing:Merge,module_folders:Newest,talk_reuse:Guess,\
                     files_there:Rename,missing_feats:Wait,light_theme:true)";
        assert_eq!(read(newer), Settings { light_theme: true, ..Default::default() });
        // Each name it does know reads as before, and as it is written.
        let all = Settings {
            export_existing: ExistingArchive::Overwrite,
            module_folders: ModuleFolders::Module,
            talk_reuse: TalkReuse::File,
            files_there: FilesThere::Skip,
            missing_feats: MissingFeats::Refuse,
            shadow_quality: ShadowQuality::High,
            graphics_backend: GraphicsBackend::Metal,
            ..Default::default()
        };
        let text = ron::to_string(&all).unwrap();
        assert!(text.contains("shadow_quality:High") && text.contains("talk_reuse:File"), "{text}");
        assert_eq!(read(&text), all);
        let json = serde_json::to_string(&all).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), all);
        for (name, _) in ShadowQuality::NAMES.iter().chain(&[("Ultra", ShadowQuality::Fast)]) {
            let read: ShadowQuality = ron::from_str(name).unwrap();
            let known = ShadowQuality::NAMES.iter().find(|(n, _)| n == name);
            assert_eq!(read, known.map_or(ShadowQuality::Fast, |(_, v)| *v), "{name}");
        }
    }

    /// Settings of which one does not read (a number where this version
    /// keeps a switch, a list of another shape) are read field by field:
    /// the others are as saved, and the one is named. Text that is no
    /// settings at all is an error.
    #[test]
    fn settings_are_read_field_by_field_where_the_whole_does_not_read() {
        let saved = Settings {
            light_theme: true,
            recent: vec![PathBuf::from("/modules/a (1).mod"), PathBuf::from("b,c\"d.mod")],
            shadow_quality: ShadowQuality::High,
            script_style: ScriptStyle { font_size: 17, ..Default::default() },
            ..Default::default()
        };
        let text = ron::to_string(&saved).unwrap();
        assert_eq!(Settings::read_fields(&text), Ok((saved.clone(), Vec::new())));
        // One field of another type, one of another shape, one unknown.
        let odd = text
            .replacen("no_shadows:false", "no_shadows:3", 1)
            .replacen("last_areas:[]", "last_areas:[(1,2,3)]", 1)
            .replacen("(recent:", "(a_newer_setting:Some((1,\"x\")),recent:", 1);
        assert_ne!(odd, text);
        assert!(ron::from_str::<Settings>(&odd).is_err());
        let (read, unread) = Settings::read_fields(&odd).unwrap();
        assert_eq!(read, saved);
        assert_eq!(unread.len(), 2, "{unread:?}");
        assert!(unread[0].starts_with("last_areas (") || unread[1].starts_with("last_areas ("));
        assert!(unread.iter().any(|u| u.starts_with("no_shadows (")), "{unread:?}");
        // Cut short, or no RON.
        assert!(Settings::read_fields(&text[..text.len() / 2]).is_err());
        assert!(Settings::read_fields("not ron").is_err());
    }

    /// A setting written twice (a file changed by hand, a sync conflict)
    /// loses none of the others: the last copy is the one read.
    #[test]
    fn a_setting_written_twice_keeps_the_others() {
        let (read, _) =
            Settings::read_fields("(light_theme:false,light_theme:true,recent:[\"/a.mod\"])")
                .expect("it reads");
        assert!(read.light_theme);
        assert_eq!(read.recent, vec![PathBuf::from("/a.mod")]);
    }

    /// A new installation's settings differ from the defaults (an existing
    /// user's, before the shell) in the Bottom Dock closed and editors
    /// opening as tabs (M3's T10), and in having nothing of an older
    /// version to scale or take (its window sizes, M3's T11; its docks'
    /// sizes, T14).
    #[test]
    fn a_new_installation_differs_from_the_defaults_only_in_the_log_closed() {
        let new = Settings::new_installation();
        let old = Settings::default();
        assert!(new.hide_log && !old.hide_log);
        assert_eq!(
            (new.open_editors, old.open_editors),
            (OpenEditors::Tabs, OpenEditors::Floating)
        );
        // (And its window sizes, none yet, are the theme's: never scaled;
        // and it has no dock sizes of an older version to take.)
        assert!(new.window_sizes_scaled && !old.window_sizes_scaled);
        assert!(new.dock_sizes_taken && !old.dock_sizes_taken);
        let back = Settings {
            hide_log: false,
            open_editors: OpenEditors::Floating,
            window_sizes_scaled: false,
            dock_sizes_taken: false,
            ..new.clone()
        };
        assert_eq!(back, old);
        // (Each alone is a difference.)
        let untaken = Settings { dock_sizes_taken: false, ..new.clone() };
        assert_ne!(
            Settings { hide_log: false, window_sizes_scaled: false, ..untaken.clone() },
            old
        );
        assert_ne!(
            Settings {
                open_editors: OpenEditors::Floating,
                window_sizes_scaled: false,
                ..untaken.clone()
            },
            old
        );
        assert_ne!(
            Settings { hide_log: false, open_editors: OpenEditors::Floating, ..untaken },
            old
        );
        assert_ne!(Settings { dock_sizes_taken: true, ..back }, old);
    }

    /// The window sizes kept before the theme (a file without
    /// `window_sizes_scaled`, every Moonglow's to 4.1.0 and the branch's
    /// before it) are made as much taller as their kind's windows are now,
    /// once: a form's by `FORMS_TALLER`, a window of rows by
    /// `ROWS_TALLER`, the widths as they were, a kind with no window (an
    /// area) or one this version does not know as it was; marked, and run
    /// again nothing changes. A file with the marker, and a new
    /// installation, are never scaled.
    #[test]
    fn window_sizes_from_before_the_theme_are_scaled_once() {
        use crate::tabs::{FORMS_TALLER, ROWS_TALLER};
        let sizes = || {
            vec![
                ("creature".to_string(), [820, 640]),
                ("area-properties".to_string(), [760, 600]),
                ("script".to_string(), [1120, 700]),
                ("blueprint".to_string(), [800, 500]),
                ("area".to_string(), [900, 900]),
                ("frobnicate".to_string(), [300, 200]),
            ]
        };
        let old: Settings =
            ron::from_str(&format!("(window_sizes:{})", ron::to_string(&sizes()).unwrap()))
                .unwrap();
        assert!(!old.window_sizes_scaled, "a file without the marker");
        let mut s = old.clone();
        s.scale_window_sizes();
        let tall = |h: u32, by: f32| (h as f32 * by).round() as u32;
        let want = vec![
            ("creature".to_string(), [820, tall(640, FORMS_TALLER)]),
            ("area-properties".to_string(), [760, tall(600, FORMS_TALLER)]),
            ("script".to_string(), [1120, tall(700, ROWS_TALLER)]),
            ("blueprint".to_string(), [800, tall(500, FORMS_TALLER)]),
            ("area".to_string(), [900, 900]),
            ("frobnicate".to_string(), [300, 200]),
        ];
        assert_eq!(s.window_sizes, want);
        assert_eq!(s.window_sizes[0].1, [820, 792], "a creature's 640 by 26 / 21");
        assert!(s.window_sizes_scaled, "marked");
        assert_eq!(Settings { window_sizes: sizes(), ..s.clone() }, old_marked(&old));
        let once = s.clone();
        s.scale_window_sizes();
        assert_eq!(s, once, "never twice");
        // Written and read back: marked, not scaled again.
        let mut back: Settings = ron::from_str(&once.saved_text()).unwrap();
        back.scale_window_sizes();
        assert_eq!(back, once);
        // The branch's file before the marker (this version's text without
        // it): read whole, nothing unread, and scaled once.
        let text = once.saved_text();
        assert!(text.contains("window_sizes_scaled:true,"), "{text}");
        let before = text.replace("window_sizes_scaled:true,", "");
        let (mut read, unread) = Settings::read_fields(&before).unwrap();
        assert!(unread.is_empty() && !read.window_sizes_scaled, "{unread:?}");
        read.scale_window_sizes();
        assert!(read.window_sizes_scaled);
        // A file with the marker (this version's), and a new installation.
        let mut marked = Settings { window_sizes: sizes(), ..Settings::new_installation() };
        marked.scale_window_sizes();
        assert_eq!(marked.window_sizes, sizes());
        let mut marked = Settings { window_sizes_scaled: true, window_sizes: sizes(), ..old };
        marked.scale_window_sizes();
        assert_eq!(marked.window_sizes, sizes());
    }

    /// The marker goes into the file with the sizes it marks when the
    /// desktop app saves over a file another Moonglow wrote since it was
    /// read (`saved_over`, from the settings as they were read, before the
    /// migration): read back, nothing is scaled again, and the other's
    /// change is kept.
    #[test]
    fn the_marker_is_saved_with_the_sizes_over_another_s_file() {
        let mut file = Settings {
            window_sizes: vec![("script".to_string(), [1120, 700])],
            ..Default::default()
        }
        .saved_text();
        // (A file from before the marker.)
        file = file.replace("window_sizes_scaled:false,", "");
        assert!(!file.contains("window_sizes_scaled"), "{file}");
        let (as_read, unread) = Settings::read_fields(&file).unwrap();
        assert!(unread.is_empty());
        let mut now = as_read.clone();
        now.scale_window_sizes();
        assert_eq!(now.window_sizes, [("script".to_string(), [1120, 756])]);
        // A script's window resized since.
        now.window_sizes[0].1 = [1000, 760];
        // Another Moonglow's change, saved meanwhile.
        let theirs = Settings { light_theme: true, ..as_read.clone() }.saved_text();
        let text = now.saved_over(&as_read, &theirs);
        let (mut back, unread) = Settings::read_fields(&text).unwrap();
        assert!(unread.is_empty() && back.light_theme, "theirs kept: {text}");
        assert!(back.window_sizes_scaled, "the marker saved: {text}");
        back.scale_window_sizes();
        assert_eq!(back.window_sizes, [("script".to_string(), [1000, 760])], "not scaled again");
    }

    /// `old` with its marker set and nothing else changed.
    fn old_marked(old: &Settings) -> Settings {
        Settings { window_sizes_scaled: true, ..old.clone() }
    }

    /// Open editors as it is read: a settings file without it (every
    /// Moonglow's before T10) reads As Floating Windows; each value reads
    /// back as written, in RON and JSON; a value this version does not
    /// know (a newer Moonglow's) reads as the default, nothing else lost;
    /// no file at all, a new installation's As Tabs. And what this version
    /// writes reads in a Moonglow without the field (4.1.0 reads with
    /// `serde(default)` and no `deny_unknown_fields`): the field passed
    /// over, the rest kept.
    #[test]
    fn open_editors_reads_floating_without_the_field_and_each_value_back() {
        assert_eq!(Settings::default().open_editors, OpenEditors::Floating);
        let old: Settings = ron::from_str("(light_theme:true)").unwrap();
        assert_eq!(old.open_editors, OpenEditors::Floating);
        let old: Settings = serde_json::from_str(r#"{"light_theme":true}"#).unwrap();
        assert_eq!(old.open_editors, OpenEditors::Floating);
        for value in [OpenEditors::Tabs, OpenEditors::Floating] {
            let s = Settings { open_editors: value, light_theme: true, ..Default::default() };
            let text = s.saved_text();
            assert!(text.contains(&format!("open_editors:{value:?}")), "{text}");
            assert_eq!(ron::from_str::<Settings>(&text).unwrap(), s);
            assert_eq!(Settings::read_fields(&text).unwrap(), (s.clone(), Vec::new()));
            let json = serde_json::to_string(&s).unwrap();
            assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
            // (As a Moonglow without the field reads it.)
            #[derive(Deserialize, Default)]
            #[serde(default)]
            struct Older {
                light_theme: bool,
                hide_log: bool,
            }
            let older: Older = ron::from_str(&text).unwrap();
            assert!(older.light_theme && !older.hide_log, "{text}");
        }
        let newer = Settings::default()
            .saved_text()
            .replace("open_editors:Floating", "open_editors:Docked");
        let (read, unread) = Settings::read_fields(&newer).unwrap();
        assert_eq!((read.open_editors, unread), (OpenEditors::Floating, Vec::<String>::new()));
        let dir = mg_testkit::scratch_dir("settings-open-editors");
        let read = Settings::read_eframe(&dir.join("app.ron"), "moonglow-settings");
        assert_eq!(read.settings.open_editors, OpenEditors::Tabs, "no file");
    }

    /// The docks' layouts per kind (M4's U2): nothing written until one
    /// is chosen, so a file stays as it was; an older file reads with none;
    /// kept and read back in RON and JSON; a newer Moonglow's kind and
    /// panel names read here with nothing unread; and an older Moonglow
    /// (without the field) reads a file that has them.
    #[test]
    fn the_docks_layouts_per_kind_read_and_write_both_ways() {
        let plain = Settings::default();
        assert!(!plain.saved_text().contains("dock_layouts"), "{}", plain.saved_text());
        let (read, unread) = Settings::read_fields(&plain.saved_text()).unwrap();
        assert!(read.dock_layouts.is_empty() && unread.is_empty());
        let mut kept = Settings { light_theme: true, ..Default::default() };
        let script = DockLayout {
            fronts: vec!["Reference".into(), String::new()],
            shares: vec![1400, 600],
            bottom: Some("Compiler".into()),
            column: Some(420),
            folded: Some("Help".into()),
            wide_width: Some(600),
            window_width: Some(360),
            window_bottom: Some(220),
        };
        kept.dock_layouts.insert("script".into(), script);
        // (A newer one's kind, and a panel this version has no name for.)
        let newer = DockLayout { fronts: vec!["Checks".into()], ..Default::default() };
        kept.dock_layouts.insert("a-newer-editor".into(), newer);
        let text = kept.saved_text();
        assert!(text.contains("dock_layouts"), "{text}");
        assert_eq!(Settings::read_fields(&text).unwrap(), (kept.clone(), Vec::new()));
        let json = serde_json::to_string(&kept).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), kept);
        // (An empty layout writes none of its parts.)
        let bare = Settings {
            dock_layouts: [("hak".to_string(), DockLayout::default())].into(),
            ..Default::default()
        };
        assert!(bare.saved_text().contains("\"hak\":()"), "{}", bare.saved_text());
        // (As a Moonglow without the field reads it.)
        #[derive(Deserialize, Default)]
        #[serde(default)]
        struct Older {
            light_theme: bool,
            hide_log: bool,
        }
        let older: Older = ron::from_str(&text).unwrap();
        assert!(older.light_theme && !older.hide_log, "{text}");
        let older: Older = serde_json::from_str(&json).unwrap();
        assert!(older.light_theme);
        // (A layout with a part a newer one added reads, the part passed by.)
        let added = text.replace("bottom:Some(\"Compiler\")", "bottom:Some(\"Compiler\"),split:2");
        assert_ne!(added, text);
        assert_eq!(Settings::read_fields(&added).unwrap(), (kept, Vec::new()));
    }

    /// The settings 4.1.0 kept (before the shell's dock sizes), as RON and
    /// as JSON, read as the defaults with the log open, nothing unread and
    /// nothing put aside; a setting this version no longer has (or never
    /// had) reads the same, with no warning.
    #[test]
    fn settings_from_4_1_read_with_the_log_open_and_nothing_lost() {
        // (The fields the shell added since 4.1.0: whatever their values,
        // a 4.1.0 file has none of them.)
        const ADDED: [&str; 8] = [
            "left_dock_width",
            "right_dock_width",
            "bottom_dock_height",
            "right_dock_width_wide",
            "module_panel_height",
            "dock_sizes_taken",
            "open_editors",
            "window_sizes_scaled",
        ];
        let saved = Settings { light_theme: true, ..Default::default() };
        let mut ron_text = saved.saved_text();
        for field in ADDED {
            let at = ron_text.find(&format!("{field}:")).expect(field);
            let end = at + ron_text[at..].find(',').expect("a field after it") + 1;
            ron_text.replace_range(at..end, "");
        }
        let mut json: serde_json::Value = serde_json::to_value(&saved).unwrap();
        for field in ADDED {
            assert!(json.as_object_mut().unwrap().remove(field).is_some(), "{field}");
        }
        let dir = mg_testkit::scratch_dir("settings-from-4-1");
        let path = dir.join("app.ron");
        let key = "moonglow-settings";
        let retired = ron_text.replacen("(", "(a_retired_setting:true,", 1);
        for text in [&ron_text, &retired] {
            assert!(ADDED.iter().all(|f| !text.contains(f)), "{text}");
            let kv = std::collections::HashMap::from([(key.to_string(), text.clone())]);
            std::fs::write(&path, ron::to_string(&kv).unwrap()).unwrap();
            let read = Settings::read_eframe(&path, key);
            assert_eq!(read.settings, saved, "{text}");
            assert!(!read.settings.hide_log, "the log open");
            assert!(read.unread.is_empty() && read.problem().is_none(), "{read:?}");
            assert!(read.kept.is_none(), "nothing put aside");
            let copies: Vec<_> = (std::fs::read_dir(&dir).unwrap().flatten())
                .filter(|e| e.file_name().to_string_lossy().starts_with("app.ron.unreadable-"))
                .collect();
            assert!(copies.is_empty(), "no copy: {copies:?}");
        }
        let read: Settings = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(read, saved);
        json.as_object_mut().unwrap().insert("a_retired_setting".into(), true.into());
        assert_eq!(serde_json::from_value::<Settings>(json).unwrap(), saved);
    }

    /// Where the saved settings do not read, the file as it was is kept
    /// beside it before eframe saves over it, once, and the log is told;
    /// settings that read (and no file at all) keep nothing aside.
    #[test]
    fn a_settings_file_that_does_not_read_is_kept_aside() {
        let dir = mg_testkit::scratch_dir("settings-kept-aside");
        let path = dir.join("app.ron");
        let key = "moonglow-settings";
        let write = |settings: &str| {
            let kv = std::collections::HashMap::from([
                ("egui".to_string(), "(options:())".to_string()),
                (key.to_string(), settings.to_string()),
            ]);
            std::fs::write(&path, ron::to_string(&kv).unwrap()).unwrap();
        };
        let copies = || {
            let mut all: Vec<PathBuf> = (std::fs::read_dir(&dir).unwrap().flatten())
                .map(|e| e.path())
                .filter(|p| p != &path)
                .collect();
            all.sort();
            all
        };
        // No file: a new installation's, quietly; a file without the
        // settings: the defaults (an existing user's), quietly.
        let new = SettingsRead { settings: Settings::new_installation(), ..Default::default() };
        assert_eq!(Settings::read_eframe(&path, key), new);
        assert!(copies().is_empty());
        write("(light_theme:true)");
        assert_eq!(Settings::read_eframe(&path, "another-key"), SettingsRead::default());
        // Settings that read; a newer version's name among them too.
        write("(light_theme:true,shadow_quality:Ultra)");
        let read = Settings::read_eframe(&path, key);
        assert!(read.settings.light_theme && read.problem().is_none(), "{read:?}");
        assert!(copies().is_empty());
        // One that does not read: the rest, a copy, and a line for the log.
        write("(light_theme:true,no_shadows:3)");
        let as_it_was = std::fs::read(&path).unwrap();
        let read = Settings::read_eframe(&path, key);
        assert!(read.settings.light_theme && !read.settings.no_shadows);
        let kept = read.kept.clone().expect("kept aside");
        assert_eq!(copies(), std::slice::from_ref(&kept));
        assert!(kept.file_name().unwrap().to_string_lossy().starts_with("app.ron.unreadable-"));
        assert_eq!(std::fs::read(&kept).unwrap(), as_it_was);
        let said = read.problem().unwrap();
        assert!(said.starts_with("1 of the saved settings could not be read"), "{said}");
        assert!(said.contains("no_shadows (") && said.contains("app.ron.unreadable-"), "{said}");
        // Started again before anything was saved: the same copy.
        assert_eq!(Settings::read_eframe(&path, key).kept, Some(kept.clone()));
        assert_eq!(copies().len(), 1);
        // A file cut short: the defaults, and the file kept.
        std::fs::write(&path, &as_it_was[..as_it_was.len() / 2]).unwrap();
        let read = Settings::read_eframe(&path, key);
        assert_eq!(read.settings, Settings::default());
        let said = read.problem().unwrap();
        assert!(said.starts_with("The saved settings could not be read ("), "{said}");
        assert_eq!(copies().len(), 2);
        assert_eq!(std::fs::read(read.kept.unwrap()).unwrap(), as_it_was[..as_it_was.len() / 2]);
    }

    /// A window that took another window's change into the file keeps it
    /// there at its next saves, with nothing changed of its own (it wrote
    /// its own older value back, and the two windows swapped the setting
    /// every half minute). Review 5.16: SH1.
    #[test]
    fn a_change_merged_from_another_window_stays_at_the_next_saves() {
        let started = Settings { light_theme: false, ..Default::default() };
        let text = started.saved_text();
        // Both windows read the same file.
        let mut a = (started.clone(), (started.clone(), text.clone()));
        let mut b = (started.clone(), (started.clone(), text.clone()));
        let mut file = text;
        let save = |(now, saved): &mut (Settings, (Settings, String)), file: &mut String| {
            let written = now.text_to_save(saved, Some(file.as_str()));
            *saved = (now.clone(), written.clone());
            *file = written;
        };
        b.0.light_theme = true;
        save(&mut b, &mut file);
        for at in ["first", "second", "third"] {
            save(&mut a, &mut file);
            let read: Settings = ron::from_str(&file).unwrap();
            assert!(read.light_theme, "the other window's theme at this window's {at} save");
        }
        // And this window's own change still goes over it.
        a.0.no_grass = true;
        save(&mut a, &mut file);
        let read: Settings = ron::from_str(&file).unwrap();
        assert!(read.light_theme && read.no_grass);
        // With no file there, the settings as they are.
        assert_eq!(a.0.text_to_save(&a.1, None), a.0.saved_text());
    }

    /// An option another window saved shows here at once: each setting
    /// this window did not change is taken from the file, its own unsaved
    /// change stays and is still saved after, and what it took is not
    /// written back over the other window's. Review 5.16: SH1.
    #[test]
    fn another_window_s_option_is_taken_at_once() {
        let started = Settings { light_theme: false, no_grass: false, ..Default::default() };
        // The other window: the theme (an option), and its own layout
        // (the log hidden, a dock's width, a module opened), saved.
        let mut theirs = Settings { light_theme: true, ..started.clone() };
        theirs.hide_log = !started.hide_log;
        theirs.left_dock_width = Some(333);
        theirs.recent = vec![PathBuf::from("/modules/theirs.mod")];
        let there = theirs.saved_text();
        // This one: the grass, not saved yet, and a run's own setting.
        let mut mine = Settings { no_grass: true, ..started.clone() };
        mine.hidden_in_areas = vec!["Triggers".into()];
        let held = mine.taking(&started, &there).expect("the theme changes here");
        assert!(held.light_theme && held.no_grass, "theirs taken, mine kept");
        assert_eq!(held.hidden_in_areas, mine.hidden_in_areas, "this run's own stays");
        // (Its layout is not an option: this window keeps its own.)
        assert_eq!(held.hide_log, started.hide_log);
        assert_eq!((held.left_dock_width, held.recent.len()), (None, 0));
        let was = Settings::was_after_taking(&started, &mine, &held);
        assert!(was.light_theme, "what was taken is not this window's change");
        assert!(!was.no_grass, "the grass is still this window's change");
        // Its next save writes the grass and keeps the theme, and the other
        // window's layout as it is in the file.
        let written: Settings =
            ron::from_str(&held.text_to_save(&(was.clone(), String::new()), Some(&there))).unwrap();
        assert!(written.light_theme && written.no_grass);
        assert_eq!((written.hide_log, written.left_dock_width), (theirs.hide_log, Some(333)));
        // Nothing new there: nothing to take.
        assert_eq!(held.taking(&was, &there), None);
        assert_eq!(started.taking(&started, &started.saved_text()), None);
        // What is there does not read: nothing taken.
        assert_eq!(started.taking(&started, "(light_theme:tr"), None);
        // The same setting changed here too: this window's stays.
        let mut dark = started.clone();
        dark.light_theme = false;
        let was_light = Settings { light_theme: true, ..started.clone() };
        assert_eq!(dark.taking(&was_light, &there), None);
    }

    /// Two Moonglows share one settings file: a window saves the settings
    /// it changed since it last read or saved them, and leaves the others
    /// as the other window saved them (it wrote its own, older ones back
    /// over them all).
    #[test]
    fn a_window_saves_its_own_changes_over_another_window_s() {
        let started = Settings { light_theme: false, no_grass: false, ..Default::default() };
        // The other window: the theme, and a module opened.
        let mut theirs = started.clone();
        theirs.light_theme = true;
        theirs.recent = vec![PathBuf::from("/modules/theirs.mod")];
        let saved = theirs.saved_text();
        // This one: the grass, since it started.
        let mut mine = started.clone();
        mine.no_grass = true;
        let merged: Settings = ron::from_str(&mine.saved_over(&started, &saved)).unwrap();
        assert!(merged.light_theme && merged.no_grass, "both windows' changes");
        assert_eq!(merged.recent, theirs.recent);
        // The same setting changed in both: this window's, as it saves.
        mine.light_theme = false;
        let mut was = started.clone();
        was.light_theme = true;
        let merged: Settings = ron::from_str(&mine.saved_over(&was, &saved)).unwrap();
        assert!(!merged.light_theme);
        // Nothing changed here: the file as the other window left it. And
        // nothing changed there: this window's own.
        assert_eq!(started.saved_over(&started, &saved), saved);
        assert_eq!(mine.saved_over(&started, &started.saved_text()), mine.saved_text());
        // What is there does not read: this window's own.
        assert_eq!(mine.saved_over(&started, "(light_theme:tr"), mine.saved_text());
        // And the file's text is read from where eframe keeps it.
        let dir = mg_testkit::scratch_dir("settings-saved-over");
        let path = dir.join("app.ron");
        let kv = std::collections::HashMap::from([("k".to_string(), saved.clone())]);
        std::fs::write(&path, ron::to_string(&kv).unwrap()).unwrap();
        assert_eq!(Settings::text_in_eframe_file(&path, "k"), Some(saved));
        assert_eq!(Settings::text_in_eframe_file(&path, "other"), None);
        // The docks' layouts, written only where there are some: this
        // window untouched takes the other's script layout; the other's
        // Reset Layout (none left) is not undone by this window's
        // unchanged ones; this window's own change is its.
        let mut theirs = started.clone();
        theirs.dock_layouts.insert(
            "script".into(),
            DockLayout { fronts: vec!["Reference".into()], ..Default::default() },
        );
        let merged: Settings =
            ron::from_str(&started.saved_over(&started, &theirs.saved_text())).unwrap();
        assert_eq!(merged.dock_layouts, theirs.dock_layouts, "theirs taken");
        let reset = started.saved_text();
        let merged: Settings = ron::from_str(&theirs.saved_over(&theirs, &reset)).unwrap();
        assert!(merged.dock_layouts.is_empty(), "their reset kept: {:?}", merged.dock_layouts);
        let mut mine = started.clone();
        mine.dock_layouts.insert(
            "area".into(),
            DockLayout { fronts: vec!["Preview".into()], ..Default::default() },
        );
        let merged: Settings = ron::from_str(&mine.saved_over(&started, &reset)).unwrap();
        assert_eq!(merged.dock_layouts, mine.dock_layouts, "this window's own");
    }

    /// A backend's failure is kept by GPU, driver and backend (one in place
    /// of another of the same), and settings saved before there were any
    /// read as none; a backend this version doesn't know is passed over by
    /// nothing.
    #[test]
    fn graphics_failures_are_kept_by_gpu_driver_and_backend() {
        let mut info = wgpu::AdapterInfo::new(wgpu::DeviceType::DiscreteGpu, wgpu::Backend::Dx12);
        (info.vendor, info.device, info.name) = (0x1002, 0x67df, "Radeon RX 580".into());
        info.driver_info = "25.9.1".into();
        let mut s = Settings::default();
        s.record_graphics_failure(GraphicsFailure::of(&info, "the startup check"));
        s.record_graphics_failure(GraphicsFailure::of(&info, "the area view's watch"));
        assert_eq!(s.graphics_failures.len(), 1, "one of each");
        assert_eq!(s.graphics_failures[0].what, "the area view's watch");
        assert_eq!(s.graphics_failures[0].backend, "Direct3D 12");
        assert_eq!(s.failed_backends(), [mg_render::backend::Failed::of(&info)]);
        info.backend = wgpu::Backend::Vulkan;
        s.record_graphics_failure(GraphicsFailure::of(&info, "the startup check"));
        assert_eq!(s.failed_backends().len(), 2);
        let back: Settings = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.graphics_failures, s.graphics_failures);
        let older: Settings = ron::from_str("(light_theme:true)").unwrap();
        assert!(older.graphics_failures.is_empty());
        let unknown = GraphicsFailure { backend: "WebGPU 2".into(), ..Default::default() };
        assert_eq!(unknown.failed(), None);
    }

    /// A failure is this release's: one another release recorded (or one
    /// from before records said which) is passed over by nothing, and is
    /// dropped as Moonglow starts. The release that fixes what failed
    /// tries the backend again.
    #[test]
    fn another_release_s_graphics_failure_is_tried_again() {
        let mut info = wgpu::AdapterInfo::new(wgpu::DeviceType::DiscreteGpu, wgpu::Backend::Dx12);
        (info.vendor, info.device, info.name) = (0x1002, 0x67df, "Radeon RX 580".into());
        info.driver_info = "25.9.1".into();
        let ours = GraphicsFailure::of(&info, "the startup check");
        assert_eq!(ours.version, mg_core::release::version());
        info.backend = wgpu::Backend::Vulkan;
        let older = GraphicsFailure { version: "0.0.1".into(), ..GraphicsFailure::of(&info, "x") };
        let undated = GraphicsFailure { version: String::new(), ..older.clone() };
        let mut s = Settings {
            graphics_failures: vec![older, ours.clone(), undated],
            ..Default::default()
        };
        assert_eq!(s.failed_backends(), [ours.failed().unwrap()]);
        assert_eq!(s.forget_other_releases_graphics_failures(), 2);
        assert_eq!(s.graphics_failures, std::slice::from_ref(&ours));
        assert_eq!(s.forget_other_releases_graphics_failures(), 0);
        // (A record saved before the field reads as of no release.)
        let saved = "(graphics_failures:[(vendor:4098,device:26591,backend:\"Vulkan\")])";
        let before: Settings = ron::from_str(saved).unwrap();
        assert_eq!(before.graphics_failures.len(), 1);
        assert!(before.failed_backends().is_empty());
        // The startup check's marker: a record on a line, and nothing else.
        assert_eq!(GraphicsFailure::from_line(&ours.to_line()), Some(ours));
        assert_eq!(GraphicsFailure::from_line(""), None);
        assert_eq!(GraphicsFailure::from_line("(backend:\"WebGPU 2\")"), None);
        assert_eq!(GraphicsFailure::from_line(&"(".repeat(100_000)), None);
    }

    /// The lit check's notice is hidden on one GPU, driver and backend
    /// alone (once, however often it is hidden): another backend, or a
    /// driver update, shows it again; settings saved before read as none
    /// hidden.
    #[test]
    fn a_hidden_graphics_notice_is_kept_by_gpu_driver_and_backend() {
        let mut info = wgpu::AdapterInfo::new(wgpu::DeviceType::DiscreteGpu, wgpu::Backend::Vulkan);
        (info.vendor, info.device, info.name) = (0x1002, 0x67df, "Radeon RX 480 Graphics".into());
        info.driver_info = "25.9.1".into();
        let mut s = Settings::default();
        assert!(!s.graphics_notice_hidden(&info));
        s.hide_graphics_notice(GraphicsFailure::of(&info, "the lit check, the game's shaders"));
        s.hide_graphics_notice(GraphicsFailure::of(&info, "the lit check, the game's shaders"));
        assert_eq!(s.graphics_notices_hidden.len(), 1);
        assert!(s.graphics_notice_hidden(&info));
        assert!(s.graphics_failures.is_empty(), "Automatic passes over nothing");
        let back: Settings = ron::from_str(&ron::to_string(&s).unwrap()).unwrap();
        assert!(back.graphics_notice_hidden(&info));
        let mut dx12 = info.clone();
        dx12.backend = wgpu::Backend::Dx12;
        assert!(!s.graphics_notice_hidden(&dx12));
        info.driver_info = "26.1.1".into();
        assert!(!s.graphics_notice_hidden(&info), "a driver update shows it again");
        let older: Settings = ron::from_str("(light_theme:true)").unwrap();
        assert!(older.graphics_notices_hidden.is_empty());
    }

    /// Automatic and the backends the platform has.
    #[test]
    fn each_platform_offers_its_graphics_backends() {
        use GraphicsBackend::*;
        use mg_render::backend::Platform;
        assert_eq!(GraphicsBackend::offered(Platform::Windows), [Automatic, Vulkan, Direct3d12]);
        assert_eq!(GraphicsBackend::offered(Platform::Linux), [Automatic, Vulkan]);
        assert_eq!(GraphicsBackend::offered(Platform::MacOs), [Automatic, Metal]);
        let names: Vec<_> = [Automatic, Vulkan, Direct3d12, Metal].map(|b| b.name()).into();
        assert_eq!(names, ["Automatic", "Vulkan", "Direct3D 12", "Metal"]);
    }

    #[test]
    fn settings_saved_before_script_styles_still_load() {
        let s: Settings = serde_json::from_str(r#"{"recent":["a.mod"]}"#).unwrap();
        assert_eq!(s.script_style, ScriptStyle::default());
        let mut t = s;
        t.script_style.colors[3] = Some([1, 2, 3]);
        let back: Settings = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(back, t);
        // A style saved before the background, the indentation and the
        // live check were: theirs are the defaults (four spaces, the
        // theme's ground, checked as you type).
        let old = r#"{"script_style":{"font_size":15,"colors":[null,null,null,null,null,null,null,null]}}"#;
        let s: Settings = serde_json::from_str(old).unwrap();
        assert_eq!(s.script_style.font_size, 15);
        assert_eq!((s.script_style.indent_tabs, s.script_style.indent_width), (false, 4));
        assert_eq!(s.script_style.background, None);
        assert!(!s.no_live_check);
        let mut t = s;
        (t.script_style.background, t.script_style.indent_tabs) = (Some([9, 9, 9]), true);
        t.no_live_check = true;
        let back: Settings = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(back, t);
    }

    /// Hide rows with no model is on for settings saved before it was
    /// (and by default), not written while on, and kept off once turned
    /// off, across a write and a read.
    #[test]
    fn rows_without_model_are_hidden_unless_said() {
        let s: Settings = serde_json::from_str(r#"{"recent":["a.mod"]}"#).unwrap();
        assert!(!s.show_rows_without_model, "hidden for a file saved before");
        assert!(!Settings::default().show_rows_without_model, "hidden by default");
        let text = serde_json::to_string(&s).unwrap();
        assert!(!text.contains("show_rows_without_model"), "not written while hidden");
        let mut t = s;
        t.show_rows_without_model = true;
        let back: Settings = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert!(back.show_rows_without_model, "shown, as it was left");
        assert_eq!(back, t);
    }

    /// Each palette type's Filter is kept for the next start, written
    /// only where a type has one (a file saved before reads as none).
    #[test]
    fn the_palette_s_filter_is_kept_per_type() {
        let s: Settings = serde_json::from_str(r#"{"recent":["a.mod"]}"#).unwrap();
        assert!(s.palette_filter.is_empty());
        assert!(!serde_json::to_string(&s).unwrap().contains("palette_filter"));
        let mut t = s;
        t.palette_filter.insert("utp".into(), vec!["kind/Tables".into(), "size/Large".into()]);
        let back: Settings = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(back.palette_filter, t.palette_filter);
    }

    /// Each recent module keeps the time it was opened; the times of those
    /// the list let go are let go; a save keeps the time of a module the
    /// list has, and gives a first save the time now.
    #[test]
    fn recent_modules_keep_their_times_and_drop_those_of_the_forgotten() {
        let mut s = Settings::default();
        s.remember_at(Path::new("a.mod"), 100);
        assert_eq!(s.recent_opened[Path::new("a.mod")], 100);
        s.remember_at(Path::new("a.mod"), 200);
        assert_eq!(s.recent_opened[Path::new("a.mod")], 200);
        s.remember_saved(Path::new("a.mod"));
        assert_eq!(s.recent_opened[Path::new("a.mod")], 200, "a save is not an opening");
        s.remember_saved(Path::new("new.mod"));
        assert!(s.recent_opened[Path::new("new.mod")] > 200);
        for i in 0..RECENT_MAX {
            s.remember(Path::new(&format!("{i}.mod")));
        }
        assert_eq!(s.recent.len(), RECENT_MAX);
        assert_eq!(s.recent_opened.len(), RECENT_MAX, "{:?}", s.recent_opened);
        assert!(!s.recent_opened.contains_key(Path::new("a.mod")));
    }

    /// Settings written before the times read as they were (no times),
    /// and the times read back; one with a field this version does not
    /// know keeps its list (an older Moonglow reading newer settings).
    #[test]
    fn settings_from_before_the_recent_times_read_unchanged() {
        let old: Settings = ron::from_str(r#"(recent:["/m/a.mod","/m/b.mod"])"#).unwrap();
        assert_eq!(old.recent, [PathBuf::from("/m/a.mod"), PathBuf::from("/m/b.mod")]);
        assert!(old.recent_opened.is_empty());
        let new = Settings::read_fields(
            r#"(recent:["/m/a.mod"],recent_opened:{"/m/a.mod":5},another_newer:3)"#,
        )
        .unwrap()
        .0;
        assert_eq!(new.recent, [PathBuf::from("/m/a.mod")]);
        assert_eq!(new.recent_opened[Path::new("/m/a.mod")], 5);
        // Written out and read again, and the empty map is not written.
        assert_eq!(ron::from_str::<Settings>(&ron::to_string(&new).unwrap()).unwrap(), new);
        assert!(!ron::to_string(&old).unwrap().contains("recent_opened"));
        // What an older version does with the new field: the struct it
        // reads is this one without the field; the list stays.
        #[derive(Deserialize, Default)]
        #[serde(default)]
        struct Older {
            recent: Vec<PathBuf>,
        }
        let seen: Older = ron::from_str(&ron::to_string(&new).unwrap()).unwrap();
        assert_eq!(seen.recent, new.recent);
    }

    /// A module taken off the list goes with its time and its areas, the
    /// others' stay, the settings saved and read say so, and opening it
    /// again puts it back on top.
    #[test]
    fn a_forgotten_module_leaves_nothing_until_it_is_opened_again() {
        let (a, b) = (Path::new("a.mod"), Path::new("b.mod"));
        let mut s = Settings::default();
        for m in [a, b] {
            s.remember(m);
            s.remember_area(m, "town");
            s.remember_area(m, "inn");
        }
        s.forget(a);
        s.forget(Path::new("never-there.mod"));
        let mut s: Settings = ron::from_str(&s.saved_text()).unwrap();
        assert_eq!(s.recent, [b]);
        assert_eq!(s.recent_opened.keys().collect::<Vec<_>>(), [b]);
        assert_eq!((s.last_area(a), s.recent_areas(a).len()), (None, 0));
        assert_eq!((s.last_area(b), s.recent_areas(b).len()), (Some("inn"), 2));
        s.remember(a);
        assert_eq!(s.recent, [a, b]);
        assert_eq!(s.last_area(a), None);
    }

    /// Two windows: a module taken off the list in one stays off as the
    /// other saves its settings, and returns only when the other itself
    /// opens or saves a module (its own list then goes over).
    #[test]
    fn a_forgotten_module_returns_only_by_another_window_s_open_or_save() {
        let paths = ["a.mod", "b.mod"].map(PathBuf::from);
        let started = Settings { recent: paths.to_vec(), ..Default::default() };
        let mut mine = started.clone();
        mine.forget(&paths[0]);
        let saved = mine.saved_over(&started, &started.saved_text());
        // The other window, saving another setting.
        let mut theirs = started.clone();
        theirs.no_grass = true;
        let after: Settings = ron::from_str(&theirs.saved_over(&started, &saved)).unwrap();
        assert!(after.no_grass);
        assert_eq!(after.recent, paths[1..]);
        // And opening, or saving, a module.
        let theirs_do: [fn(&mut Settings, &Path); 2] =
            [Settings::remember, Settings::remember_saved];
        for act in theirs_do {
            let mut theirs = started.clone();
            act(&mut theirs, &paths[1]);
            let after: Settings = ron::from_str(&theirs.saved_over(&started, &saved)).unwrap();
            assert_eq!(after.recent, [paths[1].clone(), paths[0].clone()]);
        }
    }

    #[test]
    fn recent_modules_are_most_recent_first_without_duplicates() {
        let mut s = Settings::default();
        for p in ["a.mod", "b.mod", "a.mod"] {
            s.remember(Path::new(p));
        }
        assert_eq!(s.recent, [PathBuf::from("a.mod"), PathBuf::from("b.mod")]);
        for i in 0..20 {
            s.remember(Path::new(&format!("{i}.mod")));
        }
        assert_eq!(s.recent.len(), RECENT_MAX);
        assert_eq!(s.recent[0], PathBuf::from("19.mod"));
    }

    #[test]
    fn each_module_s_last_area_is_kept() {
        let mut s = Settings::default();
        s.remember_area(Path::new("a.mod"), "town");
        s.remember_area(Path::new("b.mod"), "cave");
        s.remember_area(Path::new("a.mod"), "inn");
        assert_eq!(s.last_area(Path::new("a.mod")), Some("inn"));
        assert_eq!(s.last_area(Path::new("b.mod")), Some("cave"));
        assert_eq!(s.last_area(Path::new("c.mod")), None);
        assert_eq!(s.last_areas.len(), 2);
        assert_eq!(s.recent_areas(Path::new("a.mod")), ["inn", "town"]);
        s.remember_area(Path::new("a.mod"), "town");
        assert_eq!(s.recent_areas(Path::new("a.mod")), ["town", "inn"]);
        assert!(s.recent_areas(Path::new("c.mod")).is_empty());
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
    }

    /// A settings file from before M4's U23, as the tip wrote it (its
    /// `saved_text`, with "Toolbar buttons" `toolbar_icons_only` true and
    /// false, Part 2's decision 6): it reads without an error, nothing
    /// unread or kept aside, by itself and from eframe's file; written
    /// back the field is gone, and every other field is as it was written.
    /// Another window's file from before, merged over, is the same; so is
    /// the JSON a plugin is shown.
    #[test]
    fn an_old_file_with_toolbar_buttons_reads_and_is_written_without_it() {
        let files = [
            (true, include_str!("../tests/fixtures/settings-tip-icons-only-true.ron")),
            (false, include_str!("../tests/fixtures/settings-tip-icons-only-false.ron")),
        ];
        let dir = mg_testkit::scratch_dir("settings-old-toolbar-buttons");
        let key = "moonglow-settings";
        for (on, text) in files {
            let text = text.trim_end();
            assert!(text.contains(&format!("toolbar_icons_only:{on},")), "the tip's file");
            let (read, unread) = Settings::read_fields(text).expect("it reads");
            assert!(unread.is_empty(), "{unread:?}");
            let back = read.saved_text();
            assert!(!back.contains("toolbar_icons_only"), "written without it");
            let old = fields_of(text).expect("fields");
            // (`test_without_steam` was retired in 5.1.0 too, and the
            // snapping's two values in 5.15.0, each now a value and an on
            // flag in \`snapping\`.)
            let retired = ["toolbar_icons_only", "test_without_steam", "snap_grid", "snap_angle"];
            let kept: Vec<_> =
                old.into_iter().filter(|(n, _)| !retired.contains(&n.as_str())).collect();
            // (Six area header fields (the walkmeshes, grid, fog and the
            // Shadows toggle's memory) and sixteen more came after the file, Anti-aliasing, the
            // Alignment guides switch, the Sky switch, two from
            // develop's Builders' asks, M5's W1's, 5.2.0's W6's Smooth
            // scrolling, W7's Colored icons, 5.5.0's six of Options › Test
            // Module, W5's Show declarations in tips and the script fields'
            // game script warning; the snapping's value and on flag in one;
            // Stick to Ground; written at their defaults, the rest as it was.)
            let (added, written): (Vec<_>, Vec<_>) = fields_of(&back)
                .expect("fields")
                .into_iter()
                .partition(|(n, _)| !kept.iter().any(|(k, _)| k == n));
            let defaults = [
                ("anti_aliasing", "None"),
                ("area_ground_walkmesh", "false"),
                ("area_object_walkmesh", "false"),
                ("walkmesh_choice", "None"),
                ("no_area_grid", "false"),
                ("grid_squares", "None"),
                ("area_fog", "false"),
                ("shadows_before", "None"),
                ("no_alignment_guides", "false"),
                ("area_traps", "false"),
                ("no_sky", "false"),
                ("disabled_plugin_previews", "[]"),
                ("tree_tags", "false"),
                ("tree_extensions", "false"),
                ("appearance_portrait", "false"),
                ("area_tour_seen", "false"),
                ("no_smooth_scrolling", "false"),
                ("colored_icons", "false"),
                ("blueprint_names", "None"),
                ("test_starts", "Game"),
                ("test_command", "\"\""),
                ("test_joins", "false"),
                ("test_address", "\"\""),
                ("test_password", "\"\""),
                ("test_quick_start", "false"),
                ("no_symbol_tips", "false"),
                ("no_game_script_warning", "false"),
                ("moonglow_viewer", "None"),
                ("snapping", "(grid:100,grid_on:false,angle:15,angle_on:false)"),
                ("stick_to_ground", "false"),
                (
                    "build_module",
                    "(advanced:false,unused:false,unused_scripts:true,\
                     unused_conversations:true,unused_blueprints:true,missing:true,\
                     missing_off:[],compile:true,compile_scripts:true,compile_cr:true,\
                     compile_encounters:true,compile_palettes:true)",
                ),
            ]
            .map(|(n, v)| (n.to_string(), v.to_string()));
            assert_eq!(added, defaults, "only the fields added since, at their defaults");
            assert_eq!(written, kept, "nothing else changed");
            // (Its settings as written: a few not their defaults.)
            assert!(read.light_theme && read.ui_scale == Some(125), "{back}");
            assert_eq!(read.recent, [PathBuf::from("/modules/Chapter1.mod")]);
            // From eframe's file, as the desktop app reads it.
            let path = dir.join(format!("app-{on}.ron"));
            let kv = std::collections::HashMap::from([(key.to_string(), text.to_string())]);
            std::fs::write(&path, ron::to_string(&kv).unwrap()).unwrap();
            let r = Settings::read_eframe(&path, key);
            assert!(r.unread.is_empty() && r.unreadable.is_none(), "{:?}", r.problem());
            assert_eq!(r.kept, None, "nothing kept aside");
            assert_eq!(r.settings.saved_text(), back);
            // Another window's file from before, saved over: theirs read,
            // the field gone.
            let merged = Settings::default().saved_over(&Settings::default(), text);
            assert_eq!(merged, back, "another window's old file, merged");
            let json = serde_json::to_string(&read).unwrap();
            assert!(!json.contains("toolbar_icons_only"), "{json}");
            let from_json: Settings = serde_json::from_str(&json.replacen(
                '{',
                &format!("{{\"toolbar_icons_only\":{on},"),
                1,
            ))
            .unwrap();
            assert_eq!(from_json, read, "JSON with the field reads as without it");
        }
    }

    #[test]
    fn area_right_layout_normalizes_and_drops_properties_cleanly() {
        let dirty = AreaRightLayout {
            columns: vec![
                vec![],
                vec![vec![AreaRightPanel::Preview, AreaRightPanel::Preview], vec![]],
                vec![vec![AreaRightPanel::Palette]],
                vec![vec![AreaRightPanel::Properties]],
            ],
        };
        let norm = dirty.normalized();
        assert_eq!(
            norm.columns,
            vec![
                vec![vec![AreaRightPanel::Preview]],
                vec![vec![AreaRightPanel::Palette], vec![AreaRightPanel::Properties]],
            ]
        );
        assert_eq!(
            AreaRightLayout::two_columns().without_properties(),
            vec![vec![vec![AreaRightPanel::Palette, AreaRightPanel::Preview]]]
        );
        assert_eq!(
            AreaRightLayout::stacked().without_properties(),
            vec![vec![vec![AreaRightPanel::Palette, AreaRightPanel::Preview]]]
        );
        assert_eq!(
            AreaRightLayout::one_tab_bar().without_properties(),
            vec![vec![vec![AreaRightPanel::Palette, AreaRightPanel::Preview]]]
        );
        assert_eq!(AreaRightLayout::default().normalized(), AreaRightLayout::two_columns());
    }

    /// The Areas group's height: not written while opened out (the default;
    /// a file without it reads so), each other value written and read back
    /// (RON and JSON), a name a newer version wrote read as the default with
    /// the rest kept, and merged with another window's as the docks' sizes
    /// are.
    /// 5.11's settings after the update (the owner's ruling of
    /// 2026-12-01: opened out and hidden one state): as each was written
    /// then (this writer's text for these fields is 5.11's), whether the
    /// groups under the areas are hidden, and the height a double click on
    /// the bar then gives. Opened out (not written) and hidden by the
    /// double click come back hidden; fitted and dragged, shown as they
    /// were.
    #[test]
    fn the_areas_settings_of_5_11_read_after_the_update() {
        let cases = [
            ("", true, AreasHeight::Fit),
            ("areas_alone:true,", true, AreasHeight::Fit),
            ("areas_height:Fit,", false, AreasHeight::Fit),
            ("areas_height:Fit,areas_alone:true,", true, AreasHeight::Fit),
            ("areas_height:Rows(12),", false, AreasHeight::Rows(12)),
            ("areas_height:Rows(12),areas_alone:true,", true, AreasHeight::Rows(12)),
        ];
        for (fields, hidden, back) in cases {
            let text = Settings::default().saved_text().replacen('(', &format!("({fields}"), 1);
            let (mut read, unread) = Settings::read_fields(&text).unwrap();
            assert!(unread.is_empty(), "{fields}: {unread:?}");
            assert_eq!(read.areas_hidden(), hidden, "{fields}");
            // (Written back as read: nothing rewritten on reading.)
            for field in fields.split(',').filter(|f| !f.is_empty()) {
                assert!(read.saved_text().contains(field), "{fields}: {}", read.saved_text());
            }
            read.set_areas_hidden(!hidden);
            read.set_areas_hidden(false);
            assert!(!read.areas_hidden(), "{fields}");
            assert_eq!(read.areas_height, back, "{fields}: shown again");
        }
    }

    #[test]
    fn areas_height_omits_the_default_reads_back_and_merges() {
        let started = Settings::default();
        assert!(!started.saved_text().contains("areas_height"), "{}", started.saved_text());
        assert_eq!(started.areas_height, AreasHeight::Open);
        for height in [AreasHeight::Rows(23), AreasHeight::Fit] {
            let s = Settings { areas_height: height, ..Default::default() };
            let text = s.saved_text();
            assert!(text.contains("areas_height:"), "{text}");
            assert_eq!(Settings::read_fields(&text).unwrap(), (s.clone(), Vec::new()));
            let json = serde_json::to_string(&s).unwrap();
            assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
        }
        let newer = Settings { light_theme: true, ..Default::default() }.saved_text().replacen(
            '(',
            "(areas_height:Halfway,",
            1,
        );
        let (read, unread) = Settings::read_fields(&newer).unwrap();
        assert!(read.light_theme && read.areas_height == AreasHeight::Open, "{newer}");
        assert!(unread.is_empty(), "{unread:?}");
        // Another untouched window takes theirs; their Open (not written)
        // is kept over this window's unchanged height; this window's own
        // wins.
        let theirs = Settings { areas_height: AreasHeight::Rows(9), ..started.clone() };
        let merged: Settings =
            ron::from_str(&started.saved_over(&started, &theirs.saved_text())).unwrap();
        assert_eq!(merged.areas_height, AreasHeight::Rows(9));
        let merged: Settings =
            ron::from_str(&theirs.saved_over(&theirs, &started.saved_text())).unwrap();
        assert_eq!(merged.areas_height, AreasHeight::Open);
        let mine = Settings { areas_height: AreasHeight::Fit, ..started.clone() };
        let merged: Settings =
            ron::from_str(&mine.saved_over(&started, &theirs.saved_text())).unwrap();
        assert_eq!(merged.areas_height, AreasHeight::Fit);
    }

    /// The body armor is shown on: not written while a human's (files stay
    /// as they were, and a file without it reads), written and read back.
    #[test]
    fn the_body_armor_is_shown_on_is_written_only_where_chosen() {
        let usual = Settings::default().saved_text();
        assert!(!usual.contains("armor_race") && !usual.contains("armor_phenotype"), "{usual}");
        let (read, unread) = Settings::read_fields("(armor_on_woman:true)").unwrap();
        assert!(unread.is_empty() && read.armor_on_woman);
        assert_eq!((read.armor_race, read.armor_phenotype), (None, 0));
        let chosen = Settings { armor_race: Some(0), armor_phenotype: 2, ..Settings::default() };
        let text = chosen.saved_text();
        assert_eq!(Settings::read_fields(&text).unwrap(), (chosen.clone(), Vec::new()));
        let json = serde_json::to_string(&chosen).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), chosen);
    }

    /// The Outliner's fold: not written while unfolded (files stay as they
    /// were), written and read back folded (RON and JSON), and merged with
    /// another window's as the other layout settings are.
    #[test]
    fn outliner_folded_omits_unfolded_reads_back_and_merges() {
        let started = Settings::default();
        assert!(!started.saved_text().contains("outliner_folded"), "{}", started.saved_text());
        let folded = Settings { outliner_folded: true, ..Default::default() };
        let text = folded.saved_text();
        assert!(text.contains("outliner_folded:true"), "{text}");
        assert_eq!(Settings::read_fields(&text).unwrap(), (folded.clone(), Vec::new()));
        let json = serde_json::to_string(&folded).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), folded);
        // Another untouched window takes theirs; their unfolded (not
        // written) is kept over this window's unchanged fold; this
        // window's own wins.
        let merged: Settings = ron::from_str(&started.saved_over(&started, &text)).unwrap();
        assert!(merged.outliner_folded);
        let merged: Settings =
            ron::from_str(&folded.saved_over(&folded, &started.saved_text())).unwrap();
        assert!(!merged.outliner_folded);
        let merged: Settings =
            ron::from_str(&folded.saved_over(&started, &started.saved_text())).unwrap();
        assert!(merged.outliner_folded);
    }

    #[test]
    fn hide_properties_and_area_right_layout_omit_defaults_and_merge() {
        let started = Settings::default();
        let plain = started.saved_text();
        assert!(!plain.contains("hide_properties"), "{plain}");
        assert!(!plain.contains("right_dock_width_wide_one"), "{plain}");
        assert!(!plain.contains("area_right_layout"), "{plain}");

        let mut theirs = started.clone();
        theirs.hide_properties = true;
        theirs.right_dock_width_wide_one = Some(360);
        theirs.area_right_layout = Some(AreaRightLayout::stacked());
        let saved = theirs.saved_text();
        assert!(saved.contains("hide_properties:true"), "{saved}");
        assert!(saved.contains("right_dock_width_wide_one:Some(360)"), "{saved}");
        assert!(saved.contains("area_right_layout:Some("), "{saved}");

        // Another untouched window keeps theirs.
        let merged: Settings = ron::from_str(&started.saved_over(&started, &saved)).unwrap();
        assert!(merged.hide_properties);
        assert_eq!(merged.right_dock_width_wide_one, Some(360));
        assert_eq!(merged.area_right_layout, Some(AreaRightLayout::stacked()));

        // Their reset to defaults is kept over our unchanged view of it.
        let reset = started.saved_text();
        let merged: Settings = ron::from_str(&theirs.saved_over(&theirs, &reset)).unwrap();
        assert!(!merged.hide_properties);
        assert_eq!(merged.right_dock_width_wide_one, None);
        assert_eq!(merged.area_right_layout, None);

        // Our own customization wins over theirs reset.
        let mut mine = started.clone();
        mine.area_right_layout = Some(AreaRightLayout::one_tab_bar());
        let merged: Settings = ron::from_str(&mine.saved_over(&started, &reset)).unwrap();
        assert_eq!(merged.area_right_layout, Some(AreaRightLayout::one_tab_bar()));
    }

    #[test]
    fn plugin_previews_default_to_on_and_keep_their_own_switch() {
        let (mut settings, unread) =
            Settings::read_fields(r#"(plugins_enabled:["test.shape"])"#).unwrap();
        assert!(unread.is_empty());
        assert!(settings.disabled_plugin_previews.is_empty());
        settings.disabled_plugin_previews.push("test.shape".into());
        let (saved, unread) = Settings::read_fields(&settings.saved_text()).unwrap();
        assert!(unread.is_empty());
        assert_eq!(saved.plugins_enabled, ["test.shape"]);
        assert_eq!(saved.disabled_plugin_previews, ["test.shape"]);
    }

    /// Build Module's choices (BR90): Aurora's defaults in settings from
    /// before them, and kept through the saved text, RON and JSON, with a
    /// kind's name this version does not know.
    #[test]
    fn build_module_choices_round_trip_and_old_files_read() {
        let old: Settings = ron::from_str("(light_theme:true)").unwrap();
        assert_eq!(old.build_module, BuildChoices::default());
        let d = BuildChoices::default();
        assert!(!d.advanced && !d.unused && d.missing && d.compile && d.missing_off.is_empty());
        let (read, unread) = Settings::read_fields("(light_theme:true)").unwrap();
        assert!(unread.is_empty());
        assert_eq!(read.build_module, d);
        let set = Settings {
            build_module: BuildChoices {
                advanced: true,
                unused: true,
                unused_blueprints: false,
                missing: false,
                missing_off: ["Doors", "Wands"].iter().map(|s| s.to_string()).collect(),
                compile_scripts: false,
                compile_palettes: false,
                ..BuildChoices::default()
            },
            ..Settings::default()
        };
        let ron: Settings = ron::from_str(&set.saved_text()).unwrap();
        assert_eq!(ron.build_module, set.build_module);
        let json: Settings = serde_json::from_str(&serde_json::to_string(&set).unwrap()).unwrap();
        assert_eq!(json.build_module, set.build_module);
        // (Part of the choices saved, by a hand or another version: the
        // rest at their defaults.)
        let part: Settings = ron::from_str("(build_module:(advanced:true))").unwrap();
        assert_eq!(part.build_module, BuildChoices { advanced: true, ..BuildChoices::default() });
    }
}
