//! The window's commands, in one table: what each is called, when it can
//! be chosen and what it does. The menus, the Top Bar, the keys (Options ›
//! Keyboard) and whatever else offers commands read it, so a command is
//! named, enabled and run the same wherever it is chosen, and every one of
//! them can be given a key.
//!
//! [`MENUS`] and [`TOP_BAR`] say where the commands show. Commands that act
//! on one thing (an object's or a resource's context menu) are not here:
//! they belong to what they act on.

use egui::Ui;
use mg_module::palette::BlueprintKind;

use crate::icons::Icon;
use crate::{Action, Moonglow, Tab, keys};

/// A command of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Id {
    NewModule,
    OpenModule,
    OpenFolder,
    Save,
    SaveAs,
    SaveAsFolder,
    SaveAsProject,
    Import,
    /// File › Import Files…: loose files' resources.
    ImportFiles,
    /// File › Import Folder…: a folder's files' resources.
    ImportFolder,
    Export,
    /// File › Export Changed Resources…: the Export window with the
    /// resources changed since the module was opened ticked.
    ExportChanged,
    ImportConversation,
    Close,
    Exit,
    Undo,
    Redo,
    ModuleProperties,
    BuilderCode,
    /// Edit › Claims Table…: whose each area is.
    ClaimsTable,
    ResizeArea,
    RotateArea,
    /// Edit › Shift Height…: the area's tiles (or the selected ones)
    /// raised or lowered with what stands on them.
    ShiftHeight,
    /// Edit › Flatten Tiles…: the selected tiles at one height, joined to
    /// the tiles around (BR93).
    FlattenTiles,
    /// Edit › Fill Selected Tiles: with the terrain, tile or group chosen
    /// last in the palette (BR96).
    FillTiles,
    /// Edit › Fill Selected Tiles with Copied Tiles (BR96).
    FillWithCopied,
    ChangeTileset,
    FindInstance,
    /// Edit › Edit Areas Together…: the areas to edit as one.
    EditAreasTogether,
    /// Edit › Update All Instances…: Update Instances for every blueprint
    /// of the module.
    UpdateAllInstances,
    ReplaceText,
    FindReferences,
    AdvancedSearch,
    /// Edit › Convert Indentation to Tabs: the script in front's.
    IndentToTabs,
    /// Edit › Convert Indentation to Spaces.
    IndentToSpaces,
    AreaWizard,
    CreatureWizard,
    /// A blueprint wizard (the kinds of `blueprint_wizard::KINDS`).
    Wizard(BlueprintKind),
    NewConversation,
    Factions,
    Journal,
    TalkTable,
    /// Tools › 2DA File…: a table anywhere, in the 2DA editor.
    OpenTable,
    NewScript,
    /// Aurora's Tools › Script Editor: an untitled script, no name asked.
    ScriptEditor,
    NewNui,
    Palettes,
    PlaceableGallery,
    Resources,
    NewTileset,
    OpenTileset,
    NewHak,
    OpenHak,
    BuildHak,
    ReloadResources,
    Options,
    CompileAll,
    CompileModels,
    BuildModule,
    PublishNwsync,
    NwsyncContent,
    Verify,
    /// The module saved to a copy and read back (`mg roundtrip`).
    RoundTrip,
    /// The area the module starts in, opened at the start location.
    GoToStart,
    /// The camera of the area shown turned to face north again (the
    /// compass's Reorient Camera).
    ReorientCamera,
    /// A toggle of the area header, on the area in front (the toolbar
    /// rework's TB-6): no key at first.
    Header(crate::area_view::controls::Toggle),
    /// Help › Area View Tour: the card of the first run over the area in
    /// front again (TB-8).
    AreaViewTour,
    TestModule,
    TestChoose,
    /// Test Module's local server stopped (and the game joined to it):
    /// offered while one runs.
    StopTestServer,
    PackTarget,
    /// A nasher project's files its include leaves out, taken in.
    TakeInLeftOut,
    AreaStatistics,
    /// The Plugins tab.
    Plugins,
    /// Install a plugin from its archive.
    InstallPlugin,
    Manual,
    /// Help › Command Palette… (Ctrl+Shift+P): Quick Open among the
    /// commands alone (its field opened with `>`).
    CommandPalette,
    /// Quick Open (Ctrl+P): the Top Bar's field, to go to a resource or a
    /// command (`quick_open`).
    QuickOpen,
    /// Asks GitHub whether a newer Moonglow is out (`updates`).
    CheckUpdates,
    About,
    /// Tools › Preview: the Right Dock shown on its Preview panel, as
    /// Tools › Palettes shows it on the Palette (the Preview window's
    /// command until M3's T6: its id, and so a key given it, as before).
    PreviewWindow,
    FullScreen,
    /// The tab in front: closed, the next or the one before brought to the
    /// front, the one closed last opened again.
    CloseTab,
    NextTab,
    PreviousTab,
    ReopenTab,
    /// The window of the tab in front made to fill Moonglow's window, or
    /// put back (as its bar's button, a double click on it, its menu).
    MaximizeWindow,
    /// The tab in front to another editor group, a new one with one group
    /// (the Split Editor
    /// button at the right end of the focused group's tab bar).
    SplitEditor,
    TabMenu,
    /// The arrow keys given to the next pane, or the one before.
    NextPane,
    PreviousPane,
    /// View: the panes beside the middle shown or folded away.
    ViewTree,
    ViewPalettes,
    ViewProperties,
    /// View › Reference Pane: a script's Reference and Help shown or
    /// hidden, for every script (a builder's request on 5.5.0).
    ViewReference,
    /// View › Wrap Lines: the long lines of the editor in front (a script,
    /// a NUI window's source) wrapped at its right edge, for each kind of
    /// editor (a builder's request, BR98).
    WrapLines,
    ViewLog,
    /// View › Copy Log and Save Log…: the whole log, each line with its
    /// time, to the clipboard or into a text file (Jasperre's report).
    CopyLog,
    /// The report tab in front of the Bottom Dock closed (Hak Pak Conflict
    /// Analysis, Resources Used, the Claims Table: M4's U28).
    CloseReport,
    SaveLog,
    /// View › Clear Log: the log emptied.
    ClearLog,
    HidePanels,
    BringEditorsBack,
    ResetLayout,
    /// View › Interface Size: the whole interface a size larger or
    /// smaller ([`crate::options::UI_SCALES`]), or at 100% again
    /// (Options › General › Interface size; Ctrl with +, - and 0).
    ZoomIn,
    ZoomOut,
    ResetZoom,
}

/// What a menu holds, in order.
#[derive(Debug, Clone, Copy)]
pub enum Item {
    Do(Id),
    Separator,
    Sub(&'static str, &'static [Item]),
    /// The modules opened lately.
    Recent,
    /// The saved prefabs, to place.
    Prefabs,
    /// The blueprint wizards.
    Wizards,
    /// The enabled plugins' commands.
    PluginCommands,
    /// A command, and the enabled plugins' entries of a kind after it in
    /// a submenu of the command's name where there are any (File › Export
    /// › an exporter, API 0.6); else the command alone.
    WithPlugins(Id, crate::plugin_kinds::Added),
    /// The enabled plugins' wizards (API 0.6).
    PluginWizards,
    /// The enabled plugins' panels, in a submenu Panels (API 0.6).
    PluginPanels,
    /// The commands the project names (moonglow.toml's `[commands]`).
    Project,
    /// The interface sizes ([`crate::options::UI_SCALES`]), the one in
    /// use ticked (View › Interface Size).
    UiScales,
}

use Item::{Do, Separator, Sub};

/// The menu bar.
pub const MENUS: [(&str, &[Item]); 8] = [
    (
        "File",
        &[
            Do(Id::NewModule),
            Do(Id::OpenModule),
            Do(Id::OpenFolder),
            Item::Recent,
            Do(Id::Save),
            Do(Id::SaveAs),
            Do(Id::SaveAsFolder),
            Do(Id::SaveAsProject),
            Item::Project,
            Separator,
            Item::WithPlugins(Id::Import, crate::plugin_kinds::Added::Importer),
            Do(Id::ImportFiles),
            Do(Id::ImportFolder),
            Item::WithPlugins(Id::Export, crate::plugin_kinds::Added::Exporter),
            Do(Id::ExportChanged),
            Do(Id::ImportConversation),
            Separator,
            Do(Id::Close),
            Separator,
            Do(Id::Exit),
        ],
    ),
    (
        "Edit",
        &[
            Do(Id::Undo),
            Do(Id::Redo),
            Separator,
            Do(Id::ModuleProperties),
            Do(Id::BuilderCode),
            Do(Id::ClaimsTable),
            Separator,
            Do(Id::ResizeArea),
            Do(Id::RotateArea),
            Sub("Tile Heights", &[Do(Id::ShiftHeight), Do(Id::FlattenTiles)]),
            Do(Id::FillTiles),
            Do(Id::FillWithCopied),
            Do(Id::ChangeTileset),
            Separator,
            Do(Id::FindInstance),
            Item::Prefabs,
            Do(Id::EditAreasTogether),
            Do(Id::UpdateAllInstances),
            Do(Id::ReplaceText),
            Do(Id::FindReferences),
            Do(Id::AdvancedSearch),
            Separator,
            Do(Id::IndentToTabs),
            Do(Id::IndentToSpaces),
        ],
    ),
    (
        "View",
        &[
            Do(Id::ViewTree),
            Do(Id::ViewPalettes),
            Do(Id::ViewProperties),
            Do(Id::ViewReference),
            Do(Id::WrapLines),
            Do(Id::ViewLog),
            Do(Id::CopyLog),
            Do(Id::SaveLog),
            Do(Id::ClearLog),
            Separator,
            Do(Id::GoToStart),
            Separator,
            Do(Id::SplitEditor),
            Do(Id::TabMenu),
            Separator,
            // (Before the layout's two, which stay the menu's last rows.)
            Sub(
                "Interface Size",
                &[Do(Id::ZoomIn), Do(Id::ZoomOut), Do(Id::ResetZoom), Separator, Item::UiScales],
            ),
            Separator,
            Do(Id::BringEditorsBack),
            Do(Id::HidePanels),
            Do(Id::ResetLayout),
        ],
    ),
    (
        "Wizards",
        &[
            Do(Id::AreaWizard),
            Separator,
            Do(Id::CreatureWizard),
            Item::Wizards,
            Item::PluginWizards,
        ],
    ),
    (
        "Tools",
        &[
            Do(Id::NewConversation),
            Do(Id::Factions),
            Do(Id::Journal),
            Do(Id::TalkTable),
            Do(Id::OpenTable),
            Do(Id::ScriptEditor),
            Do(Id::NewScript),
            Do(Id::NewNui),
            Separator,
            Do(Id::Palettes),
            Do(Id::PreviewWindow),
            Do(Id::PlaceableGallery),
            Do(Id::Resources),
            Sub("Tilesets", &[Do(Id::NewTileset), Do(Id::OpenTileset)]),
            Sub("Haks", &[Do(Id::NewHak), Do(Id::OpenHak), Do(Id::BuildHak)]),
            Do(Id::ReloadResources),
            Do(Id::Options),
        ],
    ),
    (
        "Build",
        &[
            Do(Id::CompileAll),
            Do(Id::CompileModels),
            Do(Id::BuildModule),
            Do(Id::PublishNwsync),
            Do(Id::NwsyncContent),
            Do(Id::Verify),
            Do(Id::RoundTrip),
            Do(Id::TestModule),
            Do(Id::TestChoose),
            Do(Id::StopTestServer),
            Do(Id::PackTarget),
            Do(Id::TakeInLeftOut),
            Separator,
            Do(Id::AreaStatistics),
        ],
    ),
    (
        "Plugins",
        &[Item::PluginCommands, Item::PluginPanels, Do(Id::Plugins), Do(Id::InstallPlugin)],
    ),
    (
        "Help",
        &[
            Do(Id::Manual),
            Do(Id::AreaViewTour),
            Do(Id::CommandPalette),
            Separator,
            Do(Id::CheckUpdates),
            Do(Id::About),
        ],
    ),
];

/// A button of the Top Bar: its command, its icon, its name (its
/// accessible name and the first line of its tip) and its tip.
pub type TopBarButton = (Id, Icon, &'static str, &'static str);

/// The Top Bar's buttons ([`crate::shell::top_bar`]): the quick actions
/// after the menus (`None`: a line between their groups), and the build
/// actions at the right end. Test Module's arrow offers
/// [`TOP_BAR_TEST_MENU`].
#[derive(Debug)]
pub struct TopBar {
    /// After the menus: New, Open, Save; Undo, Redo.
    pub quick: [Option<TopBarButton>; 6],
    /// At the right end: Compile, Verify, Test Module.
    pub build: [TopBarButton; 3],
}

impl TopBar {
    /// Every command the Top Bar offers, its arrow's included.
    pub fn commands(&self) -> impl Iterator<Item = Id> + '_ {
        let quick = self.quick.iter().flatten().map(|b| b.0);
        quick.chain(self.build.iter().map(|b| b.0)).chain(TOP_BAR_TEST_MENU)
    }

    /// Every button's icon.
    pub fn icons(&self) -> impl Iterator<Item = Icon> + '_ {
        self.quick.iter().flatten().chain(self.build.iter()).map(|b| b.1)
    }
}

/// The Top Bar, today's menu bar and toolbar in one row (proposal
/// section 5). Today's other toolbar buttons have their homes elsewhere:
/// Properties and New Area in the Module panel's header, Start in View ›
/// Go to Start Location, Resources and Palettes in the Tools menu (each
/// showing its dock's panel), Preview in Quick Open (Preview
/// Window).
pub const TOP_BAR: TopBar = TopBar {
    quick: [
        Some((Id::NewModule, Icon::New, "New", "New module")),
        Some((Id::OpenModule, Icon::Open, "Open", "Open module")),
        Some((Id::Save, Icon::Save, "Save", "Save module")),
        None,
        Some((Id::Undo, Icon::Undo, "Undo", "Undo")),
        Some((Id::Redo, Icon::Redo, "Redo", "Redo")),
    ],
    build: [
        (Id::CompileAll, Icon::Compile, "Compile", "Compile all scripts"),
        (Id::Verify, Icon::Verify, "Verify", "Verify the module"),
        (Id::TestModule, Icon::Test, "Test Module", "Test the module in the game"),
    ],
};

/// What Test Module's arrow on the Top Bar offers.
pub const TOP_BAR_TEST_MENU: [Id; 1] = [Id::TestChoose];

impl Id {
    /// The Wizards menu's command that makes a new blueprint of `kind`:
    /// the Creature Wizard for creatures, a blueprint wizard otherwise.
    pub(crate) fn new_blueprint(kind: BlueprintKind) -> Id {
        if kind == BlueprintKind::Creature { Id::CreatureWizard } else { Id::Wizard(kind) }
    }

    /// Every command, in the menus' order, then those no menu has (cached).
    pub(crate) fn all_slice() -> &'static [Id] {
        static ALL: std::sync::OnceLock<Vec<Id>> = std::sync::OnceLock::new();
        ALL.get_or_init(|| {
            fn walk(items: &[Item], out: &mut Vec<Id>) {
                for item in items {
                    match item {
                        Do(id) | Item::WithPlugins(id, _) => out.push(*id),
                        Sub(_, items) => walk(items, out),
                        Item::Wizards => {
                            out.extend(crate::blueprint_wizard::KINDS.into_iter().map(Id::Wizard));
                        }
                        Separator
                        | Item::Recent
                        | Item::Prefabs
                        | Item::PluginCommands
                        | Item::PluginWizards
                        | Item::PluginPanels
                        | Item::Project
                        | Item::UiScales => {}
                    }
                }
            }
            let mut out = Vec::new();
            for (_, items) in MENUS {
                walk(items, &mut out);
            }
            out.push(Id::FullScreen);
            out.push(Id::QuickOpen);
            // (The compass's button's: no menu has it.)
            out.push(Id::ReorientCamera);
            // (The area header's toggles: no menu has them.)
            out.extend(crate::area_view::controls::Toggle::all().into_iter().map(Id::Header));
            out.extend([Id::CloseTab, Id::NextTab, Id::PreviousTab, Id::ReopenTab]);
            out.push(Id::MaximizeWindow);
            out.extend([Id::NextPane, Id::PreviousPane]);
            out
        })
    }

    /// Every command, in the menus' order, then those no menu has.
    pub fn all() -> Vec<Id> {
        Self::all_slice().to_vec()
    }

    /// The id its keys are kept under in the settings (never to change),
    /// its name in a menu (with `…` where a window follows), and what its
    /// tip says, if it has one.
    fn text(
        self,
    ) -> (std::borrow::Cow<'static, str>, std::borrow::Cow<'static, str>, &'static str) {
        let (id, label, hint) = match self {
            Id::NewModule => ("new-module", "New Module…", ""),
            Id::OpenModule => {
                ("open-module", "Open Module…", "A .mod file (a module folder: Open Folder…)")
            }
            Id::OpenFolder => {
                ("open-folder", "Open Folder…", "A module folder, or a nasher project")
            }
            Id::Save => ("save", "Save", ""),
            Id::SaveAs => ("save-as", "Save As…", ""),
            Id::SaveAsFolder => (
                "save-as-folder",
                "Save As Folder…",
                "Save the module as loose files in a new or empty folder",
            ),
            Id::SaveAsProject => (
                "save-as-project",
                "Save As nasher Project…",
                "Keep the module as text files for version control",
            ),
            Id::Import => ("import", "Import…", ""),
            Id::ImportFiles => (
                "import-files",
                "Import Files…",
                "Loose files (name.ext), as Export as Files writes them",
            ),
            Id::ImportFolder => {
                ("import-folder", "Import Folder…", "Every file in a folder and its subfolders")
            }
            Id::Export => ("export", "Export…", ""),
            Id::ExportChanged => (
                "export-changed",
                "Export Changed Resources…",
                "Export what changed since the module was opened, saved or not",
            ),
            Id::ImportConversation => (
                "import-conversation",
                "Import Conversation…",
                "A Twine (.twee) or Ink (.ink) story, as a new conversation",
            ),
            Id::Close => ("close", "Close", ""),
            Id::Exit => ("exit", "Exit", ""),
            Id::Undo => ("undo", "Undo", ""),
            Id::Redo => ("redo", "Redo", ""),
            Id::ModuleProperties => ("module-properties", "Module Properties", ""),
            Id::BuilderCode => (
                "builder-code",
                "Builder Code…",
                "Your own code, which new ResRefs begin with (kept out of version control)",
            ),
            Id::ClaimsTable => (
                "claims-table",
                "Claims Table…",
                "Who has claimed each area: claim, release, hand on or take over one",
            ),
            Id::ResizeArea => ("resize-area", "Resize Area…", ""),
            Id::RotateArea => ("rotate-area", "Rotate Area…", ""),
            Id::ShiftHeight => (
                "shift-height",
                "Shift Height…",
                "Raise or lower the area's tiles, or the selected ones, with what stands on them",
            ),
            Id::FlattenTiles => (
                "flatten-tiles",
                crate::tile_heights::FLATTEN_ITEM,
                crate::tile_heights::FLATTEN_TIP,
            ),
            Id::FillTiles => {
                ("fill-tiles", crate::tile_fill::FILL_ITEM, crate::tile_fill::FILL_TIP)
            }
            Id::FillWithCopied => (
                "fill-with-copied-tiles",
                crate::tile_fill::COPIED_ITEM,
                crate::tile_fill::COPIED_TIP,
            ),
            Id::ChangeTileset => ("change-tileset", "Change Tileset…", ""),
            Id::FindInstance => ("find-instance", "Find Instance…", ""),
            Id::EditAreasTogether => (
                "edit-areas-together",
                "Edit Areas Together…",
                "Set the lighting, fog, weather, music and scripts of several areas at once",
            ),
            Id::UpdateAllInstances => (
                "update-all-instances",
                "Update All Instances…",
                "Remake every placed object from its blueprint, where it stands. Lists them first.",
            ),
            Id::ReplaceText => (
                "replace-text",
                "Find and Replace Text…",
                "In names, descriptions, conversations and the journal",
            ),
            Id::FindReferences => (
                "find-references",
                "Find References…",
                "Where a script, area, conversation, blueprint or tag is used",
            ),
            Id::AdvancedSearch => (
                "advanced-search",
                "Advanced Search…",
                "Find blueprints and placed objects by their variables, properties, classes or any \
                 field",
            ),
            Id::IndentToTabs => (
                "convert-indent-tabs",
                "Convert Indentation to Tabs",
                "Make each line's indentation tabs, in the script in front",
            ),
            Id::IndentToSpaces => (
                "convert-indent-spaces",
                "Convert Indentation to Spaces",
                "Make each line's indentation spaces, in the script in front",
            ),
            Id::AreaWizard => ("area-wizard", "Area Wizard…", ""),
            Id::CreatureWizard => ("creature-wizard", "Creature Wizard…", ""),
            Id::Header(toggle) => return (toggle.id().into(), toggle.name(), toggle.hint()),
            Id::Wizard(kind) => {
                let what = kind.label().trim_end_matches('s');
                let id = format!("{}-wizard", what.to_ascii_lowercase().replace(' ', "-"));
                return (id.into(), format!("{what} Wizard…").into(), "");
            }
            Id::NewConversation => ("new-conversation", "New Conversation…", ""),
            Id::Factions => ("factions", "Faction Editor", ""),
            Id::Journal => ("journal", "Journal Editor", ""),
            Id::TalkTable => (
                "talk-table",
                "Talk Table",
                "The module's own talk table (text named by StrRef), or a .tlk file",
            ),
            Id::OpenTable => (
                "open-2da",
                "2DA File…",
                "Edit one of the module's or project's 2DAs, or a .2da file anywhere",
            ),
            Id::NewScript => ("new-script", "New Script…", ""),
            Id::ScriptEditor => {
                ("script-editor", "Script Editor", "Open the script editor on a new script")
            }
            Id::NewNui => ("new-nui", "New NUI Window…", "Create a game UI window and its scripts"),
            Id::Palettes => {
                ("palettes", "Palettes", "The blueprint and tile palettes, in the Right Dock")
            }
            Id::PlaceableGallery => (
                "placeable-gallery",
                "Appearance Gallery",
                "Every placeable, creature and door appearance as a picture, to give to the \
                 selection",
            ),
            Id::Resources => (
                "resources",
                "Resource Browser",
                "Every resource of the load order, in the Left Dock",
            ),
            Id::NewTileset => ("new-tileset", "New Tileset…", "A new .set file to fill"),
            Id::OpenTileset => ("open-tileset", "Open Tileset…", ""),
            Id::NewHak => ("new-hak", "New Hak", ""),
            Id::OpenHak => ("open-hak", "Open Hak…", ""),
            Id::BuildHak => (
                "build-hak",
                "Build Hak from Folder…",
                "A new hak with a folder's files, to look over and save",
            ),
            Id::ReloadResources => (
                "reload-resources",
                "Reload Resources",
                "Read again the haks, override and development folders that changed",
            ),
            Id::Options => ("options", "Options…", ""),
            Id::CompileAll => ("compile-all", "Compile All Scripts", ""),
            Id::CompileModels => (
                "compile-models",
                "Compile Models",
                "Compile the module's ASCII models against their supermodels",
            ),
            Id::BuildModule => ("build-module", "Build Module…", ""),
            Id::PublishNwsync => (
                "publish-nwsync",
                "Publish to NWSync…",
                "The module's haks and talk table, for players' games to download",
            ),
            Id::NwsyncContent => (
                "nwsync-content",
                "NWSync Content…",
                "The module's haks read from its NWSync server, and the download of what is missing",
            ),
            Id::Verify => ("verify", "Verify Module", ""),
            Id::RoundTrip => (
                "round-trip",
                "Round-Trip Check",
                "Write each GFF and 2DA of a copy anew and log what changes. The module is \
                 untouched.",
            ),
            Id::ReorientCamera => (
                "reorient-camera",
                "Reorient Camera",
                "Turn the camera of the area shown to face north again",
            ),
            Id::GoToStart => (
                "go-to-start",
                "Go to Start Location",
                "Open the area the module starts in, at the start location",
            ),
            Id::TestModule => ("test-module", "Test Module", ""),
            Id::TestChoose => (
                "test-choose",
                "Test Module, Choose Character",
                "The game asks which character to play",
            ),
            Id::StopTestServer => (
                "stop-test-server",
                "Stop Test Server",
                "Stop Test Module's local server and the game that joined it",
            ),
            Id::PackTarget => (
                "pack-target",
                "Pack the Project's Module",
                "Write the nasher project's module file, as nasher packs it",
            ),
            Id::TakeInLeftOut => (
                "take-in-left-out",
                "Add Left-Out Files to nasher.cfg",
                "Add include lines for the source files nasher.cfg leaves out, and read them",
            ),
            Id::AreaStatistics => ("area-statistics", "Area Statistics", ""),
            Id::Plugins => (
                "plugins",
                "Manage Plugins",
                "The plugins installed: enable them, and try the plugin console",
            ),
            Id::InstallPlugin => (
                "install-plugin",
                "Install Plugin from File…",
                "Install a plugin from its zip archive. It stays off until you enable it.",
            ),
            Id::Manual => ("manual", "User Manual", ""),
            Id::AreaViewTour => (
                "area-view-tour",
                "Area View Tour",
                "Show the card that names the parts of the area view again",
            ),
            Id::CommandPalette => (
                "command-palette",
                "Command Palette…",
                "Find a command by its name and run it, in Quick Open",
            ),
            Id::QuickOpen => {
                ("quick-open", "Quick Open", "Go to a resource or a command by typing its name")
            }
            Id::CheckUpdates => (
                "check-updates",
                "Check for Updates…",
                "Ask GitHub whether a newer Moonglow is out (nothing is downloaded)",
            ),
            Id::About => ("about", "About Moonglow Toolset", ""),
            // (The Preview window's id, and so a key given it, as before.)
            Id::PreviewWindow => (
                "preview-window",
                "Preview",
                "The blueprint chosen in the palette, in the Right Dock",
            ),
            Id::FullScreen => ("full-screen", "Full Screen", ""),
            Id::CloseTab => ("close-tab", "Close Tab", "The tab in front"),
            Id::MaximizeWindow => (
                "maximize-window",
                "Maximize Window",
                "Fill Moonglow's window with the tab in front, or restore it",
            ),
            Id::TabMenu => ("tab-menu", "Tab Menu", "Open the menu of the tab in front"),
            Id::SplitEditor => {
                ("split-editor", "Split Editor", "Move the tab in front to another editor group")
            }
            Id::NextTab => ("next-tab", "Next Tab", ""),
            Id::PreviousTab => ("previous-tab", "Previous Tab", ""),
            Id::ReopenTab => ("reopen-tab", "Reopen Closed Tab", "The tab closed last"),
            Id::NextPane => (
                "next-pane",
                "Next Pane",
                "Give the arrow keys to the next pane: a dock's panel or the editor area",
            ),
            Id::PreviousPane => {
                ("previous-pane", "Previous Pane", "Give the arrow keys to the pane before")
            }
            // (The Left Dock's, since it holds the Resources panel beside
            // the module tree: its id, and so a key given it, as before.)
            Id::ViewTree => ("view-tree", "Left Dock", "Show the Left Dock, or fold it away"),
            // (The Right Dock's, since the palettes are its Palette panel:
            // its id, and so a key given it, as before.)
            Id::ViewPalettes => {
                ("view-palettes", "Right Dock", "Show the Right Dock, or fold it away")
            }
            Id::ViewProperties => {
                ("view-properties", "Properties Panel", "Show or hide only the Properties panel")
            }
            Id::ViewReference => {
                ("view-reference", "Reference Pane", "Show or hide a script's Reference")
            }
            Id::WrapLines => {
                ("wrap-lines", "Wrap Lines", "Wrap long lines at the editor's right edge")
            }
            Id::ViewLog => ("view-log", "Log", "Show the log, or fold it away"),
            Id::CopyLog => {
                ("copy-log", "Copy Log", "The whole log to the clipboard, each line with its time")
            }
            Id::SaveLog => ("save-log", "Save Log…", "The whole log into a text file"),
            Id::ClearLog => ("clear-log", "Clear Log", "Empty the log"),
            Id::CloseReport => ("close-report", "Close Report", "Close the report tab in front"),
            Id::HidePanels => (
                "hide-panels",
                "Hide All Panels",
                "Fold the tree, the palettes and the log away, or bring them back",
            ),
            Id::BringEditorsBack => (
                "bring-editors-back",
                "Bring All Editors Back",
                "Return desktop windows to the main window",
            ),
            Id::ResetLayout => (
                "reset-layout",
                "Reset Layout",
                "Put the tree, the palettes and the log back where they started",
            ),
            Id::ZoomIn => ("zoom-in", "Zoom In", "Make the whole interface one size larger"),
            Id::ZoomOut => ("zoom-out", "Zoom Out", "Make the whole interface one size smaller"),
            Id::ResetZoom => {
                ("reset-zoom", "Reset Zoom", "Bring the whole interface back to its usual size")
            }
        };
        (id.into(), label.into(), hint)
    }

    /// What its tip says beside its name (empty where it has none).
    pub(crate) fn hint(self) -> &'static str {
        self.text().2
    }

    /// Its name, as Options › Keyboard lists it.
    pub fn name(self) -> String {
        self.text().1.trim_end_matches('…').to_string()
    }

    /// The id its keys are kept under in the settings.
    pub fn id(self) -> String {
        self.text().0.into_owned()
    }

    /// Its name in a menu as things are: Undo names what it would undo, a
    /// project's Pack its file.
    pub(crate) fn label(self, app: &Moonglow) -> String {
        let ws = app.ws.as_ref();
        match self {
            // (A script's step, with the keys in its editor: not the
            // module's to name, nor one it has a name for.)
            Id::Undo | Id::Redo if app.undo_script.is_some() => self.text().1.into_owned(),
            // (A side editor's, with the pointer over it or the keys in its
            // grid: named where the editor names its steps, a hak's and a
            // 2DA's.)
            Id::Undo | Id::Redo if app.local_can_undo(self == Id::Redo).is_some() => {
                match app.local_step_name(self == Id::Redo) {
                    Some(step) => format!("{} {step}", self.text().1),
                    None => self.text().1.into_owned(),
                }
            }
            Id::Undo => match ws.and_then(|ws| ws.can_undo()) {
                Some(what) => format!("Undo {what}"),
                None => "Undo".into(),
            },
            Id::Redo => match ws.and_then(|ws| ws.can_redo()) {
                Some(what) => format!("Redo {what}"),
                None => "Redo".into(),
            },
            Id::PackTarget => match ws.and_then(|ws| ws.module.project.as_ref()) {
                Some(p) => format!("Pack {}", p.target().file),
                None => self.text().1.into_owned(),
            },
            Id::HidePanels if app.panels_hidden() => "Show All Panels".into(),
            _ => self.text().1.into_owned(),
        }
    }

    /// Whether its menu row is ticked (a panel shown), where it is one
    /// that can be.
    fn ticked(self, app: &Moonglow) -> Option<bool> {
        match self {
            // (The Right Dock not drawn, its row grayed: not ticked.)
            Id::ViewPalettes => {
                Some(app.panel_shown(self) && crate::shell::right_shown(app).is_some())
            }
            Id::ViewReference => Some(!app.settings.hide_script_reference),
            Id::WrapLines => Some(wrap_of(app).is_some_and(|w| *w)),
            Id::ViewProperties => Some(
                !app.settings.hide_properties
                    && matches!(
                        app.active_editor(),
                        Some(Tab::Area(a)) if !app.props_popped_out.contains(a)
                    ),
            ),
            Id::ViewTree | Id::ViewLog => Some(app.panel_shown(self)),
            _ => None,
        }
    }

    /// Whether it is offered at all (a project's command without a
    /// project is not).
    fn shown(self, app: &Moonglow) -> bool {
        match self {
            Id::PackTarget | Id::TakeInLeftOut => {
                app.ws.as_ref().is_some_and(|ws| ws.module.project.is_some())
            }
            Id::StopTestServer => app.local_run_under_way(),
            _ => true,
        }
    }

    /// Whether it can be chosen now.
    pub(crate) fn enabled(self, app: &Moonglow) -> bool {
        let open = app.ws.is_some();
        match self {
            Id::NewModule
            | Id::OpenModule
            | Id::OpenFolder
            | Id::Exit
            | Id::Palettes
            | Id::PlaceableGallery
            | Id::Resources
            | Id::NewTileset
            | Id::OpenTileset
            | Id::NewHak
            | Id::OpenHak
            | Id::OpenTable
            | Id::BuildHak
            | Id::TalkTable
            | Id::ReloadResources
            | Id::Options
            | Id::Plugins
            | Id::Manual
            | Id::CommandPalette
            | Id::QuickOpen
            | Id::CheckUpdates
            | Id::About
            | Id::PreviewWindow
            | Id::FullScreen
            | Id::NextTab
            | Id::PreviousTab => true,
            // (The docks' panels too: the Resources panel or the Palette
            // panel without a module.)
            Id::NextPane | Id::PreviousPane => {
                open || crate::shell::left_holds(app) || crate::shell::right_shown(app).is_some()
            }
            Id::BringEditorsBack => app.has_desktop(),
            Id::ViewLog | Id::ResetLayout => true,
            Id::ZoomIn => {
                let up = ui_scale_step(ui_scale(app), true);
                up != ui_scale(app) && up <= app.largest_ui_scale
            }
            Id::ZoomOut => ui_scale_step(ui_scale(app), false) != ui_scale(app),
            Id::ResetZoom => ui_scale(app) != 100,
            Id::CopyLog | Id::SaveLog | Id::ClearLog => !app.log.entries.is_empty(),
            Id::CloseReport => crate::dock_reports::in_front(app).is_some(),
            // (Whenever the Left Dock holds a panel: its Resources panel
            // without a module too.)
            // (Or the Outliner alone: a table's columns without a module.)
            Id::ViewTree => crate::shell::left_holds(app),
            Id::HidePanels => open,
            // (Whenever the Right Dock holds a panel: the Palette panel
            // without a module too, once asked for.)
            Id::ViewPalettes => crate::shell::right_shown(app).is_some(),
            Id::ViewProperties => open && matches!(app.active_editor(), Some(Tab::Area(_))),
            Id::ViewReference => app.dock.iter_all_tabs().any(|(_, t)| matches!(t, Tab::Script(_))),
            Id::WrapLines => wrap_of(app).is_some(),
            Id::CloseTab | Id::TabMenu => app.front_tab().is_some(),
            Id::MaximizeWindow => app.front_window_tab().is_some(),
            Id::SplitEditor => app.can_split(),
            Id::ReopenTab => !app.closed_tabs.is_empty(),
            Id::InstallPlugin => app.plugin_dir.is_some(),
            Id::Undo | Id::Redo if let Some(key) = app.undo_script => {
                app.scripts.get(&key).is_some_and(|b| b.undo.can_step(matches!(self, Id::Redo)))
            }
            // (A side editor's own or the talk table's, with the pointer
            // over it or the keys in its grid.)
            Id::Undo => app
                .local_can_undo(false)
                .unwrap_or_else(|| app.ws.as_ref().is_some_and(|ws| ws.can_undo().is_some())),
            Id::Redo => app.local_can_undo(true).unwrap_or_else(|| {
                app.ws.as_ref().is_some_and(|ws| ws.can_redo().is_some())
                    // (Not with something typed in the journal's panels
                    // waiting to be set: M4's U22 review.)
                    && !crate::journal_view::typing_pending(app)
            }),
            Id::ResizeArea
            | Id::RotateArea
            | Id::ShiftHeight
            | Id::ChangeTileset
            | Id::AreaStatistics
            | Id::ReorientCamera
            | Id::Header(_)
            | Id::AreaViewTour => shown_area(app).is_some(),
            Id::FlattenTiles => flatten_on(app).is_some(),
            Id::FillTiles => crate::tile_fill::fill_on(app, false).is_some(),
            Id::FillWithCopied => crate::tile_fill::fill_on(app, true).is_some(),
            Id::IndentToTabs | Id::IndentToSpaces => script_in_front(app).is_some(),
            Id::PackTarget => self.shown(app),
            // (A project's or a module folder's: a .mod's folder holds
            // other modules too.)
            Id::BuilderCode => crate::builder_code::root(app).is_some(),
            Id::ClaimsTable => crate::claims::kept(app),
            Id::ExportChanged => app.ws.as_ref().is_some_and(|ws| {
                ws.changed_since_opened().changed.iter().any(crate::transfer::exported_changed)
            }),
            Id::TakeInLeftOut => (app.ws.as_ref())
                .and_then(|ws| ws.module.project.as_ref())
                .is_some_and(|p| !p.left_out.is_empty()),
            Id::Save
            | Id::SaveAs
            | Id::SaveAsFolder
            | Id::SaveAsProject
            | Id::Import
            | Id::ImportFiles
            | Id::ImportFolder
            | Id::Export
            | Id::ImportConversation
            | Id::Close
            | Id::ModuleProperties
            | Id::FindInstance
            | Id::EditAreasTogether
            | Id::UpdateAllInstances
            | Id::ReplaceText
            | Id::FindReferences
            | Id::AdvancedSearch
            | Id::AreaWizard
            | Id::CreatureWizard
            | Id::Wizard(_)
            | Id::NewConversation
            | Id::Factions
            | Id::Journal
            | Id::NewScript
            | Id::ScriptEditor
            | Id::NewNui
            | Id::CompileAll
            | Id::CompileModels
            | Id::BuildModule
            | Id::PublishNwsync
            | Id::NwsyncContent
            | Id::Verify
            | Id::RoundTrip
            | Id::GoToStart
            | Id::TestModule
            | Id::TestChoose => open,
            Id::StopTestServer => app.local_run_under_way(),
        }
    }

    /// Why it cannot be chosen now, in a few words (a grayed row's tip in
    /// Quick Open); empty where it can.
    pub fn why_disabled(self, app: &Moonglow) -> &'static str {
        if self.enabled(app) {
            return "";
        }
        let open = app.ws.is_some();
        match self {
            Id::Undo => "Nothing to undo",
            Id::Redo => "Nothing to redo",
            Id::CopyLog | Id::SaveLog | Id::ClearLog => "The log is empty",
            Id::CloseReport => "No report tab is in front of the Bottom Dock",
            Id::ResizeArea
            | Id::RotateArea
            | Id::ShiftHeight
            | Id::ChangeTileset
            | Id::AreaStatistics
            | Id::ReorientCamera
            | Id::Header(_)
            | Id::AreaViewTour
                if open =>
            {
                "It acts on the area shown last, and no area's view is open"
            }
            Id::FlattenTiles if shown_area(app).is_none() => {
                "It acts on the area shown last, and no area's view is open"
            }
            Id::FlattenTiles
                if shown_area(app)
                    .and_then(|a| app.area_views.get(&a))
                    .is_some_and(|v| !crate::tile_heights::offered(v)) =>
            {
                crate::tile_heights::NO_HEIGHTS
            }
            Id::FlattenTiles => "No tiles are selected (Select Tiles)",
            Id::FillTiles | Id::FillWithCopied if shown_area(app).is_none() => {
                "It acts on the area shown last, and no area's view is open"
            }
            Id::FillTiles | Id::FillWithCopied
                if shown_area(app)
                    .and_then(|a| app.area_views.get(&a))
                    .is_none_or(|v| !v.tile_mode || v.tile_selection.is_empty()) =>
            {
                "No tiles are selected (Select Tiles)"
            }
            Id::FillTiles => crate::tile_fill::NO_BRUSH,
            Id::FillWithCopied => "Copy tiles of this tileset first (Ctrl+C)",
            Id::IndentToTabs | Id::IndentToSpaces => {
                "It acts on the script in front, or the one typed in last, and none is open"
            }
            Id::CloseTab | Id::TabMenu => "No tab is open",
            Id::MaximizeWindow => "No floating editor window is open",
            Id::SplitEditor => "The editor group in front has one tab",
            Id::ReopenTab => "No tab was closed",
            Id::InstallPlugin => "Moonglow has no plugin folder",
            Id::BuilderCode => "Open a module in a folder or a nasher project first",
            Id::ClaimsTable => "The project keeps no claims table",
            Id::TakeInLeftOut => "nasher.cfg's targets leave no files out",
            Id::StopTestServer => "No local test server is running",
            Id::ExportChanged if open && !app.unsaved_module_editors().is_empty() => {
                "Nothing changed in the module yet: save the editors with unsaved changes first"
            }
            Id::ExportChanged if open => "No resource has changed since the module was opened",
            Id::ViewTree | Id::ViewPalettes => "The dock holds no panel now",
            Id::ViewProperties if open => "Switch to an area first",
            Id::ViewReference => "No script is open",
            Id::WrapLines => "Switch to a script or a NUI window's source first",
            Id::NextPane | Id::PreviousPane => "No pane is open",
            Id::ZoomIn if ui_scale(app) >= app.largest_ui_scale => {
                "The screen has no room for a larger size"
            }
            Id::ZoomIn => "The interface is at its largest size",
            Id::ZoomOut => "The interface is at its smallest size",
            Id::ResetZoom => "The interface is at its usual size",
            _ if !open => "Open a module first",
            _ => "It cannot be used now",
        }
    }

    /// Does it.
    pub(crate) fn run(self, app: &mut Moonglow, ctx: &egui::Context) {
        let action = match self {
            Id::NewModule => Action::NewModuleDialog,
            Id::OpenModule => Action::OpenModuleDialog,
            Id::OpenFolder => Action::OpenFolderDialog,
            Id::Save => Action::Save,
            Id::SaveAs => Action::SaveAsDialog,
            Id::SaveAsFolder => Action::SaveAsFolderDialog,
            Id::SaveAsProject => Action::SaveAsProjectDialog,
            Id::Import => Action::ImportDialog,
            Id::ImportFiles => Action::ImportFilesDialog,
            Id::ImportFolder => Action::ImportFolderDialog,
            Id::Export => Action::ExportDialog(Vec::new()),
            Id::ExportChanged => Action::ExportChangedDialog,
            Id::Close => Action::Close,
            Id::Exit => Action::Quit,
            // (With the keys in a script's editor, or a menu opened from
            // it, its own step: `script_view::undo_target`.)
            Id::Undo | Id::Redo if let Some(key) = app.undo_script => {
                crate::script_view::undo(app, ctx, key, self == Id::Redo);
                return;
            }
            // A desktop grid's keyboard and pointer belong to its host.
            // Resolve them before the root draws with its own input.
            Id::Undo | Id::Redo
                if app.desktop.drawing
                    && !app.tools.history_only
                    && app.local_undo(self == Id::Redo) =>
            {
                return;
            }
            Id::Undo => Action::Undo,
            Id::Redo => Action::Redo,
            Id::ModuleProperties => Action::OpenTab(Tab::ModuleProperties),
            Id::FindReferences => Action::OpenTab(Tab::References),
            Id::AdvancedSearch => Action::OpenTab(Tab::AdvancedSearch),
            Id::AreaWizard => Action::AreaWizard,
            Id::Factions => Action::OpenTab(Tab::Factions),
            Id::Journal => Action::OpenTab(Tab::Journal),
            Id::TalkTable => Action::ShowModuleTalk,
            Id::Palettes => Action::ShowPanel(crate::Panel::Palette),
            Id::PreviewWindow => Action::ShowPanel(crate::Panel::Preview),
            Id::PlaceableGallery => Action::PlaceableGallery,
            Id::Resources => Action::ShowPanel(crate::Panel::Resources),
            Id::ReloadResources => Action::ReloadResources,
            Id::Options => Action::OptionsDialog,
            Id::CompileAll => Action::CompileScripts,
            Id::CompileModels => Action::CompileModels,
            Id::Verify => Action::Verify,
            Id::RoundTrip => Action::RoundTrip,
            // (The games running looked at before the save writes the
            // module under one.)
            Id::TestModule | Id::TestChoose if !app.test_may_start() => return,
            Id::TestModule => Action::SaveThen(Box::new(Action::TestModule)),
            Id::TestChoose => Action::SaveThen(Box::new(Action::TestModuleChoose)),
            Id::StopTestServer => {
                app.stop_local_run();
                return;
            }
            Id::PackTarget => Action::PackTarget,
            Id::TakeInLeftOut => Action::TakeInLeftOut,
            Id::Manual => Action::OpenTab(Tab::Manual),
            // The rest open a window of their own, or change what shows.
            Id::ImportConversation => {
                if let Some(path) = app.dialogs.open_file(crate::dialogs::FileKind::Story, None) {
                    app.import_conversation(&path);
                }
                return;
            }
            Id::ResizeArea => {
                if let Some(a) = shown_area(app) {
                    crate::area_reshape::open_resize(app, a);
                }
                return;
            }
            Id::RotateArea => {
                if let Some(a) = shown_area(app) {
                    app.rotate_area = Some(crate::area_reshape::RotateDraft { area: a, turns: 1 });
                }
                return;
            }
            Id::ShiftHeight => {
                if let Some(a) = shown_area(app) {
                    let cells = app
                        .area_views
                        .get(&a)
                        .filter(|v| v.tile_mode)
                        .map(|v| v.tile_selection.clone())
                        .unwrap_or_default();
                    crate::area_reshape::open_shift(app, a, cells);
                }
                return;
            }
            Id::FlattenTiles => {
                if let Some((a, cells)) = flatten_on(app) {
                    crate::tile_heights::open_flatten(app, a, cells);
                }
                return;
            }
            Id::FillTiles | Id::FillWithCopied => {
                crate::tile_fill::fill_from_menu(app, self == Id::FillWithCopied);
                return;
            }
            Id::ChangeTileset => {
                if let Some(a) = shown_area(app) {
                    crate::area_reshape::open_change_tileset(app, a);
                }
                return;
            }
            Id::FindInstance => return app.open_find_instance(),
            Id::EditAreasTogether => {
                app.area_chooser.get_or_insert_with(Default::default);
                // (Shown, open or not: M4's U29.)
                return crate::tool_sections::bring(app, crate::shell::Panel::AreasTogether);
            }
            Id::UpdateAllInstances => return app.update_all_instances(),
            Id::ReplaceText => return app.open_find_text(),
            Id::IndentToTabs | Id::IndentToSpaces => {
                let tabs = self == Id::IndentToTabs;
                // (The lines selected, where the script had the keys as the
                // menu was opened: the selection was there to see.)
                let keys = app.undo_script;
                app.script_tools.convert_indent =
                    script_in_front(app).map(|k| (k, tabs, keys == Some(k)));
                return;
            }
            Id::CreatureWizard => {
                let w = crate::creature_wizard::CreatureWizard::opened(&app.settings);
                app.creature_wizard = Some(w);
                return;
            }
            Id::BuilderCode => return crate::builder_code::open(app),
            Id::ClaimsTable => return crate::claims::open_table(app),
            Id::Wizard(kind) => {
                let w = crate::blueprint_wizard::BlueprintWizard::opened(kind, &app.settings);
                app.blueprint_wizard = Some(w);
                return;
            }
            // (Their names start with the builder's code.)
            Id::NewConversation => {
                app.new_dialog_for = None;
                app.new_dialog = Some(crate::widgets::code_start(app, mg_core::ResType::DLG));
                return;
            }
            Id::NewScript => {
                app.new_script = Some(crate::widgets::code_start(app, mg_core::ResType::NSS));
                return;
            }
            Id::ScriptEditor => return app.open_script_editor(),
            Id::NewNui => {
                app.new_nui = Some(crate::widgets::code_start(app, mg_core::ResType::JUI));
                return;
            }
            Id::NewTileset => return crate::tileset_view::new_tileset(app),
            Id::OpenTileset => return crate::tileset_view::open(app),
            Id::NewHak => return crate::hak_view::new_hak(app),
            Id::OpenHak => return crate::hak_view::open_hak(app),
            Id::OpenTable => return crate::table_view::open_table_window(app),
            Id::BuildHak => return crate::hak_view::build_from_folder(app),
            Id::BuildModule => {
                // (With the choices made last time, in any module.)
                let kept = &app.settings.build_module;
                app.build.get_or_insert_with(|| crate::build_view::BuildWindow::from_choices(kept));
                return;
            }
            Id::PublishNwsync => return crate::nwsync_view::open(app),
            Id::NwsyncContent => return crate::nwsync_content_view::open(app),
            Id::AreaStatistics => {
                app.area_stats = shown_area(app);
                if app.area_stats.is_some() {
                    crate::dock_reports::bring(app, crate::shell::Panel::ResourcesUsed);
                }
                return;
            }
            Id::Plugins => {
                app.actions.push(Action::OpenTab(crate::Tab::Plugins));
                return;
            }
            Id::InstallPlugin => return app.install_plugin(),
            Id::CommandPalette => return app.quick_open.open_with(crate::quick_open::COMMANDS),
            Id::QuickOpen => return app.quick_open.open_with(""),
            Id::About => {
                app.about = true;
                return;
            }
            Id::CheckUpdates => return crate::updates::check_now(app),
            Id::GoToStart => {
                crate::area_view::go_to_start(app);
                return;
            }
            Id::ReorientCamera => {
                if let Some(view) = shown_area(app).and_then(|a| app.area_views.get_mut(&a)) {
                    crate::area_view::tools::reorient(view);
                }
                return;
            }
            Id::Header(crate::area_view::controls::Toggle::TileProperties) => {
                let s = &mut app.settings;
                s.hide_tile_properties = !s.hide_tile_properties;
                if !s.hide_tile_properties {
                    app.actions.push(Action::ShowPanel(crate::Panel::TileProperties));
                }
                return;
            }
            // (Done by the header, as a click on the toggle would be.)
            Id::Header(toggle) => {
                if let Some(view) = shown_area(app).and_then(|a| app.area_views.get_mut(&a)) {
                    view.asked.push(toggle);
                }
                return;
            }
            Id::AreaViewTour => {
                app.area_tour = shown_area(app);
                return;
            }
            Id::FullScreen => {
                let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
                return;
            }
            Id::CloseTab => match app.front_tab() {
                Some(tab) => Action::CloseTabs(vec![tab]),
                None => return,
            },
            Id::MaximizeWindow => match app.front_window_tab() {
                Some(tab) => Action::ToggleMaximize(tab),
                None => return,
            },
            Id::SplitEditor => Action::SplitEditor,
            Id::TabMenu => return app.ask_tab_menu(ctx),
            Id::NextTab => return app.step_tab(1),
            Id::PreviousTab => return app.step_tab(-1),
            Id::ReopenTab => return app.reopen_tab(),
            Id::NextPane => return app.step_pane(ctx, 1),
            Id::PreviousPane => return app.step_pane(ctx, -1),
            Id::ViewTree | Id::ViewPalettes | Id::ViewLog => {
                let shown = app.panel_shown(self);
                return app.show_panel(self, !shown);
            }
            Id::ViewProperties => {
                if let Some(Tab::Area(area)) = app.active_editor().cloned() {
                    let shown =
                        !app.settings.hide_properties && !app.props_popped_out.contains(&area);
                    if shown {
                        app.settings.hide_properties = true;
                    } else {
                        app.settings.hide_properties = false;
                        app.props_popped_out.remove(&area);
                        app.show_dock_panel(crate::Panel::Properties);
                    }
                }
                return;
            }
            Id::ViewReference => {
                app.settings.hide_script_reference = !app.settings.hide_script_reference;
                return;
            }
            Id::WrapLines => {
                if let Some(wrap) = wrap_of_mut(app) {
                    *wrap = !*wrap;
                }
                return;
            }
            Id::HidePanels => {
                let show = app.panels_hidden();
                // (A Right Dock not drawn keeps its fold for the next area.)
                let right = crate::shell::right_shown(app).is_some();
                for panel in [Id::ViewTree, Id::ViewPalettes] {
                    if panel != Id::ViewPalettes || right {
                        app.show_panel(panel, show);
                    }
                }
                // (The Bottom Dock as a whole, on whichever tab it shows.)
                app.settings.hide_log = !show;
                return;
            }
            Id::BringEditorsBack => return app.bring_back(ctx),
            Id::ResetLayout => return app.reset_layout(ctx),
            Id::ZoomIn | Id::ZoomOut => {
                return set_ui_scale(app, ui_scale_step(ui_scale(app), self == Id::ZoomIn));
            }
            Id::ResetZoom => return set_ui_scale(app, 100),
            Id::CopyLog => return app.copy_log(ctx),
            Id::CloseReport => {
                if let Some(p) = crate::dock_reports::in_front(app) {
                    crate::dock_reports::close(app, p);
                }
                return;
            }
            Id::SaveLog => return app.save_log(),
            Id::ClearLog => return app.log.clear(),
        };
        app.actions.push(action);
    }
}

/// The interface size in use: the setting's, within the sizes offered (a
/// settings file's 0 or 60000 would break the window) and no larger than
/// the screen holds ([`largest_fitting_ui_scale`]).
pub(crate) fn ui_scale(app: &Moonglow) -> u16 {
    let sizes = crate::options::UI_SCALES;
    let scale = app.settings.ui_scale.unwrap_or(100);
    scale.clamp(sizes[0], sizes[sizes.len() - 1]).min(app.largest_ui_scale.max(sizes[0]))
}

/// Where the context keeps [`Moonglow::largest_ui_scale`] (for Options'
/// Interface size row).
pub(crate) fn largest_ui_scale_id() -> egui::Id {
    egui::Id::unique("largest-ui-scale")
}

/// Why an interface size is not offered (View › Interface Size, Options).
pub(crate) const NO_ROOM_FOR_SIZE: &str = "The screen has no room for this size";

/// The interface size for a zoom egui kept from a run before (egui's own
/// Ctrl with + and - changed it without the setting): the nearest size
/// offered, `None` for the usual size.
pub(crate) fn ui_scale_kept_from_zoom(zoom: f32) -> Option<u16> {
    let per_cent = zoom * 100.0;
    let nearest = crate::options::UI_SCALES
        .into_iter()
        .min_by(|a, b| {
            (f32::from(*a) - per_cent).abs().total_cmp(&(f32::from(*b) - per_cent).abs())
        })
        .unwrap_or(100);
    (zoom.is_finite() && (zoom - 1.0).abs() > 0.001 && nearest != 100).then_some(nearest)
}

/// The largest size offered at which a window of `least` points fits a
/// screen of `monitor` points (measured at the zoom `zoom`): at 300%
/// a 1366×768 screen cannot hold the least window. Every size when the
/// screen's size is not known; the smallest when none fits.
pub(crate) fn largest_fitting_ui_scale(
    monitor: Option<egui::Vec2>,
    zoom: f32,
    least: egui::Vec2,
) -> u16 {
    let sizes = crate::options::UI_SCALES;
    let Some(monitor) = monitor.filter(|m| m.x > 0.0 && m.y > 0.0) else {
        return sizes[sizes.len() - 1];
    };
    // (In pixels the screen is monitor × zoom × the system's scale, and
    // the least window least × size × the same: the system's scale goes.)
    let room = (monitor * zoom / least).min_elem() * 100.0;
    sizes.into_iter().filter(|&s| f32::from(s) <= room + 0.01).max().unwrap_or(sizes[0])
}

/// The size of [`crate::options::UI_SCALES`] one step up from `now` (or
/// down), `now` itself at the end; a size between two steps (a settings
/// file's own) goes to the next one.
pub(crate) fn ui_scale_step(now: u16, up: bool) -> u16 {
    let sizes = crate::options::UI_SCALES;
    let next = match up {
        true => sizes.iter().copied().find(|&s| s > now),
        false => sizes.iter().rev().copied().find(|&s| s < now),
    };
    next.unwrap_or(now)
}

/// The interface set to `scale` per cent (View › Interface Size and its
/// keys): the setting, at once, and the open Options window's row with it.
fn set_ui_scale(app: &mut Moonglow, scale: u16) {
    app.settings.ui_scale = (scale != 100).then_some(scale);
    if let Some(draft) = &mut app.options {
        draft.ui_scale = scale;
    }
}

/// The area the commands about "the area" mean: the one shown last, while
/// its view is open.
pub(crate) fn shown_area(app: &Moonglow) -> Option<mg_core::ResRef> {
    app.palette.area.filter(|a| app.area_views.contains_key(a))
}

/// What Edit › Flatten Tiles… acts on: the area shown last and its tiles
/// selected in Select Tiles, where its tileset has heights.
fn flatten_on(app: &Moonglow) -> Option<(mg_core::ResRef, Vec<(u32, u32)>)> {
    let a = shown_area(app)?;
    let v = app.area_views.get(&a).filter(|v| v.tile_mode && !v.tile_selection.is_empty())?;
    crate::tile_heights::offered(v).then(|| (a, v.tile_selection.clone()))
}

/// The Wrap Lines setting of the kind of editor in front (the tab in front
/// of the pane with the focus): a script's, or a NUI window's source's.
/// With neither there, the script Edit's Convert Indentation would take
/// ([`script_in_front`]: the one last typed in, or the only one open), or
/// the source group where one is open and no script is.
fn wrap_of(app: &Moonglow) -> Option<&bool> {
    match wrap_kind(app)? {
        true => Some(&app.settings.wrap_script_lines),
        false => Some(&app.settings.wrap_nui_source_lines),
    }
}

/// [`wrap_of`], to change.
fn wrap_of_mut(app: &mut Moonglow) -> Option<&mut bool> {
    match wrap_kind(app)? {
        true => Some(&mut app.settings.wrap_script_lines),
        false => Some(&mut app.settings.wrap_nui_source_lines),
    }
}

/// [`wrap_of`]'s kind of editor: a script's (`true`), a NUI source's.
fn wrap_kind(app: &Moonglow) -> Option<bool> {
    match app.front_tab() {
        Some(Tab::Script(_)) => Some(true),
        Some(Tab::NuiSource(_)) => Some(false),
        // (A NUI design in front with its source open: the source's, not
        // that of the event script it may have opened.)
        Some(Tab::Nui(k)) if app.dock.find_tab(&Tab::NuiSource(k)).is_some() => Some(false),
        _ if script_in_front(app).is_some() => Some(true),
        _ => app.dock.iter_all_tabs().any(|(_, t)| matches!(t, Tab::NuiSource(_))).then_some(false),
    }
}

/// The script the script commands mean: the one whose editor is the tab
/// in front, else (a script in a window of its own) the one whose editor
/// had the keyboard last, else the only one open. (Open: with a tab. A
/// script whose tab closed keeps its editor's state for the session.)
fn script_in_front(app: &Moonglow) -> Option<mg_resman::ResKey> {
    let open = |k: &mg_resman::ResKey| app.scripts.contains_key(k) && app.script_open(k);
    match app.front_tab() {
        Some(Tab::Script(k)) if open(&k) => Some(k),
        _ => app.script_tools.last_typed.filter(open).or_else(|| {
            let mut keys = app.scripts.keys().filter(|k| app.script_open(k));
            keys.next().filter(|_| keys.next().is_none()).copied()
        }),
    }
}

/// The name of the command with the id `id`, as Options › Keyboard lists
/// it: what a key command that works anywhere is called
/// ([`keys::Cmd::name`]). (The names by id, made once; the id itself for
/// one that is no command.)
pub(crate) fn general_name(id: &'static str) -> &'static str {
    static NAMES: std::sync::OnceLock<std::collections::HashMap<String, String>> =
        std::sync::OnceLock::new();
    let names = NAMES.get_or_init(|| Id::all().into_iter().map(|c| (c.id(), c.name())).collect());
    names.get(id).map_or(id, String::as_str)
}

/// A command's or a key command's name, by the id its keys are kept under.
pub fn name_of(id: &str) -> String {
    Id::all()
        .into_iter()
        .find(|c| c.id() == id)
        .map(Id::name)
        .or_else(|| keys::Cmd::from_id(id).map(|c| c.name().to_string()))
        .unwrap_or_else(|| id.to_string())
}

/// A command asked for by its key while a text field that sets its text
/// when the keyboard leaves it held what was typed: the keyboard leaves
/// it, and the command is run a frame on, with what was typed set.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum AfterText {
    /// One of the window's own.
    Command(Id),
    /// A plugin's (it reads the module as the command begins).
    Plugin { plugin: String, command: String },
    /// The project's (`moonglow.toml`'s `[commands]`).
    Project(String),
}

/// Asks for `after` to be run now, or a frame on if a text field typed in
/// holds the keyboard (see [`AfterText`]).
fn run_after_text(app: &mut Moonglow, ui: &Ui, after: AfterText) {
    if crate::widgets::leave_text(ui.ctx()) {
        app.command_after_text = Some(after);
        ui.ctx().request_repaint();
    } else {
        run_after(app, ui, after);
    }
}

fn run_after(app: &mut Moonglow, ui: &Ui, after: AfterText) {
    match after {
        AfterText::Command(id) => {
            if id.enabled(app) {
                id.run(app, ui.ctx());
            }
        }
        // (Begun with the frame's actions, after the fields are drawn:
        // egui says a field lost the keyboard in two frames, and one whose
        // text a plugin's edits changed before it was drawn would set what
        // was typed again, over them.)
        AfterText::Plugin { plugin, command } => {
            if app.ws.is_some() {
                let selected = app.plugin_selection();
                let values = Default::default();
                let open = None;
                app.actions.push(Action::RunPluginCommand {
                    plugin,
                    command,
                    selected,
                    values,
                    open,
                });
            }
        }
        AfterText::Project(name) => app.actions.push(Action::ProjectCommand(name)),
    }
}

/// The commands whose key was pressed, run (a key pressed for a command
/// that cannot be chosen now is still used up).
pub(crate) fn keys_pressed(app: &mut Moonglow, ui: &Ui) {
    // (A letter given to a command stays a letter in a text field.)
    let typing = ui.memory(|m| m.focused().is_some());
    // (And Undo and Redo are the text field's that has been typed in since
    // it got the keyboard: its own typing is taken back, not the module's
    // last change, which may be in an area nobody is looking at. GitHub
    // issue 18. A field only stepped into, or left, has nothing of its
    // own to take back: there they are the module's.)
    let focused = ui.memory(|m| m.focused());
    if app.text_typed.is_some() && app.text_typed != focused {
        app.text_typed = None;
    }
    // (A list with the keyboard is no text: its Delete removes rows, and
    // Undo after it is the module's.)
    let edits = ui.ctx().egui_wants_keyboard_input()
        && !crate::list_keys::has_keyboard(ui.ctx())
        && ui.input(|i| {
            i.events.iter().any(|e| match e {
                egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Cut => true,
                egui::Event::Key { key, pressed: true, .. } => {
                    matches!(key, egui::Key::Backspace | egui::Key::Delete)
                }
                _ => false,
            })
        });
    if edits {
        app.text_typed = focused;
    }
    // (A script's editor keeps them whenever it has the keyboard: Enter's
    // indent, Tab, a completion and a replacement are its steps as much
    // as typing is, and it has them still after the keyboard went to its
    // Find field and came back.)
    let in_text = (app.text_typed.is_some() && ui.ctx().egui_wants_keyboard_input())
        || crate::script_view::has_keys(app, ui.ctx());
    // A command kept from the frame before (see below): run now.
    if let Some(after) = app.command_after_text.take() {
        run_after(app, ui, after);
    }
    if !ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))) {
        return;
    }
    // (Undo and Redo's keys of Options › Keyboard in a script's editor:
    // its own history's, as the menu's are. Taken before the editor is
    // drawn, so that its own Ctrl+Z doesn't take a second step.)
    let script = crate::script_view::with_keys(app, ui.ctx());
    // (Quick Open's field has the keys: what changes the module or a tab
    // waits, its keys left to the field, Ctrl+Z its own undo:
    // `quick_open::runs_from_field`.)
    let searching = focused == Some(crate::quick_open::field_id());
    for &id in Id::all_slice() {
        if id == Id::TabMenu && crate::shell::keys_blocked(ui.ctx()) {
            continue;
        }
        if searching && !crate::quick_open::runs_from_field(id) {
            continue;
        }
        if let (Some(key), Id::Undo | Id::Redo) = (script, id) {
            if ui.input_mut(|i| app.keymap.consume_outside_text(i, &id.id(), typing)) {
                crate::script_view::undo(app, ui.ctx(), key, id == Id::Redo);
            }
            continue;
        }
        if in_text && matches!(id, Id::Undo | Id::Redo) {
            continue;
        }
        let pressed = ui.input_mut(|i| app.keymap.consume_outside_text(i, &id.id(), typing));
        // The Save key in a script editor that has the keyboard is that
        // script's Save (as Aurora's script editor's Ctrl+S): its text
        // into the module, not the module to its file (El Grillo's
        // request). File › Save is the module's still.
        if pressed
            && id == Id::Save
            && let Some(script) = crate::script_view::with_keys(app, ui.ctx())
        {
            app.actions.push(crate::Action::SaveScript(script));
            continue;
        }
        if pressed && id.enabled(app) {
            // Quick Open by its keys: the keys go back, at its Escape, to
            // the widget that has them now (before a field typed in gives
            // them up for the command below). Any other command closes it.
            if matches!(id, Id::QuickOpen | Id::CommandPalette) {
                if !app.quick_open.open {
                    app.quick_open.return_to =
                        focused.filter(|f| *f != crate::quick_open::field_id());
                }
            } else {
                app.quick_open.close(ui.ctx(), false);
            }
            // With a text field typed in that sets its text when the
            // keyboard leaves it, the keyboard leaves it first and the
            // command is run a frame on: one that closes the field's tab,
            // goes to another or saves would else be done without what
            // was typed. (Wrap Lines only lays the text out again, the
            // field's own included: it keeps the keyboard there.)
            // Tab Menu hands focus back to the editor on Escape.
            if matches!(id, Id::WrapLines | Id::TabMenu) {
                run_after(app, ui, AfterText::Command(id));
            } else {
                run_after_text(app, ui, AfterText::Command(id));
            }
        }
    }
    // The plugins' commands, after the window's own: a key both have is
    // the window's. (They too wait for a field typed in to set its text:
    // a plugin reads the module as its command begins.)
    let plugin_commands = app.plugin_commands_cached();
    for c in plugin_commands.iter() {
        if searching {
            break;
        }
        let pressed = ui.input_mut(|i| app.keymap.consume_outside_text(i, &c.key_id, typing));
        if pressed && app.ws.is_some() {
            app.quick_open.close(ui.ctx(), false);
            let after = AfterText::Plugin { plugin: c.plugin.clone(), command: c.command.clone() };
            run_after_text(app, ui, after);
        }
    }
    // And the project's.
    let project = crate::project_commands::commands(app).map(|(_, c)| c).unwrap_or_default();
    for c in project {
        if searching {
            break;
        }
        let id = crate::project_commands::key_id(&c.name);
        let pressed = ui.input_mut(|i| app.keymap.consume_outside_text(i, &id, typing));
        if pressed && c.run.is_some() {
            app.quick_open.close(ui.ctx(), false);
            run_after_text(app, ui, AfterText::Project(c.name));
        }
    }
}

/// The menus by the keyboard (GitHub issue 9): which row of the open menu
/// the keys are at, and of its submenu if one is open.
#[derive(Debug, Clone, Default)]
pub struct MenuKeys {
    /// The row the keys are at, in the menu (`[row]`) or in a submenu of
    /// it (`[row of the submenu's entry, row in it]`). Empty: the pointer
    /// has the menus, and no row is marked.
    path: Vec<usize>,
    /// Each level's rows as last drawn: whether each can be chosen.
    rows: Vec<Vec<bool>>,
    /// And the letter each begins with (lower case), for a letter typed.
    initials: Vec<Vec<char>>,
    /// Enter or Space was pressed: the marked row is chosen as it is drawn.
    choose: bool,
    /// Right was pressed: a submenu's entry opens it.
    into: bool,
    /// Alt went down, and nothing else has been pressed since.
    alt_alone: bool,
    /// Left or Escape left a submenu: its entry closes it as it is drawn.
    close_sub: bool,
    /// The keys moved the marked row: it is scrolled into view as it is
    /// drawn (a menu taller than the window, EM-2).
    reveal: bool,
    /// Where the marked row was last drawn ([`crate::Moonglow::menu_marked_row`]).
    pub(crate) marked: Option<egui::Rect>,
}

impl MenuKeys {
    /// Whether the keys are at row `row` of `level`.
    fn at(&self, level: usize, row: usize) -> bool {
        self.path.len() == level + 1 && self.path[level] == row
    }

    /// The marked row moved by `by`, round the ends, past rows that can't
    /// be chosen.
    fn step(&mut self, by: isize) {
        let Some(level) = self.path.len().checked_sub(1) else { return };
        let Some(rows) = self.rows.get(level).filter(|r| r.iter().any(|on| *on)) else { return };
        let n = rows.len() as isize;
        let mut at = self.path[level] as isize;
        for _ in 0..n {
            at = (at + by).rem_euclid(n);
            if rows[at as usize] {
                break;
            }
        }
        self.path[level] = at as usize;
    }

    /// The marked row moved to the next that begins with `letter`, round
    /// the ends (from the top where none is marked).
    fn seek(&mut self, letter: char) {
        if self.path.is_empty() {
            self.path = vec![usize::MAX];
        }
        let level = self.path.len() - 1;
        let (Some(rows), Some(initials)) = (self.rows.get(level), self.initials.get(level)) else {
            return;
        };
        let n = rows.len();
        let from = self.path[level];
        let found = (1..=n)
            .map(|by| if from == usize::MAX { by - 1 } else { (from + by) % n })
            .find(|at| rows[*at] && initials.get(*at) == Some(&letter));
        match found {
            Some(at) => self.path[level] = at,
            None if from == usize::MAX => self.path[level] = self.first(level),
            None => {}
        }
    }

    /// The first row of a level that can be chosen.
    fn first(&self, level: usize) -> usize {
        self.rows.get(level).and_then(|r| r.iter().position(|on| *on)).unwrap_or(0)
    }
}

/// The menu bar, from [`MENUS`]. By the mouse as egui has it, and: with a
/// menu open, the pointer over another menu's name opens that one. By the
/// keyboard: Alt (pressed and let go alone) or F10 opens the first menu,
/// and closes the menus (F10 over an area's view is Select Tiles there,
/// while that is its key); Left and Right go from menu to menu, round the
/// ends; Up and Down from row to row, past separators and rows that can't
/// be chosen; Enter or Space chooses; Right opens a submenu, Left closes
/// it; Escape closes the submenu the keys are in, else the menus. Alt and
/// a menu's first letter (underlined) opens that menu; with a menu open, a
/// letter goes to the next row that begins with it.
pub(crate) fn menu_bar(app: &mut Moonglow, ui: &mut Ui) {
    use egui::{Key, Modifiers, Popup};
    let ctx = ui.ctx().clone();
    // A letter pressed: with Alt alone held, a menu's (unless a command
    // was given Alt and that letter in Options › Keyboard: the command's
    // then); with a menu open and nothing held, a row's. Taken from the
    // frame's keys, with the text it typed.
    let keymap = &app.keymap;
    let letter = |alt: bool| {
        ctx.input_mut(|i| {
            let m = i.modifiers;
            if m.alt != alt || m.ctrl || m.shift || m.command {
                return None;
            }
            let found = i.events.iter().find_map(|e| match e {
                egui::Event::Key { key, pressed: true, repeat: false, .. }
                    if !(alt && keymap.bound(e)) =>
                {
                    let name = key.name();
                    let c = name.chars().next().filter(|c| name.len() == 1 && c.is_alphabetic())?;
                    Some((*key, c.to_ascii_lowercase()))
                }
                _ => None,
            })?;
            if alt && !MENUS.iter().any(|(name, _)| initial(name) == found.1) {
                return None;
            }
            i.events.retain(|e| match e {
                egui::Event::Key { key, .. } => *key != found.0,
                egui::Event::Text(t) => !t.eq_ignore_ascii_case(&found.1.to_string()),
                _ => true,
            });
            Some(found.1)
        })
    };
    let mnemonic = letter(true);
    // Alt alone: down, then up with no key or button between.
    let (alt_down, other) = ctx.input(|i| {
        // (Alt+Tab to another program and back is not Alt alone: the
        // window lost the keyboard meanwhile. Nor is Alt held while a
        // button is down: a door dragged off its hooks, one dropped from
        // the palette freely.)
        let other = i.pointer.any_pressed()
            || i.pointer.any_down()
            || i.pointer.any_released()
            || !i.focused
            || i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::WindowFocused(_)
                )
            });
        (i.modifiers.alt && i.focused, other)
    });
    let was = std::mem::replace(&mut app.menu_keys.alt_alone, alt_down);
    let alt_released = was && !alt_down && !other && !app.menu_alt_spoiled;
    if !alt_down {
        app.menu_alt_spoiled = false;
    } else if other || ctx.input(|i| i.modifiers.ctrl || i.modifiers.shift) {
        app.menu_alt_spoiled = true;
    }
    // F10 with the pointer over an area editor (its header, shelf or view)
    // is that editor's while it is Select Tiles' key there (Aurora's),
    // unless a menu is open to close.
    let areas = std::mem::take(&mut app.area_hovered)
        && app.menu_open.is_none()
        && ctx.input(|i| app.keymap.pressed(i, crate::keys::Cmd::SelectTiles));
    // (F10 alone: egui's NONE matches Shift too, and Shift+F10 opens a
    // focused row's menu, M4's U23 fix.)
    let f10 =
        |i: &mut egui::InputState| !i.modifiers.shift && i.consume_key(Modifiers::NONE, Key::F10);
    let toggle = alt_released || (!areas && ctx.input_mut(f10));

    let mut tops: Vec<(egui::Id, egui::Response)> = Vec::new();
    let mut keys = std::mem::take(&mut app.menu_keys);
    let was_open = app.menu_open;
    // (Read before the menus are drawn: a row chosen is chosen this frame.)
    let pressed = |key: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key));
    if was_open.is_some() && !ctx.egui_wants_keyboard_input() {
        // (The arrow keys are the menus' here, not egui's own menu keys,
        // which since 0.37 move the keyboard's focus from row to row and
        // would take Enter for the row they had come to.)
        ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        let path = keys.path.clone();
        if pressed(Key::ArrowDown) {
            if keys.path.is_empty() {
                keys.path = vec![keys.first(0)];
            } else {
                keys.step(1);
            }
        }
        if pressed(Key::ArrowUp) {
            if keys.path.is_empty() {
                keys.path = vec![keys.first(0)];
            }
            keys.step(-1);
        }
        keys.choose = pressed(Key::Enter) || pressed(Key::Space);
        keys.into = false;
        if let Some(c) = letter(false) {
            keys.seek(c);
        }
        // Escape in a submenu closes that one; else egui closes the menus.
        if keys.path.len() > 1 && pressed(Key::Escape) {
            keys.path.pop();
            keys.close_sub = true;
        }
        keys.reveal = keys.path != path;
    }
    let mut switch: Option<isize> = None;
    if was_open.is_some() {
        if pressed(Key::ArrowLeft) {
            if keys.path.len() > 1 {
                keys.path.pop();
                keys.close_sub = true;
            } else {
                switch = Some(-1);
            }
        }
        if pressed(Key::ArrowRight) {
            // (A submenu's entry takes it, as it is drawn; else the next menu.)
            keys.into = true;
        }
    }
    app.menu_keys = keys;
    app.menu_keys.marked = None;
    for level in &mut app.menu_keys.rows {
        level.clear();
    }
    for level in &mut app.menu_keys.initials {
        level.clear();
    }

    // (The suite's menus: titles hovered `raised`, open and rows hovered
    // `accent-fill`.)
    let config = egui::containers::menu::MenuConfig::new().style(mg_uikit::menu_style);
    // (egui's menu bar takes the width it is given: given the menus' own,
    // as they took it in the last frame, the Top Bar's buttons follow
    // them. When that changes, the frame is drawn again.)
    let width_id = ui.scope_id().with("menu-bar-width");
    let start = ui.cursor().min.x;
    let width = ui.data(|d| d.get_temp::<f32>(width_id)).unwrap_or(ui.available_width());
    let size = egui::vec2(width.min(ui.available_width()), ui.available_height());
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        type MenuJobs = (u32, egui::FontFamily, std::sync::Arc<[egui::WidgetText]>);
        let font = egui::TextStyle::Button.resolve(ui.style());
        let jobs_id = ui.scope_id().with("menu-bar-jobs");
        let font_key = (font.size.to_bits(), font.family.clone());
        let jobs = ui
            .data(|d| d.get_temp::<MenuJobs>(jobs_id))
            .filter(|(s, f, _)| *s == font_key.0 && *f == font_key.1)
            .map(|(_, _, j)| j)
            .unwrap_or_else(|| {
                let color = egui::Color32::PLACEHOLDER;
                let plain = egui::TextFormat { font_id: font, color, ..Default::default() };
                let under =
                    egui::TextFormat { underline: egui::Stroke::new(1.0, color), ..plain.clone() };
                let made: std::sync::Arc<[egui::WidgetText]> = MENUS
                    .iter()
                    .map(|(name, _)| {
                        let mut job = egui::text::LayoutJob::default();
                        let split = name.chars().next().map_or(0, char::len_utf8);
                        job.append(&name[..split], 0.0, under.clone());
                        job.append(&name[split..], 0.0, plain.clone());
                        egui::WidgetText::LayoutJob(std::sync::Arc::new(job))
                    })
                    .collect();
                ui.data_mut(|d| d.insert_temp(jobs_id, (font_key.0, font_key.1, made.clone())));
                made
            });
        egui::MenuBar::new().style(mg_uikit::menu_bar_style).config(config).ui(ui, |ui| {
            for ((_, items), job) in MENUS.iter().zip(jobs.iter()) {
                let (response, _) =
                    egui::containers::menu::MenuButton::new(job.clone()).ui(ui, |ui| {
                        mg_uikit::menu_scroll(ui, |ui| {
                            app.menu_row = vec![0];
                            menu(app, ui, items, 0);
                        })
                    });
                tops.push((Popup::default_response_id(&response), response));
            }
        });
    });
    if let Some((_, last)) = tops.last() {
        let measured = (last.rect.right() - start).ceil();
        if (measured - width).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(width_id, measured));
            ui.ctx().request_discard("the menu bar's width changed");
        }
    }

    let open = tops.iter().position(|(id, _)| Popup::is_id_open(&ctx, *id));
    let n = tops.len() as isize;
    let mut go = None;
    let by_letter = mnemonic.and_then(|c| MENUS.iter().position(|(name, _)| initial(name) == c));
    match open {
        Some(now) => {
            // Right, on a row that is no submenu's: the next menu.
            if std::mem::take(&mut app.menu_keys.into) {
                switch = Some(1);
            }
            if let Some(by) = switch {
                go = Some((now as isize + by).rem_euclid(n) as usize);
            }
            // The pointer over another menu's name opens it.
            let hovered = tops.iter().position(|(_, r)| r.hovered());
            if let Some(h) = hovered.filter(|h| *h != now)
                && ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
            {
                go = Some(h);
                app.menu_keys.path.clear();
            }
            if toggle {
                Popup::close_all(&ctx);
                app.menu_keys.path.clear();
                go = None;
            }
            // (The pointer moved over the menu: it has the rows again.)
            if ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO) && switch.is_none() {
                app.menu_keys.path.clear();
            }
        }
        None => {
            app.menu_keys.path.clear();
            if toggle && !Popup::is_any_open(&ctx) {
                go = Some(0);
            }
        }
    }
    if let Some(to) = by_letter.filter(|to| Some(*to) != open) {
        go = Some(to);
    }
    if let Some(to) = go {
        Popup::open_id(&ctx, tops[to].0);
        // (Opened by a key: its first row marked, once it has been drawn.)
        let keyed = switch.is_some() || toggle || by_letter.is_some();
        app.menu_keys.path = if keyed { vec![usize::MAX] } else { Vec::new() };
        ctx.request_repaint();
    }
    // A menu opened by a key marks its first row that can be chosen.
    if app.menu_keys.path == [usize::MAX] && open.is_some() && go.is_none() {
        app.menu_keys.path = vec![app.menu_keys.first(0)];
        ctx.request_repaint();
    }
    app.menu_keys.choose = false;
    app.menu_keys.close_sub = false;
    app.menu_keys.reveal = false;
    app.menu_open = tops.iter().position(|(id, _)| Popup::is_id_open(&ctx, *id));
    // A menu opened from a script's editor and closed with nothing chosen
    // (Escape, Alt or F10, a click on its name) gives the keys back to the
    // editor, so that Ctrl+Z after it is the script's still. (A click
    // elsewhere is a click outside the editor: the keys stay nowhere.)
    let unused = ctx.input(|i| i.key_pressed(Key::Escape))
        || toggle
        || tops.iter().any(|(_, r)| r.clicked());
    if was_open.is_some() && app.menu_open.is_none() && unused {
        crate::script_view::give_keys_back(app, &ctx);
    }
}

/// The letter a menu's or a row's name begins with (past a tick or
/// spaces before it), lower case.
fn initial(name: &str) -> char {
    let first = name.chars().find(|c| c.is_alphanumeric());
    first.map_or(' ', |c| c.to_lowercase().next().unwrap_or(c))
}

/// A menu row's keys (beside its name), laid out by the row and painted
/// by [`add_entry`] in the color its state gives (`mg_uikit::MenuKeys`):
/// `on-fill` where the row is lit, under the pointer or the keys' cursor
/// (the weak text did not read on the menu's `accent-fill`). None where
/// it has no keys.
fn keys_of(ui: &Ui, key: String) -> Option<mg_uikit::MenuKeys> {
    (!key.is_empty()).then(|| mg_uikit::MenuKeys::new(ui, key))
}

/// A row of a menu, for the keys: counted, marked where the keys are at
/// it, and chosen by Enter. Returns the button to draw, and whether the
/// keys chose it.
fn row<'a>(
    app: &mut Moonglow,
    ui: &Ui,
    level: usize,
    name: &str,
    entry: egui::Button<'a>,
    enabled: bool,
) -> (egui::Button<'a>, bool) {
    if app.menu_row.len() <= level {
        app.menu_row.resize(level + 1, 0);
    }
    let index = app.menu_row[level];
    app.menu_row[level] += 1;
    if app.menu_keys.rows.len() <= level {
        app.menu_keys.rows.resize(level + 1, Vec::new());
    }
    app.menu_keys.rows[level].push(enabled);
    if app.menu_keys.initials.len() <= level {
        app.menu_keys.initials.resize(level + 1, Vec::new());
    }
    app.menu_keys.initials[level].push(initial(name));
    let at = app.menu_keys.at(level, index);
    let chosen = at && enabled && std::mem::take(&mut app.menu_keys.choose);
    // (The row the keys came to, in view in a menu taller than the window,
    // EM-2: the row goes where the cursor is, a row high.)
    if at {
        let high = ui.spacing().interact_size.y;
        let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(1.0, high));
        if std::mem::take(&mut app.menu_keys.reveal) {
            ui.scroll_to_rect(rect, None);
        }
        app.menu_keys.marked = Some(rect.with_max_x(ui.max_rect().right()));
    }
    (entry.selected(at), chosen)
}

/// A submenu's entry: a row for the keys, opened by Right or Enter (and
/// kept open while the keys are in it), its own rows a level deeper.
fn submenu(
    app: &mut Moonglow,
    ui: &mut Ui,
    level: usize,
    name: &str,
    enabled: bool,
    contents: impl FnOnce(&mut Moonglow, &mut Ui),
) -> egui::Response {
    use egui::containers::menu::{MenuState, SubMenu};
    let (button, chosen) = row(app, ui, level, name, egui::Button::new(name), enabled);
    let index = app.menu_row[level] - 1;
    let at = app.menu_keys.at(level, index);
    let inside = app.menu_keys.path.len() == level + 2 && app.menu_keys.path[level] == index;
    let enter = at && enabled && (chosen || app.menu_keys.into);
    if enter {
        app.menu_keys.into = false;
        app.menu_keys.path.push(usize::MAX);
    }
    if !enabled {
        return ui.add_enabled(false, button);
    }
    if enter || inside {
        // (Held open for the keys: the pointer is elsewhere. Said before
        // the entry is drawn, and as shown, or the menu forgets it.)
        let id = SubMenu::id_from_widget_id(ui.next_auto_id());
        MenuState::mark_shown(ui.ctx(), id);
        MenuState::from_ui(ui, |state, _| state.open_item = Some(id));
    }
    if at && std::mem::take(&mut app.menu_keys.close_sub) {
        MenuState::from_ui(ui, |state, _| state.open_item = None);
        ui.ctx().request_repaint();
    }
    // (Its words and a chevron: `mg_uikit`'s submenu row.)
    let entry = mg_uikit::IconButton::new(Icon::ChevronRight, name)
        .label(mg_uikit::Label::WordsOnly)
        .selected(at);
    let response = entry
        .menu(ui, |ui| {
            if app.menu_row.len() <= level + 1 {
                app.menu_row.resize(level + 2, 0);
            }
            app.menu_row[level + 1] = 0;
            contents(app, ui);
        })
        .response;
    if inside && app.menu_keys.path.last() == Some(&usize::MAX) {
        let first = app.menu_keys.first(level + 1);
        *app.menu_keys.path.last_mut().expect("just seen") = first;
        ui.ctx().request_repaint();
    }
    if enter {
        ui.ctx().request_repaint();
    }
    response
}

fn menu(app: &mut Moonglow, ui: &mut Ui, items: &[Item], level: usize) {
    for item in items {
        match *item {
            Do(id) => button(app, ui, id, level),
            Separator => {
                mg_uikit::menu_separator(ui);
            }
            Sub(name, items) => {
                submenu(app, ui, level, name, true, |app, ui| menu(app, ui, items, level + 1));
            }
            Item::Wizards => {
                for kind in crate::blueprint_wizard::KINDS {
                    button(app, ui, Id::Wizard(kind), level);
                }
            }
            Item::WithPlugins(id, kind) => {
                let entries = app.plugin_entries(kind);
                if entries.is_empty() {
                    button(app, ui, id, level);
                } else {
                    let name = id.label(app).trim_end_matches('…').to_string();
                    submenu(app, ui, level, &name, true, |app, ui| {
                        button(app, ui, id, level + 1);
                        mg_uikit::menu_separator(ui);
                        plugin_entries(app, ui, &entries, level + 1);
                    });
                }
            }
            Item::PluginWizards => {
                let entries = app.plugin_entries(crate::plugin_kinds::Added::Wizard);
                if !entries.is_empty() {
                    mg_uikit::menu_separator(ui);
                    plugin_entries(app, ui, &entries, level);
                }
            }
            Item::PluginPanels => {
                let entries = app.plugin_entries(crate::plugin_kinds::Added::Panel);
                if !entries.is_empty() {
                    submenu(app, ui, level, "Panels", true, |app, ui| {
                        plugin_entries(app, ui, &entries, level + 1);
                    });
                    mg_uikit::menu_separator(ui);
                }
            }
            Item::PluginCommands => {
                let commands = app.plugin_commands_cached();
                let several = commands.iter().any(|c| c.plugin != commands[0].plugin);
                let mut at = 0;
                while at < commands.len() {
                    // Each plugin's under its name, when there are several.
                    let plugin = &commands[at].plugin;
                    let n = commands[at..].iter().take_while(|c| &c.plugin == plugin).count();
                    if several {
                        mg_uikit::menu_heading(ui, &commands[at].plugin_name);
                    }
                    plugin_command_rows(app, ui, level, &commands[at..at + n], 0);
                    at += n;
                }
                if !commands.is_empty() {
                    mg_uikit::menu_separator(ui);
                }
            }
            Item::Project => {
                let commands =
                    crate::project_commands::commands(app).map(|(_, c)| c).unwrap_or_default();
                let enabled = !commands.is_empty();
                submenu(app, ui, level, "Project", enabled, |app, ui| {
                    for c in commands {
                        let name = format!("{}…", c.label);
                        let can = c.run.is_some();
                        let mut entry = egui::Button::new(&name);
                        let id = crate::project_commands::key_id(&c.name);
                        let keys = keys_of(ui, app.keymap.label_of(&id, ui.ctx()));
                        if let Some(keys) = &keys {
                            entry = entry.shortcut_text(keys.atom());
                        }
                        let (entry, chosen) = row(app, ui, level + 1, &name, entry, can);
                        let tip = crate::project_commands::tip(&c);
                        let at = app.menu_keys.at(level + 1, app.menu_row[level + 1] - 1);
                        let (r, _) = add_entry(ui, can, entry, keys.as_ref(), at);
                        let r = r.on_hover_text(&tip).on_disabled_hover_text(&tip);
                        if r.clicked() || chosen {
                            app.actions.push(Action::ProjectCommand(c.name));
                            egui::Popup::close_all(ui.ctx());
                        }
                    }
                    mg_uikit::menu_separator(ui);
                    let name = "Command Output";
                    let can = crate::project_commands::has_output(app);
                    let (entry, chosen) =
                        row(app, ui, level + 1, name, egui::Button::new(name), can);
                    let r = ui
                        .add_enabled(can, entry)
                        .on_hover_text("The last command's output, all of it, and how it ended");
                    if r.clicked() || chosen {
                        app.project_commands.show = true;
                        egui::Popup::close_all(ui.ctx());
                    }
                })
                .on_disabled_hover_text(
                    "The update and submit commands a project's moonglow.toml names ([commands])",
                );
            }
            Item::UiScales => {
                let now = ui_scale(app);
                for scale in crate::options::UI_SCALES {
                    let name = format!("{scale}%");
                    let fits = scale <= app.largest_ui_scale;
                    let entry = egui::Button::new(tick_atoms(&name));
                    let (entry, chosen) = row(app, ui, level, &name, entry, fits);
                    let at = app.menu_keys.at(level, app.menu_row[level] - 1);
                    let (r, tick) = add_entry(ui, fits, entry, None, at);
                    paint_tick(ui, &r, tick, scale == now, at, &name);
                    let r = r.on_disabled_hover_text(NO_ROOM_FOR_SIZE);
                    if fits && (r.clicked() || chosen) {
                        set_ui_scale(app, scale);
                        if chosen {
                            egui::Popup::close_all(ui.ctx());
                        }
                    }
                }
            }
            Item::Recent => {
                let recent = app.settings.recent.clone();
                let enabled = !recent.is_empty();
                submenu(app, ui, level, "Recent Modules", enabled, |app, ui| {
                    for p in recent {
                        let name = p.display().to_string();
                        let entry = egui::Button::new(&name);
                        let (entry, chosen) = row(app, ui, level + 1, &name, entry, true);
                        if ui.add(entry).clicked() || chosen {
                            app.actions.push(Action::OpenModule(p));
                            egui::Popup::close_all(ui.ctx());
                        }
                    }
                    mg_uikit::menu_separator(ui);
                    submenu(app, ui, level + 1, REMOVE_RECENT, true, |app, ui| {
                        let open = app.module_path();
                        for p in app.settings.recent.clone() {
                            let name = p.display().to_string();
                            let can = open.as_ref() != Some(&p);
                            let entry = egui::Button::new(&name);
                            let (entry, chosen) = row(app, ui, level + 2, &name, entry, can);
                            let r = ui.add_enabled(can, entry);
                            if r.on_disabled_hover_text(RECENT_IS_OPEN).clicked() || chosen {
                                app.settings.forget(&p);
                                egui::Popup::close_all(ui.ctx());
                            }
                        }
                    });
                });
            }
            Item::Prefabs => {
                let names = crate::prefabs::list(app.prefab_dir.as_deref());
                let enabled = app.ws.is_some() && !names.is_empty();
                submenu(app, ui, level, "Prefabs", enabled, |app, ui| {
                    for n in names {
                        let (entry, chosen) =
                            row(app, ui, level + 1, &n, egui::Button::new(&n), true);
                        let r = ui.add(entry).on_hover_text("Place it in the area shown");
                        if r.clicked() || chosen {
                            app.actions.push(Action::PlacePrefab(n));
                            egui::Popup::close_all(ui.ctx());
                        }
                    }
                })
                .on_disabled_hover_text("Save objects as a prefab from an area's menu first");
            }
        }
    }
}

/// What takes a module off the recent list: File › Recent Modules' last
/// row, and the Welcome page's rows' menu.
pub(crate) const REMOVE_RECENT: &str = "Remove from List";

/// Why the module open can't be taken off the recent list.
pub(crate) const RECENT_IS_OPEN: &str = "This module is open";

/// A command's menu entry: its name as things are, its first key, its tip.
fn button(app: &mut Moonglow, ui: &mut Ui, id: Id, level: usize) {
    if !id.shown(app) {
        return;
    }
    let name = id.label(app);
    let ticked = id.ticked(app);
    let mut entry = match ticked {
        Some(_) => egui::Button::new(tick_atoms(&name)),
        None => egui::Button::new(&name),
    };
    let keys = keys_of(ui, app.keymap.label_of(&id.id(), ui.ctx()));
    if let Some(keys) = &keys {
        entry = entry.shortcut_text(keys.atom());
    }
    let enabled = id.enabled(app);
    let (entry, chosen) = row(app, ui, level, &name, entry, enabled);
    let at = app.menu_keys.at(level, app.menu_row[level] - 1);
    let (mut r, tick) = add_entry(ui, enabled, entry, keys.as_ref(), at);
    if let Some(on) = ticked {
        paint_tick(ui, &r, tick, on, at, &name);
    }
    // (View's Left Dock and Right Dock say what they will do in a window
    // that folds the dock by its width.)
    let hint = match id {
        Id::ViewTree => crate::shell::dock_tip(app, mg_uikit::shell::Side::Left),
        Id::ViewPalettes => crate::shell::dock_tip(app, mg_uikit::shell::Side::Right),
        _ => None,
    };
    let hint = hint.map_or(std::borrow::Cow::Borrowed(id.text().2), std::borrow::Cow::Owned);
    if !hint.is_empty() {
        r = r.on_hover_text(hint.as_ref());
    }
    // (Grayed, Export Changed Resources says why: nothing changed is not
    // plain from the menu, as no module open or no area shown is.)
    if !enabled && id == Id::ExportChanged {
        r = r.on_disabled_hover_text(id.why_disabled(app));
    }
    if r.clicked() || chosen {
        id.run(app, ui.ctx());
        if chosen {
            egui::Popup::close_all(ui.ctx());
        }
    }
}

/// A command's row in a menu outside the menu bar (Test Module's arrow on
/// the Top Bar), read from the window before the menu is drawn: named as
/// the menus name it, with its keys and its tip, enabled as it is.
pub(crate) struct CommandRow {
    pub(crate) id: Id,
    label: String,
    keys: String,
    enabled: bool,
}

impl CommandRow {
    pub(crate) fn of(app: &Moonglow, ctx: &egui::Context, id: Id) -> CommandRow {
        let keys = app.keymap.label_of(&id.id(), ctx);
        CommandRow { id, label: id.label(app), keys, enabled: id.enabled(app) }
    }

    /// Whether it can be chosen now.
    pub(crate) fn enabled(&self) -> bool {
        self.enabled
    }

    /// Draws it; whether it was chosen (the menu is closed then: the
    /// caller runs it).
    pub(crate) fn show(&self, ui: &mut Ui) -> bool {
        let mut entry = egui::Button::new(&self.label);
        let keys = keys_of(ui, self.keys.clone());
        if let Some(keys) = &keys {
            entry = entry.shortcut_text(keys.atom());
        }
        let (mut r, _) = add_entry(ui, self.enabled, entry, keys.as_ref(), false);
        let hint = self.id.hint();
        if !hint.is_empty() {
            r = r.on_hover_text(hint);
        }
        let chosen = r.clicked();
        if chosen {
            ui.close();
        }
        chosen
    }
}

/// The id of a tick's room in a menu row ([`tick_atoms`]).
fn tick_id() -> egui::IdSalt {
    egui::IdSalt::new("menu-tick")
}

/// A menu row's words after a tick's room (an icon's, 16 px).
fn tick_atoms(name: &str) -> egui::Atoms<'static> {
    let mut atoms = egui::Atoms::default();
    atoms.push_right(egui::Atom::custom(tick_id(), egui::Vec2::splat(16.0)));
    atoms.push_right(name.to_string());
    atoms
}

/// A menu row `entry` added, enabled or not, its `keys` painted where it
/// has them (lit where the row is, or where the keys' cursor is `at` it),
/// and the room it laid out for its tick, where it has one
/// ([`tick_atoms`]).
fn add_entry(
    ui: &mut Ui,
    enabled: bool,
    entry: egui::Button<'_>,
    keys: Option<&mg_uikit::MenuKeys>,
    at: bool,
) -> (egui::Response, Option<egui::Rect>) {
    ui.add_enabled_ui(enabled, |ui| {
        let laid = entry.atom_ui(ui);
        if let Some(keys) = keys {
            keys.paint(ui, &laid, at || mg_uikit::menu_row_lit(&laid.response));
        }
        (laid.response.clone(), laid.rect(tick_id()))
    })
    .inner
}

/// A ticked menu row's tick (`check`, in its words' color) in `room`, the
/// room [`tick_atoms`] left at its start (`lit`: the keys' cursor is at
/// it), and its state for a screen reader: a check box named `name`,
/// ticked or not.
fn paint_tick(
    ui: &Ui,
    r: &egui::Response,
    room: Option<egui::Rect>,
    on: bool,
    lit: bool,
    name: &str,
) {
    let enabled = r.enabled();
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, on, name));
    if let Some(room) = room.filter(|_| on && ui.is_rect_visible(r.rect)) {
        let color = ui.style().interact_selectable(r, lit).text_color();
        Icon::Check.paint(ui.painter(), room, color);
    }
}

/// A plugin's commands in the Plugins menu at `depth` of their submenus
/// (API 0.7's `menu`): each without a submenu there a row, each submenu
/// once, where its first command is, holding those that name it.
fn plugin_command_rows(
    app: &mut Moonglow,
    ui: &mut Ui,
    level: usize,
    commands: &[crate::plugins::PluginCommand],
    depth: usize,
) {
    let mut made: Vec<&str> = Vec::new();
    for c in commands {
        let enabled = app.ws.is_some();
        let Some(name) = c.menu.get(depth) else {
            let mut entry = egui::Button::new(&c.title);
            let keys = keys_of(ui, app.keymap.label_of(&c.key_id, ui.ctx()));
            if let Some(keys) = &keys {
                entry = entry.shortcut_text(keys.atom());
            }
            let (entry, chosen) = row(app, ui, level, &c.title, entry, enabled);
            let at = app.menu_keys.at(level, app.menu_row[level] - 1);
            let (mut r, _) = add_entry(ui, enabled, entry, keys.as_ref(), at);
            if !c.hint.is_empty() {
                r = r.on_hover_text(&c.hint);
            }
            if r.clicked() || chosen {
                app.run_plugin_command(&c.plugin, &c.command);
                if chosen {
                    egui::Popup::close_all(ui.ctx());
                }
            }
            continue;
        };
        if made.contains(&name.as_str()) {
            continue;
        }
        made.push(name);
        let inside: Vec<crate::plugins::PluginCommand> =
            commands.iter().filter(|d| d.menu.get(depth) == Some(name)).cloned().collect();
        submenu(app, ui, level, name, enabled, |app, ui| {
            plugin_command_rows(app, ui, level + 1, &inside, depth + 1);
        });
    }
}

/// The enabled plugins' exporters, importers, wizards or panels in a
/// menu: each plugin's under its name, where there are several; a panel's
/// ticked while it is shown.
fn plugin_entries(
    app: &mut Moonglow,
    ui: &mut Ui,
    entries: &[crate::plugin_kinds::PluginEntry],
    level: usize,
) {
    let several = entries.iter().any(|e| e.plugin != entries[0].plugin);
    let mut last = None;
    for e in entries {
        if several && last != Some(&e.plugin) {
            mg_uikit::menu_heading(ui, &e.plugin_name);
        }
        last = Some(&e.plugin);
        let enabled = app.plugin_entry_enabled(e);
        // (A panel ticked while shown, as View's panes are.)
        let ticked = match e.kind {
            crate::plugin_kinds::Added::Panel => Some(app.plugin_panel_open(&e.plugin, &e.id)),
            _ => None,
        };
        let entry = match ticked {
            Some(_) => egui::Button::new(tick_atoms(&e.title)),
            None => egui::Button::new(&e.title),
        };
        let (entry, chosen) = row(app, ui, level, &e.title, entry, enabled);
        let (mut r, tick) = add_entry(ui, enabled, entry, None, false);
        if let Some(on) = ticked {
            let at = app.menu_keys.at(level, app.menu_row[level] - 1);
            paint_tick(ui, &r, tick, on, at, &e.title);
        }
        let tip = match e.hint.as_str() {
            "" => format!("Of the plugin {}", e.plugin_name),
            hint => format!("{hint}\nOf the plugin {}", e.plugin_name),
        };
        r = r.on_hover_text(tip);
        if r.clicked() || chosen {
            app.actions.push(Action::RunPluginEntry {
                kind: e.kind,
                plugin: e.plugin.clone(),
                id: e.id.clone(),
            });
            egui::Popup::close_all(ui.ctx());
        }
    }
}

/// The menu a command is in.
fn menu_of(id: Id) -> Option<&'static str> {
    fn has(items: &[Item], id: Id) -> bool {
        items.iter().any(|item| match item {
            Do(other) | Item::WithPlugins(other, _) => *other == id,
            Sub(_, items) => has(items, id),
            Item::Wizards => matches!(id, Id::Wizard(_)),
            Separator
            | Item::Recent
            | Item::Prefabs
            | Item::PluginCommands
            | Item::PluginWizards
            | Item::PluginPanels
            | Item::Project
            | Item::UiScales => false,
        })
    }
    MENUS.iter().find(|(_, items)| has(items, id)).map(|(name, _)| *name)
}

/// What a command row of Quick Open runs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Choice {
    Window(Id),
    /// A plugin's command: the plugin's id and the command's.
    Plugin(String, String),
    /// A plugin's exporter, importer, wizard or panel (API 0.6).
    Entry(crate::plugin_kinds::Added, String, String),
    /// A project's command (`[commands]`), by its name.
    Project(String),
    /// A key command of the editor in front (Options › Keyboard's other
    /// groups): the conversation's Toggle Bookmark (M5's W4).
    Editor(keys::Cmd),
}

/// A command as Quick Open lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) choice: Choice,
    pub(crate) label: String,
    /// Its menu (a plugin's command: the plugin's name).
    pub(crate) menu: String,
    /// The id its keys are kept under.
    pub(crate) key_id: String,
    pub(crate) enabled: bool,
    /// Other words Quick Open finds it by (Aurora's caption for the same
    /// command: "Display Grid" for Grid, TB-6); empty where none.
    pub(crate) also: String,
}

/// Every command Quick Open offers, in the menus' order (`quick_open`
/// ranks them for what is typed): the window's own (Quick Open and the
/// Command Palette aside there), the enabled plugins' commands and
/// entries, and the open project's commands.
pub(crate) fn found(app: &Moonglow) -> Vec<Row> {
    let window =
        Id::all().into_iter().filter(|id| *id != Id::CommandPalette && id.shown(app)).map(|id| {
            let (menu, also) = match id {
                Id::Header(t) => ("Area Header", t.aurora().unwrap_or_default()),
                _ => (menu_of(id).unwrap_or_default(), ""),
            };
            Row {
                choice: Choice::Window(id),
                label: id.label(app),
                menu: menu.to_string(),
                key_id: id.id(),
                enabled: id.enabled(app),
                also: also.to_string(),
            }
        });
    let plugin_commands = app.plugin_commands_cached();
    let plugins = plugin_commands.iter().map(|c| Row {
        label: c.path_title(),
        choice: Choice::Plugin(c.plugin.clone(), c.command.clone()),
        menu: c.plugin_name.clone(),
        key_id: c.key_id.clone(),
        enabled: app.ws.is_some(),
        also: String::new(),
    });
    // (Their exporters, importers, wizards and panels, by their menus.)
    use crate::plugin_kinds::Added;
    let entries = [
        (Added::Exporter, "Export"),
        (Added::Importer, "Import"),
        (Added::Wizard, "Wizards"),
        (Added::Panel, "Panels"),
    ]
    .into_iter()
    .flat_map(|(kind, menu)| app.plugin_entries(kind).into_iter().map(move |e| (menu, e)))
    .map(|(menu, e)| Row {
        enabled: app.plugin_entry_enabled(&e),
        key_id: format!("{}/{}:{}", e.plugin, menu.to_lowercase(), e.id),
        label: e.title.clone(),
        menu: format!("{menu} {}", e.plugin_name),
        choice: Choice::Entry(e.kind, e.plugin, e.id),
        also: String::new(),
    })
    .collect::<Vec<_>>();
    // (The project's commands, as File › Project has them.)
    let project = crate::project_commands::commands(app).map(|(_, c)| c).unwrap_or_default();
    let project = project.into_iter().map(|c| Row {
        key_id: crate::project_commands::key_id(&c.name),
        label: format!("{}…", c.label),
        menu: "Project".to_string(),
        enabled: c.run.is_some(),
        choice: Choice::Project(c.name),
        also: String::new(),
    });
    // (The editor in front's, by its group's name: the conversation's.)
    // (And a read-only text's in front: its Find, v5.2's W3.)
    // (And the area in front's tools and camera, by Aurora's captions too:
    // TB-6.)
    let editor = crate::dialog_view::palette_commands(app).into_iter();
    let editor = editor.chain(crate::browser::palette_commands(app));
    let editor = editor.chain(crate::area_view::palette_commands(app)).map(|(cmd, enabled)| Row {
        choice: Choice::Editor(cmd),
        label: cmd.name().to_string(),
        menu: cmd.group().name().to_string(),
        key_id: cmd.id().to_string(),
        enabled,
        also: crate::area_view::controls::aurora_of_key(cmd).unwrap_or_default().to_string(),
    });
    window.chain(editor).chain(plugins).chain(entries).chain(project).collect()
}

/// Runs a command as its menu row does (Quick Open's rows).
pub(crate) fn run_choice(app: &mut Moonglow, ctx: &egui::Context, choice: Choice) {
    match choice {
        Choice::Window(id) => id.run(app, ctx),
        Choice::Plugin(plugin, command) => app.run_plugin_command(&plugin, &command),
        Choice::Entry(kind, plugin, id) => {
            app.actions.push(Action::RunPluginEntry { kind, plugin, id })
        }
        // (Saved first, asked as from File › Project.)
        Choice::Project(name) => app.actions.push(Action::ProjectCommand(name)),
        Choice::Editor(cmd) => {
            crate::dialog_view::run_palette_command(app, cmd);
            crate::browser::run_palette_command(app, cmd);
            crate::area_view::run_palette_command(app, cmd);
        }
    }
}

impl crate::Moonglow {
    /// Where the row of the menu bar's open menu that the keys marked was
    /// last drawn, where they marked one (the menu bar's keys mark a row,
    /// not egui's focus): for tests.
    pub fn menu_marked_row(&self) -> Option<egui::Rect> {
        self.menu_keys.marked
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// A script whose tab was closed with nothing unsaved keeps its
    /// editor's state for the session, but is no script the script
    /// commands mean: "the only one open" was any script with that state,
    /// so Convert Indentation could go to a script with no tab.
    #[test]
    fn the_script_in_front_is_never_a_closed_one() {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let key = mg_resman::ResKey::parse("closed", mg_core::ResType::NSS).unwrap();
        let buf = crate::script_view::ScriptBuffer::read(b"void main() {}\n", (0, 0, 0));
        app.scripts.insert(key, buf);
        assert_eq!(script_in_front(&app), None, "its tab closed");
        app.script_tools.last_typed = Some(key);
        assert_eq!(script_in_front(&app), None, "typed in last, its tab closed since");
        app.dock.main_surface_mut().push_to_first_leaf(Tab::Script(key));
        assert_eq!(script_in_front(&app), Some(key), "its tab open");
    }

    #[test]
    fn every_command_has_an_id_of_its_own() {
        let all = Id::all();
        let ids: HashSet<String> = all.iter().map(|c| c.id()).collect();
        assert_eq!(ids.len(), all.len(), "{all:?}");
        assert!(all.iter().all(|c| !c.name().is_empty() && !c.name().contains('…')));
        // Ids are what the settings keep keys under: these must not move.
        assert_eq!(Id::BuildModule.id(), "build-module");
        assert_eq!(Id::Wizard(BlueprintKind::Door).id(), "door-wizard");
        assert_eq!(Id::Wizard(BlueprintKind::Item).id(), "item-wizard");
        assert_eq!(Id::Save.id(), "save");
        assert_eq!(Id::SaveAsFolder.id(), "save-as-folder");
        assert_eq!(Id::SaveAsProject.id(), "save-as-project");
        assert_eq!(Id::TestChoose.id(), "test-choose");
    }

    #[test]
    fn the_keys_that_work_anywhere_are_all_commands() {
        // Each general key command is a command here (so its key runs it),
        // and no command's id is another group's key command's.
        let ids: HashSet<String> = Id::all().iter().map(|c| c.id()).collect();
        for cmd in keys::Cmd::ALL {
            let general = cmd.group() == keys::Group::General;
            assert_eq!(ids.contains(cmd.id()), general, "{}", cmd.id());
        }
        // (And named as that command is: one name, the menus'.)
        for cmd in keys::Cmd::ALL {
            assert!(!cmd.name().is_empty() && cmd.name() != cmd.id(), "{}", cmd.id());
            if cmd.group() == keys::Group::General {
                let id = Id::all().into_iter().find(|c| c.id() == cmd.id()).unwrap();
                assert_eq!(cmd.name(), id.name());
            }
        }
        assert_eq!(keys::Cmd::Save.name(), "Save");
        assert_eq!(keys::Cmd::TestChoose.name(), "Test Module, Choose Character");
        assert_eq!(name_of("build-module"), "Build Module");
        assert_eq!(name_of("camera-forward"), "Move Camera Forward");
        assert_eq!(name_of("some-plugin.command"), "some-plugin.command");
    }

    #[test]
    fn the_top_bar_and_menus_name_commands_once() {
        let all = Id::all();
        let unique: HashSet<Id> = all.iter().copied().collect();
        assert_eq!(unique.len(), all.len(), "a command is in the menus twice");
        let mut on_bar = HashSet::new();
        for id in TOP_BAR.commands() {
            assert!(all.contains(&id), "{id:?} is a command of the menus");
            assert!(on_bar.insert(id), "{id:?} is on the Top Bar twice");
        }
        assert!(on_bar.contains(&Id::TestModule) && on_bar.contains(&Id::TestChoose));
    }

    /// The main window in a harness, its first frame drawn.
    fn sized_harness(scale: Option<u16>) -> egui_kittest::Harness<'static, Moonglow> {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.settings.ui_scale = scale;
        let mut h = egui_kittest::Harness::builder()
            .with_context_setup(mg_uikit::FieldLabels::install)
            .with_size(egui::vec2(1280.0, 720.0))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        h.run();
        h
    }

    /// The window's next frame as the start of a run whose egui kept the
    /// zoom `zoom` from the last (egui's own Ctrl with + and - set it in
    /// 5.1).
    fn restored(h: &mut egui_kittest::Harness<'static, Moonglow>, zoom: f32) {
        h.ctx.set_zoom_factor(zoom);
        h.state_mut().zoom_kept_seen = false;
        h.run();
    }

    /// A zoom egui kept from a run before becomes the setting's nearest
    /// size, once: the menu ticks it and Zoom In goes on from it. The
    /// usual zoom leaves the setting unset.
    #[test]
    fn a_zoom_egui_kept_becomes_the_interface_size() {
        let mut h = sized_harness(None);
        restored(&mut h, 1.5);
        assert_eq!(h.state().settings.ui_scale, Some(150));
        assert_eq!(ui_scale(h.state()), 150, "ticked in View › Interface Size");
        assert!(Id::ResetZoom.enabled(h.state()));
        let ctx = h.ctx.clone();
        Id::ZoomIn.run(h.state_mut(), &ctx);
        h.run();
        assert_eq!(h.state().settings.ui_scale, Some(175));
        assert!((h.ctx.zoom_factor() - 1.75).abs() < 0.001, "{}", h.ctx.zoom_factor());
        // (Between two sizes: the nearest.)
        let mut h = sized_harness(None);
        restored(&mut h, 1.3);
        assert_eq!(h.state().settings.ui_scale, Some(125));
        // The usual size, or a size already set: left as they are.
        let mut h = sized_harness(None);
        restored(&mut h, 1.0);
        assert_eq!(h.state().settings.ui_scale, None);
        assert_eq!(ui_scale(h.state()), 100);
        let mut h = sized_harness(Some(110));
        restored(&mut h, 1.5);
        assert_eq!(h.state().settings.ui_scale, Some(110));
        assert!((h.ctx.zoom_factor() - 1.1).abs() < 0.001);
        // Only once a run: Reset Zoom stays reset.
        Id::ResetZoom.run(h.state_mut(), &ctx);
        h.run();
        h.run();
        assert_eq!(h.state().settings.ui_scale, None);
        assert!((h.ctx.zoom_factor() - 1.0).abs() < 0.001);
    }

    /// A settings file's size out of the sizes offered is used as the
    /// nearest end of them: 0 and 5 broke egui's layout, 60000 its
    /// painting.
    #[test]
    fn an_interface_size_out_of_range_is_kept_in_it() {
        for (scale, zoom) in [(0, 0.9), (5, 0.9), (60000, 3.0)] {
            let mut h = sized_harness(Some(scale));
            h.run();
            assert!((h.ctx.zoom_factor() - zoom).abs() < 0.001, "{scale}: {}", h.ctx.zoom_factor());
            assert_eq!(ui_scale(h.state()), (zoom * 100.0).round() as u16, "{scale}");
            // (The window's least size given for the size in use.)
            let ppp = h.ctx.pixels_per_point();
            assert_eq!(h.state().least_size_for, Some(ppp), "{scale}: least size");
        }
    }

    /// No larger than the screen holds the least window at: on a 1366×768
    /// screen 300% (a least window 960 pixels high) is used as 200%, and
    /// the larger sizes are not offered.
    #[test]
    fn the_interface_size_fits_the_screen() {
        let least = crate::LEAST_WINDOW_SIZE;
        let small = Some(egui::vec2(1366.0, 768.0));
        assert_eq!(largest_fitting_ui_scale(small, 1.0, least), 200);
        // (Measured at another zoom, the same screen.)
        assert_eq!(largest_fitting_ui_scale(small.map(|m| m / 2.0), 2.0, least), 200);
        assert_eq!(largest_fitting_ui_scale(Some(egui::vec2(1920.0, 1080.0)), 1.0, least), 300);
        assert_eq!(largest_fitting_ui_scale(None, 1.0, least), 300);
        assert_eq!(largest_fitting_ui_scale(Some(egui::vec2(300.0, 200.0)), 1.0, least), 90);
        let mut h = sized_harness(Some(300));
        // (The screen in points at the zoom of the frame's start, as
        // egui-winit measures it before each frame.)
        for _ in 0..6 {
            let points = small.map(|m| m / h.ctx.zoom_factor());
            h.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().monitor_size =
                points;
            h.step();
        }
        assert_eq!(h.state().largest_ui_scale, 200);
        assert!((h.ctx.zoom_factor() - 2.0).abs() < 0.001, "{}", h.ctx.zoom_factor());
        assert_eq!(ui_scale(h.state()), 200, "the size ticked is the size used");
        assert!(!Id::ZoomIn.enabled(h.state()));
        assert_eq!(h.state().settings.ui_scale, Some(300), "the setting kept for a larger screen");
        assert_eq!(h.state().least_size_for, Some(h.ctx.pixels_per_point()), "least size");
    }

    /// A run's first frames on a 1366×768 screen, with `scale` saved and
    /// egui's zoom `zoom` kept from the last run: the zoom in use and the
    /// largest size, frame by frame, with the window's sizes sent (each
    /// in pixels, at the frame's scale).
    fn first_frames(scale: Option<u16>, zoom: f32) -> Vec<(f32, u16, Vec<egui::Vec2>)> {
        let app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let mut h = egui_kittest::Harness::builder()
            .with_context_setup(mg_uikit::FieldLabels::install)
            .with_size(egui::vec2(1280.0, 720.0))
            .build_ui_state(|ui, app: &mut Moonglow| app.ui(ui), app);
        // (The harness drew frames as it was made, at 100%: this run
        // starts now, with egui's zoom as kept.)
        h.ctx.set_zoom_factor(zoom);
        h.step();
        assert!((h.ctx.zoom_factor() - zoom).abs() < 1e-3);
        let app = h.state_mut();
        app.settings.ui_scale = scale;
        app.zoom_kept_seen = false;
        app.zoom_seen = None;
        app.largest_ui_scale = crate::options::UI_SCALES[crate::options::UI_SCALES.len() - 1];
        app.least_size_for = None;
        let small = egui::vec2(1366.0, 768.0);
        let mut out = Vec::new();
        for _ in 0..8 {
            // (The screen in points at the zoom of the frame's start, as
            // egui-winit measures it before each frame.)
            let points = small / h.ctx.zoom_factor();
            h.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().monitor_size =
                Some(points);
            h.step();
            let ppp = h.ctx.pixels_per_point();
            let sent = h.output().viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .filter_map(|c| match c {
                    egui::ViewportCommand::MinInnerSize(s)
                    | egui::ViewportCommand::InnerSize(s) => Some(*s * ppp),
                    _ => None,
                })
                .collect();
            out.push((h.ctx.zoom_factor(), h.state().largest_ui_scale, sent));
        }
        out
    }

    /// A saved 300% on a 1366×768 screen: the screen is measured in the
    /// first frame, so 300% is never applied and no window size larger
    /// than the screen is ever sent (it grew the window past the screen,
    /// nothing shrinking it back). A zoom of 3 kept from 5.1 the same,
    /// once its own first frame (drawn at the zoom kept) is past.
    #[test]
    fn a_size_too_large_for_the_screen_is_never_applied_from_the_first_frame() {
        let small = egui::vec2(1366.0, 768.0);
        for (scale, zoom, from) in [(Some(300), 1.0, 0), (Some(250), 1.0, 0), (None, 3.0, 1)] {
            let frames = first_frames(scale, zoom);
            assert!(frames.iter().all(|f| f.1 == 200), "{scale:?} {zoom}: {frames:?}");
            assert!(frames[from..].iter().all(|f| f.0 <= 2.0 + 1e-3), "{scale:?}: {frames:?}");
            let sent: Vec<egui::Vec2> = frames.iter().flat_map(|f| f.2.clone()).collect();
            assert!(!sent.is_empty(), "{scale:?} {zoom}: the least size sent: {frames:?}");
            assert!(
                sent.iter().all(|s| s.x <= small.x + 0.5 && s.y <= small.y + 0.5),
                "{scale:?} {zoom}: {frames:?}"
            );
            assert!((frames[7].0 - 2.0).abs() < 1e-3, "{scale:?} {zoom}: {frames:?}");
        }
    }
}
