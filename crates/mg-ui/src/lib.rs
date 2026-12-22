//! Moonglow's user interface (egui). [`Moonglow`] is the whole application
//! state; [`Moonglow::ui`] draws it into any `egui::Ui`, so the same code runs
//! in the desktop window and in `egui_kittest` tests. Widgets never change
//! the module directly: they queue [`Action`]s, which run after the frame and
//! turn edits into undoable [`mg_edit::Command`]s.

pub mod appearance_gallery;
mod area_audio;
mod area_grass;
mod area_props;
pub mod area_reshape;
pub mod area_sets;
pub mod area_tools;
pub mod area_view;
pub mod audio;
pub mod bake_view;
pub mod blueprint;
pub mod blueprint_wizard;
mod browser;
pub mod build_view;
pub mod builder_code;
pub mod bulk;
#[cfg(test)]
mod chrome_colors;
mod claims;
pub mod color_button;
pub mod commands;
pub mod copy_as;
pub mod creature_wizard;
mod desktop;
pub mod dialog_export;
pub mod dialog_view;
pub mod dialogs;
mod dock_look;
pub mod dock_reports;
pub mod faction_view;
mod form_pages;
mod gff_view;
mod gpu_timer;
pub mod hak_view;
mod icons;
mod images;
#[cfg(test)]
mod interface_glyphs;
pub mod jobs;
pub mod journal_view;
pub mod keys;
pub mod levelup_view;
pub mod light_maker;
pub mod lighting;
mod list_keys;
mod manual;
mod menu;
mod minimap;
mod minimap_export;
mod model_textures;
pub mod model_view;
pub mod module_folder;
pub mod module_props;
mod narrowing;
mod nui_view;
/// The NUI designer's header and panels' names (M4's U18), for the tests
/// and plugins that find its controls.
pub mod nui_names {
    pub use crate::nui_view::checks::CHECKS_ROWS;
    pub use crate::nui_view::design::BINDS_TABLE;
    pub use crate::nui_view::panels::{ELEMENT_ACTIONS, OUTLINER_ACTIONS};
    // (The source group's, M4's U19.)
    pub use crate::nui_view::source::{
        BINDING_JSON, EVENT_SCRIPT, JUI_SOURCE, OPENER_SCRIPT, SETTINGS_TEXT, SOURCE,
        SOURCE_HEADER, SOURCE_TEXT,
    };
    pub use crate::nui_view::{
        BUILD, BUILD_STATE, EXPORT, HOW_TO_OPEN, IMPORT, INTERACT, NUI_HEADER, PAGE, RESET, VIEW,
    };
}
pub mod open_in_viewer;
pub mod open_tabs;
pub mod pipelines_kept;
/// NUI windows drawn off the screen: `mg nui render` and `mg nui layout`.
pub mod nui_render {
    pub use crate::nui_view::headless::{
        Area, Element, Error, Layout, Look, Options, Picture, Window, layout, render,
    };
}
mod destination;
pub mod layers;
pub mod nwsync_content_view;
pub mod nwsync_view;
mod options;
mod outliner;
mod outside;
pub mod paint_mode;
pub mod palette_categories;
pub mod palette_delete;
pub mod palette_view;
pub mod param_sets;
pub mod plugin_events;
pub mod plugin_kinds;
mod plugin_pages;
pub mod plugin_programs;
pub mod plugins;
pub mod prefabs;
mod preview_values;
pub mod problems;
mod project_commands;
pub mod project_fields;
pub mod properties_panel;
pub mod quick_open;
pub mod recovery;
pub mod references;
pub mod renderer_check;
mod report_table;
mod ro_gff;
pub mod row_copy;
pub mod saved;
pub mod script_field;
mod script_layout;
pub mod script_nav;
mod script_panels;
mod script_reference;
pub mod script_tools;
mod script_view;
pub mod script_wizard;
pub mod search;
pub mod search_results;
pub mod settings;
mod shell;
mod shown_path;
mod side_doc;
mod sky_picker;
pub mod store_wizard;
pub mod swaps;
pub mod table_view;
mod tabs;
pub mod tag_clash;
pub mod talk_typed;
pub mod talk_view;
pub mod terrain_mode;
mod test_command;
pub mod test_module;
mod text;
pub mod tile_fill;
pub mod tile_heights;
pub mod tile_select;
mod tile_view;
pub mod tileset_view;
mod tool_sections;
pub mod trace;
mod transfer;
mod tree;
pub mod updates;
pub mod viewers;
pub use browser::RESOURCE_HEADER;

/// The id egui keeps the window's panel `salt` by (its `PanelState`,
/// its edge's handle under `"__resize"`): since egui 0.37 a panel's id is
/// its salt under the `Ui` it is shown in (the window's root `Ui`, a test
/// harness's own, or a dock's for a panel inside it), as the shell noted
/// where it last drew it; under the root `Ui` before. (0.36 kept it by
/// the salt alone, `Id::unique(salt)`: where an earlier version left a
/// dock's size.)
pub fn panel_id(ctx: &egui::Context, salt: &str) -> egui::Id {
    let noted = ctx.data(|d| d.get_temp::<egui::Id>(panel_key(salt)));
    noted.unwrap_or_else(|| ctx.viewport_id().root_ui_id().with(salt))
}

/// Notes that the panel `salt` is shown in `ui` (for [`panel_id`]), and
/// gives its id.
pub(crate) fn note_panel(ui: &egui::Ui, salt: &str) -> egui::Id {
    let id = ui.scope_id().with(salt);
    ui.ctx().data_mut(|d| d.insert_temp(panel_key(salt), id));
    id
}

fn panel_key(salt: &str) -> egui::Id {
    egui::Id::unique("mg-ui-panel").with(salt)
}
pub use outliner::{FOLD_OUTLINER, OUTLINER, UNFOLD_OUTLINER};
pub use script_panels::{BOOKMARKED_LINES, COMPILER_MESSAGES, FOUND_AS_YOU_TYPE};
pub use script_reference::{SCRIPT_HELP, SCRIPT_REFERENCE};
pub use script_view::SCRIPT_HEADER;
pub use search_results::SEARCH_HITS;
pub use shell::{
    LEAST_WINDOW_SIZE, Panel, RIGHT_COLUMN_TWO, RIGHT_DOCK, RIGHT_DOCK_LEAST, SCRIPT_PANE_LEAST,
};
pub use tree::TreeAt;
pub mod var_sets;
mod welcome;
pub mod widgets;
pub mod wizards;
mod worn;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use egui_dock::{DockArea, DockState};
use mg_core::ResType;
use mg_edit::{Command, Workspace};
use mg_module::new::AreaSpec;
use mg_module::{Module, ModuleLocation};
use mg_resman::{GameInstall, LayerClass, ResKey, priority};
use mg_rules::GameData;

pub use browser::Browser;
pub use dialogs::{Dialogs, FileKind, NoDialogs};
/// The device features asked for where the adapter has them (BC textures,
/// 32-bit depth with a stencil for the shadow volumes).
pub use mg_render::OPTIONAL_FEATURES;
pub use mg_render::backend as graphics;
/// Direct3D 12's shader compiler (DXC beside the program, else FXC).
pub use mg_render::dx12;
/// Carrying on when one model fails (for the application's panic hook).
pub use mg_render::guard as model_guard;
pub use options::{OptionsDraft, OptionsPage, UI_SCALES};
pub use settings::{AreasHeight, BuildChoices, GraphicsBackend, OpenEditors, Settings};
pub use tabs::Tab;
pub use text::set_edit_language;
pub use transfer::{ExportDraft, ImportDraft};
pub use wizards::{AreaWizard, Wizard};

/// `setup` (egui-wgpu's: the window's, or a test's) with the backend
/// options every wgpu instance Moonglow makes takes: Direct3D 12 compiles
/// with the compiler `mg_render::dx12` chose (the DXC beside the program,
/// else FXC). On OpenGL the device asks for at least wgpu's default
/// limits, as far as the adapter has them: egui-wgpu's own device asks
/// for WebGL 2's there, which allow no storage buffer in a vertex shader,
/// and the renderer's first pipeline was a validation panic (the tests'
/// device; the window's asks for the adapter's already). What else was
/// asked for stays (the tests' 8192 pixels a texture at most). The
/// instance's backends are Automatic's: [`graphics_setup_for`].
pub fn graphics_setup(setup: egui_wgpu::WgpuSetup) -> egui_wgpu::WgpuSetup {
    graphics_setup_for(setup, None)
}

/// [`graphics_setup`] with the backend chosen in Options (`wanted`;
/// `None`: Automatic): the instance is made with that backend alone where
/// it has an adapter, and with OpenGL only where nothing else draws
/// ([`mg_render::backend::instance_backends`]: making an instance starts
/// its backends, and an OpenGL driver crashed Moonglow so, GitHub issue
/// 69).
pub fn graphics_setup_for(
    mut setup: egui_wgpu::WgpuSetup,
    wanted: Option<wgpu::Backend>,
) -> egui_wgpu::WgpuSetup {
    if let egui_wgpu::WgpuSetup::CreateNew(new) = &mut setup {
        new.instance_descriptor.backend_options = mg_render::dx12::backend_options();
        // (`WGPU_BACKEND` set but empty or naming no backend is as not
        // set: wgpu's own reading leaves no backend then, and no window.)
        new.instance_descriptor.backends = mg_render::backend::instance_backends(
            mg_render::backend::backends_from_env().0,
            wanted,
            mg_render::backend::Platform::current(),
            mg_render::backend::adapters_of,
        );
        let asked = new.device_descriptor.clone();
        new.device_descriptor = std::sync::Arc::new(move |adapter| {
            let mut descriptor = asked(adapter);
            if adapter.get_info().backend == wgpu::Backend::Gl {
                descriptor.required_limits = (descriptor.required_limits)
                    .or_better_values_from(&wgpu::Limits::default())
                    .or_worse_values_from(&adapter.limits());
            }
            descriptor
        });
    }
    setup
}

/// Where a tool window is, or opens: a window of its own over the area
/// (as each does at first), a tab of the main pane beside the areas, or a
/// pane split off the middle. (`palettes`, the palettes' pane before they
/// were the Right Dock's Palette panel, is no place now: read, it is
/// "where its kind opens", and `Settings::shell_migrate` drops it.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Window,
    Middle,
    /// A pane of its own split off a side of the middle (GitHub issue 22),
    /// this many thousandths of it.
    Split(Side, u16),
}

/// A side of the middle a pane is split off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
    Above,
    Below,
}

impl Place {
    /// The place as the settings and a module's open tabs keep it:
    /// `window`, `middle`, `split left 300`.
    fn text(self) -> String {
        match self {
            Place::Window => "window".into(),
            Place::Middle => "middle".into(),
            Place::Split(side, share) => format!("split {} {share}", side.name()),
        }
    }

    /// The place [`Place::text`] wrote (a split's share kept between a
    /// twentieth and nineteen twentieths); `None` for other text.
    fn parse(text: &str) -> Option<Place> {
        let mut words = text.split_whitespace();
        Some(match (words.next()?, words.next()) {
            ("window", None) => Place::Window,
            ("middle", None) => Place::Middle,
            ("split", Some(side)) => {
                let side = match side {
                    "left" => Side::Left,
                    "right" => Side::Right,
                    "above" => Side::Above,
                    "below" => Side::Below,
                    _ => return None,
                };
                Place::Split(side, words.next()?.parse::<u16>().ok()?.clamp(50, 950))
            }
            _ => return None,
        })
    }
}

impl Side {
    fn name(self) -> &'static str {
        match self {
            Side::Left => "left",
            Side::Right => "right",
            Side::Above => "above",
            Side::Below => "below",
        }
    }
}

/// Something the user asked for, run after the frame is drawn.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Folds the Right Dock away (as its fold button and View › Right
    /// Dock do).
    FoldPalettes,
    /// Shows a panel of the docks: its dock unfolded on it (Tools ›
    /// Resource Browser shows the Resources panel, Tools › Palettes the
    /// Palette panel).
    ShowPanel(Panel),
    /// Shows a Properties form's own Preview (M4's U11; the Preview
    /// button of the tab given): its panel in front where the tab is the
    /// active docked editor, its window's right pane where it floats; a
    /// tab or window of the model's own where neither is drawn (a window
    /// too narrow for its pane).
    ShowPreview(Tab),
    /// Shows the Properties panel in front, its dock unfolded, where the
    /// area is the active docked editor (a double click on one of its
    /// objects, ruling Q1; dragged out, its window's own pane shows it).
    ShowProperties(mg_core::ResRef),
    /// Puts a popped-out placed-object Properties tab or window back into
    /// the docked Properties panel without cancelling edits.
    PopInProperties(Tab),
    /// A pending plugin command held for a Protected Area answer.
    FinishPluginApply,
    /// A pending import held for a Protected Area answer.
    FinishImport,
    /// A save-warning quick-fix held for a Protected Area answer.
    ApplySaveFix {
        plugin: String,
        label: String,
        cmd: mg_edit::Command,
        then: Box<Action>,
    },
    NewModuleDialog,
    /// Creates a module with this name (then opens the Area Wizard).
    NewModule(String),
    AreaWizard,
    NewArea(AreaSpec),
    OpenModuleDialog,
    /// Opens a module the user chose: a `.mod` with a folder of its name
    /// beside it asks which first (Options › General).
    OpenModule(PathBuf),
    /// Opens this module as it is (the answer to that question).
    OpenModuleAsIs(PathBuf),
    /// Opens a recovery copy as the module it came from (Recover Unsaved
    /// Work), in place of the open one.
    Recover(recovery::Copy),
    /// Opens the Export window with these resources chosen.
    ExportDialog(Vec<ResKey>),
    /// Opens the Export window with the resources changed since the module
    /// was opened chosen (File › Export Changed Resources…).
    ExportChangedDialog,
    /// Writes resources as loose files (a script with its compiled script,
    /// an area with its `.git` and `.gic`; with `dependencies`, the module
    /// resources they use too): into the scratch folder (Options › Folders;
    /// asked for the first time), or a folder asked for.
    ExportFiles {
        keys: Vec<ResKey>,
        dependencies: bool,
        scratch: bool,
    },
    /// Writes conversations into a folder asked for, each as a file of its
    /// own in `format` (`NAME.ink`), as the conversation editor's Export
    /// writes one: the module tree's Export as Ink… and the rest.
    ExportConversations {
        keys: Vec<ResKey>,
        format: mg_module::dialog_io::Format,
    },
    /// Export Model Files… of an area: what the game draws it with, into a
    /// folder asked for (`model_view::export_area_files`).
    ExportAreaFiles(mg_core::ResRef),
    /// Export as Blueprint…: a placed object written into an archive as a
    /// blueprint of its own (`transfer::run_export_object`).
    ExportObject {
        area: mg_core::ResRef,
        kind: mg_area::ObjectKind,
        index: usize,
    },
    /// Open in Moonglow Viewer: the item's scratch folder written and the
    /// Viewer started on it (`open_in_viewer::open`).
    OpenInViewer(model_view::Source),
    Export(ExportDraft),
    ImportDialog,
    /// File › Import Files…: files picked, into Import Resources.
    ImportFilesDialog,
    /// File › Import Folder…: a folder picked, into Import Resources.
    ImportFolderDialog,
    Import(ImportDraft),
    /// Reports the module's haks' conflicts.
    HakReport,
    OptionsDialog,
    /// The Options window opened at `page`, scrolled to its section
    /// headed `section` where it has one (the area header's Customize
    /// Header…: Area › Header).
    OptionsDialogAt(options::OptionsPage, &'static str),
    /// Uses these folders for the game and the user directory (reloading the
    /// game data; closes the module).
    ApplyOptions(Box<OptionsDraft>),
    Save,
    SaveAsDialog,
    /// Choose a module directory, even when its name contains a period.
    SaveAsFolderDialog,
    /// Saves the module to another place (Save As's), once the plugins'
    /// `resource-saving` handlers have had their say.
    SaveAt(ModuleLocation),
    /// The first save, with the destination and follow-up kept together
    /// across a plugin question.
    SaveAtThen(ModuleLocation, Box<Action>),
    /// File › Save As nasher Project…: the module into a nasher project
    /// (made in the folder chosen if it has none).
    SaveAsProjectDialog,
    /// File › Open Folder…: a module folder or a nasher project.
    OpenFolderDialog,
    /// Build › Pack *file*: a nasher project's module file, as nasher packs it.
    PackTarget,
    /// Build › Add Left-Out Files to nasher.cfg: an include line for the
    /// files the project's include leaves out, and they are read.
    TakeInLeftOut,
    /// Saves, then runs the action if the module was saved.
    SaveThen(Box<Action>),
    /// Runs an action that would discard unsaved changes, without asking.
    Proceed(Box<Action>),
    Close,
    Undo,
    Redo,
    /// Saves the module's talk table (Talk Table › Save).
    SaveTalkTable,
    /// Areas' minimaps: one saved as a PNG asked for, several each
    /// `NAME.png` in a folder asked for; `notes`, their enabled map notes
    /// marked as the game's map marks them.
    ExportMinimaps {
        areas: Vec<mg_core::ResRef>,
        notes: bool,
    },
    /// Makes these areas' placeables static, where nothing is lost by it.
    StaticPlaceables(Vec<mg_core::ResRef>),
    /// Runs a plugin's command on what a right-click menu was opened on
    /// (its `ctx.selection`).
    RunPluginCommand {
        plugin: String,
        command: String,
        selected: Vec<mg_plugin::Selected>,
        /// The values of the fields of the panel it is run from, by field
        /// id (`ctx.values`; API 0.9): empty from anywhere else.
        values: std::collections::BTreeMap<String, serde_json::Value>,
        /// From a page of Properties (API 0.15): its `ctx.open`, what the
        /// page shows (the first, and each of several edited together),
        /// not what is in front. `None` from anywhere else.
        open: Option<(mg_plugin::Selected, Vec<mg_plugin::Selected>)>,
    },
    /// Runs a plugin's exporter, importer or wizard (API 0.6), or shows
    /// its panel (or, shown, closes it).
    RunPluginEntry {
        kind: plugin_kinds::Added,
        plugin: String,
        id: String,
    },
    /// A creature's feats sorted by name, as Aurora's creature Properties
    /// window writes them at its OK (`mg_edit::lists::feats_by_name`): its
    /// document and its path there. Run after what the window asked for
    /// in the frame its OK was pressed in, as its own step of Undo.
    SortFeats(ResKey, mg_edit::GffPath),
    /// Makes the fix offered beside this line of the log (a finding of
    /// Verify Module's), as one undoable command.
    ApplyFix(usize),
    /// Every fix offered of a check (by its id), as one step of Undo.
    ApplyFixesOf(String),
    /// Opens a resource's editor, as a double click in the module tree
    /// does: a script in the external editor too, if Options say so.
    OpenResource(ResKey),
    /// The talk table's lines to a CSV file, or (true) read from one.
    TalkCsv(bool),
    /// Find References for a talk-table line, by its StrRef.
    FindStrRef(u32),
    /// The game's `dialog.tlk` written out (M4's U17): as JSON, else CSV.
    GameTalkExport(bool),
    /// The game's `dialog.tlk` shown in the Talk Table tab, read-only (the
    /// Resources panel's row, Quick Open: M4's U17, the owner's ruling).
    ShowGameTalk,
    /// The module's talk table in the Talk Table tab (Tools › Talk Table,
    /// Module Properties' Edit… and New…, a 2DA cell's Talk Table): the
    /// game's `dialog.tlk` let go of where the tab showed it.
    ShowModuleTalk,
    /// A NUI designer's source group (M4's U19): opened beside the
    /// designer's group (`true`), or closed (`false`).
    NuiSource(ResKey, bool),

    /// The resource browser's Save As: a resource of the load order to a
    /// file (the copy the game reads, or the one a layer has, by its
    /// label).
    SaveResource(ResKey, Option<String>),
    /// A model of the load order saved as text (decompiled).
    SaveModelText(ResKey, Option<String>),
    /// The resource browser's Export as Files: those listed, into a folder
    /// (an overridden copy with its layer's label, as that layer has it).
    SaveResources(Vec<(ResKey, Option<String>)>),
    /// The same, as JSON (`nwn_tlk`'s).
    TalkJson(bool),
    /// The talk table editor opens a `.tlk` file anywhere, or (true) makes
    /// one.
    TalkFile(bool),
    /// Makes every static placeable of these areas dynamic.
    DynamicPlaceables(Vec<mg_core::ResRef>),
    Apply(Command),
    /// Applies a command a field's typing made: its text typed put in the
    /// module's talk table first, where Options › Language says so
    /// (`talk_typed`).
    ApplyTyped(Command),
    /// [`Action::ApplyTyped`], with what was answered of texts the talk
    /// table has already.
    ApplyTypedWith(Command, Vec<(String, talk_typed::Answer)>),
    /// Applies a command that makes something (a wizard's, a paste's),
    /// with the edits the plugins' handlers of what it makes add to it
    /// (`plugin_events`): one command.
    ApplyMade(Command, plugin_events::Made),
    /// Creates a NUI window with this name and opens it in the NUI Creator.
    NewNui(String),
    /// Brings NUI windows into the module from files the user chooses
    /// (the NUI Creator's Import…), as `mg nui import` does.
    ImportNui,
    /// Builds a NUI window's opener include and event script (Build &
    /// compile), then, when `export`, offers what it is made of for export.
    GenerateNui {
        name: String,
        export: bool,
    },
    OpenTab(Tab),
    /// Closes a tab's window (Escape over a model's window).
    CloseTab(Tab),
    /// Closes tabs as their close buttons would: one with unsaved work of
    /// its own (a hak, a tileset) asks first and stays.
    CloseTabs(Vec<Tab>),
    /// A tab's own window made to fill the main pane, or put back as it
    /// was.
    ToggleMaximize(Tab),
    /// A tab's own window minimized to the Status Bar (hidden, a chip
    /// there for it), or (`false`) shown again where it was, in front.
    MinimizeWindow(Tab, bool),
    /// Split Editor: the tab in front of the focused editor group to a
    /// group of its own at its right (or, with two groups or more, to the
    /// group beside it), the focus with it.
    SplitEditor,
    /// Build › Test Module, Choose Character: the game's character
    /// selection for the module.
    TestModuleChoose,
    /// Test From Here: the module as it is now (saved or not), starting in
    /// `area` at `at`, facing `facing` (radians from east); with
    /// `choose`, by the game's character selection, as Test Module,
    /// Choose Character.
    TestFromHere {
        area: mg_core::ResRef,
        at: [f32; 3],
        facing: f32,
        choose: bool,
    },
    /// Tools › Reload Resources: haks and folders that changed on disk.
    ReloadResources,
    /// The scripts that include this one are compiled again (it was
    /// saved, with Automatically Compile Scripts on Save).
    CompileIncluders(ResKey),
    /// Scripts compiled one by one (a script's Compile, a save), each
    /// with the compiled script made: noted as compiled where the module
    /// has it now, for Compile All to pass over.
    NoteCompiled(Vec<(ResKey, Vec<u8>)>),
    /// A script editor's Save (its header's, or the Save key while its
    /// text has the keyboard): the text into the module, not the module
    /// to its file.
    SaveScript(ResKey),
    /// A script editor's To Scratch, once the script is saved (and
    /// compiled, if `compiled`): its source copied into the scratch
    /// folder, and its compiled script only if it compiled just now.
    ScriptToScratch {
        key: ResKey,
        compiled: bool,
        /// And made a debug file, which goes with it.
        debug: bool,
    },
    /// Edit › Prefabs › a prefab: placed with a click in the area shown.
    PlacePrefab(String),
    /// Edit › Find References: where a resource is used.
    FindReferences(ResKey),
    /// The Rename window for a resource.
    RenameDialog(ResKey),
    /// The Rename window's Rename: the resource renamed everywhere, with
    /// what follows it (its tabs, the log, the scripts compiled again:
    /// `Moonglow::rename_resource`). An action, so that a rename held for
    /// the Protected Area window goes ahead whole from there: its command
    /// alone was applied, and the tabs kept the old name.
    RenameResource {
        from: ResKey,
        to: mg_core::ResRef,
        literals: bool,
    },
    /// Opens the Placeable Gallery.
    PlaceableGallery,
    /// The palette's More › Refresh Palette: the module's custom palette
    /// of a type made anew from the blueprints, as Aurora's is.
    RefreshPalette(mg_module::palette::BlueprintKind),
    /// Copy…: asks for the copy's ResRef and Tag.
    CopyDialog(ResKey),
    /// The Copy window's Create Copy: the copy made, with what follows it
    /// (the log, an area's tags checked, the palette and the copy's
    /// window: `copy_as::make`). An action for the Protected Area
    /// window, as [`Action::RenameResource`] is.
    CopyResource(Box<copy_as::CopyDraft>),
    /// Edit beside a script's name: opens the module's script, else the
    /// game's; a script that is nowhere is made in the module first (as
    /// Aurora does). `condition`: one that answers whether a conversation
    /// line shows.
    EditScript {
        name: mg_core::ResRef,
        condition: bool,
    },
    /// Asks whether to delete a resource of the module (the module tree's
    /// Delete…).
    DeleteDialog(ResKey),
    /// Asks whether to delete the resources chosen in the module tree (its
    /// Delete… of several).
    DeleteChosenDialog(Vec<ResKey>),
    /// Claim This Area: the area claimed by the builder's code in the
    /// project's claims table.
    Claim(mg_core::ResRef),
    /// Release Claim: the builder's claim of the area let go.
    ReleaseClaim(mg_core::ResRef),
    /// File › Project › a command the project names (`[commands]`): the
    /// module saved and its files let go, the command run in the project's
    /// folder (allowed first), the module's files read again.
    ProjectCommand(String),
    /// Deletes a resource of the module (an area with its objects, a
    /// script with its compiled one).
    DeleteResource(ResKey),
    /// Deletes resources of the module, as one step.
    DeleteResources(Vec<ResKey>),
    /// Deletes resources of the module and the objects placed from the
    /// blueprints among them (but in areas read-only here), as one step.
    DeleteResourcesAndInstances(Vec<ResKey>),
    /// Renames a blueprint (and points its editor at the new name).
    RenameBlueprint {
        from: ResKey,
        to: mg_core::ResRef,
    },
    CompileScripts,
    /// Build › Compile Models: the module's models kept as text.
    CompileModels,
    Verify,
    /// Build › Round-Trip Check: the module saved to a copy and read back,
    /// its GFFs and 2DAs written anew (`mg roundtrip`).
    RoundTrip,
    /// Saves, then starts the game on the module (F9).
    TestModule,
    Quit,
    /// The window's own close button: Quit, asked about first where there
    /// is no unsaved work to ask about (Options › General).
    CloseWindow,
    /// The renderer's notice: Quit (unsaved work asked about first), and
    /// start again with the module, through this backend
    /// ([`renderer_check::restart`]).
    RestartGraphics(wgpu::Backend),
    /// The update notice's and window's Restart Now: Quit (unsaved work
    /// asked about first), install the update that is ready, and start
    /// again with the module ([`updates::restart`]).
    RestartToUpdate,
}

/// Where a window is: where it was last put, where its panes were when
/// first drawn there, and where that makes it now.
#[derive(Debug, Clone, Copy)]
struct WindowTrack {
    put: egui::Rect,
    /// Its panes last frame.
    seen: Option<egui::Rect>,
    first: Option<egui::Rect>,
    now: egui::Rect,
    /// Where its panes' corner should come to be (a window put back).
    aim: Option<egui::Pos2>,
}

/// How serious a log message is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Warning,
    Error,
}

impl Level {
    /// The color its messages are written in.
    pub(crate) fn color(self, ui: &egui::Ui) -> egui::Color32 {
        match self {
            Level::Info => ui.visuals().text_color(),
            Level::Warning => ui.visuals().warn_fg_color,
            Level::Error => ui.visuals().error_fg_color,
        }
    }
}

/// The message log (Aurora's output pane).
#[derive(Debug, Clone, Default)]
pub struct Log {
    pub entries: Vec<(Level, String)>,
    /// When each entry was said, the local time of day (`14:03:27`), as
    /// the Compiler tab's messages have it (Jasperre's report).
    pub times: Vec<String>,
    /// The fixes the last Verify's findings offer, each beside its line.
    pub fixes: Vec<OfferedFix>,
    /// Counted up as the fixes change (offered, made, undone, let go of):
    /// Problems' Fix All follows it.
    pub(crate) fixes_revision: u64,
    /// What those fixes were worked out on.
    pub(crate) fix_guard: mg_edit::fix::Guard,
    /// Each line's height as the panel last drew it (0: not yet): the
    /// lines out of sight take their room alone.
    rows: Vec<f32>,
    /// The lines under an entry's fold (Compile All's: which scripts were
    /// compiled, and why), by the entry's place.
    pub details: HashMap<usize, Vec<String>>,
    /// The entries whose fold is open.
    pub(crate) unfolded: std::collections::HashSet<usize>,
}

/// How many detail lines an entry keeps; the rest are counted.
const DETAIL_LINES: usize = 500;

/// A fix offered beside a line of the log (a finding of Verify Module's):
/// made only when its button is clicked, as one undoable command.
#[derive(Debug, Clone)]
pub struct OfferedFix {
    /// The line's place in the log, and its text (a line that is not the
    /// one it was offered beside has no button).
    pub line: usize,
    pub text: String,
    pub fix: mg_edit::fix::Fix,
    /// Made already (and not undone since).
    pub made: bool,
    /// The check whose finding it fixes (Fix All of it).
    pub check: String,
    /// The step of Undo it was made as, and what making it changed of
    /// the guard: its Undo takes both back, and its button is offered
    /// again.
    pub step: Option<u64>,
    pub record: Option<mg_edit::fix::Made>,
}

impl Log {
    /// Empties the log, and the fixes beside its lines go with them.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.times.clear();
        self.fixes.clear();
        self.fixes_revision += 1;
        self.rows.clear();
        self.details.clear();
        self.unfolded.clear();
    }

    /// A message with details under a fold, closed until asked: at most
    /// [`DETAIL_LINES`] of them, "and N more" for the rest.
    pub fn info_with(&mut self, s: impl Into<String>, mut details: Vec<String>) {
        let line = self.entries.len();
        self.info(s);
        if details.len() > DETAIL_LINES {
            let more = details.len() - DETAIL_LINES;
            details.truncate(DETAIL_LINES);
            details.push(format!("and {more} more"));
        }
        if !details.is_empty() {
            self.details.insert(line, details);
        }
    }

    /// Opens or closes the fold under line `line`.
    pub fn toggle_fold(&mut self, line: usize) {
        if self.details.contains_key(&line) && !self.unfolded.remove(&line) {
            self.unfolded.insert(line);
        }
    }

    /// The fix offered beside line `line`, if one is.
    pub fn fix_at(&self, line: usize) -> Option<&OfferedFix> {
        let text = &self.entries.get(line)?.1;
        self.fixes.iter().find(|f| f.line == line && f.text == *text)
    }

    pub fn info(&mut self, s: impl Into<String>) {
        self.said(Level::Info, s.into());
    }
    pub fn warn(&mut self, s: impl Into<String>) {
        self.said(Level::Warning, s.into());
    }
    /// A message of any level. (The debug log has the messages too.)
    pub(crate) fn said(&mut self, level: Level, s: String) {
        trace::note(format!("log {level:?}: {s}"));
        self.entries.push((level, s));
        self.times.push(script_tools::clock());
    }

    /// Line `line` as the log shows it: the time it was said, then the
    /// message.
    pub fn shown(&self, line: usize) -> String {
        let msg = self.entries.get(line).map_or("", |e| e.1.as_str());
        match self.times.get(line) {
            Some(at) => format!("{at} {msg}"),
            None => msg.to_string(),
        }
    }
    pub fn error(&mut self, s: impl Into<String>) {
        self.said(Level::Error, s.into());
    }

    /// The whole log as text, a line each as the log shows it (its time
    /// first), for Copy Log and Save Log….
    /// An entry's details follow it, indented, whether its fold is open
    /// or not: a copy is complete.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for i in 0..self.entries.len() {
            out += &self.shown(i);
            out.push('\n');
            for d in self.details.get(&i).into_iter().flatten() {
                out += &format!("    {d}\n");
            }
        }
        out
    }
}

/// The places of the module's haks as last found for plugins
/// (`Moonglow::plugin_haks`).
#[derive(Debug, Clone)]
pub(crate) struct HakPlacesKept {
    pub(crate) at: std::time::Instant,
    pub(crate) haks: Vec<String>,
    pub(crate) held: Vec<String>,
    pub(crate) places: Vec<mg_module::game_data::HakPlace>,
}

/// The application.
/// [`Moonglow::theme`] of these settings and theme file.
pub(crate) fn theme_of(
    settings: &Settings,
    watch: &mg_uikit::user_theme::Watch,
) -> mg_uikit::Theme {
    if settings.theme_file.is_some()
        && let Some(base) = watch.base()
    {
        return base;
    }
    match settings.light_theme {
        true => mg_uikit::Theme::Light,
        false => mg_uikit::Theme::Dark,
    }
}

/// The theme in use as a theme file writes it (Save Theme As): the theme
/// file's where one is chosen and reads, else the built-in theme.
pub(crate) fn theme_in_use(
    settings: &Settings,
    watch: &mg_uikit::user_theme::Watch,
) -> mg_uikit::user_theme::UserTheme {
    match settings.theme_file.as_ref().and(watch.theme()) {
        Some(t) => t.clone(),
        None => mg_uikit::user_theme::UserTheme::built_in(theme_of(settings, watch)),
    }
}

/// The folder of the user themes: `themes` in Moonglow's data folder
/// ([`recovery::data_dir`]).
pub fn themes_dir() -> Option<std::path::PathBuf> {
    recovery::data_dir().map(|d| d.join("themes"))
}

pub struct Moonglow {
    pub install: Option<GameInstall>,
    /// The game data, with the open module's haks and module layered in.
    /// The game's data, shared with the jobs that read it while they run
    /// (changed only between them: [`exclusive`]).
    pub game: Option<Arc<GameData>>,
    pub ws: Option<Workspace>,
    pub dock: DockState<Tab>,
    desktop: desktop::Desktop,
    pub log: Log,
    /// The game's shader programs the log was told couldn't be drawn
    /// (the renderer's [`mg_render::Renderer::game_shader_failures`]): told
    /// once each.
    shader_failures_told: Vec<String>,
    pub actions: Vec<Action>,
    pub dialogs: Box<dyn Dialogs>,
    /// Where sounds play: [`audio::Silence`] until the desktop app gives
    /// its speakers.
    pub speaker: Box<dyn audio::Speaker>,
    /// The files the log was told the game is silent on (by role, name, type
    /// found and length), told once each; let go when a module is closed.
    pub(crate) sound_said:
        std::collections::HashSet<(audio::Role, mg_core::ResRef, ResType, usize)>,
    /// Game images decoded for the UI, by lowercase name.
    pictures: images::Pictures,
    /// The module (identity and revision) `pictures` was last checked
    /// against ([`images::forget_changed`]).
    pictures_seen: Option<(u64, u64)>,
    /// The game's NUI skin, its fonts and the pictures the open windows
    /// use, as the NUI Creator's preview draws them.
    pub(crate) nui_assets: nui_view::skin::Assets,
    /// What each NUI Creator tab shows of its window: the selection, the
    /// preview's settings, the checks.
    pub(crate) nui_views: HashMap<ResKey, nui_view::State>,
    /// The New NUI Window window's name.
    pub(crate) new_nui: Option<String>,
    /// NUI windows being imported whose resources the module has, until
    /// asked whether to replace them.
    pub(crate) nui_import: Option<Vec<mg_nui::import::Incoming>>,
    palettes: images::Palettes,
    /// The area's sounds (Options › Sounds), and the area view heard this
    /// frame.
    area_audio: area_audio::AreaAudio,
    pub(crate) heard: Option<area_audio::Heard>,
    /// Open script editors' text, by script.
    pub(crate) scripts: HashMap<ResKey, script_view::ScriptBuffer>,
    /// Script editors' laid-out text, reused between frames.
    pub(crate) laid_out: HashMap<ResKey, script_layout::LaidOut>,
    /// Pending text of single-line fields being edited, by widget id.
    pub(crate) buffers: HashMap<egui::Id, String>,
    /// The game's codepage the text in [`Moonglow::buffers`] was read by
    /// (`encoding.2da`): when the module's haks change it, a field being
    /// typed in is read again by the new one.
    buffers_codepage: Option<mg_core::Codepage>,
    /// The text field of a Properties window that has the keyboard, and
    /// what it would set if left now. A field that is gone before the
    /// keyboard left it (another page chosen, its window closed) is set
    /// from this, so that what was typed is not lost.
    pub(crate) held_text: Option<blueprint::HeldText>,
    /// The tabs by when each was last in front, the latest first.
    tabs_recent: Vec<Tab>,
    /// Next Tab going through the tabs by when they were last used: the
    /// order it began with, and where it is in it.
    tab_cycle: Option<(Vec<Tab>, usize)>,
    pub wizard: Option<Wizard>,
    /// An open blueprint wizard.
    pub blueprint_wizard: Option<blueprint_wizard::BlueprintWizard>,
    pub settings: Settings,
    /// The Options window's pending values, while it is open.
    pub options: Option<OptionsDraft>,
    pub export: Option<ExportDraft>,
    /// An Export to an archive that is there, asking whether to append.
    pub export_ask: Option<transfer::ExportAsk>,
    /// Conversations exported from the module tree into a folder that has
    /// files of their names, asking whether to overwrite them.
    pub dialog_export_ask: Option<dialog_export::Ask>,
    pub browser: Browser,
    pub loc_edit: Option<widgets::LocStringEdit>,
    pub module_page: module_props::Page,
    /// Each open blueprint editor's page.
    pub blueprint_pages: blueprint::Pages,
    /// The ids of placed objects' Properties windows (and of the items
    /// they hold), by where their objects are: a window keeps its id as
    /// it follows its object, and with it its widgets' state (its scroll,
    /// a field being typed in). Given as a window is first drawn.
    pub(crate) window_ids: HashMap<(mg_core::ResRef, mg_edit::GffPath), egui::Id>,
    /// What each open Properties window has changed, for its Cancel.
    pub(crate) properties_changed: blueprint::Changed,
    /// The windows closed this frame whose Cancel is to be done, as
    /// Options' "Closing a window cancels its changes" asks
    /// (`blueprint::closing`): done after the frame's actions.
    pub(crate) closing_cancels: Vec<((ResKey, mg_edit::GffPath), blueprint::WindowChanges)>,
    pub faction_view: faction_view::FactionView,
    pub journal_view: journal_view::JournalView,
    pub dialog_views: HashMap<ResKey, dialog_view::DialogView>,
    /// A conversation opened or brought to the front: its tree takes the
    /// keys at its next frame, as Aurora's does (not the module tree it was
    /// opened from, whose Delete would delete the whole conversation).
    pub(crate) dialog_keys: Option<ResKey>,
    pub dialog_clip: Option<dialog_view::DialogClip>,
    /// Find or Find Next pressed in this conversation this frame: its
    /// Search brought to the front as the next frame begins
    /// (`dialog_view::search_forward`, M4's U14).
    pub(crate) dialog_search_forward: Option<ResKey>,
    /// F6 came to a conversation's panel: its first field takes the
    /// keyboard's focus as it is drawn (M4's U14).
    pub(crate) dialog_panel_focus: Option<palette_view::Keys>,
    /// The heights each conversation's Conversation panel's rows took as
    /// they were drawn last in a section of their own: its section's least height
    /// (`dialog_view::conversation_least`, M4's U14 review).
    pub(crate) dialog_conversation_heights: HashMap<ResKey, f32>,
    /// The New Conversation window's name.
    pub new_dialog: Option<String>,
    /// Where the New Conversation window's conversation goes when made from
    /// an object's Conversation field's New: the object's documents and
    /// paths, and the field's name.
    pub new_dialog_for: Option<(Vec<(mg_resman::ResKey, mg_edit::GffPath)>, String)>,
    pub script_tools: script_tools::ScriptTools,
    /// Search Results' hits (M4's U13): the last search's, whatever the
    /// editor in front (`search_results`).
    pub search_results: search_results::SearchResults,
    /// Problems' findings, by the source that found them (M4's U20: the
    /// tileset editor's Check; `problems`).
    pub problems: problems::Problems,
    /// The textures of each tile model a tileset's Textures listed, and
    /// how many of them are missing, by the model's name: its header's
    /// count (`tileset_view::panel_detail`, made before the panel is).
    pub(crate) textures_seen: HashMap<String, (usize, usize)>,
    /// The NUI window whose last Build failed, and why: shown by its Build button.
    pub(crate) nui_build_error: Option<(String, String)>,
    /// The NUI designers whose checks found more errors this frame: their
    /// Checks brought to the front at the next frame's start, the Bottom
    /// Dock (or the window's bottom pane) opened (`shell::bottom_forward`,
    /// M4's U19).
    pub(crate) nui_checks_forward: Vec<ResKey>,
    /// A floating designer's window's place before its source group widened
    /// it, and the place it was given then (M4's U19): the first given back
    /// as the group closes, where the window still stands at the second;
    /// moved or sized by the builder meanwhile, theirs narrowed by the room
    /// it was given.
    pub(crate) nui_widened: HashMap<ResKey, (egui::Rect, egui::Rect, Option<egui::Pos2>)>,
    /// The Save Script As window: the script and the new name.
    pub(crate) script_save_as: Option<(ResKey, String)>,
    /// The conversation Save Conversation As is asking a name for, and
    /// the name typed.
    pub(crate) dialog_save_as: Option<(ResKey, String)>,
    /// The conversations saved under another name, for Undo and Redo to
    /// move their editors.
    pub(crate) dialog_saves: Vec<dialog_view::SavedAs>,
    /// The New Script window's name.
    pub new_script: Option<String>,
    pub script_wizard: Option<script_wizard::ScriptWizard>,
    /// The GPU for 3D views (from the window), if there is one.
    pub viewport: Option<model_view::Viewport3d>,
    /// The palette's hover previews.
    pub thumbnails: model_view::Thumbnails,
    /// The module's talk table, open for editing (Tools › Talk Table).
    pub talk: Option<mg_module::talk::Table>,
    pub talk_view: talk_view::TalkView,
    /// The game's `dialog.tlk` while the Talk Table tab shows it,
    /// read-only (M4's U17; the owner's ruling: in the one tab).
    pub game_talk: Option<talk_view::GameTalk>,
    /// The talk-table lines typed for the module's fields, kept with the
    /// steps that set them, and the question asked of a text the table
    /// has already (`talk_typed`).
    pub typed: talk_typed::TypedState,
    /// The haks layered into the game data, as the module listed them.
    pub(crate) haks_layered: Vec<String>,
    /// Where the module's haks were last found, for plugins'
    /// `ctx.module:haks()` (`plugin_haks`): when, for which haks and
    /// NWSync content, and the places. A panel's refresh, a layer and an
    /// at-once event read it, never the disk, within its few seconds.
    pub(crate) hak_places: std::cell::RefCell<Option<HakPlacesKept>>,
    /// Changes to the game data asked for while something else still read
    /// it, made once it is free ([`Moonglow::make_waiting_game_changes`]),
    /// and whether the log has said so.
    pub(crate) game_waits: GameWaits,
    pub(crate) game_waits_told: bool,
    /// The keys of commands (Options › Keyboard), and the settings they
    /// were read from.
    pub keymap: keys::Keymap,
    keymap_from: std::collections::BTreeMap<String, Vec<String>>,
    /// The open project's commands' names and own keys the keymap was
    /// made with.
    project_keys_from: Vec<(String, Option<String>)>,
    /// Haks open in the hak editor.
    pub haks: Vec<hak_view::HakDoc>,
    /// The hak whose resource's sound the Preview plays, with the module
    /// open then (`hak_view::follow_all` stops it with the hak closed or
    /// another module).
    pub(crate) hak_sound: Option<(u32, Option<PathBuf>)>,
    /// The sound a resource's viewer plays on the Preview channel (a hak's
    /// Preview, a read-only tab: `viewers`), whose it is: another Play
    /// anywhere takes the channel and lets it go.
    pub(crate) viewer_sound: Option<viewers::Playing>,
    /// The window's picture decodes, a few at a time (`viewers`).
    pub(crate) decodes: viewers::Decodes,
    /// The 2DAs open in the table editor.
    pub tables: Vec<table_view::TableDoc>,
    pub(crate) next_table: u32,
    /// The 2DA tables' bookmarked rows, kept for the session alone (never
    /// in the settings): by what each table is kept by
    /// (`table_view::bookmarks_key`), so a table closed and opened again
    /// in the same run has them again.
    pub(crate) table_bookmarks: std::collections::HashMap<String, Vec<usize>>,
    /// The Open 2DA window.
    pub open_table: Option<table_view::OpenTable>,
    pub(crate) next_hak: u32,
    /// Module Properties › Custom Content: the hak list's rows chosen.
    pub hak_list: module_props::HakList,
    /// Where Build Hak from Folder suggests saving.
    pub(crate) suggested_hak: Option<std::path::PathBuf>,
    /// Add Haks and Talk Table: what goes where, before it's done.
    pub attach: Option<module_props::AttachDraft>,
    /// Build › Publish to NWSync.
    pub publish: Option<nwsync_view::Publish>,
    /// Build › NWSync Content, and the module's NWSync content as it was
    /// put into the game data.
    pub nwsync_content: nwsync_content_view::NwSyncContent,
    /// Test Module on a local server with NWNX, under way
    /// ([`test_module::LocalRun`]), and what the status bar says of it.
    pub(crate) local_run: Option<(test_module::LocalRun, String)>,
    /// The Log said once that NWNX runs on Linux servers only.
    pub(crate) nwnx_linux_said: bool,
    /// Tilesets open in the tileset editor.
    pub tilesets: Vec<tileset_view::TilesetDoc>,
    pub(crate) next_tileset: u32,
    pub(crate) tileset_ask: Option<tileset_view::TilesetAsk>,
    pub(crate) minimap_job: Option<tileset_view::MinimapJob>,
    /// The side editors' tabs (a hak's, a 2DA's, a tileset's) closed with
    /// unsaved changes, waiting in turn for the question to be answered
    /// (`side_doc::closing_window`).
    pub(crate) side_closing: std::collections::VecDeque<Tab>,
    /// What closing the window, Exit, File › Close or another module asked
    /// for, waiting for the side editors' questions to be answered
    /// ([`Moonglow::ask_side_docs`]): carried on with once none is left,
    /// dropped by Cancel.
    pub side_then: Option<Action>,
    /// Why a side editor's document could not be saved, the last time it
    /// was tried: said in its closing question and under its editor.
    pub(crate) side_failed: Option<(Tab, String)>,
    /// What waits for the module's Save's haks to be written (their jobs,
    /// one after another), while they are: the plugins told of the save,
    /// and what the save was for (Test Module, Exit, another module...).
    /// Each is given whether every hak was saved ([`Moonglow::when_saved`]).
    pub(crate) saved_waits: Option<Vec<hak_view::AfterSave>>,
    /// The actions of the batch `run_actions` runs that have not run yet.
    pub(crate) batch_rest: Vec<Action>,
    /// The side editor (or the talk table's) under the pointer, as drawn
    /// this frame: Undo and Redo are its (`Moonglow::local_undo`).
    pub(crate) undo_under_pointer: Option<Tab>,
    /// The 2DA grid that has the keys, as drawn this frame: Undo and Redo
    /// are its, the pointer over no side editor.
    pub(crate) undo_keys: Option<Tab>,
    /// The side editor the pointer was over before it went onto the Top
    /// Bar (or a menu opened): Edit › Undo and the Top Bar's are its
    /// while the pointer is there (`pointer_on_bars`).
    pub(crate) undo_before_bars: Option<Tab>,
    pub(crate) pointer_on_bars: bool,
    /// The side editor (or the talk table's) the user last worked in, by
    /// a pointer press or a key (`Moonglow::note_worked`); None, the
    /// module (the tree, an area, the log): with the pointer on the Top
    /// Bar come from no side editor, Undo and Redo are its.
    pub(crate) undo_worked: Option<Tab>,
    /// The side editor whose tab the pointer was pressed on this frame.
    pub(crate) pressed_side_tab: Option<Tab>,
    /// What the shell yields at this frame's width (`shell::frame_yields`,
    /// decided once as the frame begins).
    pub(crate) yields: mg_uikit::shell::Yields,
    /// The Left Dock unfolded by hand in a window whose width folds it
    /// (under 1500): shown until the window is wide enough not to fold it
    /// (`shell::set_dock_open`), the builder's `hide_tree` untouched.
    pub(crate) left_unfolded_here: bool,
    /// The Right Dock unfolded by hand in a window whose width folds it.
    pub(crate) right_unfolded_here: bool,
    /// The side dock the builder unfolded last, which stays where both do
    /// not fit (`shell::left_folded`).
    pub(crate) unfolded_last: Option<mg_uikit::shell::Side>,
    /// The Right Dock stood in more than one tab bar at the last frame
    /// (the wide layout's two columns, or stacked sections): F6 stops at
    /// each bar's panel in front ([`Moonglow::right_bars`]).
    pub(crate) right_columns: bool,
    /// Whether the docked `Properties` panel is currently drawn in its own
    /// full-height column on ultrawide (`shell::right_dock`), allowing
    /// every-page-on-one-scroll layout (`properties_panel::one_scroll`).
    pub(crate) props_full_height: bool,
    /// Areas whose placed-object Properties were popped out into a tab or
    /// floating window (`properties_panel::open_in_tab`). While present,
    /// the docked Properties pane closes for that area to reclaim space.
    pub(crate) props_popped_out: std::collections::HashSet<mg_core::ResRef>,
    /// The wide layout's auto-hide of Properties as it was last let
    /// change, for the active area: whether something editable was
    /// selected (`shell::hold_wide_properties`, which keeps it while a
    /// press in the area view may still be a click, a double click or a
    /// drag).
    pub(crate) wide_props: Option<(mg_core::ResRef, bool)>,
    /// When the last press in an area view was let go (egui's clock), and
    /// whether the press under way began in one.
    pub(crate) area_press: (Option<f64>, bool),
    /// Whether [`Moonglow::wide_props`] waits to change (for the tests'
    /// `under_way`).
    pub(crate) wide_props_waiting: bool,
    /// An Area Right Dock pane currently being dragged to rearrange the
    /// dock's columns, stacked sections, or tab bars.
    pub(crate) right_dock_drag: Option<Panel>,
    /// Placed-object `Instance`/`Instances` tabs currently docked in the
    /// main surface (`DockArea` moves `self.dock` out while drawing tabs).
    pub(crate) docked_instance_tabs: Vec<Tab>,
    /// The panel in front of each of the Right Dock's tab bars at the
    /// last frame, in the order they were drawn (`shell::right_dock`).
    pub(crate) right_bars: Vec<Panel>,
    /// Where each of the Right Dock's stacked sections was drawn at the
    /// last frame, by the panel in front of it (`shell::right_dock`; none
    /// where it holds one tab bar). For the window's tests.
    pub(crate) right_places: Vec<(Panel, egui::Rect)>,
    /// The panel in front of each pane of the floating editors' windows
    /// drawn at the last frame (`shell::window_panes`): F6 stops at each,
    /// after the editor area; and those being drawn this frame.
    pub(crate) window_bars: Vec<Panel>,
    pub(crate) window_bars_drawn: Vec<Panel>,
    pub(crate) window_previews_drawn: Vec<Tab>,
    /// The Right Dock's panels chosen in front in the run, the last one
    /// chosen last: each section's front is the last of its panels here
    /// (`shell::section_front`).
    pub(crate) right_fronts: Vec<Panel>,
    /// The Bottom Dock's panel chosen last (its tab or its switch), for
    /// the run: shown where the dock holds it (`shell::bottom_shown`).
    pub(crate) bottom_panel: Option<Panel>,
    /// Each floating editor's window's bottom pane's panel brought to the
    /// front in the run (a tab clicked there, a script's compile or
    /// search), by the editor's tab: shown where the pane holds it
    /// (`shell::window_panes`), before the kind's kept one.
    pub(crate) window_bottoms: HashMap<Tab, Panel>,
    /// The panel brought to the front of a section of a floating editor's
    /// window's right pane in the run, by the window's tabs (M4's U14: a
    /// floating conversation's Search, asked by Find), before the run's
    /// and the kind's fronts; a tab chosen there takes its place.
    pub(crate) window_rights: HashMap<Tab, Panel>,
    /// The Left Dock's panel chosen last (its tab selected), for the run:
    /// shown where the dock holds it (`shell::left_shown`).
    pub(crate) left_panel: Panel,
    /// The Left Dock's panel drawn last (the arrow keys go from one
    /// panel to the other with its tab: `shell::left_dock`).
    pub(crate) left_drawn: Option<Panel>,
    /// The Outliner's own state (`outliner.rs`): the selection it
    /// follows, its keys' row.
    pub(crate) outliner: outliner::Outliner,
    /// The Resources panel was asked for with no module open: from then
    /// on the Left Dock holds it with no module open too, for the run.
    pub(crate) resources_alone: bool,
    /// Where the Left Dock was drawn at this frame, unfolded
    /// (`shell::left_dock`; `None` from the start of each frame until it
    /// is drawn).
    pub(crate) left_rect: Option<egui::Rect>,
    /// Where the Left and the Right Dock's strips were drawn at the last
    /// frame, where folded: a floating editor first opens clear of them
    /// (`open_window`).
    pub(crate) strips: [Option<egui::Rect>; 2],
    /// Where the Right Dock was drawn at this frame, unfolded
    /// (`shell::right_dock`; `None` from the start of each frame until it
    /// is drawn, its panels' room while they are).
    pub(crate) right_rect: Option<egui::Rect>,
    /// Where the Bottom Dock was drawn at the last frame
    /// ([`Moonglow::bottom_dock_rect`]).
    pub(crate) bottom_rect: Option<egui::Rect>,
    /// How many times the Status Bar has made the last line's tip (only
    /// while it is hovered or has the focus): [`Moonglow::last_line_tips`].
    pub(crate) last_line_tips: usize,
    /// Where the Right Dock's Preview panel's body was drawn at this
    /// frame, under the dock's tab bar (`shell::right_dock`; `None` from
    /// the start of each frame until it is drawn, and while the Palette's
    /// tab is in front).
    pub(crate) preview_rect: Option<egui::Rect>,
    /// The Right Dock's panel chosen or moved to last in the run (its tab
    /// in front), shown where the dock holds it (`shell::right_shown`);
    /// `None` until then and again as a module opens, the front the
    /// settings keep for the editor's kind shown (`shell::section_front`).
    pub(crate) right_panel: Option<Panel>,
    /// Where panels' bodies are to be drawn in this frame, after the
    /// editor area (`shell::draw_late`: the Preview's, so that an editor's
    /// tab showing the same model keeps its view, as it did beside the
    /// Preview window). Set by `shell::panel_body`, taken when drawn.
    pub(crate) late_slots: Vec<shell::LateSlot>,
    /// What a kind of editor brings to the docks in the library's own
    /// tests (`shell::brings_of`): its kind (`Tab::kind`) and the panels.
    #[cfg(test)]
    pub(crate) sample_brings: Option<(&'static str, shell::Brings)>,
    /// The test panels' bodies drawn, each with its host, and their late
    /// bodies drawn (`shell::panel_body`, `shell::draw_late`).
    #[cfg(test)]
    pub(crate) sample_hosts: Vec<(Panel, shell::Host, Option<Tab>)>,
    #[cfg(test)]
    pub(crate) sample_late_drawn: Vec<(Panel, Option<Tab>)>,
    /// The floating editors' windows' panes drawn, by name, with their
    /// places (`shell::window_panes`).
    #[cfg(test)]
    pub(crate) sample_panes: Vec<(&'static str, egui::Rect)>,
    /// The Palette panel was asked for (Tools › Palettes, Tools ›
    /// Preview, a strip button) where the active editor brings none: no
    /// module open, no game data read, or a tab other than an area's in
    /// front. The Right Dock holds it (the game's standard palettes in it
    /// without a module, or without the game's data the words saying so)
    /// until the active editor brings the Palette itself
    /// (`shell::follow_editor`).
    pub(crate) palettes_asked: bool,
    /// Whether the Right Dock may hold the Palette panel, and a blueprint's
    /// own Preview (true; in its window's pane where it floats). Tests of
    /// other windows turn it off, so that the dock is not drawn beside
    /// what they look at.
    pub palette_dock: bool,
    /// The script whose editor has the keys, or had them when the menu
    /// still open was opened (the click on it takes them): Edit › Undo
    /// and Redo and the Top Bar's are that editor's, as its keys are
    /// (`script_view::undo_target`).
    pub(crate) undo_script: Option<ResKey>,
    /// The module Test Module looked for running games on before its save
    /// ([`Moonglow::test_may_start`]): not looked for, and warned of, again
    /// once saved.
    test_checked: Option<String>,
    pub model_views: HashMap<model_view::Source, model_view::ModelView>,
    /// The Palette Categories window, when open.
    pub palette_categories: Option<palette_categories::PaletteCategories>,
    /// The palette's Delete Category question (the category holds the
    /// module's blueprints).
    pub palette_category_delete: Option<palette_categories::DeleteCategory>,
    /// Palette Categories' New Palette window.
    pub palette_new: Option<palette_categories::NewPaletteWindow>,
    /// The areas' names as last read (Options › General: Show areas by
    /// name).
    pub(crate) area_names: tree::AreaNames,
    /// What is placed in the areas opened out in the module tree (in
    /// every area, while its Filter has something typed), each with what
    /// it was read from (`tree::Read`).
    pub(crate) area_contents: HashMap<mg_core::ResRef, (tree::Read, tree::AreaContents)>,
    /// Open area viewers, by area.
    pub area_views: HashMap<mg_core::ResRef, area_view::AreaView>,
    /// The Adjust Location window.
    pub adjust: Option<area_tools::AdjustLocation>,
    /// The scale a creature's Properties are being given by their slider,
    /// shown in the area's view before it is let go.
    pub(crate) scaling: Option<area_tools::Scaling>,
    /// Custom Light… (`light_maker`), while it is open.
    pub light_draft: Option<light_maker::LightDraft>,
    /// The area editor's tool sections' own state (M4's U29: a tool opened
    /// since the last frame, a main action to make).
    pub(crate) tools: tool_sections::Tools,
    /// Bake Walkmesh to Transform (`bake_view`): its Right Dock panel, its
    /// steps' rows files, the save's question.
    pub bake: bake_view::BakeState,
    /// The settings Custom Light was last written with, offered next.
    pub last_light: mg_module::lights::LightSpec,
    /// Find Instance's form and hits (Edit › Find Instance…, the Bottom
    /// Dock's Search Results tab; a window before M4's U28).
    pub find_instance: Option<area_tools::FindInstance>,
    /// The Tile Properties panel's tiles and values, while it shows tiles
    /// (`tile_select::panel`: read again as the selection or the area
    /// changes).
    pub tile_props: Option<tile_select::TileProps>,
    /// The areas whose views were last drawn in Select Tiles (read where
    /// the view is out of `area_views`, being drawn: `shell::brings_of`).
    pub(crate) tile_mode_areas: std::collections::HashSet<mg_core::ResRef>,
    /// F6 came to Tile Properties: its first control takes the keyboard's
    /// focus as it is next drawn (`tile_select::panel`).
    pub(crate) tile_props_focus: bool,
    /// F6 has just given the Properties panel the keys: its page shown
    /// takes the keyboard's focus as it is drawn (`properties_panel`).
    pub(crate) props_focus: bool,
    /// A Properties form is being drawn in the Properties panel: its ids
    /// are the panel's own (`blueprint::window_state_id`).
    pub(crate) panel_form: bool,
    /// The Properties panel's paths, kept while its area's selection stays.
    pub(crate) panel_kept: Option<crate::properties_panel::PanelKept>,
    /// The editors dragged out into windows too narrow for their right pane
    /// (`shell::window_panes`, the last frame's): a double click in such an
    /// area opens the Properties window, there being no panel to show; a
    /// blueprint's Preview button opens the model's own tab.
    pub(crate) panes_dropped: std::collections::HashSet<Tab>,
    /// The Properties panel's page shown for each type of object (kept
    /// as another object of that type is selected; the windows keep
    /// theirs by object, `blueprint_pages`).
    pub(crate) panel_pages: HashMap<ResType, &'static str>,
    /// Another area's Tile Properties panel's, while this frame's is
    /// `tile_props` (two areas in Select Tiles, one dragged out).
    pub(crate) tile_props_aside: std::collections::HashMap<mg_core::ResRef, tile_select::TileProps>,
    /// The Build Module window, while it is open.
    pub build: Option<build_view::BuildWindow>,
    /// Build's Counted as Used field in Problems: what is typed in it.
    pub(crate) build_used: build_view::UsedDraft,
    /// Setup Store (a creature's context menu).
    pub store_wizard: Option<store_wizard::StoreWizard>,
    /// Add Popup Text (a placeable's context menu).
    pub popup_text: Option<store_wizard::PopupText>,
    /// The Creature Levelup Wizard.
    pub levelup: Option<levelup_view::LevelupWizard>,
    /// Wizards › Creature Wizard.
    pub creature_wizard: Option<creature_wizard::CreatureWizard>,
    /// The area Resources Used reports on, while its Bottom Dock tab is
    /// open (the Area Statistics window before M4's U28).
    pub area_stats: Option<mg_core::ResRef>,
    /// The Resize Area window, while it is open.
    pub resize_area: Option<area_reshape::ResizeDraft>,
    /// The steps of Resize Area that moved an area's tiles (rows and
    /// columns at the south or west): step, area and how far, which the
    /// view's camera follows on Undo and Redo.
    pub(crate) resize_steps: Vec<(u64, mg_core::ResRef, [f32; 2])>,
    /// The Rotate Area window, while it is open.
    pub rotate_area: Option<area_reshape::RotateDraft>,
    /// The Shift Height window, while it is open.
    pub shift_height: Option<area_reshape::ShiftDraft>,
    /// The Flatten Tiles window, while it is open.
    pub flatten: Option<tile_heights::FlattenDraft>,
    /// The Change Tileset window, while it is open.
    pub change_tileset: Option<area_reshape::TilesetDraft>,
    /// What to open after the Area Wizard's area is made: the viewer, its
    /// properties.
    pub after_new_area: (bool, bool),
    /// Tiles copied in an area viewer.
    pub tile_clip: Option<tile_select::TileClip>,
    /// Fill Tiles' preview, while its menu item is under the pointer.
    pub fill_preview: tile_fill::FillPreview,
    /// The area views' placeable brush is on (their tool shelf's Paint): the
    /// placeables chosen in the palette are painted, not placed one a click.
    pub paint: bool,
    /// Objects copied in an area viewer.
    pub object_clip: Option<area_view::ObjectClip>,
    /// The items copied in an inventory, as it held them (a placed
    /// object's whole item, a blueprint's entry naming one), to paste into
    /// another's as a drag carries them.
    pub item_clip: Vec<mg_gff::Struct>,
    /// An object to show and select when its area's view is next drawn.
    pub area_focus: Option<(mg_core::ResRef, mg_area::ObjectKind, usize)>,
    /// The area whose view goes to the start location when next drawn.
    pub(crate) start_focus: Option<mg_core::ResRef>,
    /// The area whose view selects the start location when next drawn
    /// (the module tree's Start Location row, its tab not open), and
    /// whether Adjust Location opens for it then.
    pub(crate) start_pick: Option<(mg_core::ResRef, bool)>,
    /// The References tab.
    pub references: references::References,
    /// The text field typed in since it got the keyboard: Undo and Redo
    /// are its own there (`commands::keys_pressed`).
    pub(crate) text_typed: Option<egui::Id>,
    /// A command asked for by its key while a text field was typed in:
    /// run in the next frame, after the field has set its text.
    pub(crate) command_after_text: Option<commands::AfterText>,
    /// What each script was compiled from when Compile All last compiled
    /// it (its stamp), and what those stamps were made with: a script
    /// whose stamp is the same is not compiled again.
    pub(crate) script_stamps: mg_module::build::Remembered,
    /// Where what Compile All remembers is kept from one session to the
    /// next (a file a module, in Moonglow's own folder); `None`: not kept.
    pub compiled_dir: Option<PathBuf>,
    /// Where a nasher project's locked objects are kept (a file a
    /// project, in Moonglow's own folder: the lock is kept out of the
    /// project's files); `None`: locks in a project last the session.
    pub locks_dir: Option<PathBuf>,
    /// Where each module's open tabs are kept, to open again with it (a
    /// file a module, in Moonglow's own folder: `open-tabs`); `None`: not
    /// kept.
    pub open_tabs_dir: Option<PathBuf>,
    open_tabs: open_tabs::OpenTabs,
    /// Where the game's shaders, compiled, are kept from one session to the
    /// next (in the user's cache folder); `None`: compiled each session.
    pub shader_cache_dir: Option<PathBuf>,
    /// Open in Moonglow Viewer: where the Viewer is looked for, what was
    /// found, and where the scratch folders go (the window gives it the
    /// machine's environment and the cache folder; tests their own).
    pub viewer: open_in_viewer::ViewerLink,
    /// Where each module's pipelines of the game's programs are kept, to
    /// be made again as it opens (a file a module, in the user's cache
    /// folder: [`pipelines_kept`]); `None`: not kept.
    pub pipelines_dir: Option<PathBuf>,
    pipelines_kept: pipelines_kept::PipelinesKept,
    /// The Rename window, while open.
    pub rename: Option<references::RenameDraft>,
    /// The Placeable Gallery, while it is open.
    pub placeable_gallery: Option<appearance_gallery::Gallery>,
    /// The textures of the row the Appearance Gallery's panel shows, read
    /// once for it on a thread of their own.
    pub(crate) gallery_textures: appearance_gallery::TexturesCache,
    /// The Copy window (Edit Copy, the module tree's Copy…).
    pub copy_as: Option<copy_as::CopyDraft>,
    /// The Duplicate Tags window: tags a paste or a copy put on more than
    /// one object, and Retag.
    pub tag_clash: Option<tag_clash::TagClash>,
    /// The module's tags, area by area, for the paste's and Setup Store's
    /// checks ([`tag_clash::view`]).
    pub(crate) tag_cache: mg_module::tags::TagCache,
    /// The module's doors, triggers and waypoints as transitions see them
    /// (Go to Destination), kept until the module changes.
    pub(crate) destination_links: Option<std::sync::Arc<destination::Links>>,
    /// The Builder Code window (Edit › Builder Code…): the code typed.
    pub builder_code: Option<builder_code::Draft>,
    /// The script editor's code navigation and errors as you type.
    pub script_nav: script_nav::Nav,
    /// The Save as Prefab window: the name being typed and the objects.
    pub prefab_save: Option<(String, area_view::ObjectClip)>,
    /// The waypoints' tags of the areas not open, for Create Waypoint and
    /// Create Set.
    pub(crate) waypoint_tags: area_view::WaypointTags,
    /// The lights of placeables.2da (`area_view::stock_lights`,
    /// `made_lights`), found once for each reading of the table.
    pub(crate) lights_kept: std::cell::RefCell<Option<area_view::LightsKept>>,
    /// The interface size was set from the settings (to set it back).
    scaled: bool,
    /// The zoom egui kept from the last run was looked at (once, in the
    /// first frame: [`commands::ui_scale_kept_from_zoom`]).
    zoom_kept_seen: bool,
    /// The largest interface size whose least window fits the screen
    /// ([`commands::largest_fitting_ui_scale`]): the largest offered.
    pub(crate) largest_ui_scale: u16,
    /// The frame of the last pass drawn and the zoom it was drawn at.
    zoom_seen: Option<(u64, f32)>,
    /// The zoom the screen's size of this frame was measured at: the last
    /// pass's of the frame before ([`Moonglow::zoom_seen`]).
    screen_zoom: Option<f32>,
    /// The scale (points to pixels) the window's least size was last
    /// given for (`shell::keep_least_size`).
    least_size_for: Option<f32>,
    /// The models' windows open as the frame began.
    pub(crate) open_models: Vec<Tab>,
    /// The folder Export as Files last wrote to (offered again).
    pub(crate) export_dir: Option<PathBuf>,
    /// An Export Files (of a model) asking about files already there.
    pub model_export: Option<model_view::ModelExport>,
    /// The Update Instances window.
    pub update_draft: Option<bulk::UpdateDraft>,
    /// The palette's Delete Blueprint window (objects are placed from
    /// the blueprints).
    pub palette_delete: Option<palette_delete::DeleteDraft>,
    /// The objects placed from the blueprints a Delete window asks about,
    /// for those blueprints and the module as it was (identity, revision).
    pub(crate) delete_found: Option<(Vec<ResKey>, (u64, u64), palette_delete::Found)>,
    /// The Edit Areas Together window: the areas being chosen.
    pub(crate) area_chooser: Option<area_props::AreaChooser>,
    /// Find and Replace Text's form and the strings it found (Search
    /// Results' header and rows, M4's U28).
    pub text_replace: Option<bulk::TextReplace>,
    /// Find and Replace Text's Find to be run again (a Replace in N made):
    /// at the next frame's start, as a job.
    pub(crate) text_refind: bool,
    /// The Advanced Search tab's state.
    pub advanced_search: search::AdvancedSearch,
    /// What its last question found in each resource, for the next time
    /// (named with the game data: forgotten with it).
    pub(crate) search_kept: mg_module::search::Kept,
    /// Where prefabs are kept (the app sets Moonglow's data folder's
    /// `prefabs`; none: prefabs can't be saved).
    pub prefab_dir: Option<PathBuf>,
    /// The prefab deleted last, its name and text: the palette's Undo
    /// Delete puts it back.
    pub prefab_deleted: Option<(String, String)>,
    /// Where variable sets are kept (`var_sets`).
    pub var_set_dir: Option<PathBuf>,
    /// Where conversation scripts' parameter sets are kept (`param_sets`).
    pub param_set_dir: Option<PathBuf>,
    /// Where Edit Areas Together's sets are kept (`area_sets`).
    pub area_set_dir: Option<PathBuf>,
    /// What each area holds, for Edit Areas Together's Holding (read
    /// again once an area's bytes change).
    pub(crate) area_holds: mg_module::areas::HoldsCache,
    /// Where lighting is kept (`lighting`: an area's Visual settings under
    /// a name).
    pub lighting_dir: Option<PathBuf>,
    /// When changed haks and folders were last looked for.
    reload_checked: Option<std::time::Instant>,
    /// The custom talk table's file and its time when loaded.
    tlk_stamp: Option<(PathBuf, std::time::SystemTime)>,
    /// The blueprint palettes pane.
    pub palette: palette_view::PaletteView,
    /// Hak Pak Conflict Analysis' report and how it is shown: its Bottom
    /// Dock tab's state (M4's U28; a window before), with What the Module
    /// Uses' lines once asked for (`mg_preview::usage`, as `mg haks
    /// --usage`).
    pub hak_report: Option<dock_reports::HakConflicts>,
    /// Resources Used's table (its row chosen).
    pub(crate) used_table: report_table::Table,
    /// Resources Used's rows, and what they were counted for (the area,
    /// the revision its view read, whether it was reading).
    #[allow(clippy::type_complexity)]
    pub(crate) used_rows:
        Option<((mg_core::ResRef, Option<u64>, bool), std::sync::Arc<Vec<(&'static str, String)>>)>,
    /// The Bottom Dock's least height for the panel in front, as its first
    /// row's end was last drawn (`shell::first_row_ends`): its form and a
    /// whole row (M4's U28).
    pub(crate) dock_need: f32,
    /// The custom talk table loaded into the game data, by name.
    custom_tlk: Option<String>,
    pub var_edit: Option<widgets::VarTableEdit>,
    /// The Variables pages of the open Properties windows: each object's
    /// list as being edited there (`widgets::variables_page`).
    pub(crate) var_pages: HashMap<(ResKey, mg_edit::GffPath), widgets::VarPage>,
    /// Objects' variables as a color is being picked for them, not yet
    /// set (a picker open: the Variables page's swatch, the Tint
    /// section's): the area views draw the objects so, and the command is
    /// made as the picker closes. What the windows ask for in a frame
    /// ([`Moonglow::var_preview_next`]) is drawn from the next.
    pub var_preview: Vec<(ResKey, mg_edit::GffPath, Vec<mg_gff::Struct>)>,
    pub(crate) var_preview_next: Vec<(ResKey, mg_edit::GffPath, Vec<mg_gff::Struct>)>,
    pub picker: Option<widgets::Picker>,
    /// Select Resource for a script field, or Save Resource for an
    /// untitled script, while it is open (`script_field`).
    pub script_picker: Option<script_field::ScriptPicker>,
    /// The script drop lists' names, and what they were made from.
    pub(crate) script_names: Option<script_field::NamesKept>,
    /// The untitled scripts being edited: what each one's Save fills.
    pub(crate) untitled: HashMap<ResKey, script_field::Untitled>,
    /// A game's or a hak's script Edit was clicked for, while its
    /// warning is asked (`script_field`).
    pub game_script_ask: Option<ResKey>,
    /// Resources chosen in the picker, by the field that asked.
    pub(crate) picked: HashMap<egui::Id, mg_core::ResRef>,
    /// Resources open in read-only viewers, parsed once.
    pub(crate) viewed: HashMap<(ResKey, Option<String>), std::sync::Arc<browser::Viewed>>,
    /// How many times Options' changes were set in the settings (M4's
    /// U23; counted where they are set since its fix, `apply_options` or
    /// the OK of looks alone): once an OK, never while it is open, never
    /// at Cancel, Escape or its ×. For the tests.
    pub(crate) options_applied: usize,
    /// The game's folders and language another window saved, last asked
    /// to be read ([`Moonglow::take_settings`]): asked once, not again at
    /// each save while the reload waits or was refused.
    game_taken: Option<GameSettings>,
    /// The pass in which an area view last had something in hand (a
    /// brush, a paste, a drag, a terrain tool): Escape is its then.
    pub(crate) area_tool_at: u64,
    /// How many times the load order changed (`load_order_changed`): what
    /// is kept of the game data by name between frames (the numbers there
    /// are models and icons of, a model's textures, the textures to pick
    /// from) is kept for this. Reload Resources changes the game data in
    /// place, so its address tells nothing.
    pub(crate) load_order: u64,
    /// How many times the custom talk table was read again
    /// (`load_custom_tlk`): what is kept of the game's names (`game_names`)
    /// is kept for this too. Not a load order change, which would cost the
    /// browser's 2DA views their Find and selection at every talk table Save.
    pub(crate) tlk_generation: u64,
    /// The Properties window Escape is Cancel for this frame, as Aurora's
    /// Escape is (`blueprint::window_drawn_but` presses it).
    pub(crate) escape_cancel: Option<Tab>,
    /// Escape for a docked tab with OK and Cancel (ruling R1): the tab in
    /// front of its group with the pointer or the keyboard in it, as the
    /// editor area was drawn (`escape_docked_seen`), where the key is
    /// still there once the editor area is drawn (a field of the tab, or
    /// something drawn before it, did not take it), and no window in front
    /// took it this frame (`escape_taken`). Taken as that tab's Escape in
    /// the next frame (`escape_docked`), so that one tab, never two, takes
    /// an Escape: the editor groups are drawn before the windows over them.
    pub(crate) escape_docked_seen: Option<Tab>,
    pub(crate) escape_taken: bool,
    pub(crate) escape_docked: Option<Tab>,
    escape_docked_next: Option<Tab>,
    /// The docked tab with OK and Cancel an Escape would be the Cancel of
    /// now (the Status Bar's Esc hint, M3's T12), as `tabs::Viewer::body`
    /// foresees it while the editor area is drawn (cleared as each frame
    /// begins): by T10's rule where nothing has the keyboard (where
    /// something has, where the key goes is known only at the Escape, and
    /// no hint is shown). (A window in front with OK and Cancel takes an
    /// Escape only where no docked tab does.)
    pub(crate) escape_hint_next: Option<Tab>,
    pub(crate) window_layers_drawn: Vec<egui::LayerId>,
    pub(crate) window_escape_candidates: Vec<(Tab, egui::LayerId)>,
    /// The pointer over a floating model's window as the editor area was
    /// drawn: an Escape closes that window, whatever docked tab would
    /// take it otherwise (`tabs::Viewer::body`'s `model`).
    pub(crate) model_under_pointer_next: bool,
    /// The pointer over the Options tab as the editor area was drawn (its
    /// Enter is OK then, with nothing typed in): the Status Bar's Enter
    /// hint.
    pub(crate) options_hovered_next: bool,
    /// The tabs in front of floating windows as the editor area was drawn
    /// (cleared as each frame begins), each with its window's layer and
    /// whether the pointer is over it, where it is or the last press was
    /// in it: the Status Bar's editor in place of the docked one
    /// ([`Moonglow::active_editor`], `shell::update_shown`). M4's U23
    /// fix: a floating read-only tab's counts, a floating Faction Editor's
    /// hints.
    pub(crate) window_tabs_next: Vec<(Tab, egui::LayerId, bool)>,
    /// The tab in front of the pane with the dock's focus
    /// ([`Moonglow::front_tab`], or the active editor), read before the
    /// dock is taken out to draw the tabs: what a tab's keys are for while
    /// it draws (a script's Ctrl+F with its text without the keys).
    pub(crate) keys_tab: Option<Tab>,
    /// What the Status Bar shows ([`shell::shown`]), made once a frame
    /// after the editor area is drawn and shown by the next frame's bar
    /// (drawn before the editor area, whose state it reads); a frame is
    /// asked for where it changed.
    pub(crate) bar_shown: shell::Shown,
    /// The Resources panel in use as the Left Dock was drawn last (the
    /// pointer over it, or its list with the keys): `Some(over)`, where
    /// `over` says the pointer is over it. The Status Bar's hints are the
    /// panel's then (the Resources board's).
    pub(crate) resources_here: Option<bool>,
    /// What the Status Bar shows in place of the active editor's hints and
    /// counts, for tests of the bar's room ([`Moonglow::status_for_tests`]).
    pub(crate) status_for_tests: Option<shell::Shown>,
    /// Where the last press of a pointer button was, and the layer it was
    /// on: where the keyboard is for a docked tab's Escape (egui takes the
    /// keyboard from a field at an Escape before anything is drawn, and
    /// does not say where that field was).
    pub(crate) last_press: Option<(egui::Pos2, Option<egui::LayerId>)>,
    /// The widget that had the keyboard as the last frame ended (egui
    /// takes it from the widget at an Escape before anything is drawn).
    focus_was: Option<egui::Id>,
    /// Where the keyboard was at this frame's Escape: the widget that had
    /// it (its layer and middle), else the last press; and whether a
    /// widget had it. `None` without an Escape.
    pub(crate) keyboard_at: Option<(Option<egui::LayerId>, egui::Pos2)>,
    pub(crate) keyboard_focused: bool,
    /// Where the docked tabs with OK and Cancel in front of their groups
    /// were drawn at the last frame (their layers and rectangles), and this
    /// frame's: the keyboard in one of them is that tab's.
    pub(crate) cancel_rects: Vec<(egui::LayerId, egui::Rect)>,
    pub(crate) cancel_rects_next: Vec<(egui::LayerId, egui::Rect)>,
    /// Tabs the user moved by hand of late (dragged, or by Split Editor):
    /// in As Tabs mode, the only docked moves a kind's place is kept for
    /// (`remember_window_places`).
    moved_by_hand: Vec<Tab>,
    /// A resource for the module tree to bring into view, its group
    /// opened (and, an area, if asked, opened out to what is placed in
    /// it): that of the tab just chosen, or of its menu's Show in Module
    /// Tree (`tree::reveal_tab`).
    pub tree_reveal: Option<(ResKey, bool)>,
    /// The area the module tree last brought into view.
    pub tree_area: Option<mg_core::ResRef>,
    /// The row the module tree marks as the one in hand: the resource of
    /// the tab last chosen (or the area of the one in front).
    pub tree_marked: Option<ResKey>,
    /// The tab in front when the module tree last looked
    /// (`tree::follow_front_tab`), and how many tabs were open.
    pub(crate) tree_front: (Option<Tab>, Vec<Tab>, usize),
    /// The tab the module tree last went to (`tree::reveal_tab`): the
    /// focus given to its pane after is no tab chosen.
    pub(crate) tree_went: Option<Tab>,
    /// The one object selected in the area in front, as the module tree
    /// shows it (its row marked): its area, kind and place in its list;
    /// and whether the tree has still to go to it.
    pub tree_object: Option<(mg_core::ResRef, mg_area::ObjectKind, usize)>,
    pub tree_object_pending: bool,
    /// The resources chosen together in the module tree (Ctrl and Shift
    /// with a click, or the resources of a tab of several), and the row
    /// a Shift+click goes from. Marked, and what a menu acts on, when
    /// there are several.
    pub tree_selected: std::collections::BTreeSet<ResKey>,
    /// The module as it was when those chosen were last held to its
    /// resources (its revision, and how many it has).
    tree_selected_at: (u64, usize),
    pub(crate) tree_anchor: Option<ResKey>,
    /// The rows of the tab chosen while the module tree's Filter had this
    /// text typed: listed under it, which would hide them, until it is
    /// changed.
    pub(crate) tree_kept: Option<(Vec<ResKey>, String)>,
    /// The placed objects chosen together in the module tree, those of
    /// one area: as the area view's selection, or by Ctrl and Shift with a
    /// click there; and the row a Shift+click goes from.
    pub tree_objects: Option<(mg_core::ResRef, std::collections::BTreeSet<tree::Placed>)>,
    pub(crate) tree_objects_anchor: Option<tree::Anchor>,
    /// The area view's selection as the module tree last saw it.
    pub(crate) tree_seen_selection: Option<(mg_core::ResRef, Vec<tree::Placed>)>,
    /// The area whose view had the start location selected, as the module
    /// tree last saw it (`tree::follow_selection`).
    pub(crate) tree_seen_start: Option<mg_core::ResRef>,
    /// Objects to select in an area's view once it is open (the module
    /// tree's Go To on several).
    pub(crate) area_select: Option<(mg_core::ResRef, Vec<tree::Placed>)>,
    /// Adjust Location to open for the area's selection once its view has
    /// selected [`Moonglow::area_select`] (the module tree's Adjust
    /// Location…).
    pub(crate) area_adjust: Option<mg_core::ResRef>,
    /// The module tree's row the arrow keys are at (a click puts them
    /// there), whether it is to be brought into view, and a group to open
    /// or close at the next frame.
    pub tree_cursor: Option<tree::TreeAt>,
    pub(crate) tree_cursor_moved: bool,
    pub(crate) tree_fold: Option<(tree::TreeAt, bool)>,
    /// The keys come from the Filter by Down: to the first row it matches
    /// once the rows are laid out.
    pub(crate) tree_to_match: bool,
    pub import: Option<ImportDraft>,
    pub(crate) pending_import: Option<transfer::PendingImport>,
    /// An action waiting for the answer to "save changes?".
    pub confirm_discard: Option<Action>,
    /// Why the module could not be saved when that question's Save was
    /// answered: said under it, asked again; let go when it is answered.
    pub(crate) module_failed: Option<String>,
    /// The unsaved work ([`Moonglow::unsaved_mark`]) as it was when New
    /// Module… or Open Module… was let through: their second step asks
    /// again where it is other work by then.
    pub(crate) discard_asked: Option<u64>,
    /// A `.mod` waiting for the answer to "open the folder beside it?".
    pub module_folder: Option<PathBuf>,
    /// What is asked of claimed and protected areas.
    pub(crate) claims: claims::ClaimsState,
    /// The project's commands (File › Project): the one asked about, its
    /// output.
    pub(crate) project_commands: project_commands::CommandsState,
    /// Options › Test Module's command, running ([`test_command`]).
    pub(crate) test_command: Option<test_command::Running>,
    /// The window's close button was pressed with nothing unsaved: asked
    /// whether to close.
    pub closing: bool,
    /// The graphics adapter and its limits, for the debug log.
    render_info: Option<String>,
    /// Why the window draws with its adapter (the desktop app's choice by
    /// Options › General › Graphics backend, `WGPU_BACKEND` or AMD on
    /// Windows), and of which: for the debug log.
    pub graphics_choice: Option<String>,
    /// The backend and the adapter the window draws with, for Options
    /// (`Direct3D 12, AMD Radeon PRO …`).
    pub(crate) drawing_with: Option<String>,
    /// A nasher project's files changed outside Moonglow.
    pub(crate) outside: outside::OutsideState,
    /// The windows maximized, and where each was before (and its panes'
    /// corner then).
    pub(crate) maximized: HashMap<Tab, (egui::Rect, egui::Pos2)>,
    /// The tabs of windows drawn this frame: each one's button and the
    /// layer its window is on ([`Moonglow::window_bars`]).
    pub(crate) tab_buttons: Vec<(Tab, egui::Rect, egui::LayerId, egui::Rect)>,
    /// The menus by the keyboard: where the keys are, the rows counted as
    /// they are drawn (a menu's, its submenu's), the menu open, and
    /// whether Alt was used with something else since it went down.
    pub(crate) menu_keys: commands::MenuKeys,
    /// (One count for each level of submenu open: a plugin's commands
    /// nest as deep as its manifest says.)
    pub(crate) menu_row: Vec<usize>,
    pub(crate) menu_open: Option<usize>,
    pub(crate) menu_alt_spoiled: bool,
    /// Whether the pointer was over an area's view when one was last
    /// drawn: F10 is Select Tiles there, not the menus'.
    pub(crate) area_hovered: bool,
    /// The area whose view shows the first-run card now (the toolbar
    /// rework's TB-8: Help › Area View Tour, or the first area opened),
    /// until its Got It.
    pub area_tour: Option<mg_core::ResRef>,
    /// The first-run card shows by itself the first time an area opens
    /// (`Settings::area_tour_seen`): the desktop app's (off by default,
    /// so that tests and tools that make a window see none).
    pub first_run_cards: bool,
    /// Where each open tool window was seen last (see [`Place`]).
    tab_places: HashMap<Tab, Place>,
    /// Each pane's tabs in their order, as this frame began (the dock is
    /// out of reach while its tabs are drawn).
    pub(crate) panes_tabs: Vec<Vec<Tab>>,
    /// The tabs in a window of their own as this frame began, each with
    /// whether its window is maximized (the dock is out of reach while
    /// its tabs are drawn: their double click and their menu's Maximize
    /// or Restore read this).
    pub(crate) window_tabs: HashMap<Tab, tabs::WindowTab>,
    pub(crate) tab_menu: tabs::TabMenu,
    /// Each tab's look this frame (its icon, name, modified dot and title
    /// laid out: `tabs::prepare`, before the dock is drawn).
    pub(crate) doc_tabs: HashMap<Tab, tabs::Look>,
    /// What the tabs' looks are kept by from frame to frame.
    pub(crate) look_cache: tabs::LookCache,
    /// The tabs in front of their panes, as this frame began.
    pub(crate) fronts: std::collections::HashSet<Tab>,
    /// The tab in front of each pane at the last frame: a pane whose tab in
    /// front is another now scrolls its tab bar to it (`reveal_fronts`).
    fronts_before: std::collections::HashSet<Tab>,
    /// Where each tab was drawn at the last frame, and the part of it in
    /// sight.
    pub(crate) tab_rects: HashMap<Tab, (egui::Rect, egui::Rect)>,
    /// The tab being dragged this frame (its parts drawn where it is
    /// dragged, not in its place: `TabViewer::on_tab_dragged`).
    pub(crate) dragged_tab: Option<Tab>,
    /// A test's hold on the 2DA editor's looks for a table's description:
    /// while set, a look stays under way (as one walking a large folder).
    #[doc(hidden)]
    pub hold_description_looks: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Holds every Find References to Row of the 2DA editor's References
    /// panel at its start while set (M4's U16), as
    /// [`Moonglow::hold_description_looks`] holds the description's look:
    /// for a test to see it under way, and stopped as another row is
    /// chosen. Never set by the application.
    #[doc(hidden)]
    pub hold_reference_looks: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// A 2DA grid's tab whose pane is to take the focus once the editor
    /// area is drawn (`table_view::focus_asked`: its grid was given the
    /// keys).
    pub(crate) focus_asked_tab: Option<Tab>,
    /// The active editor's tab as the frame began (`table_view::active_tab`:
    /// the dock is the editor area's while its tabs are drawn).
    pub(crate) active_tab_now: Option<Tab>,
    /// The tabs closed, the last one last: Reopen Closed Tab's.
    pub(crate) closed_tabs: Vec<Tab>,
    /// Where each window (by its first tab) is.
    windows: HashMap<Tab, WindowTrack>,
    /// The width of a window's frame round its panes (its stroke: the dock
    /// gives its windows no margin), for following a window egui_dock made.
    window_frame: f32,
    /// Where the panes are drawn (under the Top Bar, beside the tree).
    dock_rect: Option<egui::Rect>,
    /// The resources waiting for the answer to "delete it?" (one, or those
    /// chosen in the module tree).
    pub confirm_delete: Option<Vec<ResKey>>,
    pub quit_requested: bool,
    /// What the startup check and the area view's watch found of the
    /// renderer here, for the notice under the Top Bar.
    pub renderer_check: renderer_check::RendererCheck,
    /// The lit check, once the game's data is read
    /// ([`renderer_check::lit_check`]).
    pub lit_check: renderer_check::LitCheck,
    /// Moonglow is to be started again when it has quit (Restart with …,
    /// in the renderer's notice): the desktop app does it.
    pub relaunch: Option<renderer_check::Relaunch>,
    /// Test Module asked to minimize the window (Options › General).
    pub minimize_requested: bool,
    /// Where conversation backups go (Options › Conversation Editor), a
    /// folder per module: the desktop app gives its data folder's
    /// `conversation-backups`; none, none are written. (They went to the
    /// system's temporary folder's `moonglow-backups`, which another
    /// user of the machine could make, or link elsewhere, first.)
    pub conversation_backups: Option<std::path::PathBuf>,
    /// Where recovery copies of unsaved work go (Options › General); none
    /// until the desktop app gives its data folder.
    pub recovery_dir: Option<std::path::PathBuf>,
    autosave: recovery::Autosave,
    /// Recovery copies a session that did not end left (Recover Unsaved
    /// Work).
    pub recoveries: Vec<recovery::Copy>,
    /// Where Print writes the pages it opens in the browser; `None`, the
    /// run's own folder's `print` (`mg_module::build::own_scratch_dir`).
    pub print_dir: Option<std::path::PathBuf>,
    /// When conversations were last backed up, and what was written.
    dialog_backup_at: Option<std::time::Instant>,
    dialog_backed_up: HashMap<ResKey, Vec<u8>>,
    /// Help › User Manual's chapter and rendering cache.
    manual: manual::Manual,
    /// Help › About is open.
    pub about: bool,
    /// Help › Check for Updates… and the daily check (`updates`).
    pub updates: updates::Updates,
    /// What the Welcome page and No area open keep between frames (the
    /// update line's sight, whether the module has areas, a drag's paths).
    welcome: welcome::Kept,
    /// The window's content area at the last frame (where new windows go).
    screen: Option<egui::Rect>,
    /// The widths of the Left Dock and of the editor area at the last
    /// frame (the Top Bar yields by the editor's).
    tree_width: Option<f32>,
    dock_width: Option<f32>,
    /// The plugins installed, and what they are doing (`plugins`).
    pub plugins: plugins::Plugins,
    previews: preview_values::Previews,
    /// Where plugins are installed (the application gives Moonglow's data
    /// folder's `plugins`).
    pub plugin_dir: Option<PathBuf>,
    /// Where the answers about projects' own plugins are kept (which may
    /// run): a file of Moonglow's own folder, never a project's
    /// (`mg_plugin::project::answers_path`). None: kept for this run only.
    pub plugin_answers: Option<PathBuf>,
    /// Where the answers about external programs are kept, a file of their
    /// own beside it (`mg_plugin::external::answers_path`). None: no
    /// program can be allowed.
    pub program_answers: Option<PathBuf>,
    /// Where the values of plugins' settings of scope `user` are kept,
    /// shared with `mg` (`plugin-settings.json` in Moonglow's data
    /// folder); `None` (the tests): in Moonglow's settings alone.
    pub plugin_values: Option<PathBuf>,
    /// Started without plugins (`--no-plugins`): none are read.
    pub no_plugins: bool,
    /// The keys are to be worked out again (the plugins changed).
    keymap_stale: bool,
    /// Quick Open: the Top Bar's field, what is typed in it and its index
    /// (`quick_open`). The Command Palette is Quick Open among the commands.
    pub quick_open: quick_open::QuickOpen,
    /// The job under way, if one is (`jobs`).
    pub(crate) job: Option<jobs::Job>,
    /// Jobs run while the window keeps drawing (the application turns
    /// this on); off, starting a job waits for it, as tests want.
    pub background_jobs: bool,
    /// The area views keep the picture they have, not drawn again, while
    /// a project's command holds the module's haks closed
    /// (`release_haks`): drawn without them, an area on a hak's tileset
    /// showed its grid alone until the command ended. Read again when the
    /// haks are opened again (`hold_areas_end`).
    pub(crate) areas_held: bool,
    /// How long the window waits for what reads the game data on a thread
    /// to let go of it ([`RELEASE_WAIT`]; the tests' own).
    #[doc(hidden)]
    pub release_wait: std::time::Duration,
    /// How many times a module was opened or closed: a job on the module
    /// knows the one it began on (`jobs`; M4's U28 review).
    pub(crate) modules_opened: u64,
    /// The folder of the user themes (Options › Appearance › Theme): `themes`
    /// in Moonglow's data folder ([`recovery::data_dir`]); the tests' own.
    pub themes_dir: Option<std::path::PathBuf>,
    /// The theme file in use (`Settings::theme_file`), read again when it
    /// changes on disk.
    pub(crate) theme_watch: mg_uikit::user_theme::Watch,
}

impl std::fmt::Debug for Moonglow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Moonglow")
            .field("install", &self.install)
            .field("module", &self.module_path())
            .finish()
    }
}

/// The smallest window whose size is remembered for the next of its kind.
const MIN_REMEMBERED: egui::Vec2 = egui::vec2(260.0, 160.0);

impl Moonglow {
    /// The application over a game install (loaded now; failures are logged).
    pub fn new(install: Option<GameInstall>, dialogs: Box<dyn Dialogs>) -> Moonglow {
        let mut log = Log::default();
        let game = load_game(install.as_ref(), &mut log);
        Self::new_with_log(install, game, log, dialogs)
    }

    /// The application with an already-opened [`GameData`] (used by tests to
    /// share immutable base install layers while still keeping `Arc::strong_count == 1`).
    #[doc(hidden)]
    pub fn new_with_game(
        install: Option<GameInstall>,
        game: Option<GameData>,
        dialogs: Box<dyn Dialogs>,
    ) -> Moonglow {
        let mut log = Log::default();
        if let Some(gi) = &install
            && game.is_some()
        {
            log_game_loaded(gi, &mut log);
        }
        Self::new_with_log(install, game.map(Arc::new), log, dialogs)
    }

    fn new_with_log(
        install: Option<GameInstall>,
        game: Option<Arc<GameData>>,
        log: Log,
        dialogs: Box<dyn Dialogs>,
    ) -> Moonglow {
        Moonglow {
            install,
            game,
            ws: None,
            dock: DockState::new(vec![Tab::Welcome]),
            desktop: Default::default(),
            log,
            shader_failures_told: Vec::new(),
            actions: Vec::new(),
            dialogs,
            speaker: Box::new(audio::Silence::default()),
            sound_said: Default::default(),
            pictures: HashMap::new(),
            pictures_seen: None,
            nui_assets: Default::default(),
            nui_views: HashMap::new(),
            new_nui: None,
            nui_import: None,
            palettes: Default::default(),
            area_audio: Default::default(),
            heard: None,
            scripts: HashMap::new(),
            laid_out: HashMap::new(),
            buffers: HashMap::new(),
            buffers_codepage: None,
            held_text: None,
            tabs_recent: Vec::new(),
            tab_cycle: None,
            wizard: None,
            blueprint_wizard: None,
            settings: Settings::default(),
            options: None,
            export: None,
            export_ask: None,
            dialog_export_ask: None,
            browser: Browser::new(),
            loc_edit: None,
            module_page: module_props::Page::default(),
            blueprint_pages: Default::default(),
            window_ids: Default::default(),
            properties_changed: Default::default(),
            closing_cancels: Vec::new(),
            faction_view: faction_view::FactionView::default(),
            journal_view: journal_view::JournalView::default(),
            dialog_views: HashMap::new(),
            dialog_keys: None,
            dialog_clip: None,
            dialog_search_forward: None,
            dialog_panel_focus: None,
            dialog_conversation_heights: HashMap::new(),
            new_dialog: None,
            new_dialog_for: None,
            script_tools: script_tools::ScriptTools::default(),
            search_results: search_results::SearchResults::default(),
            problems: problems::Problems::default(),
            textures_seen: HashMap::new(),
            nui_build_error: None,
            nui_checks_forward: Vec::new(),
            nui_widened: HashMap::new(),
            script_save_as: None,
            dialog_save_as: None,
            dialog_saves: Vec::new(),
            script_picker: None,
            script_names: None,
            untitled: HashMap::new(),
            game_script_ask: None,
            new_script: None,
            script_wizard: None,
            viewport: None,
            thumbnails: Default::default(),
            talk: None,
            typed: Default::default(),
            talk_view: Default::default(),
            game_talk: None,
            haks_layered: Vec::new(),
            hak_places: Default::default(),
            game_waits: GameWaits::default(),
            game_waits_told: false,
            keymap: Default::default(),
            keymap_from: Default::default(),
            project_keys_from: Vec::new(),
            haks: Vec::new(),
            hak_sound: None,
            viewer_sound: None,
            decodes: Default::default(),
            next_hak: 0,
            tables: Vec::new(),
            next_table: 0,
            table_bookmarks: Default::default(),
            open_table: None,
            hak_list: Default::default(),
            suggested_hak: None,
            attach: None,
            publish: None,
            nwsync_content: Default::default(),
            local_run: None,
            nwnx_linux_said: false,
            tilesets: Vec::new(),
            next_tileset: 0,
            tileset_ask: None,
            minimap_job: None,
            side_closing: Default::default(),
            side_then: None,
            side_failed: None,
            saved_waits: None,
            batch_rest: Vec::new(),
            undo_under_pointer: None,
            undo_keys: None,
            undo_before_bars: None,
            pointer_on_bars: false,
            undo_worked: None,
            pressed_side_tab: None,
            yields: mg_uikit::shell::Yields::of(1600.0, 1600.0),
            left_unfolded_here: false,
            right_unfolded_here: false,
            unfolded_last: None,
            right_columns: false,
            props_full_height: false,
            props_popped_out: Default::default(),
            wide_props: None,
            area_press: (None, false),
            wide_props_waiting: false,
            right_dock_drag: None,
            docked_instance_tabs: Vec::new(),
            right_bars: Vec::new(),
            right_places: Vec::new(),
            window_bars: Vec::new(),
            window_bars_drawn: Vec::new(),
            window_previews_drawn: Vec::new(),
            right_fronts: Vec::new(),
            bottom_panel: None,
            window_bottoms: HashMap::new(),
            window_rights: HashMap::new(),
            left_rect: None,
            strips: [None; 2],
            left_panel: Panel::Module,
            left_drawn: None,
            outliner: Default::default(),
            resources_alone: false,
            right_rect: None,
            bottom_rect: None,
            last_line_tips: 0,
            preview_rect: None,
            right_panel: None,
            late_slots: Vec::new(),
            #[cfg(test)]
            sample_brings: None,
            #[cfg(test)]
            sample_hosts: Vec::new(),
            #[cfg(test)]
            sample_late_drawn: Vec::new(),
            #[cfg(test)]
            sample_panes: Vec::new(),
            palettes_asked: false,
            palette_dock: true,
            undo_script: None,
            test_checked: None,
            model_views: HashMap::new(),
            palette_categories: None,
            palette_category_delete: None,
            palette_new: None,
            area_names: Default::default(),
            area_contents: Default::default(),
            area_views: HashMap::new(),
            adjust: None,
            light_draft: None,
            tools: Default::default(),
            bake: Default::default(),
            last_light: Default::default(),
            find_instance: None,
            area_focus: None,
            start_focus: None,
            start_pick: None,
            references: Default::default(),
            text_typed: None,
            command_after_text: None,
            script_stamps: Default::default(),
            compiled_dir: None,
            locks_dir: None,
            open_tabs_dir: None,
            open_tabs: Default::default(),
            shader_cache_dir: None,
            viewer: Default::default(),
            pipelines_dir: None,
            pipelines_kept: Default::default(),
            rename: None,
            copy_as: None,
            tag_clash: None,
            tag_cache: Default::default(),
            destination_links: None,
            builder_code: None,
            placeable_gallery: None,
            gallery_textures: Default::default(),
            script_nav: Default::default(),
            prefab_save: None,
            waypoint_tags: Default::default(),
            lights_kept: Default::default(),
            update_draft: None,
            palette_delete: None,
            delete_found: None,
            export_dir: None,
            model_export: None,
            open_models: Vec::new(),
            scaled: false,
            zoom_kept_seen: false,
            zoom_seen: None,
            screen_zoom: None,
            largest_ui_scale: options::UI_SCALES[options::UI_SCALES.len() - 1],
            least_size_for: None,
            area_chooser: None,
            text_replace: None,
            text_refind: false,
            advanced_search: Default::default(),
            search_kept: Default::default(),
            prefab_dir: None,
            prefab_deleted: None,
            var_set_dir: None,
            param_set_dir: None,
            area_set_dir: None,
            area_holds: Default::default(),
            lighting_dir: None,
            reload_checked: None,
            tlk_stamp: None,
            paint: false,
            object_clip: None,
            item_clip: Vec::new(),
            tile_clip: None,
            fill_preview: Default::default(),
            after_new_area: (false, false),
            tile_props: None,
            tile_mode_areas: Default::default(),
            tile_props_aside: Default::default(),
            tile_props_focus: false,
            props_focus: false,
            panel_form: false,
            panel_kept: None,
            panes_dropped: Default::default(),
            panel_pages: HashMap::new(),
            area_stats: None,
            build: None,
            build_used: Default::default(),
            store_wizard: None,
            popup_text: None,
            levelup: None,
            creature_wizard: None,
            resize_area: None,
            resize_steps: Vec::new(),
            rotate_area: None,
            shift_height: None,
            flatten: None,
            change_tileset: None,
            palette: Default::default(),
            hak_report: None,
            used_table: Default::default(),
            used_rows: None,
            dock_need: 0.0,
            custom_tlk: None,
            var_edit: None,
            var_pages: HashMap::new(),
            var_preview: Vec::new(),
            var_preview_next: Vec::new(),
            picker: None,
            picked: HashMap::new(),
            viewed: HashMap::new(),
            options_applied: 0,
            game_taken: None,
            area_tool_at: 0,
            load_order: 0,
            tlk_generation: 0,
            escape_cancel: None,
            escape_docked_seen: None,
            escape_taken: false,
            escape_docked: None,
            escape_docked_next: None,
            escape_hint_next: None,
            window_layers_drawn: Vec::new(),
            window_escape_candidates: Vec::new(),
            model_under_pointer_next: false,
            options_hovered_next: false,
            window_tabs_next: Vec::new(),
            keys_tab: None,
            bar_shown: shell::Shown::default(),
            resources_here: None,
            status_for_tests: None,
            last_press: None,
            focus_was: None,
            keyboard_at: None,
            keyboard_focused: false,
            cancel_rects: Vec::new(),
            cancel_rects_next: Vec::new(),
            moved_by_hand: Vec::new(),
            tree_reveal: None,
            tree_area: None,
            tree_marked: None,
            tree_front: Default::default(),
            tree_went: None,
            tree_object: None,
            tree_object_pending: false,
            tree_selected: Default::default(),
            tree_selected_at: (0, 0),
            tree_anchor: None,
            tree_kept: None,
            tree_objects: None,
            tree_objects_anchor: None,
            tree_seen_selection: None,
            tree_seen_start: None,
            area_select: None,
            area_adjust: None,
            scaling: None,
            tree_cursor: None,
            tree_cursor_moved: false,
            tree_fold: None,
            tree_to_match: false,
            import: None,
            pending_import: None,
            confirm_discard: None,
            module_failed: None,
            discard_asked: None,
            module_folder: None,
            claims: Default::default(),
            project_commands: Default::default(),
            test_command: None,
            closing: false,
            render_info: None,
            graphics_choice: None,
            drawing_with: None,
            outside: Default::default(),
            maximized: HashMap::new(),
            tab_buttons: Vec::new(),
            menu_keys: Default::default(),
            menu_row: vec![0],
            menu_open: None,
            menu_alt_spoiled: false,
            area_hovered: false,
            area_tour: None,
            first_run_cards: false,
            tab_places: HashMap::new(),
            panes_tabs: Vec::new(),
            window_tabs: HashMap::new(),
            tab_menu: Default::default(),
            doc_tabs: HashMap::new(),
            look_cache: tabs::LookCache::default(),
            fronts: Default::default(),
            fronts_before: Default::default(),
            tab_rects: HashMap::new(),
            dragged_tab: None,
            hold_description_looks: Default::default(),
            hold_reference_looks: Default::default(),
            focus_asked_tab: None,
            active_tab_now: None,
            closed_tabs: Vec::new(),
            windows: HashMap::new(),
            window_frame: 1.0,
            dock_rect: None,
            confirm_delete: None,
            quit_requested: false,
            renderer_check: Default::default(),
            lit_check: Default::default(),
            relaunch: None,
            minimize_requested: false,
            conversation_backups: None,
            recovery_dir: None,
            autosave: Default::default(),
            recoveries: Vec::new(),
            print_dir: None,
            dialog_backup_at: None,
            dialog_backed_up: HashMap::new(),
            manual: Default::default(),
            about: false,
            updates: Default::default(),
            welcome: Default::default(),
            screen: None,
            tree_width: None,
            dock_width: None,
            plugins: Default::default(),
            previews: Default::default(),
            plugin_dir: None,
            plugin_answers: None,
            program_answers: None,
            plugin_values: None,
            no_plugins: false,
            keymap_stale: false,
            quick_open: Default::default(),
            job: None,
            background_jobs: false,
            areas_held: false,
            release_wait: RELEASE_WAIT,
            modules_opened: 0,
            themes_dir: themes_dir(),
            theme_watch: Default::default(),
        }
    }

    /// The theme the window wears: Options › Appearance › Theme's choice
    /// (dark unless chosen), applied each frame. For a theme file, its
    /// base (its tokens are [`Moonglow::user_theme`]'s); where the file
    /// does not read, the base it says, else the one kept with the choice.
    pub fn theme(&self) -> mg_uikit::Theme {
        theme_of(&self.settings, &self.theme_watch)
    }

    /// The theme file in use, where one is chosen and reads.
    pub fn user_theme(&self) -> Option<&mg_uikit::user_theme::UserTheme> {
        self.settings.theme_file.as_ref()?;
        self.theme_watch.theme()
    }

    /// Follows the theme file chosen (`Settings::theme_file`): read when it
    /// is chosen, and again when it changes on disk (looked at about once a
    /// second, only while a file is in use). What a read says wrong goes to
    /// the log, with its line.
    fn follow_theme_file(&mut self, ctx: &egui::Context) {
        let Some(file) = self.settings.theme_file.as_deref() else {
            self.theme_watch.follow(None, None, 0.0);
            return;
        };
        let now = ctx.input(|i| i.time);
        let read = self.theme_watch.follow(self.themes_dir.as_deref(), Some(file), now);
        // (Looked at again in a second, also in a window left alone.)
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(
            mg_uikit::user_theme::LOOK_EVERY,
        ));
        let Some(read) = read else { return };
        for w in &read.warnings {
            self.log.warn(format!("The theme file {}, {w}", read.file));
        }
        if let Some(e) = read.error {
            let base = self.theme().name();
            self.log.error(format!(
                "The theme file {} does not read ({e}). Moonglow uses the {base} theme.",
                read.file
            ));
        }
    }

    /// Whether the 3D views draw with the game's shaders: the Shaders
    /// switch, unless the lit check found that they draw nothing here
    /// ([`renderer_check::RendererCheck::game_shaders_off`]).
    pub fn game_shaders(&self) -> bool {
        self.settings.game_shaders() && self.renderer_check.game_shaders_off.is_none()
    }

    /// The Shaders switch turned to `on`: on, the game's shaders again,
    /// whatever the lit check found (the builder asked for them). The
    /// pictures made with the other shaders (the galleries', a hovered
    /// row's preview, a tile's variants) are let go, to be made anew as
    /// they are asked for.
    pub fn set_game_shaders(&mut self, on: bool) {
        let before = self.game_shaders();
        self.settings.game_shaders = Some(on);
        if on {
            self.renderer_check.game_shaders_off = None;
        }
        let shaders = self.game_shaders();
        if let Some(vp) = self.viewport.as_mut() {
            vp.renderer.game_shaders = shaders;
        }
        if shaders != before {
            self.thumbnails.forget(self.viewport.as_ref());
        }
    }

    pub fn module_path(&self) -> Option<PathBuf> {
        self.ws.as_ref().and_then(|w| w.module.location.as_ref()).map(|l| l.path().to_path_buf())
    }

    /// The window title: module name and a modified marker.
    pub fn title(&self) -> String {
        match (&self.ws, self.module_path()) {
            (Some(ws), Some(p)) => format!(
                "Moonglow Toolset - {}{}",
                p.file_name().unwrap_or_default().to_string_lossy(),
                if ws.is_modified() { " *" } else { "" }
            ),
            (Some(_), None) => "Moonglow Toolset - (new module)".into(),
            _ => "Moonglow Toolset".into(),
        }
    }

    /// Gives the app the window's GPU, for 3D views.
    pub fn set_render_state(&mut self, render_state: egui_wgpu::RenderState) {
        self.render_info = Some(format!(
            "{:?}; limits: texture {} px, bind groups {}; BC textures {}",
            render_state.adapter.get_info(),
            render_state.device.limits().max_texture_dimension_2d,
            render_state.device.limits().max_bind_groups,
            render_state.device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC),
        ));
        let adapter = render_state.adapter.get_info();
        self.renderer_check.adapter = Some(adapter.clone());
        self.drawing_with = Some(format!(
            "{}, {}",
            mg_render::backend::backend_name(adapter.backend),
            adapter.name
        ));
        self.viewport = Some(model_view::Viewport3d::new(render_state));
    }

    /// The application with saved settings: their game install (or the
    /// detected one) and recent modules.
    pub fn with_settings(mut settings: Settings, dialogs: Box<dyn Dialogs>) -> Moonglow {
        // (An older Moonglow's, made the shell's: `Settings::shell_migrate`.)
        settings.shell_migrate();
        // (Sizes kept before the theme's rows, made as tall as their
        // windows are now: `Settings::scale_window_sizes`.)
        settings.scale_window_sizes();
        let mut app = Moonglow::new(settings.install(), dialogs);
        set_edit_language(mg_core::Language(settings.edit_language.unwrap_or(0)));
        // (From the start, so that it has a module opened at once.)
        trace::set(trace::wanted(!settings.no_debug_log));
        app.settings = settings;
        app.find_viewer();
        app
    }

    /// Draws the whole application.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        // (A desktop window's paste that came to this one: taken before a
        // desktop window's question clears the events.)
        widgets::routed_pastes_begin(ui.ctx());
        // (A text field's right-click menu: what its row asked, sent to
        // the field as its keys send it, and its keys, before anything
        // reads the events.)
        self.desktop_input(ui);
        widgets::text_menus_begin(ui.ctx());
        // (Tab is a 2DA grid's with its keys, before any control can take
        // it: M4's U16.)
        self.active_tab_now = table_view::front_of_focused(self);
        report_table::tab_from_the_rows(ui.ctx());
        table_view::keep_tab_for_the_grid(self, ui.ctx());
        faction_view::keep_tab_for_the_matrix(self, &ui.ctx().clone());
        // (The game's text is read by the open module's table, if its haks
        // have one: `encoding.2da`.)
        let codepage = self.game.as_deref().map(GameData::codepage);
        if codepage != self.buffers_codepage {
            if let (Some(was), Some(now)) = (self.buffers_codepage, codepage) {
                for typed in self.buffers.values_mut() {
                    *typed = text::read_again(typed, was, now);
                }
            }
            self.buffers_codepage = codepage;
        }
        text::set_game_codepage(codepage);
        if let Some(talk) = &mut self.talk {
            talk.game = self.game.as_deref().map(GameData::codepage);
        }
        self.trace_frame(ui);
        self.poll_local_run(&ui.ctx().clone());
        // (Pressed by the window it was for, in the frame it was asked.)
        self.escape_cancel = None;
        // (A docked tab's Escape, seen as the last frame drew the editor
        // area, and no window's: that tab's now.)
        self.escape_docked = self.escape_docked_next.take();
        self.escape_docked_seen = None;
        self.escape_taken = false;
        // (The Status Bar's Esc and Enter hints, as the editor area was
        // drawn last.)
        self.escape_hint_next = None;
        self.window_layers_drawn.clear();
        self.window_escape_candidates.clear();
        self.model_under_pointer_next = false;
        self.options_hovered_next = false;
        self.window_tabs_next.clear();
        self.window_previews_drawn.clear();
        let pressed = ui.input(|i| i.pointer.any_pressed().then(|| i.pointer.interact_pos()));
        if let Some(at) = pressed.flatten() {
            self.last_press = Some((at, ui.ctx().layer_id_at(at)));
        }
        // Where the keyboard is, for an Escape (ruling R1): the widget that
        // had it, else where the last press was. (Its place is read only
        // at an Escape, when egui has taken the keyboard from it already:
        // reading a widget's response at a frame's end changed what the
        // next frame's widgets did.)
        self.cancel_rects = std::mem::take(&mut self.cancel_rects_next);
        self.keyboard_at = None;
        self.keyboard_focused = false;
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            let widget = self.focus_was.and_then(|id| ui.ctx().read_response(id));
            self.keyboard_focused = widget.is_some();
            self.keyboard_at = match widget {
                Some(r) => Some((Some(r.layer_id), r.rect.center())),
                None => self.last_press.map(|(p, l)| (l, p)),
            };
        }
        // (A color being picked, as the windows asked in the frame before.)
        self.var_preview = std::mem::take(&mut self.var_preview_next);
        let wearer = self.wearer();
        self.thumbnails.begin_frame(self.ws.as_ref(), wearer);
        images::forget_changed(
            &mut self.pictures,
            &self.palettes,
            self.ws.as_ref(),
            &mut self.pictures_seen,
        );
        widgets::install_fonts(ui.ctx());
        script_layout::watch_fonts(ui.ctx());
        // (Ctrl+Insert, Shift+Delete and Shift+Insert as Copy, Cut and
        // Paste: first, before anything reads the keys; and before them,
        // the paste a Paste button asked for, its own, and a key pressed
        // instead.)
        widgets::pastes_begin(ui.ctx());
        widgets::clipboard_keys(ui.ctx());
        widgets::plain_pastes(ui.ctx());
        widgets::dialogs_begin(ui.ctx());
        widgets::text_begin(ui.ctx());
        // Models that broke what builds or poses them, last frame: left out
        // of what is drawn, and said so. (Only a window that draws makes
        // them, and the list is the process's: a test's window with no GPU
        // must not take another's.)
        let failures =
            if self.viewport.is_some() { mg_render::guard::take_failures() } else { Vec::new() };
        for failure in failures {
            self.log.error(format!(
                "A model could not be shown and is left out ({failure}). The module is unharmed; \
                 a report was written for the report of the problem (Help › User Manual, \
                 Troubleshooting)"
            ));
        }
        // And what the GPU refused (a texture too large for it, a frame's
        // drawing): left out, each said once.
        let refused =
            if self.viewport.is_some() { mg_render::guard::take_gpu_errors() } else { Vec::new() };
        for refused in refused {
            self.log.error(format!(
                "The GPU refused part of what is drawn and it is left out ({refused}). The \
                 module is unharmed (Help › User Manual, Troubleshooting)"
            ));
        }
        // The device lost (the driver reset, the GPU removed): the work
        // kept now, and the builder told; nothing more is drawn.
        if self.viewport.is_some()
            && let Some(why) = mg_render::guard::take_device_loss()
        {
            renderer_check::device_lost(self, why);
        }
        // The Shaders switch, for every 3D view (they share one renderer),
        // and the game's programs that couldn't be drawn, said once each.
        renderer_check::lit_check(self);
        self.poll_live_check(ui.ctx(), false);
        self.script_tools.poll_symbol_job(ui.ctx(), false);
        let shaders = self.game_shaders();
        // (The lit check having turned them off: the pictures made with
        // them let go, as the switch does.)
        if self.viewport.as_ref().is_some_and(|vp| vp.renderer.game_shaders != shaders) {
            self.thumbnails.forget(self.viewport.as_ref());
        }
        // (What the renderer read and made apart since the last frame taken,
        // whoever draws next: what is still being read is the window's work
        // under way, `under_way`.)
        if let Some(vp) = self.viewport.as_mut() {
            vp.renderer.take_finished();
        }
        // (Options › Area › Largest textures changed: the textures read
        // again at the new size, and the pictures made anew.)
        let limit = self.settings.texture_limit.map(u32::from);
        if self.viewport.as_ref().is_some_and(|vp| vp.gpu.texture_limit() != limit) {
            if let Some(vp) = self.viewport.as_mut() {
                vp.gpu.set_texture_limit(limit);
                vp.renderer.clear_textures();
            }
            self.thumbnails.forget(self.viewport.as_ref());
            for view in self.area_views.values_mut() {
                view.redraw_picture();
            }
            for view in self.model_views.values_mut() {
                view.redraw_picture();
            }
        }
        // (Options › Area › Anti-aliasing changed: the renderer made anew
        // for the count, the views' targets and the pictures made again.)
        if let Some(vp) = self.viewport.as_ref() {
            let samples = options::samples_drawn(self.settings.anti_aliasing, vp.sample_counts());
            if vp.samples() != samples {
                self.thumbnails.forget(self.viewport.as_ref());
                self.thumbnails.targets = None;
                self.let_go_of_view_targets();
                if let Some(vp) = self.viewport.as_mut() {
                    vp.set_samples(samples);
                }
                for view in self.area_views.values_mut() {
                    view.redraw_picture();
                }
                for view in self.model_views.values_mut() {
                    view.redraw_picture();
                }
            }
        }
        if let Some(vp) = self.viewport.as_mut() {
            vp.renderer.game_shaders = shaders;
            // (Once: the programs' cache folder, and a frame asked for when
            // the worker has made a pipeline.)
            if !vp.configured {
                vp.configured = true;
                vp.renderer.set_shader_cache(self.shader_cache_dir.clone());
                let (ctx, at_once) = (ui.ctx().clone(), self.background_jobs);
                vp.renderer.set_game_waker(move || jobs::wake(&ctx, at_once));
            }
            // (Forgotten with the programs, when the resources are read
            // again: told again if they still fail.)
            if vp.renderer.game_shader_failures().is_empty() {
                self.shader_failures_told.clear();
            }
            for (what, why) in vp.renderer.game_shader_failures() {
                if !self.shader_failures_told.contains(what) {
                    self.shader_failures_told.push(what.clone());
                    self.log.warn(format!(
                        "The game's shader {what} is drawn with Moonglow's own shader instead: \
                         {why}"
                    ));
                }
            }
        }
        // (The open module's pipelines of the game's programs, made again
        // as it opens, and kept for the next session.)
        self.keep_pipelines();
        // The suite's look (mg-uikit), in Options › Appearance › Theme's
        // choice (dark unless chosen; a theme file's tokens on its base). Cheap once applied; it also gives
        // the scroll bars that are always there, with room of their own
        // (egui's float over the content and show only under the pointer,
        // so a list gave no sign that there was more of it).
        self.follow_theme_file(ui.ctx());
        match self.user_theme() {
            Some(user) => mg_uikit::apply_user(ui.ctx(), user),
            None => mg_uikit::apply(ui.ctx(), self.theme()),
        }
        // (egui's own resize corner off: the windows and the resizable
        // dialogs paint the boards' grip, `mg_uikit::paint_resize_grip`,
        // where egui's three strokes in the frame's color were.)
        if ui.ctx().global_style().visuals.resize_corner_size > 0.0 {
            ui.ctx().all_styles_mut(|s| s.visuals.resize_corner_size = 0.0);
        }
        // Options › General › Smooth scrolling: off, a wheel's notch and a
        // jump in code land at once (`mg_uikit::scrolling`).
        mg_uikit::scrolling::smooth_scrolling(ui.ctx(), !self.settings.no_smooth_scrolling);
        // Options › General › Colored icons: each kind's icon in its hue
        // in the module tree, the Outliner and the palette.
        mg_uikit::hues::colored_icons(ui.ctx(), self.settings.colored_icons);
        // Options › General › Interface size, which View › Interface Size
        // and its keys (Ctrl with +, - and 0) set too (when chosen; else
        // the size is egui's own, 100%). egui's own keys for its zoom are
        // off: they would change the size without the setting.
        if ui.ctx().options(|o| o.zoom_with_keyboard) {
            ui.ctx().options_mut(|o| o.zoom_with_keyboard = false);
        }
        // (A zoom egui kept from a run before the setting drove it, made
        // with egui's own keys: the setting's nearest size, once, so the
        // builder keeps the size they had and the menu ticks it.)
        if !std::mem::replace(&mut self.zoom_kept_seen, true) && self.settings.ui_scale.is_none() {
            self.settings.ui_scale = commands::ui_scale_kept_from_zoom(ui.ctx().zoom_factor());
        }
        // (No larger than the screen holds the least window at, and in
        // the sizes offered whatever a settings file says.)
        // (egui-winit measures the screen before the frame, at the zoom
        // the frame before ended at: a zoom set takes only as the next
        // pass begins, perhaps within this frame, which a comparison with
        // this pass's zoom would get wrong, and the sizes would swing. In
        // the first frame nothing was set yet: measured at once, before a
        // size too large is ever applied or the least size sent for it.)
        let frame = ui.ctx().cumulative_frame_nr();
        let zoom = ui.ctx().zoom_factor();
        match self.zoom_seen {
            Some((seen, last)) if seen != frame => self.screen_zoom = Some(last),
            None => self.screen_zoom = Some(zoom),
            Some(_) => {}
        }
        self.zoom_seen = Some((frame, zoom));
        let monitor = ui.ctx().input(|i| i.viewport().monitor_size);
        self.largest_ui_scale = commands::largest_fitting_ui_scale(
            monitor,
            self.screen_zoom.unwrap_or(zoom),
            LEAST_WINDOW_SIZE,
        );
        // (For Options' Interface size row, which has no `Moonglow`.)
        let largest = self.largest_ui_scale;
        ui.ctx().data_mut(|d| d.insert_temp(commands::largest_ui_scale_id(), largest));
        match self.settings.ui_scale.map(|_| commands::ui_scale(self)) {
            Some(scale) => {
                let zoom = f32::from(scale) / 100.0;
                if (ui.ctx().zoom_factor() - zoom).abs() > 0.001 {
                    ui.ctx().set_zoom_factor(zoom);
                }
                self.scaled = true;
            }
            // Set back to the usual size: once.
            None if std::mem::take(&mut self.scaled) => ui.ctx().set_zoom_factor(1.0),
            None => {}
        }
        // The window's least size, in points: in pixels it follows the
        // interface size (and Ctrl with + and -).
        shell::keep_least_size(self, ui.ctx());
        self.screen = Some(ui.ctx().content_rect());
        // (What the shell yields at this width: read by the bars and the
        // docks drawn below.)
        shell::frame_yields(self, ui.ctx());
        shell::take_dock_sizes(self, ui.ctx());
        shell::keys_leave_panels_not_drawn(self, ui.ctx());
        palette_view::let_go_of_held_keys(ui.ctx());
        // (The area editor's tools, M4's U29: opened, brought to the front;
        // a main action pressed, made.)
        tool_sections::follow(self);
        if std::mem::take(&mut self.minimize_requested) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        self.poll_job(ui.ctx());
        self.gallery_textures.poll();
        self.make_waiting_game_changes(ui.ctx());
        updates::frame(self, ui.ctx());
        self.next_plugin_event();
        project_commands::on_open_frame(self);
        project_commands::view_wait_frame(self, ui.ctx());
        self.panels_frame(ui.ctx());
        self.layers_frame(ui.ctx());
        self.preview_values_frame(ui.ctx());
        // (Before the Top Bar's menus and buttons, which are drawn before
        // the editor: they see the keys it had.)
        script_view::undo_target(self, ui.ctx());
        // (A running job has the window to itself.)
        if !self.busy() {
            self.shortcuts(ui);
        }
        // (A menu open as the frame began: one of its entries may be
        // chosen in it, and close it.)
        let menu_was_open = egui::Popup::is_any_open(ui.ctx());
        // The Top Bar: the menus, the quick actions and the build actions
        // in one row (the shell, `shell.rs`).
        let bars = shell::top_bar(self, ui);
        // Quick Open's popover under its field (and the field over the bar
        // where the bar's middle had room for its icon alone).
        quick_open::after_bar(self, ui, bars);
        // (On the way from a side editor to Edit › Undo or the Top Bar's,
        // or with a menu open, Undo stays the editor's the pointer left.)
        self.pointer_on_bars =
            ui.rect_contains_pointer(bars) || menu_was_open || egui::Popup::is_any_open(ui.ctx());
        if !self.pointer_on_bars {
            self.undo_before_bars = self.undo_under_pointer.clone();
        }
        // A newer release, told under the Top Bar until dismissed.
        updates::notice_bar(self, ui);
        // A renderer that draws nothing (the startup check, the area
        // view's watch).
        renderer_check::notice_bar(self, ui);
        // The Status Bar, the Left and Right Docks the whole height
        // between the bars, and the Bottom Dock under the editor area
        // (WideArea.png). Each dock leaves the middle its room, however it
        // was left (their sizes are kept between runs): the log at most
        // half the window's height, each side dock at most two fifths of
        // its width. Each has one control that folds or closes it (GitHub
        // issue 10): a side dock's button at its tab bar's end (folded,
        // the chevron at its strip's top), the Bottom Dock's switch in the
        // Status Bar.
        // (What Check found of a tileset followed, its tab drawn or not.)
        tileset_view::follow_all(self);
        // (Each hak followed: what was made of one that changed let go, a
        // description typed set where its field was left, M4's U21.)
        hak_view::follow_all(self, ui.ctx());
        // (A resource viewer's sound stopped where it is drawn no more,
        // read-only pictures unseen a while let go: M5's W6.)
        viewers::follow(self, ui.ctx());
        // (A Bottom Dock panel a script asked to the front last frame.)
        search_results::follow(self);
        problems::follow(self);
        dock_reports::follow(self);
        shell::bottom_forward(self);
        // (The game's dialog.tlk shown made again from changed game data
        // before anything reads it: the panels and the Status Bar, drawn
        // before the list, never a frame behind it.)
        talk_view::refresh(self);
        shell::status_bar(self, ui);
        // (Set again where the Left Dock draws the Resources panel.)
        self.resources_here = None;
        // (Set again by the side editors and the talk table's, if they are
        // drawn, and by the panels a table brings to the Right Dock, M4's
        // U16, drawn before the editor area: so cleared before the docks.)
        self.undo_under_pointer = None;
        self.undo_keys = None;
        self.pressed_side_tab = None;
        shell::left_dock(self, ui);
        shell::right_dock(self, ui);
        // (The Bottom Dock and the editor area drawn within the room the
        // side docks leave them: in a window too narrow for what they
        // hold, cut there, never drawn over a dock. The shell's yields,
        // M3 T14, leave them the editor area's least where the window has
        // it, 370 points in the least window.)
        let whole_clip = ui.clip_rect();
        ui.set_clip_rect(whole_clip.intersect(ui.available_rect_before_wrap()));
        shell::bottom_dock(self, ui);
        self.heard = None;
        // The options' draft shows in its tab.
        if self.options.is_some() && self.dock.find_tab(&Tab::Options).is_none() {
            self.run_now(Action::OpenTab(Tab::Options));
        }
        self.keep_middle();
        table_view::follow_looks(self, ui.ctx());
        // (And a talk table's Find and Find References, M4's U17, whether
        // its tab or panels are drawn or not.)
        talk_view::follow(self, ui.ctx());
        self.tab_number_keys(ui.ctx());
        // (Flush with the bars and the docks, as the boards draw it: no
        // margin of egui's round the editor area, whose width the boards'
        // yields are measured by: 974 at 1280.)
        let flush = egui::Frame::central_panel(ui.style()).inner_margin(0);
        egui::CentralPanel::default().frame(flush).show(ui, |ui| {
            self.dock_width = Some(ui.available_width());
            self.dock_rect = Some(ui.max_rect());
            // No pane (one docked beside another) is dragged to nothing, or
            // over all of its neighbor.
            for (_, node) in self.dock.iter_all_nodes_mut() {
                if let egui_dock::Node::Vertical(split) | egui_dock::Node::Horizontal(split) = node
                {
                    split.fraction = match split.fraction {
                        f if f.is_finite() => f.clamp(0.12, 0.88),
                        _ => 0.5,
                    };
                }
            }
            // (The dock is out of reach while its tabs are drawn: the model
            // windows open, for a page that shows a model unless one is.)
            self.open_models = self
                .dock
                .iter_all_tabs()
                .map(|(_, t)| t)
                .filter(|t| {
                    matches!(t, Tab::Model(_) | Tab::InstanceModel { .. } | Tab::ModelCopy { .. })
                })
                .cloned()
                .collect();
            self.panes_tabs = self.dock.iter_leaves().map(|(_, l)| l.tabs.clone()).collect();
            self.window_tabs = (self.dock.iter_leaves())
                .filter(|(p, _)| !p.surface.is_main())
                .flat_map(|(p, l)| {
                    let window = tabs::WindowTab {
                        maximized: self.surface_maximized(p.surface),
                        alone: self.dock[p.surface].num_tabs() == 1,
                    };
                    l.tabs.iter().map(move |t| (t.clone(), window))
                })
                .collect();
            self.docked_instance_tabs = (self.dock.iter_all_tabs())
                .filter(|(p, t)| {
                    p.surface.is_main() && matches!(t, Tab::Instance { .. } | Tab::Instances { .. })
                })
                .map(|(_, t)| t.clone())
                .collect();
            self.fronts = (self.dock.iter_leaves())
                .filter_map(|(_, l)| l.tabs.get(l.active.0).cloned())
                .collect();
            self.reveal_fronts();
            self.dragged_tab = None;
            // (The keys never in a minimized window: where a tab of one was
            // brought to the front by a way other than opening it (the
            // tab keys), the window comes back.)
            if let Some(path) = self.dock.focused_leaf()
                && self.window_minimized(path.surface)
            {
                self.restore_window(path.surface);
            }
            tabs::prepare(self, ui.ctx());
            self.desktop_frame(ui.ctx());
            self.update_area_target();
            self.keys_tab = self.front_tab().or_else(|| self.active_editor().cloned());
            let mut dock = std::mem::replace(&mut self.dock, DockState::new(Vec::new()));
            // A window's frame without a margin: egui_dock makes a collapsed
            // window as tall as its tab bar, margin included, which left
            // half the bar (and half the arrow that opens it again).
            ui.spacing_mut().window_margin = egui::Margin::ZERO;
            // (What is left of the frame round a window's panes: its stroke.)
            self.window_frame = ui.visuals().window_stroke.width;
            {
                let mut viewer = tabs::Viewer { app: self };
                // (Its own close buttons, shown on the tab in front and the
                // one under the pointer: `doc_tab_parts`. The groups' bars
                // have no arrow and no close all, and room at their right
                // end for Split Editor; the windows' keep both.)
                DockArea::new(&mut dock)
                    .tab_context_menus(false)
                    .style(mg_uikit::dock::doc_tabs_style(ui))
                    // (A floating window's bars in `title-bar`, a step
                    // above its body; the docked ones keep `bar`.)
                    .window_style(mg_uikit::dock::window_style(ui))
                    .show_close_buttons(false)
                    .main_surface_end_room(tabs::SPLIT_ROOM)
                    // (A window's tabs end before Maximize, and a window
                    // is never too narrow for its bar's buttons.)
                    .window_end_room(tabs::WINDOW_END_ROOM)
                    .window_min_width(tabs::window_least_width())
                    // (Shift changes nothing on a window's buttons: in
                    // egui_dock's mode for it, Shift turned the close all
                    // into a window's close that a click did not close.)
                    .secondary_button_on_modifier(false)
                    .show_inside(ui, &mut viewer);
            }
            self.dock = dock;
            self.detach_from_menu();
            // (A 2DA grid given the keys this frame: its tab's pane takes the
            // focus, its editor the active one, M4's U16.)
            if let Some(tab) = self.focus_asked_tab.take()
                && let Some(at) = self.dock.find_tab(&tab)
            {
                let path = egui_dock::NodePath { surface: at.surface, node: at.node };
                self.dock.set_focused_node_and_surface(path);
            }
            // (A docked tab's Escape, where no window in front took it.)
            // (Looked at again once the tabs are drawn: a field of the tab
            // that kept the Escape for itself, `widgets::keep_escape`, or
            // took the key, has it.)
            let still = widgets::escape_past_dialogs(ui.ctx())
                && ui.input(|i| i.key_pressed(egui::Key::Escape));
            self.escape_docked_next =
                self.escape_docked_seen.take().filter(|_| !self.escape_taken && still);
            if self.escape_docked_next.is_some() {
                ui.ctx().request_repaint();
            }
            self.doc_tab_parts(ui);
            self.window_bars(ui);
        });
        ui.set_clip_rect(whole_clip);
        // (Over the editor area's widgets beside it, M5's W8.)
        shell::right_edge_seam(self, ui);
        // (What a NUI designer's panels changed where its editor was not
        // drawn after them, M4's U18.)
        nui_view::follow(self, ui.ctx());
        // (Where the user worked, as the dock was drawn: the active editor
        // the Top Bar's Undo falls back to.)
        self.note_worked(ui.ctx());
        if trace::on() {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            for (path, leaf) in self.dock.iter_leaves() {
                path.surface.0.hash(&mut h);
                path.node.0.hash(&mut h);
                leaf.rect.min.x.to_bits().hash(&mut h);
                leaf.rect.min.y.to_bits().hash(&mut h);
                leaf.rect.max.x.to_bits().hash(&mut h);
                leaf.rect.max.y.to_bits().hash(&mut h);
                leaf.active.0.hash(&mut h);
                leaf.tabs.len().hash(&mut h);
                for t in &leaf.tabs {
                    t.hash(&mut h);
                }
            }
            trace::changed_key("panes", &h.finish(), || self.panes());
        }
        // (A window put again, where it had landed beside its place: the
        // frame that moves it asked for.)
        if self.remember_window_sizes() {
            ui.ctx().request_repaint();
        }
        self.remember_window_places(ui.ctx());
        self.note_recent_tabs(ui.ctx());
        tree::follow_front_tab(self);
        self.prune_tree_selection();
        self.backup_timer(ui);
        self.autosave_timer(ui);
        self.reload_timer(ui);
        recovery::window(self, ui);
        manual::about_window(self, ui.ctx());
        updates::window(self, ui.ctx());
        // The area view's sounds go on between frames.
        let heard = self.heard.take();
        if area_audio::update(self, heard, ui.input(|i| i.time)) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
        // (The files an Export as Files would write over, asked about:
        // the resource browser's panel may be folded meanwhile.)
        browser::exporting_window(self, ui.ctx());
        wizards::ui(self, ui);
        blueprint_wizard::ui(self, ui);
        transfer::ui(self, ui);
        dialog_export::ask_window(self, ui.ctx());
        if !self.desktop.dialogs_drawn {
            self.editor_dialogs(ui);
        }
        script_wizard::window(self, ui);
        shell::draw_late(self, ui);
        // (A Bottom Dock panel drawn before what it shows changed.)
        shell::follow_bottom(self, ui.ctx());
        build_view::window(self, ui.ctx());
        store_wizard::window(self, ui.ctx());
        store_wizard::popup_window(self, ui.ctx());
        references::rename_window(self, ui.ctx());
        references::delete_window(self, ui.ctx());
        copy_as::window(self, ui.ctx());
        tag_clash::window(self, ui.ctx());
        builder_code::window(self, ui.ctx());
        claims::windows(self, ui.ctx());
        plugin_events::window(self, ui.ctx());
        project_commands::window(self, ui.ctx());
        test_command::tick(self, ui.ctx());
        outside::window(self, ui.ctx());
        script_nav::rename_window(self, ui.ctx());
        prefabs::save_window(self, ui.ctx());
        palette_categories::window(self, ui.ctx());
        palette_categories::delete_window(self, ui.ctx());
        palette_categories::new_window(self, ui.ctx());
        bulk::update_window(self, ui.ctx());
        palette_delete::window(self, ui.ctx());
        if !self.desktop.closing_drawn {
            if !self.side_closing.is_empty() && self.has_desktop() && !ui.input(|i| i.focused) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            side_doc::closing_window(self, ui.ctx());
        }
        table_view::open_table_ui(self, ui.ctx());
        nwsync_view::window(self, ui.ctx());
        nwsync_content_view::window(self, ui.ctx());
        levelup_view::window(self, ui.ctx());
        creature_wizard::window(self, ui.ctx());
        plugins::replace_window(self, ui.ctx());
        plugins::project_window(self, ui.ctx());
        plugin_programs::window(self, ui.ctx());
        plugins::settings_window(self, ui.ctx());
        plugins::remove_window(self, ui.ctx());
        jobs::window(self, ui.ctx());
        // (What the Status Bar shows, made once a frame after the editor area
        // and all dialog windows have drawn so dialog closing does not lag by
        // a frame.)
        shell::update_shown(self, ui.ctx());
        // The pictures the frame's views asked for and lack: a few now.
        model_view::make_thumbnails(self, ui.ctx());
        // The 3D views not drawn lately: their targets let go of (and a
        // closed area's scene).
        let now = ui.input(|i| i.time);
        area_view::let_go_of_unseen(self, now);
        model_view::let_go_of_unseen(self, now);
        blueprint::let_go_of_unseen(self, ui.ctx());
        // A Properties text field that was typed in and is not drawn any
        // more: set now, as it would have been when left, and among what
        // its window's Cancel sets back.
        // (A journal's number field not seen with the keyboard this frame
        // has nothing typed waiting: `journal_view::typing_pending`.)
        let pass = ui.ctx().cumulative_pass_nr();
        self.journal_view.number_typed = self.journal_view.number_typed.filter(|p| *p == pass);
        if let Some(held) = self.held_text.take_if(|h| h.drawn != ui.ctx().cumulative_pass_nr()) {
            if let Some(command) = held.command {
                if let Some(w) = &held.window {
                    let noted = blueprint::but_for(&command, &w.kept);
                    blueprint::note_command(self, &w.tab, &w.targets, &noted);
                }
                // (A localized string's text typed: as when its field is
                // left.)
                self.actions.push(match held.typed {
                    true => Action::ApplyTyped(command),
                    false => Action::Apply(command),
                });
            } else if let Some(action) = held.action {
                self.actions.push(action);
            }
            self.buffers.remove(&held.id);
        }
        // (What a Properties window changed is kept while it is open, or
        // about to open: a blueprint's copy just made, its window's Cancel
        // to take back, `blueprint::note_made`.)
        let (dock, actions) = (&self.dock, &self.actions);
        let opening =
            |tab: &Tab| actions.iter().any(|a| matches!(a, Action::OpenTab(t) if t == tab));
        self.properties_changed.retain(|_, changes| {
            dock.find_tab(&changes.tab).is_some() || (changes.opening && opening(&changes.tab))
        });
        // (A conversation's panels' edits whose editor was not drawn after
        // them this frame: set now, on the lines they were made on.)
        dialog_view::flush_panels(self);
        if !self.actions.is_empty() || !self.closing_cancels.is_empty() {
            // A command from the main menu can precede the losing
            // field's commit in a child drawn later in this pass.
            if self.has_desktop() && self.actions.iter().any(desktop::project_action) {
                self.actions.sort_by_key(desktop::project_action);
            }
            self.run_actions();
            // Show the result now, not at the next input event.
            ui.ctx().request_repaint();
        }
        self.open_tabs_frame(ui.ctx());
        // (The right-click menu of the text field with the keys, once
        // every field is drawn.)
        widgets::text_menus_end(ui.ctx());
        widgets::dialogs_end(ui.ctx());
        self.focus_was = ui.ctx().memory(|m| m.focused());
    }

    // Editor-local windows share the launching viewport. Project prompts
    // and the job queue stay on the main window.
    fn editor_dialogs(&mut self, ui: &mut egui::Ui) {
        widgets::ui(self, ui);
        script_view::windows(self, ui);
        nui_view::windows(self, ui);
        dialog_view::windows(self, ui);
        dialog_view::test_window(self, ui);
        area_tools::windows(self, ui);
        bake_view::save_window(self, ui.ctx());
        area_reshape::windows(self, ui.ctx());
        hak_view::adding_window(self, ui.ctx());
        model_view::export_window(self, ui.ctx());
        module_props::attach_window(self, ui.ctx());
        talk_typed::window(self, ui.ctx());
        tileset_view::windows(self, ui.ctx());
    }

    /// The debug log's start of a frame: once, the settings and the
    /// graphics adapter; then the window and what is under way, as they
    /// change.
    fn trace_frame(&mut self, ui: &egui::Ui) {
        trace::set(trace::wanted(!self.settings.no_debug_log));
        if !trace::on() {
            return;
        }
        trace::changed_key(
            "graphics",
            &(self.render_info.as_deref(), self.graphics_choice.as_deref()),
            || {
                let info = self.render_info.as_deref().unwrap_or("none");
                match &self.graphics_choice {
                    Some(why) => format!("{info}; taken by {why}"),
                    None => info.to_string(),
                }
            },
        );
        let s = &self.settings;
        let settings_key = (
            s.game_root.as_deref(),
            s.user_dir.as_deref(),
            s.user_dir_this_run.as_deref(),
            s.no_last_area,
            s.area_names,
            s.ui_scale,
            s.still_objects,
            s.unlit_areas,
            &s.plugins_enabled,
            self.install.as_ref().map(|i| i.root.as_path()),
        );
        trace::changed_key("settings", &settings_key, || {
            format!(
                "game {:?}, user folder {:?} (this run {:?}), last area {}, areas by name \
                     {}, scale {:?}, still objects {}, unlit {}, plugins {:?}; install {:?}",
                s.game_root,
                s.user_dir,
                s.user_dir_this_run,
                !s.no_last_area,
                s.area_names,
                s.ui_scale,
                s.still_objects,
                s.unlit_areas,
                s.plugins_enabled,
                self.install.as_ref().map(|i| i.root.clone()),
            )
        });
        let r = ui.ctx().content_rect();
        let window_key = (
            [r.min.x.to_bits(), r.min.y.to_bits(), r.max.x.to_bits(), r.max.y.to_bits()],
            ui.ctx().pixels_per_point().to_bits(),
            ui.ctx().zoom_factor().to_bits(),
            self.tree_width.map(f32::to_bits),
            self.dock_width.map(f32::to_bits),
            self.job.as_ref().map(|j| j.title.as_str()),
            self.module_path(),
            self.game.is_some(),
            self.viewport.is_some(),
        );
        trace::changed_key("window", &window_key, || {
            format!(
                "{:?}, {} points per pixel, zoom {}; tree {:?} wide, panes {:?} wide; job \
                     {:?}; module {:?}; game data {}; 3D viewport {}",
                ui.ctx().content_rect(),
                ui.ctx().pixels_per_point(),
                ui.ctx().zoom_factor(),
                self.tree_width,
                self.dock_width,
                self.job.as_ref().map(|j| j.title.clone()),
                self.module_path(),
                self.game.is_some(),
                self.viewport.is_some(),
            )
        });
    }

    /// The panes and their tabs, for the debug log: each pane's surface
    /// and node, where it is on screen, its tabs and the one shown.
    fn panes(&self) -> String {
        let mut out = Vec::new();
        for (path, leaf) in self.dock.iter_leaves() {
            let tabs: Vec<String> = leaf.tabs.iter().map(|t| format!("{t:?}")).collect();
            out.push(format!(
                "[surface {} node {} at {:?} shows #{}: {}]",
                path.surface.0,
                path.node.0,
                leaf.rect,
                leaf.active.0,
                tabs.join(", ")
            ));
        }
        if out.is_empty() { "none".into() } else { out.join(" ") }
    }

    /// Where a tool window is: a window of its own, a tab of the main
    /// pane, or a pane split off the middle.
    fn place_of(&self, tab: &Tab) -> Option<Place> {
        let path = self.dock.find_tab(tab)?;
        if !path.surface.is_main() {
            return Some(Place::Window);
        }
        Some(self.split_of(path.node).unwrap_or(Place::Middle))
    }

    /// Splits the middle ([`Moonglow::middle_pane`]) at `side` for `tab`,
    /// the new pane `share` thousandths of the two, and gives its place;
    /// `None` with no middle to split.
    fn split_middle(&mut self, side: Side, share: u16, tab: &Tab) -> Option<egui_dock::NodePath> {
        let at = self.middle_pane()?.node;
        // (The fraction is the left or upper pane's, whichever is new.)
        let share = f32::from(share) / 1000.0;
        let main = self.dock.main_surface_mut();
        let [_, new] = match side {
            Side::Left => main.split_left(at, share, vec![tab.clone()]),
            Side::Right => main.split_right(at, 1.0 - share, vec![tab.clone()]),
            Side::Above => main.split_above(at, share, vec![tab.clone()]),
            Side::Below => main.split_below(at, 1.0 - share, vec![tab.clone()]),
        };
        Some(egui_dock::NodePath::new(egui_dock::SurfaceIndex::main(), new))
    }

    /// An editor group of the main surface off a side of the middle
    /// ([`Moonglow::middle_pane`]): which side, and how much of the two it
    /// is. A group beside another that is itself beside the middle (three
    /// groups in a row) is by the part of the main surface that holds it:
    /// the side of the middle that part is on, and its share.
    fn split_of(&self, node: egui_dock::NodeIndex) -> Option<Place> {
        let middle = self.middle_pane()?.node;
        let within = |mut n: egui_dock::NodeIndex, of: egui_dock::NodeIndex| loop {
            if n == of {
                return true;
            }
            match n.parent() {
                Some(p) => n = p,
                None => return false,
            }
        };
        if within(middle, node) {
            return None;
        }
        // (Up from the group to the part whose other half holds the middle.)
        let mut at = node;
        loop {
            let parent = at.parent()?;
            let sibling = if at.is_left() { parent.right() } else { parent.left() };
            if within(middle, sibling) {
                let (side, share) = match &self.dock.main_surface()[parent] {
                    egui_dock::Node::Horizontal(split) if at.is_left() => {
                        (Side::Left, split.fraction)
                    }
                    egui_dock::Node::Horizontal(split) => (Side::Right, 1.0 - split.fraction),
                    egui_dock::Node::Vertical(split) if at.is_left() => {
                        (Side::Above, split.fraction)
                    }
                    egui_dock::Node::Vertical(split) => (Side::Below, 1.0 - split.fraction),
                    _ => return None,
                };
                let share = (share.clamp(0.05, 0.95) * 1000.0).round() as u16;
                return Some(Place::Split(side, share));
            }
            at = parent;
        }
    }

    /// The editor groups of the main surface, in order: depth first, the
    /// left or upper part of each split before the other (left to right
    /// for groups side by side).
    pub(crate) fn editor_groups(&self) -> Vec<egui_dock::NodePath> {
        fn walk(
            tree: &egui_dock::Tree<Tab>,
            at: egui_dock::NodeIndex,
            out: &mut Vec<egui_dock::NodePath>,
        ) {
            if at.0 >= tree.len() {
                return;
            }
            match &tree[at] {
                egui_dock::Node::Leaf(leaf) if !leaf.tabs.is_empty() => {
                    out.push(egui_dock::NodePath::new(egui_dock::SurfaceIndex::main(), at));
                }
                egui_dock::Node::Horizontal(_) | egui_dock::Node::Vertical(_) => {
                    walk(tree, at.left(), out);
                    walk(tree, at.right(), out);
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        walk(self.dock.main_surface(), egui_dock::NodeIndex::root(), &mut out);
        out
    }

    /// The editor group with the focus: the main surface's pane that has
    /// it, or had it last while a window has it, else the middle's
    /// ([`Moonglow::active_editor`]'s group).
    pub(crate) fn focused_group(&self) -> Option<egui_dock::NodePath> {
        let main = egui_dock::SurfaceIndex::main();
        (self.dock.main_surface().focused_leaf())
            .map(|node| egui_dock::NodePath { surface: main, node })
            .filter(|p| self.dock.leaf(*p).is_ok_and(|l| !l.tabs.is_empty()))
            .or_else(|| self.middle_pane())
    }

    /// Whether Split Editor has a tab to move: the focused group has more
    /// than one (a group's only tab moved would leave it empty).
    pub(crate) fn can_split(&self) -> bool {
        let leaf = self.focused_group().and_then(|p| self.dock.leaf(p).ok());
        leaf.is_some_and(|l| l.tabs.len() > 1)
    }

    /// Split Editor: the tab in front of the focused group moves to a
    /// group of its own at the group's right, half of the room, with one
    /// group; with two or more, into the group after it (the one before
    /// it, for the last), at its end. The group it went to has the focus,
    /// so the docks follow it ([`Moonglow::active_editor`]).
    pub(crate) fn split_editor(&mut self) {
        if !self.can_split() {
            return;
        }
        let Some(from) = self.focused_group() else { return };
        let Ok(leaf) = self.dock.leaf(from) else { return };
        let index = leaf.active;

        let groups = self.editor_groups();
        let at = groups.iter().position(|g| *g == from).unwrap_or(0);
        let to = match groups.len() {
            0 | 1 => None,
            n => Some(groups[if at + 1 < n { at + 1 } else { at - 1 }]),
        };
        let main = self.dock.main_surface_mut();
        let Some(tab) = main.remove_tab((from.node, index)) else { return };
        // (Moved by the user: its kind's place is kept.)
        self.moved_by_hand(&tab);
        match to {
            Some(to) => {
                self.dock.set_focused_node_and_surface(to);
                self.dock.push_to_focused_leaf(tab.clone());
            }
            None => {
                self.dock.main_surface_mut().split_right(from.node, 0.5, vec![tab.clone()]);
            }
        }
        // (In front of it, its group given the focus, and the module tree
        // going to it, as a click.)
        self.show_tab(tab.clone());
        tree::reveal_tab(self, &tab);
    }

    /// The editor group a NUI designer opens in where its kind has no place
    /// kept: the focused group, unless that is a source group (a group
    /// whose tab in front is a designer's source), then its design's group.
    fn design_group(&self) -> Option<egui_dock::NodePath> {
        let focused = self.focused_group()?;
        let front = self.dock.leaf(focused).ok().and_then(|l| l.tabs.get(l.active.0).cloned());
        match front {
            Some(Tab::NuiSource(key)) => self
                .dock
                .find_tab(&Tab::Nui(key))
                .map(|p| egui_dock::NodePath { surface: p.surface, node: p.node })
                .or(Some(focused)),
            _ => Some(focused),
        }
    }

    /// The window of its own `tab` is in, as Moonglow follows it: the tab
    /// it is tracked by (any of the window's: a second designer gathered
    /// into the first's window is not it) and where it stands now; `None`
    /// for a tab of the main window.
    fn tracked_window(&self, tab: &Tab) -> Option<(Tab, egui::Rect)> {
        let at = self.dock.find_tab(tab).filter(|p| !p.surface.is_main())?;
        (self.windows.iter())
            .find(|(t, _)| self.dock.find_tab(t).is_some_and(|p| p.surface == at.surface))
            .map(|(t, w)| (t.clone(), w.now))
    }

    /// A NUI designer's source group (M4's U19, the NUI board's `crier.jui`
    /// beside the design): brought forward where it is open; else a group
    /// of its own at the right of the designer's group, the designer
    /// keeping the board's share (640 of the two's 1018), in the main
    /// window or in the designer's own (widened by the source's room as
    /// far as the screen has it, so that the designer keeps its width and
    /// its panes). Its group has the focus.
    fn open_nui_source(&mut self, key: mg_resman::ResKey) {
        let source = Tab::NuiSource(key);
        if self.dock.find_tab(&source).is_some() {
            self.show_tab(source);
            return;
        }
        // (Never without its design: the design first.)
        if self.dock.find_tab(&Tab::Nui(key)).is_none() {
            self.run_now(Action::OpenTab(Tab::Nui(key)));
        }
        let Some(at) = self.dock.find_tab(&Tab::Nui(key)) else { return };
        let path = egui_dock::NodePath { surface: at.surface, node: at.node };
        let mut share = nui_view::SOURCE_SHARE;
        // (Where the window stands now, as Moonglow follows it; else as
        // egui_dock last drew it.)
        let window = self.tracked_window(&Tab::Nui(key)).filter(|(_, r)| r.is_positive());
        if let Some((tracked, rect)) = window {
            // (Wider by the source's room, moved left where the screen's
            // right edge is in the way; on a screen too narrow for both, the
            // design gives up some of its own, down to the board's share.)
            let screen = self.screen.unwrap_or(egui::Rect::EVERYTHING);
            let wider = (rect.width() + nui_view::SOURCE_WIDTH).min(screen.width());
            if wider > rect.width() {
                let left = rect.left().min(screen.right() - wider).max(screen.left());
                let to = egui::Rect::from_min_size(
                    egui::pos2(left, rect.top()),
                    egui::vec2(wider, rect.height()),
                );
                // (Its panes' corner, where they come to be put back.)
                let corner = self.windows.get(&tracked).and_then(|w| w.seen).map(|r| r.min);
                self.put_window(&tracked, to);
                self.nui_widened.insert(key, (rect, to, corner));
                share = ((wider - nui_view::SOURCE_WIDTH) / wider).max(nui_view::SOURCE_SHARE);
            }
        }
        let leaf = egui_dock::Node::leaf(source.clone());
        self.dock.split(path, egui_dock::Split::Right, share, leaf);
        self.show_tab(source);
    }

    /// The editor group off `side` of the middle, where there is one: a
    /// kind kept there opens in it rather than in another split off.
    fn group_off(&self, side: Side) -> Option<egui_dock::NodePath> {
        let groups = self.editor_groups();
        groups
            .into_iter()
            .find(|g| matches!(self.split_of(g.node), Some(Place::Split(s, _)) if s == side))
    }

    /// Where the next editor of a kind opens: where one of its kind was
    /// last put (GitHub issue 14), else its kind's default
    /// ([`Moonglow::default_place`]). `None`: the focused editor group.
    fn place_for(&self, tab: &Tab) -> Option<Place> {
        let kept = kept_by_kind(&self.settings.window_places, tab);
        // ("split left 300": the side, and thousandths of the two.)
        kept.and_then(|(_, p)| Place::parse(p)).or_else(|| self.default_place(tab))
    }

    /// Where an editor opens with no place kept for its kind: as Options ›
    /// General › Open editors says, a tab of the focused editor group
    /// (`None`, As Tabs) or a window of its own (As Floating Windows).
    /// The tabs that open in a window in both ([`Tab::floats`]) do so.
    fn default_place(&self, tab: &Tab) -> Option<Place> {
        match self.settings.open_editors {
            settings::OpenEditors::Tabs if !tab.floats() => None,
            _ => Some(Place::Window),
        }
    }

    /// Notes that the user moved `tab` by hand (dragged it, or Split
    /// Editor moved it): in As Tabs mode, the docked moves its kind's place
    /// is kept for. For tests, which move tabs on the dock itself.
    #[doc(hidden)]
    pub fn moved_by_hand(&mut self, tab: &Tab) {
        if !self.moved_by_hand.contains(tab) {
            self.moved_by_hand.push(tab.clone());
        }
    }

    /// Holds the resources chosen in the module tree to those the module
    /// has, when it changed: one deleted or renamed stayed chosen, and a
    /// plugin's command run on the tree's selection was handed it (the
    /// tree shown or folded away).
    fn prune_tree_selection(&mut self) {
        let Some(ws) = &self.ws else { return };
        let now = (ws.revision(), ws.module.len());
        if self.tree_selected_at != now {
            self.tree_selected_at = now;
            self.tree_selected.retain(|k| ws.module.contains(k));
        }
    }

    /// The middle: the editor group of the areas (the first that holds an
    /// area, or the one that says none is open), else the first editor
    /// group ([`Moonglow::editor_groups`]); the main surface's pane where it
    /// has no tab. What the other groups are kept by, as splits off its
    /// sides ([`Moonglow::split_of`]).
    pub(crate) fn middle_pane(&self) -> Option<egui_dock::NodePath> {
        let groups = self.editor_groups();
        let areas = groups.iter().find(|g| {
            self.dock
                .leaf(**g)
                .is_ok_and(|l| l.tabs.iter().any(|t| matches!(t, Tab::Area(_) | Tab::NoArea)))
        });
        (areas.or(groups.first()).copied())
            .or_else(|| (self.dock.iter_leaves().map(|(p, _)| p)).find(|p| p.surface.is_main()))
    }

    /// Notes where the user put an editor (a tab seen in another place
    /// than the frame before), for the next of its kind: a window of its
    /// own where that is not where its kind opens anyway (As Tabs: Move to New Window,
    /// or a tab dragged out), a group of the editor area otherwise. In As
    /// Tabs mode, where editors live among the groups, a docked place is
    /// kept only for a tab the user moved by hand (dragged, or by Split
    /// Editor): a place is measured from the middle (the areas' group),
    /// which moves as groups are split or emptied, and a tab that did not
    /// move would otherwise keep a place for its kind.
    fn remember_window_places(&mut self, ctx: &egui::Context) {
        if let Some(tab) = self.dragged_tab.clone() {
            self.moved_by_hand(&tab);
        }
        let tabs = self.settings.open_editors == settings::OpenEditors::Tabs;
        let open: Vec<Tab> =
            (self.dock.iter_all_tabs().map(|(_, t)| t)).filter(|t| !t.docks()).cloned().collect();
        self.tab_places.retain(|t, _| open.contains(t));
        // (Not while one is dragged, or made to fill the pane.)
        for tab in open {
            if self.desktop_of(&tab).is_some() {
                continue;
            }
            let Some(now) = self.place_of(&tab) else { continue };
            let before = self.tab_places.insert(tab.clone(), now);
            if before.is_some_and(|b| b != now) && !self.maximized.contains_key(&tab) {
                if tabs && now != Place::Window && !self.moved_by_hand.contains(&tab) {
                    continue;
                }
                let kind = tab.kind();
                self.settings.window_places.retain(|(k, _)| k != kind);
                // (Where one opens anyway: not kept.)
                if Some(now) == self.default_place(&tab) {
                    continue;
                }
                self.settings.window_places.push((kind.to_string(), now.text()));
            }
        }
        // (A drag's drop is seen in the frame its button is let go.)
        if !ctx.input(|i| i.pointer.any_down()) {
            self.moved_by_hand.clear();
        }
    }

    /// Whether a dock is shown (View): the Left Dock (`ViewTree`), the
    /// Right Dock (`ViewPalettes`), the Log in front of the open Bottom
    /// Dock (`ViewLog`).
    pub(crate) fn panel_shown(&self, panel: commands::Id) -> bool {
        match panel {
            commands::Id::ViewTree => !shell::left_folded(self),
            // (View › Log: the Log shown, in front of the Bottom Dock.)
            commands::Id::ViewLog => shell::bottom_shows(self, Panel::Log),
            _ => !shell::right_folded(self),
        }
    }

    /// Shows a dock's panel `panel` (Tools › Resource Browser or Tools ›
    /// Palettes, its tab or its strip button clicked): its dock unfolded
    /// on its tab. The Resources or Palette panel asked for with no module
    /// open is held by its dock from then on
    /// ([`shell::Panel::available`]).
    pub(crate) fn show_dock_panel(&mut self, panel: Panel) {
        match panel.dock() {
            // (The Outliner is no tab: the dock unfolded, the keys its.)
            shell::Dock::Left if panel == Panel::OUTLINER => {
                shell::set_dock_open(self, mg_uikit::shell::Side::Left, true);
                // (Its rows too, where its chevron had folded it.)
                self.settings.outliner_folded = false;
                self.outliner.to_first |= self.outliner.cursor.is_none();
            }
            shell::Dock::Left => {
                if panel == Panel::Resources && self.ws.is_none() {
                    self.resources_alone = true;
                }
                self.left_panel = panel;
                shell::set_dock_open(self, mg_uikit::shell::Side::Left, true);
            }
            shell::Dock::Right => {
                // (The palettes asked for by name are shown whatever the
                // active editor is: without a module, without the game's
                // data, which the panel then says it lacks, beside a tab
                // that brings no panels. Where the active editor brings
                // them, the request goes at the next frame:
                // `shell::follow_editor`.)
                // (Not the Preview where the active editor brings its own,
                // a blueprint's, M4's U11: no palettes come with it.)
                // (Nor where it brings a Preview of its own drawing, a
                // tileset's or a hak's, M4's U20 and U21.)
                let own = panel == Panel::Preview
                    && (shell::own_preview(self, self.active_editor()).is_some()
                        || self.active_editor().is_some_and(|t| shell::brings_of(self, t).diagram));
                if matches!(panel, Panel::Palette | Panel::Preview) && !own {
                    self.palettes_asked = true;
                    // (Asked for, it is shown: a test that kept the dock
                    // from coming with the module too.)
                    self.palette_dock = true;
                }
                shell::choose_right(self, panel);
                shell::set_dock_open(self, mg_uikit::shell::Side::Right, true);
            }
            // (The Bottom Dock opened on it.)
            shell::Dock::Bottom => {
                shell::choose_bottom(self, panel);
                self.settings.hide_log = false;
            }
        }
    }

    /// The active docked editor (the plan's decision 2): the tab in front
    /// of the main surface's pane with the focus, or that had it last (the
    /// main surface's own record, which egui_dock keeps while a floating
    /// window has the focus, moves as panes close and starts anew with the
    /// dock), else of the middle's (the areas'). A floating window never
    /// counts (it keeps its own panes), so one with the focus leaves the
    /// docks as the editor under it has them. Read before the editor area
    /// is drawn: a tab brought to the front is the active editor from the
    /// next frame.
    pub fn active_editor(&self) -> Option<&Tab> {
        // A native area still owns the main Palette and Outliner. Its
        // Properties stay in the native host. Other editors bring their
        // own panes without replacing the editor behind the main docks.
        if let Some(area) = self.desktop_area() {
            return Some(area);
        }
        let main = egui_dock::SurfaceIndex::main();
        let focused = (self.dock.main_surface().focused_leaf())
            .map(|node| egui_dock::NodePath { surface: main, node })
            .filter(|p| self.dock.leaf(*p).is_ok());
        let path = focused.or_else(|| self.middle_pane())?;
        let leaf = self.dock.leaf(path).ok()?;
        leaf.tabs.get(leaf.active.0)
    }

    /// Shows `hints` and `counts` in the Status Bar in place of the active
    /// editor's (`None`: its own again), for the tests of how the bar
    /// yields, whatever is open.
    #[doc(hidden)]
    pub fn status_for_tests(&mut self, shown: Option<(Vec<mg_uikit::status::Hint>, Vec<String>)>) {
        self.status_for_tests = shown.map(|(hints, counts)| shell::Shown {
            hints,
            counts: counts.into_iter().map(shell::Count::new).collect(),
            note: None,
        });
    }

    /// Opens (`true`) or closes every kind of the Outliner at the next
    /// frame, as its Expand All and Collapse All do: for the hand-run
    /// timing tests.
    #[doc(hidden)]
    pub fn outliner_fold_all(&mut self, open: bool) {
        self.outliner.fold_all = Some(open);
    }

    /// How long making what the Status Bar shows takes, once
    /// (`shell::update_shown`, run once a frame after the editor area):
    /// for the hand-run cost test.
    #[doc(hidden)]
    pub fn time_status_for_tests(&mut self, ctx: &egui::Context) -> std::time::Duration {
        let started = std::time::Instant::now();
        shell::update_shown(self, ctx);
        started.elapsed()
    }

    /// What the Status Bar shows (from the last frame on): each hint as a
    /// screen reader says it, then each count.
    pub fn status_said(&self) -> Vec<String> {
        self.bar_shown.said()
    }

    /// The lines of designer `key`'s source group that its control chosen
    /// takes, as marked under its text (first, last; from 0): for the tests.
    #[doc(hidden)]
    pub fn nui_source_lines(&self, key: &mg_resman::ResKey) -> Option<(usize, usize)> {
        nui_view::source::lines(self.nui_views.get(key)?)
    }

    /// The badge on `panel`'s Status Bar switch for the active docked
    /// editor, as it would be drawn now: its words and its kind (for the
    /// tests: a screen reader is told the switch's name alone).
    #[doc(hidden)]
    pub fn switch_badge(&self, panel: Panel) -> Option<(String, mg_uikit::BadgeKind)> {
        let badge = panel.badge_for_tests(self)?;
        Some((badge.text().to_string(), badge.badge_kind()))
    }

    /// Where the Right Dock's Preview panel's body was drawn at the last
    /// frame, under the dock's tab bar: `None` where it was not drawn (the
    /// Palette's tab in front, the dock folded or not drawn).
    pub fn preview_panel_rect(&self) -> Option<egui::Rect> {
        self.preview_rect
    }

    /// How many times a tab's document was compared with its saved copy for
    /// its modified dot (for tests: none while it changes, one once it
    /// rests).
    #[doc(hidden)]
    pub fn dot_comparisons(&self) -> u64 {
        self.look_cache.comparisons
    }

    /// Where a tab of the editor area (a group's, or a floating window's)
    /// was drawn at the last frame, its whole button (part of it may be
    /// scrolled out of its bar's sight): `None` where it was not drawn.
    pub fn tab_rect(&self, tab: &Tab) -> Option<egui::Rect> {
        self.tab_rects.get(tab).map(|r| r.0)
    }

    /// Where the editor area (the `DockArea` between the docks) was drawn
    /// at the last frame.
    pub fn editor_area_rect(&self) -> Option<egui::Rect> {
        self.dock_rect
    }

    /// Where the Right Dock was drawn at the last frame, from its inner
    /// edge to its outer one and the Top Bar to the Status Bar: `None`
    /// where it was folded, or not drawn.
    pub fn right_dock_rect(&self) -> Option<egui::Rect> {
        self.right_rect
    }

    /// Whether the Right Dock drew a `Properties` bar in the last frame.
    pub fn properties_bar_shown(&self) -> bool {
        self.right_bars.contains(&Panel::Properties)
    }

    /// Whether placed-object Properties for `area` are currently popped out
    /// into a tab or floating window.
    pub fn is_props_popped_out(&self, area: mg_core::ResRef) -> bool {
        self.props_popped_out.contains(&area)
    }

    /// Whether the docked `Properties` panel is using every-page-on-one-scroll
    /// mode (dedicated full-height column on ultrawide).
    pub fn props_one_scroll(&self) -> bool {
        properties_panel::one_scroll(self, shell::Host::Dock)
    }

    /// Where the Left Dock was drawn at the last frame, from its outer
    /// edge to its inner one (the line along it included) and the Top Bar
    /// to the Status Bar: `None` where it was folded, or not drawn.
    pub fn left_dock_rect(&self) -> Option<egui::Rect> {
        self.left_rect
    }

    /// Where the Bottom Dock was drawn at the last frame, its tab bar and
    /// the log under it: `None` where it was closed.
    pub fn bottom_dock_rect(&self) -> Option<egui::Rect> {
        self.bottom_rect
    }

    /// The panel a floating editor's window's bottom pane was brought to
    /// in the run, by the editor's tab (for tests).
    #[doc(hidden)]
    pub fn window_bottom_for_test(&self, tab: &Tab) -> Option<Panel> {
        self.window_bottoms.get(tab).copied()
    }

    /// The panel the Bottom Dock shows (its tab in front): `None` where it
    /// is closed, or holds no panel.
    pub fn bottom_dock_shows(&self) -> Option<Panel> {
        (!self.settings.hide_log).then(|| shell::bottom_shown(self)).flatten()
    }

    /// How many times the Status Bar has made the tip of the log's last
    /// line: only in a frame where the line is hovered or has the focus,
    /// for the window's tests (the tip is not made, nor a long entry read,
    /// in the others).
    #[doc(hidden)]
    pub fn last_line_tips(&self) -> usize {
        self.last_line_tips
    }

    /// Where the Right Dock's stacked section showing `panel` was drawn at
    /// the last frame (its header included). For the window's tests.
    #[doc(hidden)]
    pub fn right_section_rect(&self, panel: Panel) -> Option<egui::Rect> {
        self.right_places.iter().find(|(p, _)| *p == panel).map(|(_, r)| *r)
    }

    /// The panel the Right Dock shows (its tab selected): `None` where the
    /// dock is folded, or holds no panel and is not drawn.
    pub fn right_dock_shows(&self) -> Option<Panel> {
        if shell::right_folded(self) {
            return None;
        }
        shell::right_shown(self)
    }

    /// The control chosen in NUI window `key`'s designer, as a JSON pointer
    /// into the window ("" the window itself): `None` where no designer of
    /// it was drawn. For the tests (M4's U18).
    #[doc(hidden)]
    pub fn nui_chosen(&self, key: &ResKey) -> Option<String> {
        self.nui_views.get(key).map(nui_view::chosen)
    }

    /// Selects the control at `path` (a JSON pointer) in NUI window `key`'s
    /// designer, as a problem's link does: as the next frame starts, on the
    /// Design page. For the timing (`nui_perf`).
    #[doc(hidden)]
    pub fn nui_choose(&mut self, key: &ResKey, path: &str) {
        nui_view::choose(self.nui_views.entry(*key).or_default(), path);
    }

    /// Whether NUI window `key`'s designer is in Interact. For the timing
    /// (`nui_perf`).
    #[doc(hidden)]
    pub fn nui_interacts(&self, key: &ResKey) -> bool {
        self.nui_views.get(key).is_some_and(nui_view::interacts)
    }

    /// The controls chosen together in NUI window `key`'s designer, by
    /// path (for the tests: M4's U19 review).
    #[doc(hidden)]
    pub fn nui_chosen_many(&self, key: &ResKey) -> Vec<String> {
        self.nui_views.get(key).map(nui_view::chosen_many).unwrap_or_default()
    }

    /// Chooses bind `name` in NUI window `key`'s Bindings table, as a click
    /// on its row does (for the timing: M4's U19 review).
    #[doc(hidden)]
    pub fn nui_choose_bind(&mut self, key: &ResKey, name: &str) {
        nui_view::choose_bind(self.nui_views.entry(*key).or_default(), name);
    }

    /// How many times Options' changes have been set in the settings
    /// (M4's U23): once for each OK. For the tests.
    #[doc(hidden)]
    pub fn options_applied(&self) -> usize {
        self.options_applied
    }

    /// How often Edit Areas Together's rows shown and its ticked areas'
    /// set were worked out, and how often the ticked areas were walked
    /// (`tool_sections::Tools::walks`): never every frame. For the tests.
    #[doc(hidden)]
    pub fn areas_together_counts(&self) -> (u64, u64, u64) {
        let made = self.area_chooser.as_ref().map_or((0, 0), |c| c.made);
        (made.0, made.1, self.tools.walks)
    }

    /// How often Edit Areas Together worked out what its Cancel All would
    /// take back (M5's W2): when the history or its steps change, never
    /// every frame. For the tests.
    #[doc(hidden)]
    pub fn areas_together_runs(&self) -> u64 {
        self.area_chooser.as_ref().map_or(0, |c| c.runs)
    }

    /// The areas Edit Areas Together has ticked (none where it is closed),
    /// and its row chosen by the keys. For the tests.
    #[doc(hidden)]
    pub fn areas_together_ticked(&self) -> Option<(Vec<mg_core::ResRef>, Option<mg_core::ResRef>)> {
        let c = self.area_chooser.as_ref()?;
        Some((c.chosen.iter().copied().collect(), c.cursor))
    }

    /// The read-only GFF views' counts (M4's U23), wherever they are drawn
    /// (the tab, the hak editor's Preview): how many times their
    /// shown rows were listed, all told (once for each fold or unfold:
    /// none in a frame that changes nothing), and the most rows one drew
    /// in its last frame (those in sight alone). For the tests.
    #[doc(hidden)]
    pub fn read_only_counts(&self) -> (usize, usize) {
        browser::read_only_counts()
    }

    /// How many pictures the read-only tabs keep decoded (let go of a
    /// while after their tabs are drawn no more). For the tests.
    #[doc(hidden)]
    pub fn read_only_pictures(&self) -> usize {
        self.browser.pictures.len()
    }

    /// Whether a resource's viewer has the Preview channel's sound (its
    /// button says Stop). For the tests.
    #[doc(hidden)]
    pub fn viewer_plays(&self) -> bool {
        self.viewer_sound.is_some()
    }

    /// The window's picture decodes: threads decoding, and pictures waiting
    /// or being decoded. For the tests.
    #[doc(hidden)]
    pub fn picture_decodes(&self) -> (usize, usize) {
        (self.decodes.workers(), self.decodes.pending())
    }

    /// How many of the window's picture decodes no thread has taken yet.
    /// For the tests.
    #[doc(hidden)]
    pub fn picture_decodes_untaken(&self) -> usize {
        self.decodes.untaken()
    }

    /// How many times NUI window `key`'s Bindings table walked the window
    /// for its binds' uses (once for each change of the module's bytes:
    /// none in a frame that changes nothing). For the tests.
    #[doc(hidden)]
    pub fn nui_binds_walks(&self, key: &ResKey) -> usize {
        self.nui_views.get(key).map_or(0, nui_view::binds_walks)
    }

    /// How many copies of NUI window `key` its designer made to edit (one
    /// for each change of the module's bytes: none in a frame that changes
    /// nothing). For the tests (M4's U18).
    #[doc(hidden)]
    pub fn nui_copies(&self, key: &ResKey) -> usize {
        self.nui_views.get(key).map_or(0, nui_view::copies)
    }

    /// NUI window `key`'s generation (one more for each frame in which it
    /// may have changed), and how many times its canvas drew with the
    /// layout kept from the frame before. For the tests (batch 5 of the
    /// timing views).
    #[doc(hidden)]
    pub fn nui_kept(&self, key: &ResKey) -> (u64, usize) {
        self.nui_views.get(key).map_or((0, 0), nui_view::kept)
    }

    /// How many times NUI window `key`'s canvas put the variant it edits
    /// together in its window, and walked a long chart's series (none in a
    /// frame that changes nothing). For the tests.
    #[doc(hidden)]
    pub fn nui_walks(&self, key: &ResKey) -> (usize, usize) {
        self.nui_views.get(key).map_or((0, 0), |s| {
            let w = nui_view::walks(s);
            (w.contexts, w.series)
        })
    }

    /// Where NUI window `key`'s designer keeps its working copy's words (the
    /// window's, its root's, each variant's): the same from frame to frame
    /// while nothing copies them. For the tests (M4's U18 review).
    #[doc(hidden)]
    pub fn nui_identity(&self, key: &ResKey) -> Option<Vec<usize>> {
        self.nui_views.get(key).and_then(nui_view::identity)
    }

    /// NUI window `key`'s designer edits its variant `name` in its slot, as
    /// Layers' row does. For the timing (`nui_perf`, M4's U18 review).
    #[doc(hidden)]
    pub fn nui_edit_variant(&mut self, key: &ResKey, name: &str) {
        nui_view::edit_variant(self, *key, name);
    }

    /// The panel the Left Dock shows (its tab selected; the Outliner where
    /// it holds the Outliner alone, `shell::outliner_alone`): `None` where
    /// the dock is folded, or holds no panel and is not drawn.
    pub fn left_dock_shows(&self) -> Option<Panel> {
        if shell::left_folded(self) {
            return None;
        }
        shell::left_shown(self).or(shell::outliner_alone(self).then_some(Panel::OUTLINER))
    }

    /// Whether every one of them is folded away.
    /// (A Right Dock not drawn, the tab in front bringing no panels,
    /// counts as hidden, whatever its fold.)
    pub(crate) fn panels_hidden(&self) -> bool {
        use commands::Id::{ViewPalettes, ViewTree};
        let right = shell::right_shown(self).is_some() && self.panel_shown(ViewPalettes);
        !right && !self.panel_shown(ViewTree) && self.settings.hide_log
    }

    /// Shows a dock, or folds it away (a side dock leaves a strip at its
    /// edge, and is as wide when it comes back).
    pub(crate) fn show_panel(&mut self, panel: commands::Id, show: bool) {
        match panel {
            commands::Id::ViewTree => shell::set_dock_open(self, mg_uikit::shell::Side::Left, show),
            // (View › Log: the Bottom Dock opened on the Log, or closed.)
            commands::Id::ViewLog => {
                if show {
                    shell::choose_bottom(self, Panel::Log);
                }
                self.settings.hide_log = !show;
            }
            _ => shell::set_dock_open(self, mg_uikit::shell::Side::Right, show),
        }
    }

    /// View › Reset Layout: the shell as it is designed (a new
    /// installation's): the Left and Right Docks unfolded at their first
    /// widths, the Bottom Dock closed, its first height kept for when it
    /// is opened.
    pub(crate) fn reset_layout(&mut self, ctx: &egui::Context) {
        self.bring_back(ctx);
        for id in ["tree", "log", shell::RIGHT_DOCK_ID, shell::MODULE_PANEL_ID] {
            let id = panel_id(ctx, id);
            ctx.data_mut(|d| d.remove::<egui::containers::panel::PanelState>(id));
        }
        self.settings.hide_tree = false;
        self.settings.hide_log = Settings::new_installation().hide_log;
        self.settings.hide_palettes = false;
        self.settings.hide_properties = false;
        // (In a narrow window, folded by its width again: as designed.)
        self.left_unfolded_here = false;
        self.right_unfolded_here = false;
        // (Not chosen: the sizes the window's layout gives, 320 for the
        // Left Dock in a wide window; and never taken from what egui
        // kept, which a small window drew smaller.)
        self.settings.dock_sizes_taken = true;
        self.settings.left_dock_width = None;
        self.settings.right_dock_width = None;
        self.settings.right_dock_width_wide = None;
        self.settings.right_dock_width_wide_one = None;
        self.settings.area_right_layout = None;
        self.settings.bottom_dock_height = None;
        self.settings.module_panel_height = None;
        self.settings.bookmarks_panel_height = None;
        self.settings.columns_panel_height = None;
        self.settings.layers_panel_height = None;
        // (The Areas group opened out again.)
        self.settings.areas_height = settings::AreasHeight::default();
        // (The Outliner unfolded again.)
        self.settings.outliner_folded = false;
        // (The groups under the areas shown again.)
        self.settings.areas_alone = false;
        // (Tile Properties whole with All Tiles on.)
        self.settings.all_tiles_expanded = false;
        self.settings.parts_panel_height = None;
        self.settings.types_panel_height = None;
        self.settings.factions_panel_height = None;
        // (The sections' shares and the tabs in front, per kind.)
        self.settings.dock_layouts.clear();
        self.settings.window_places.clear();
        // (Every window minimized shown again.)
        for surface in self.minimized_surfaces() {
            self.restore_window(surface);
        }
    }

    /// Whether a tab may close now, letting go of what it held: a side
    /// editor's (a hak, a 2DA, a tileset) with unsaved changes asks first,
    /// and stays for the answer.
    pub(crate) fn may_close(&mut self, tab: &Tab) -> bool {
        // (Closed, its draft goes: Cancel.)
        if *tab == Tab::Options {
            self.options = None;
        }
        // (Closed with what it changed: set back as its Cancel does, when
        // asked for, as Aurora's close button does.)
        if self.settings.close_cancels {
            blueprint::closing(self, tab);
        }
        self.may_close_side(tab)
    }

    /// Drops popped-out state for any area whose `Instance`/`Instances`
    /// window or tab is no longer open.
    pub(crate) fn sync_props_popped_out(&mut self) {
        self.props_popped_out
            .retain(|area| self.dock.iter_all_tabs().any(|(_, t)| t.edits_in(*area)));
    }

    /// Notes a tab closed, for Reopen Closed Tab: those that show a
    /// resource or a tool of the module, not a side editor's (a hak's, a
    /// 2DA's, a tileset's: closed, it has let its file go).
    pub(crate) fn closed(&mut self, tab: &Tab) {
        self.sync_props_popped_out();
        // (The Plugins tab's install note goes with it, as its window's
        // did: M4's U29.)
        if *tab == Tab::Plugins {
            self.plugins.install_note = None;
        }
        // (Edit Areas Together's tab closed by its close button or menu:
        // the tool closes, as its Close does, and is not reopened by
        // Reopen Closed Tab without its state. BR89.)
        if *tab == Tab::AreasTogether {
            crate::tool_sections::close(self, crate::shell::Panel::AreasTogether);
            return;
        }
        if side_doc::is_side(tab) || matches!(tab, Tab::Options) {
            return;
        }
        self.closed_tabs.retain(|t| t != tab);
        self.closed_tabs.push(tab.clone());
        let extra = self.closed_tabs.len().saturating_sub(20);
        self.closed_tabs.drain(..extra);
    }

    /// Reopen Closed Tab: the tab closed last that can still be shown (its
    /// resource is in the module still).
    pub(crate) fn reopen_tab(&mut self) {
        while let Some(tab) = self.closed_tabs.pop() {
            let there = match tab.renamable() {
                Some(key) => self.ws.as_ref().is_some_and(|ws| ws.module.contains(&key)),
                None => true,
            };
            if there && self.dock.find_tab(&tab).is_none() {
                self.actions.push(Action::OpenTab(tab));
                return;
            }
        }
    }

    /// The pane the tab keys work in: the editor group with the focus
    /// (whatever its tabs), or a window's pane with the focus that has tabs
    /// to go between; else the focused group ([`Moonglow::focused_group`]).
    fn tab_pane(&self) -> Option<egui_dock::NodePath> {
        let tabs = |p: &egui_dock::NodePath| self.dock.leaf(*p).map_or(0, |l| l.tabs.len());
        let focused =
            (self.dock.focused_leaf()).filter(|p| tabs(p) > usize::from(!p.surface.is_main()));
        focused.or_else(|| self.focused_group())
    }

    /// The tab Close Tab closes: the one in front of the pane with the
    /// focus (a window's, or the middle's), if it can be closed.
    pub fn front_tab(&self) -> Option<Tab> {
        let pane = self.dock.focused_leaf().or_else(|| self.tab_pane())?;
        let leaf = self.dock.leaf(pane).ok()?;
        leaf.tabs.get(leaf.active.0).filter(|t| t.closeable()).cloned()
    }

    /// The tab in front ([`Moonglow::front_tab`]) where it is in a window
    /// of its own: what Maximize Window maximizes.
    pub(crate) fn front_window_tab(&self) -> Option<Tab> {
        let tab = self.front_tab()?;
        let path = self.dock.find_tab(&tab)?;
        (!path.surface.is_main() && self.desktop_of(&tab).is_none()).then_some(tab)
    }

    /// Next Tab and Previous Tab: the pane's next tab brought to the
    /// front, round from the last to the first.
    pub(crate) fn step_tab(&mut self, by: isize) {
        let Some(pane) = self.tab_pane() else { return };
        let Ok(leaf) = self.dock.leaf(pane) else { return };
        let n = leaf.tabs.len() as isize;
        if n < 2 {
            return;
        }
        if !self.settings.tabs_by_recent {
            let next = (leaf.active.0 as isize + by).rem_euclid(n) as usize;
            self.show_tab(leaf.tabs[next].clone());
            return;
        }
        // By when they were last used (Options › General): the order as
        // it was when the keys began, gone through for as long as Ctrl is
        // held ([`Moonglow::note_recent_tabs`] ends it).
        let (order, at) = self.tab_cycle.take().unwrap_or_else(|| {
            let mut order: Vec<Tab> =
                self.tabs_recent.iter().filter(|t| leaf.tabs.contains(t)).cloned().collect();
            order.extend(leaf.tabs.iter().filter(|t| !self.tabs_recent.contains(t)).cloned());
            let at = leaf.tabs.get(leaf.active.0).and_then(|t| order.iter().position(|o| o == t));
            (order, at.unwrap_or(0))
        });
        let at = (at as isize + by).rem_euclid(order.len() as isize) as usize;
        let tab = order[at].clone();
        self.tab_cycle = Some((order, at));
        self.show_tab(tab);
    }

    /// The editor area's keys: what its tab used last (a window's too)
    /// has: a talk table's lines, a table's cells (and which table), else
    /// an area's.
    pub(crate) fn editor_keys(&self) -> (palette_view::Keys, Option<u32>) {
        use palette_view::Keys;
        match self.tabs_recent.first() {
            Some(Tab::TalkTable) => (Keys::Talk, None),
            Some(Tab::Table(id)) => (Keys::Table, Some(*id)),
            // (A tileset's tile list, M4's U20.)
            Some(Tab::Tileset(_)) => (Keys::Tiles, None),
            // (A hak's table of resources, M4's U21.)
            Some(Tab::Hak(_)) => (Keys::Hak, None),
            // (The faction editor's matrix, M4's U22.)
            Some(Tab::Factions) => (Keys::Factions, None),
            _ => (Keys::Area, None),
        }
    }

    /// Next Pane and Previous Pane (F6): the arrow keys given to the next
    /// of the panes shown, round from the last, left to right and then
    /// down: the Left Dock's panel shown (the module tree, at the row they
    /// were at, else its first; or the resource browser's list), the
    /// Outliner under it where the area is in front (its row, else its
    /// first), the editor area (an area's view has them, as after a click
    /// in it), the Right Dock's Palette panel, the Bottom Dock's log.
    pub(crate) fn step_pane(&mut self, ctx: &egui::Context, by: isize) {
        use palette_view::Keys;
        // Each pane's keys are what its tab in front has: the Left Dock's
        // its panel's (the tree's rows, the resource browser's list); the
        // editor area's (the tab used last, a window's too) a talk table's
        // lines or a table's cells, else an area's; the Right Dock's the
        // palette.
        let mut panes = Vec::new();
        // (A conversation's bookmarks, each list a stop of its own: the
        // conversation whose they are. Docked, the one the Outliner lists;
        // in windows, those drawn at the last frame, in their order.)
        let mut marks: Vec<Option<outliner::Owner>> = Vec::new();
        // (Only what is drawn: a folded dock, by the window's width or by
        // the builder, is passed by; its strip's buttons, View's rows and
        // their keys unfold it.)
        if let Some(panel) = self.left_dock_shows() {
            // (Holding the Outliner alone, no module open: its one stop.)
            if panel != Panel::OUTLINER {
                panes.push((panel.keys(), None));
                marks.push(None);
            }
            // (The Outliner under its tabs' panel, before the editor
            // area: left to right, then down. Folded to its header, by its
            // chevron or a short dock, passed by: no rows to take them.)
            if Panel::OUTLINER.available(self) && !self.outliner.folded {
                panes.push((outliner::keys_of(self), None));
                marks.push(outliner::contents(self).and_then(outliner::Contents::owner));
            }
        }
        // (A floating conversation's window's Outliner, its bookmarks: at
        // the window's left, so before its editor and its right pane, left
        // to right, then down, as T14 orders the docks.)
        let in_windows =
            self.outliner.marks_last.iter().filter(|(_, window)| *window).map(|(k, _)| *k);
        for key in in_windows {
            panes.push((Keys::Marks, None));
            marks.push(Some(key));
        }
        // (The editor area's place among them.)
        let middle = panes.len();
        panes.push(self.editor_keys());
        marks.push(None);
        // (Each floating editor's window's other panes after it.)
        // (The Appearance Gallery's Appearance panel among them, M4's
        // U26: F6 there takes the keys from the panes.)
        for p in self.window_bars.iter().filter(|p| **p != Panel::OUTLINER) {
            panes.push((p.keys(), None));
            marks.push(None);
        }
        // (The Right Dock's one stop: its panel in front's, the palette's
        // rows or the Preview's model.)
        if let Some(panel) = self.right_dock_shows() {
            // (In two columns, a stop for each: the Palette's, then the
            // Preview's.)
            match self.right_columns {
                true => panes.extend(self.right_bars.iter().map(|p| (p.keys(), None))),
                false => panes.push((panel.keys(), None)),
            }
        }
        // The Bottom Dock last, below them all, where it is shown: its
        // panel in front's (the log's).
        if !self.settings.hide_log
            && let Some(panel) = shell::bottom_shown(self)
        {
            panes.push((panel.keys(), None));
        }
        // (The Right Dock's and the Bottom Dock's stops have no bookmarks.)
        marks.resize(panes.len(), None);
        let now = panes.iter().zip(&marks).position(|(p, m)| {
            palette_view::keys_are(ctx, p.0)
                && (p.0 != Keys::Marks || *m == self.outliner.marks_keys)
        });
        // (The keys anywhere else, a conversation's lines: as the middle's.)
        let now = now.unwrap_or(middle.min(panes.len() - 1));
        let at = (now as isize + by).rem_euclid(panes.len() as isize) as usize;
        let (next, table) = panes[at];
        palette_view::give_keys(ctx, next);
        // (A tileset's tile list: the tileset's in front, M4's U20.)
        if next == Keys::Tiles
            && let Some(Tab::Tileset(id)) = self.tabs_recent.first()
        {
            tileset_view::take_keys(ctx, *id);
        }
        // (A hak's table: the hak's in front, M4's U21.)
        if next == Keys::Hak
            && let Some(Tab::Hak(id)) = self.tabs_recent.first()
        {
            hak_view::take_keys(ctx, *id);
        }
        // (What has the keyboard's focus lets go of it: a stop that takes
        // it (a panel's first field, Cell's Value, References' button)
        // asks for it again as it is drawn, and the lists' keys work only
        // with none, `tree::keys_free`. A stop left from References'
        // button kept it, and the Outliner's keys did nothing.)
        if let Some(focused) = ctx.memory(|m| m.focused()) {
            ctx.memory_mut(|m| m.surrender_focus(focused));
        }
        // (A talk table's lines: the tab's, M4's U17.)
        if self.has_desktop() {
            let target = match next {
                Keys::Tree | Keys::Outliner | Keys::Palette | Keys::Log => {
                    Some(egui::ViewportId::ROOT)
                }
                _ => self.front_tab().and_then(|t| self.desktop_of(&t)),
            };
            if let Some(id) = target
                && id != ctx.viewport_id()
            {
                ctx.send_viewport_cmd_to(id, egui::ViewportCommand::Focus);
            }
        }
        if next == Keys::Talk
            && let Some(which) =
                self.tabs_recent.first().and_then(|t| talk_view::Which::of(self, t))
        {
            talk_view::take_keys(ctx, which);
        }
        if next == Keys::Marks
            && let Some(key) = marks[at]
        {
            outliner::take_marks(self, ctx, key);
        }
        if let Some(id) = table {
            table_view::take_keys(ctx, id);
            // (At its first cell, where none is selected: the arrows go
            // from a cell.)
            if let Some(doc) = self.tables.iter_mut().find(|d| d.id == id)
                && doc.selected.is_none()
                && !doc.edit.table().is_empty()
            {
                doc.selected = Some((0, 0));
            }
        }
        if next == Keys::Outliner {
            outliner::take_keys(self, ctx);
        }
        if next == Keys::Tree && self.tree_cursor.is_none() {
            self.tree_cursor = Some(tree::first_row());
            self.tree_cursor_moved = true;
        }
        if next == Keys::Palette {
            self.palette.to_first = true;
        }
        // (Tile Properties: its first control takes the focus as it is
        // drawn, `tile_select::panel`.)
        self.tile_props_focus = next == Keys::TileProperties;
        // (Properties: its page shown takes the focus as it is drawn,
        // `properties_panel::panel`.)
        self.props_focus = next == Keys::Properties;
        // (Reference: its filter takes the focus as it is drawn,
        // `script_reference::reference`.)
        self.script_tools.reference_focus = next == Keys::Reference;
        self.script_tools.help_focus = next == Keys::Help;
        // (Compiler, Bookmarks, Search Results: the panel takes it.)
        let lists = [Keys::Compiler, Keys::Bookmarks, Keys::SearchResults];
        self.script_tools.list_focus = lists.contains(&next).then_some(next);
        // (A conversation's panels: their first field takes it.)
        // (And a table's Cell and References, M4's U16.)
        let node = [
            Keys::NodeData,
            Keys::NodeSearch,
            Keys::Conversation,
            Keys::Cell,
            Keys::TableReferences,
            // (And a talk table's String and Talk Table, M4's U17.)
            Keys::TalkString,
            Keys::TalkFile,
            // (And a NUI designer's Components and Bindings, M4's U18.)
            Keys::NuiComponents,
            Keys::NuiBindings,
            // (And its Checks, M4's U19.)
            Keys::NuiChecks,
            // (And Problems and a tileset's Textures, M4's U20.)
            Keys::Problems,
            Keys::Textures,
            // (And a hak's Details, M4's U21.)
            Keys::HakDetails,
            // (And a journal's and the faction editor's panels, M4's U22.)
            Keys::JournalEntry,
            Keys::JournalCategory,
            Keys::FactionPanel,
            Keys::Reaction,
            Keys::Reactions,
        ];
        self.dialog_panel_focus = node.contains(&next).then_some(next);
        // (In two columns, the column the keys go to is the dock's panel.)
        if self.right_columns
            && let Some(p) = self.right_bars.iter().copied().find(|p| p.keys() == next)
        {
            shell::focus_right(self, p);
        }
        // (At the row they were at in the browser's list, else its first.)
        if next == Keys::Browser && self.browser.cursor.is_none() {
            self.browser.go_to(0);
        }
    }

    /// Notes the tab in front of each pane (the middle's, a window's) as
    /// the pane's one used last, each frame; not while Next Tab is going
    /// through the tabs with Ctrl held, which ends when it is let go (the
    /// tab arrived at is then the one used last). One list for every
    /// pane: a pane's order is its tabs' in it ([`Moonglow::step_tab`]).
    fn note_recent_tabs(&mut self, ctx: &egui::Context) {
        if self.tab_cycle.is_some() {
            if ctx.input(|i| i.modifiers.command || i.modifiers.ctrl) {
                return;
            }
            self.tab_cycle = None;
        }
        let fronts: Vec<(Tab, Vec<Tab>)> = (self.dock.iter_leaves())
            .filter_map(|(_, leaf)| {
                Some((leaf.tabs.get(leaf.active.0)?.clone(), leaf.tabs.clone()))
            })
            .collect();
        for (front, tabs) in fronts {
            // (Its pane's first in the list already: nothing changes, and
            // the panes' fronts don't push each other down, frame by
            // frame.)
            if self.tabs_recent.iter().find(|t| tabs.contains(t)) == Some(&front) {
                continue;
            }
            self.tabs_recent.retain(|t| *t != front);
            self.tabs_recent.insert(0, front);
            // (Closed ones go as the list is looked through; not kept
            // without end.)
            self.tabs_recent.truncate(64);
        }
    }

    /// The tab of a number (from 1; 9: its last) of the pane the tab keys
    /// work in ([`Moonglow::tab_pane`]), brought to the front.
    fn number_tab(&mut self, number: usize) {
        let Some(leaf) = self.tab_pane().and_then(|p| self.dock.leaf(p).ok()) else {
            return;
        };
        let tab = if number == 9 { leaf.tabs.last() } else { leaf.tabs.get(number - 1) };
        if let Some(tab) = tab.cloned() {
            self.show_tab(tab);
        }
    }

    /// Brings a tab that is open to the front of its pane, as a click on
    /// it would.
    fn show_tab(&mut self, tab: Tab) {
        if let Some(path) = self.dock.find_tab(&tab) {
            self.restore_window(path.surface);
            let _ = self.dock.set_active_tab(path);
            self.dock.set_focused_node_and_surface(egui_dock::NodePath {
                surface: path.surface,
                node: path.node,
            });
        }
    }

    /// Ctrl and a digit: the middle's tab of that number (9: the last), as
    /// in a browser. Not while text is typed in (the script editor's
    /// numbered bookmarks are Ctrl and a digit there).
    fn tab_number_keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        use egui::Key::{Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9};
        let keys = [Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9];
        let pressed = ctx
            .input_mut(|i| keys.iter().position(|k| i.consume_key(egui::Modifiers::COMMAND, *k)));
        if let Some(i) = pressed {
            self.number_tab(i + 1);
        }
    }

    /// With a module open, the editor area never goes empty: its editor
    /// groups are its panes with tabs (a tab dragged to a side of a group
    /// makes a group, and a group whose last tab goes is gone, the group
    /// beside it taking its room, egui_dock's own), and with the last tab
    /// of the last group closed a pane that says no area is open takes the
    /// whole area, and goes when something opens there. A tool's group left
    /// alone (the Faction Editor split off an area's right, the area and
    /// Module Properties closed) is an editor group as any, and takes the
    /// editor area (GitHub issues 11 and 20's last part, settled by the
    /// editor groups of M3's T9: the boards' editor area holds editors
    /// alone, the placeholder only where it has none).
    pub(crate) fn keep_middle(&mut self) {
        if self.ws.is_none() {
            return;
        }
        let main: Vec<&Tab> = (self.dock.iter_all_tabs())
            .filter(|(p, _)| p.surface.is_main())
            .map(|(_, t)| t)
            .collect();
        let others = main.iter().any(|t| **t != Tab::NoArea);
        let placeholder = main.contains(&&Tab::NoArea);
        if others && placeholder {
            if let Some(path) = self.dock.find_tab(&Tab::NoArea) {
                self.dock.remove_tab(path);
            }
        } else if !others && !placeholder {
            self.dock.main_surface_mut().push_to_first_leaf(Tab::NoArea);
        }
    }

    /// Opens a tab in a window of its own, sized for it and fitted to the
    /// screen, centered over the main pane, each a little below and right
    /// of the last.
    fn open_window(&mut self, tab: Tab) {
        // (Kept from the main window's edges by a window of panes' first
        // size.)
        const WINDOW_MARGIN: f32 = 24.0;
        let screen = self
            .screen
            .unwrap_or(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0)));
        let main = self
            .dock
            .iter_leaves()
            // (The pane that says no area is open is as no pane: windows
            // open where they did with the middle empty.)
            .find(|(p, leaf)| p.surface.is_main() && !leaf.tabs.contains(&Tab::NoArea))
            .map(|(_, leaf)| leaf.rect)
            .filter(|r| r.is_positive())
            .unwrap_or(screen);
        // Below the Top Bar (the main pane's top), never over it.
        let room = egui::Rect::from_min_max(egui::pos2(screen.left(), main.top()), screen.max);
        // Placed clear of a folded dock's strip: a window's resize handles
        // reach past its edges by egui's corner grab
        // (`resize_grab_radius_corner`, 10), and over the strip's buttons
        // (Show the Left Dock) a click would take hold of the window's
        // corner instead (M4's U22 review). Its size is still fitted to
        // the room (the margin takes the strip), narrowed only where it
        // would not fit beside it. (A dock open is the window's to lie
        // over, as it was.)
        const GRAB: f32 = 10.0;
        let mut clear = room;
        if let Some(strip) = self.strips[0] {
            clear.min.x = clear.min.x.max(strip.right() + GRAB + 1.0);
        }
        if let Some(strip) = self.strips[1] {
            clear.max.x = clear.max.x.min(strip.left() - GRAB - 1.0);
        }
        // As wide and tall as one of its kind was last left.
        let left = kept_by_kind(&self.settings.window_sizes, &tab);
        // (One left too small to use, by an older version, is passed over.)
        let left = left
            .filter(|(_, s)| s[0] as f32 >= MIN_REMEMBERED.x && s[1] as f32 >= MIN_REMEMBERED.y);
        // (A Properties form with its own Preview, the game's data read:
        // that much wider, its pane beside the form's 980, M4's U11. A
        // window of the kind left at a size opens so, its pane drawn only
        // where the form keeps its least beside it.)
        // (A conversation's, its Outliner at its left: that much wider,
        // M4's U15, its tree keeping the room it had.)
        let first = match shell::own_preview(self, Some(&tab)) {
            Some(_) => tab.window_size() + egui::vec2(RIGHT_DOCK_LEAST + 1.0, 0.0),
            None if matches!(tab, Tab::Dialog(_)) => {
                tab.window_size() + egui::vec2(shell::WINDOW_LEFT_WIDE + 1.0, 0.0)
            }
            // (A table's, its Cell and References at its right and its
            // columns at its left, M4's U16: that much wider, its grid
            // keeping the room it had.)
            // (A tileset's too, its Preview and Textures at its right and
            // its parts at its left, M4's U20: its list and form keeping
            // the room they had.)
            // (A hak's too, its Preview and Details at its right and its
            // types at its left, M4's U21: its table keeping its room.)
            // (The faction editor's too, its Faction, Reaction and
            // Reactions at its right and its factions at its left, M4's
            // U22: its matrix keeping its room.)
            None if matches!(
                tab,
                Tab::Table(_) | Tab::Nui(_) | Tab::Tileset(_) | Tab::Hak(_) | Tab::Factions
            ) =>
            {
                tab.window_size()
                    + egui::vec2(RIGHT_DOCK_LEAST + 1.0 + shell::WINDOW_LEFT_WIDE + 1.0, 0.0)
            }
            // (A talk table's, its String, References and Talk Table at
            // its right, M4's U17: that much wider, its list keeping the
            // room it had.)
            // (The journal's too, its Entry and Category at its right,
            // M4's U22.)
            None if tab == Tab::TalkTable || tab == Tab::Journal => {
                tab.window_size() + egui::vec2(RIGHT_DOCK_LEAST + 1.0, 0.0)
            }
            None => tab.window_size(),
        };
        let want = left.map_or(first, |(_, s)| egui::vec2(s[0] as f32, s[1] as f32));
        let remembered = left.is_some();
        // Some of the main pane (the area view) shows beside it.
        // (The Options need their width, and aren't worked in beside it.)
        // (An editor that brings its panels into its window, a talk table,
        // a 2DA, a conversation: clipped to the main window, less a margin,
        // not to the room between the docks: it may stand over a dock, as a
        // window dragged there does, and its panes and header keep their
        // room. The coordinator's ruling at M4's U17 review.)
        let panes = matches!(
            tab,
            Tab::Dialog(_)
                | Tab::Table(_)
                | Tab::Nui(_)
                | Tab::Tileset(_)
                | Tab::Hak(_)
                | Tab::Factions
                | Tab::Journal
        ) || tab == Tab::TalkTable;
        let wide = if tab == Tab::Options {
            room.width()
        } else if panes {
            (room.width() - 2.0 * WINDOW_MARGIN).max(420.0).min(room.width())
        } else {
            (main.width() * 0.85).max(420.0).min(room.width())
        };
        let size = if remembered {
            // (As it was left, if the screen still has the room.)
            egui::vec2(want.x.min(room.width()), want.y.min(room.height()))
        } else {
            egui::vec2(want.x.min(wide), want.y.min(room.height() * 0.9))
        };
        let size = egui::vec2(size.x.min(clear.width()), size.y);
        let windows = self
            .dock
            .iter_surfaces()
            .filter(|s| matches!(s, egui_dock::Surface::Window(..)))
            .count();
        let step = 28.0 * (windows % 8) as f32;
        let mut at = main.center() - size / 2.0 + egui::vec2(step, step);
        at.x = at.x.min(clear.right() - size.x).max(clear.left());
        at.y = at.y.min(room.bottom() - size.y).max(room.top());
        self.dock.add_window(vec![tab.clone()]);
        self.put_window(&tab, egui::Rect::from_min_size(at, size));
    }

    /// The bar beside a window's tabs does what its tab does: a double
    /// click maximizes the window and restores it, and a right click
    /// offers that; a button at its right end before the Close does it
    /// too, and shows which the window is (the `maximize` icon, or
    /// `restore`). (egui_dock gives the bar nothing; a builder looked for
    /// them there, as on any window's title.) The window is still dragged
    /// by it. And each window's resize grip, in its bottom right corner
    /// (the Floating board's `.fw-grip`), where it is not folded.
    fn window_bars(&mut self, ui: &mut egui::Ui) {
        let buttons = std::mem::take(&mut self.tab_buttons);
        let mut toggle = None;
        let mut pop_in = None;
        let mut minimize = None;
        let mut grips: Vec<(egui::LayerId, egui::Rect)> = Vec::new();
        for (path, leaf) in self.dock.iter_leaves() {
            let Some(tab) = leaf.tabs.get(leaf.active.0).or(leaf.tabs.first()) else { continue };
            if path.surface.is_main() {
                continue;
            }
            let own: Vec<_> = buttons.iter().filter(|(t, ..)| leaf.tabs.contains(t)).collect();
            let Some(layer) = own.first().map(|b| b.2) else { continue };
            if !leaf.collapsed {
                grips.push((layer, leaf.rect));
            }
            // Maximize beside the Close at the bar's right end (the
            // board's `.tools`), both 22 points square.
            let side = mg_uikit::metrics::ICON_BUTTON;
            let row = leaf.rect.top()..=leaf.viewport.top();
            let at = egui::Rect::from_min_size(
                egui::pos2(
                    leaf.rect.right() - tabs::WINDOW_BAR_END,
                    (leaf.rect.top() + leaf.viewport.top()) / 2.0 - side / 2.0,
                ),
                egui::vec2(side, side),
            );
            if leaf.collapsed {
                continue;
            }
            // Minimize before Maximize, Pop In (a creature's properties)
            // before Minimize.
            let min_at = egui::Rect::from_min_size(
                egui::pos2(at.left() - tabs::WINDOW_BUTTON_GAP - side, at.top()),
                egui::vec2(side, side),
            );
            let is_instance = matches!(tab, Tab::Instance { .. } | Tab::Instances { .. });
            let pop_at = is_instance.then(|| {
                egui::Rect::from_min_size(
                    egui::pos2(min_at.left() - tabs::WINDOW_BUTTON_GAP - side, at.top()),
                    egui::vec2(side, side),
                )
            });
            let end_left = pop_at.map_or(min_at.left(), |r| r.left());
            // From the last tab to Pop In / Minimize (none where the tabs
            // fill the bar: the buttons are there all the same).
            let left = own.iter().map(|b| b.1.right()).fold(leaf.rect.left(), f32::max) + 2.0;
            let bar = egui::Rect::from_x_y_ranges(left.min(end_left)..=end_left, row);
            let response = bar.is_positive().then(|| {
                let id = egui::Id::unique(("window-bar", path.surface.0, path.node.0));
                let builder = egui::UiBuilder::new().layer_id(layer).max_rect(bar);
                ui.scope_builder(builder, |ui| {
                    // (Not cut to the editor area: a window's bar lies over
                    // the docks too, a maximized one's over both. Cut so,
                    // its double click did nothing over the Left and Right
                    // Docks.)
                    ui.set_clip_rect(bar);
                    // (Not a stop of Tab: Maximize is the keyboard's.)
                    ui.interact(bar, id, egui::Sense::CLICK)
                })
                .inner
            });
            if response.as_ref().is_some_and(egui::Response::double_clicked) {
                toggle = Some(tab.clone());
            }
            if let Some(pop_at) = pop_at {
                let pop_btn = mg_uikit::IconButton::new(icons::POP_IN, "Pop In")
                    .icon_only(true)
                    .on_title_bar();
                let popped = ui
                    .scope_builder(egui::UiBuilder::new().layer_id(layer).max_rect(pop_at), |ui| {
                        ui.set_clip_rect(pop_at.expand(1.0));
                        ui.put(pop_at, pop_btn)
                            .on_hover_text("Put these properties back in the Properties panel")
                            .clicked()
                    })
                    .inner;
                if popped {
                    pop_in = Some(tab.clone());
                }
            }
            let min_btn = mg_uikit::IconButton::new(icons::MINIMIZE, "Minimize")
                .icon_only(true)
                .on_title_bar();
            let minimized = ui
                .scope_builder(egui::UiBuilder::new().layer_id(layer).max_rect(min_at), |ui| {
                    ui.set_clip_rect(min_at.expand(1.0));
                    ui.put(min_at, min_btn).on_hover_text(tabs::MINIMIZE_TIP).clicked()
                })
                .inner;
            if minimized {
                minimize = Some(tab.clone());
            }
            let maximized = self.windows_maximized(&leaf.tabs);
            let label = if maximized { "Restore" } else { "Maximize" };
            let tip = if maximized {
                "Put the window back where it was, or double-click the bar"
            } else {
                "Fill the main window, or double-click the bar"
            };
            // (Registered after the bar: it takes its clicks.)
            let icon = if maximized { icons::RESTORE } else { icons::MAXIMIZE };
            let button = mg_uikit::IconButton::new(icon, label).icon_only(true).on_title_bar();
            let pressed = ui
                .scope_builder(egui::UiBuilder::new().layer_id(layer).max_rect(at), |ui| {
                    // (Its window's own layer, over the main window: not
                    // cut to the main window's panels, which hid it where
                    // a window's bar lay over the Top Bar.)
                    ui.set_clip_rect(at.expand(1.0));
                    ui.put(at, button).on_hover_text(tip).clicked()
                })
                .inner;
            if pressed {
                toggle = Some(tab.clone());
            }
            if let Some(response) = &response {
                mg_uikit::context_menu(response, |ui| {
                    if is_instance && ui.button("Pop In").clicked() {
                        pop_in = Some(tab.clone());
                        ui.close();
                    }
                    if ui.button("Minimize").clicked() {
                        minimize = Some(tab.clone());
                        ui.close();
                    }
                    if ui.button(label).clicked() {
                        toggle = Some(tab.clone());
                        ui.close();
                    }
                });
            }
        }
        // The grips, one a window (its panes' union: a window split in
        // two has one corner), framed by the window's stroke.
        let mut windows: Vec<(egui::LayerId, egui::Rect)> = Vec::new();
        for (layer, rect) in grips {
            match windows.iter_mut().find(|(l, _)| *l == layer) {
                Some((_, r)) => *r = r.union(rect),
                None => windows.push((layer, rect)),
            }
        }
        for (layer, panes) in windows {
            let window = panes.expand(self.window_frame);
            // (Lit where egui resizes it by the corner, no further.)
            let hot = mg_uikit::window::resize_grip_hot(ui.ctx(), window, layer);
            mg_uikit::paint_resize_grip(&ui.ctx().layer_painter(layer), window, hot);
        }
        if let Some(tab) = pop_in {
            self.actions.push(Action::PopInProperties(tab));
        }
        if let Some(tab) = toggle {
            self.actions.push(Action::ToggleMaximize(tab));
        }
        if let Some(tab) = minimize {
            self.actions.push(Action::MinimizeWindow(tab, true));
        }
    }

    /// The windows minimized to the Status Bar, in the dock's order.
    pub(crate) fn minimized_surfaces(&self) -> Vec<egui_dock::SurfaceIndex> {
        (self.dock.iter_surfaces_indexed())
            .filter_map(|(i, s)| match s {
                egui_dock::Surface::Window(_, state) if state.hidden() => Some(i),
                _ => None,
            })
            .collect()
    }

    /// Whether the window `surface` is minimized to the Status Bar.
    pub(crate) fn window_minimized(&self, surface: egui_dock::SurfaceIndex) -> bool {
        !surface.is_main() && self.minimized_surfaces().contains(&surface)
    }

    /// The tab in front of each window minimized to the Status Bar (its
    /// first pane's), in the dock's order: what each chip shows.
    pub fn minimized_windows(&self) -> Vec<Tab> {
        self.minimized_window_tabs().into_iter().map(|(front, _)| front).collect()
    }

    /// Each minimized window's tab in front and all its tabs (its panes' in
    /// order), in the dock's order: the Status Bar's chips.
    pub(crate) fn minimized_window_tabs(&self) -> Vec<(Tab, Vec<Tab>)> {
        (self.minimized_surfaces().into_iter())
            .filter_map(|s| {
                let mut leaves = self.dock.iter_leaves().filter(|(p, _)| p.surface == s);
                let (_, first) = leaves.next()?;
                let front = first.tabs.get(first.active.0).or(first.tabs.first())?.clone();
                let mut tabs = first.tabs.clone();
                tabs.extend(leaves.flat_map(|(_, l)| l.tabs.iter().cloned()));
                Some((front, tabs))
            })
            .collect()
    }

    /// Minimize: the window `surface` hidden, its chip in the Status Bar;
    /// the keys, where it had them, to the middle.
    pub(crate) fn minimize_window(&mut self, surface: egui_dock::SurfaceIndex) {
        let Some(state) = self.dock.get_window_state_mut(surface) else { return };
        state.set_hidden(true);
        if self.dock.focused_leaf().is_some_and(|p| p.surface == surface)
            && let Some(middle) = self.middle_pane()
        {
            self.dock.set_focused_node_and_surface(middle);
        }
    }

    /// The window `surface` shown again where it was, in front, with the
    /// keys (its chip's click, a resource of it opened again).
    pub(crate) fn restore_window(&mut self, surface: egui_dock::SurfaceIndex) {
        if let Some(id) = desktop::host(&self.dock, surface) {
            self.desktop.focus = Some(id);
            return;
        }
        let Some(state) = self.dock.get_window_state_mut(surface) else { return };
        if !state.hidden() {
            return;
        }
        state.set_hidden(false);
        let first = self.dock.iter_leaves().find(|(p, _)| p.surface == surface).map(|(p, _)| p);
        if let Some(path) = first {
            self.dock.set_focused_node_and_surface(path);
        }
    }

    /// Whether the window of these tabs (one of its panes') is maximized:
    /// it is known by its first tab.
    fn windows_maximized(&self, tabs: &[Tab]) -> bool {
        let Some(path) = tabs.first().and_then(|t| self.dock.find_tab(t)) else { return false };
        self.surface_maximized(path.surface)
    }

    /// Whether floating `surface` is maximized (known by its first leaf tab).
    /// Not while the dock's tabs are drawn, the dock being empty then:
    /// [`Moonglow::window_tabs`].
    pub(crate) fn surface_maximized(&self, surface: egui_dock::SurfaceIndex) -> bool {
        !surface.is_main()
            && (self.dock.iter_leaves())
                .find(|(p, _)| p.surface == surface)
                .and_then(|(_, leaf)| leaf.tabs.first())
                .is_some_and(|first| self.maximized.contains_key(first))
    }

    /// Where each window is: its first tab, and the room its panes take.
    /// (egui_dock doesn't say where a window is; its panes do.)
    fn window_panes(&self) -> Vec<(Tab, egui::Rect)> {
        let mut out: Vec<(egui_dock::SurfaceIndex, Tab, egui::Rect)> = Vec::new();
        for (path, leaf) in self.dock.iter_leaves() {
            let Some(tab) = leaf.tabs.first() else { continue };
            if path.surface.is_main()
                || self.desktop_of(tab).is_some()
                || !leaf.rect.is_positive()
                || !leaf.rect.is_finite()
            {
                continue;
            }
            match out.iter_mut().find(|(s, ..)| *s == path.surface) {
                Some((_, _, rect)) => *rect = rect.union(leaf.rect),
                None => out.push((path.surface, tab.clone(), leaf.rect)),
            }
        }
        out.into_iter().map(|(_, tab, rect)| (tab, rect)).collect()
    }

    /// Each frame: where each window is now, from where it was put and
    /// how its panes have moved and grown since; and its size, by the kind
    /// of its first tab, for the next of the kind to open at (not a
    /// maximized one's).
    fn remember_window_sizes(&mut self) -> bool {
        let mut again = Vec::new();
        // A maximized window stays so as Moonglow's window is resized:
        // put over the room again where it changed.
        if let Some(room) = self.maximize_room() {
            let moved = |put: egui::Rect| {
                (put.min - room.min).length() > 0.5 || (put.max - room.max).length() > 0.5
            };
            for tab in self.maximized.keys() {
                if self.windows.get(tab).is_some_and(|w| moved(w.put)) {
                    again.push((tab.clone(), room));
                }
            }
        }
        // The windows with a pane folded (the arrow at their bar's left).
        let folded: Vec<Tab> = self
            .dock
            .iter_leaves()
            .filter(|(p, leaf)| !p.surface.is_main() && leaf.collapsed)
            .flat_map(|(_, leaf)| leaf.tabs.iter().cloned())
            .collect();
        for (tab, panes) in self.window_panes() {
            // A window Moonglow didn't open (a tab dragged out of a pane,
            // the main pane's too, into a window of its own: egui_dock's)
            // is followed from where it is, its panes inside its frame (a
            // builder's report: without, Maximize did nothing on it).
            let frame = self.window_frame;
            let track = self.windows.entry(tab.clone()).or_insert_with(|| {
                let put = panes.expand(frame);
                WindowTrack { put, seen: Some(panes), first: Some(panes), now: put, aim: None }
            });
            // (Once it has settled there: a window is a frame or two in
            // getting where it was put.)
            let settled = track.seen.replace(panes) == Some(panes);
            let first = match track.first {
                Some(first) => first,
                None if settled => {
                    // Put back where it was, it may land beside it (held
                    // inside the screen at the size it still had): put
                    // there again, once, now that it is small.
                    if let Some(aim) = track.aim.take()
                        && (aim - panes.min).length() > 0.5
                    {
                        again.push((tab, track.put));
                        continue;
                    }
                    *track.first.insert(panes)
                }
                None => continue,
            };
            track.now = egui::Rect::from_min_size(
                track.put.min + (panes.min - first.min),
                track.put.size() + (panes.size() - first.size()),
            );
            if self.maximized.contains_key(&tab) || panes == first {
                continue;
            }
            // (Not a window folded to its bar, nor one squeezed to nothing:
            // the next of its kind opened as small, as if it had folded.)
            let small =
                track.now.width() < MIN_REMEMBERED.x || track.now.height() < MIN_REMEMBERED.y;
            if folded.contains(&tab) || small {
                continue;
            }
            let size = [track.now.width().round() as u32, track.now.height().round() as u32];
            let kind = tab.kind();
            match self.settings.window_sizes.iter_mut().find(|(k, _)| k == kind) {
                Some((_, s)) => *s = size,
                None => self.settings.window_sizes.push((kind.to_string(), size)),
            }
        }
        let put = !again.is_empty();
        for (tab, rect) in again {
            self.put_window(&tab, rect);
        }
        // (Closed windows are forgotten.)
        let dock = &self.dock;
        self.maximized.retain(|t, _| dock.find_tab(t).is_some());
        self.windows.retain(|t, _| dock.find_tab(t).is_some());
        put
    }

    /// Puts a tab's window at `rect` (position and size), and follows it
    /// from there.
    fn put_window(&mut self, tab: &Tab, rect: egui::Rect) {
        let Some(path) = self.dock.find_tab(tab) else { return };
        let Some(state) = self.dock.get_window_state_mut(path.surface) else { return };
        state.set_position(rect.min).set_size(rect.size());
        trace::note(format!("  window of {tab:?} put at {rect:?}"));
        self.windows.insert(
            tab.clone(),
            WindowTrack { put: rect, seen: None, first: None, now: rect, aim: None },
        );
    }

    /// The room a maximized window takes: the whole of Moonglow's window
    /// under its Top Bar, over the module tree, the palettes and
    /// the log as well as the panes (a builder: Maximize "doesn't make it
    /// fill the screen").
    fn maximize_room(&self) -> Option<egui::Rect> {
        match (self.dock_rect, self.screen) {
            (Some(dock), Some(screen)) => {
                Some(egui::Rect::from_min_max(egui::pos2(screen.left(), dock.top()), screen.max))
            }
            (dock, screen) => dock.or(screen),
        }
    }

    /// [`Action::ToggleMaximize`]: the tab's window over the whole of
    /// [`Moonglow::maximize_room`], or back where it was.
    fn toggle_maximize(&mut self, tab: &Tab) {
        // (The window is followed by its first tab.)
        let Some(path) = self.dock.find_tab(tab) else { return };
        if path.surface.is_main() {
            return;
        }
        let first = self
            .dock
            .iter_leaves()
            .find(|(p, _)| p.surface == path.surface)
            .and_then(|(_, leaf)| leaf.tabs.first().cloned());
        let Some(tab) = first else { return };
        if let Some((was, corner)) = self.maximized.remove(&tab) {
            self.put_window(&tab, was);
            if let Some(track) = self.windows.get_mut(&tab) {
                track.aim = Some(corner);
            }
        } else if let (Some(room), Some(track)) = (self.maximize_room(), self.windows.get(&tab)) {
            let corner = track.seen.map_or(track.now.min, |r| r.min);
            self.maximized.insert(tab.clone(), (track.now, corner));
            self.put_window(&tab, room);
        }
    }

    fn shortcuts(&mut self, ui: &mut egui::Ui) {
        // The keys as Options › Keyboard last set them.
        // (And the open project's commands' own keys, as they read: a
        // project opened, or its file changed, takes the keys anew.)
        let empty: &[mg_module::project_file::ProjectCommand] = &[];
        let project = self
            .ws
            .as_ref()
            .filter(|ws| {
                ws.module
                    .location
                    .as_ref()
                    .and_then(mg_module::project_file::ProjectFile::root_of)
                    .is_some()
            })
            .map_or(empty, |ws| ws.module.project_file.commands.as_slice());
        let project_changed = self.project_keys_from.len() != project.len()
            || self
                .project_keys_from
                .iter()
                .zip(project)
                .any(|((n, k), c)| n != &c.name || k != &c.key);
        if std::mem::take(&mut self.keymap_stale)
            || self.keymap_from != self.settings.key_bindings
            || project_changed
        {
            let commands = self.plugin_commands_cached();
            self.keymap = keys::Keymap::new(&self.settings.key_bindings);
            plugins::register_keys(&mut self.keymap, &commands);
            project_commands::register_keys(&mut self.keymap, project);
            self.keymap_from = self.settings.key_bindings.clone();
            self.project_keys_from =
                project.iter().map(|c| (c.name.clone(), c.key.clone())).collect();
        }
        // (Find's keys, for the search fields.)
        self.keymap.share_find(ui.ctx());
        // Options › Keyboard takes the next key itself. (While Quick Open's
        // field has the keys, it is a text field as any: the keys that type
        // are its, and the window's keys with Ctrl or a function key still
        // run their commands, which close it: `commands::keys_pressed`.)
        if self.options.as_ref().is_some_and(|o| o.recording.is_some()) {
            return;
        }
        let title = self.menu_title(ui.ctx());
        commands::keys_pressed(self, ui, title.is_some());
        if let Some(tab) = title {
            self.focused_tab_menu(ui.ctx(), tab);
        }
    }

    /// The log's lines (in the Bottom Dock, under its tab bar:
    /// `shell::bottom_dock`).
    pub(crate) fn log_ui(&mut self, ui: &mut egui::Ui) {
        use palette_view::Keys;
        let pane = ui.max_rect();
        // The keys (from a click in it, or Next Pane, F6) scroll it: a
        // line at a time, a page, to its ends; Escape hands them back.
        let mut scroll = 0.0;
        if palette_view::keys_are(ui.ctx(), Keys::Log) && !ui.ctx().egui_wants_keyboard_input() {
            use egui::Key;
            // (A line as tall as the last drawn.)
            let drawn = self.log.rows.iter().rev().find(|h| **h > 0.0).copied();
            let line = drawn.unwrap_or_else(|| {
                ui.text_style_height(&egui::TextStyle::Monospace) + ui.spacing().item_spacing.y
            });
            let page = (pane.height() - line).max(line);
            let steps = [
                (Key::ArrowDown, -line),
                (Key::ArrowUp, line),
                (Key::PageDown, -page),
                (Key::PageUp, page),
                (Key::End, -1e9),
                (Key::Home, 1e9),
            ];
            scroll = ui.input_mut(|i| {
                steps
                    .into_iter()
                    .filter(|(k, _)| i.consume_key(egui::Modifiers::NONE, *k))
                    .map(|s| s.1)
                    .sum()
            });
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
                palette_view::give_keys(ui.ctx(), Keys::Area);
            }
        }
        // (A click anywhere in it: on a line, between them, on a button;
        // not one on a window or a popup over it, which is theirs.)
        let origin = ui.input(|i| i.pointer.primary_pressed().then(|| i.pointer.press_origin()));
        let ours = ui.layer_id();
        let clicked_in = origin
            .flatten()
            .is_some_and(|p| pane.contains(p) && ui.ctx().layer_id_at(p).is_none_or(|l| l == ours));
        // No minimum of its own (egui's is 64 points), so the panel decides.
        let shown = egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .min_scrolled_height(0.0)
            .show(ui, |ui| {
                if scroll != 0.0 {
                    // (At once, as a list's cursor moves.)
                    let now = egui::style::ScrollAnimation::none();
                    ui.scroll_with_delta_animation(egui::vec2(0.0, scroll), now);
                }
                let mut clicked = None;
                let mut folded = None;
                let mut fix_all = None;
                // (Fix All beside the first fix of a check with several
                // to make.)
                let mut firsts: Vec<(usize, String, usize)> = Vec::new();
                let mut by_check: HashMap<&str, usize> = HashMap::new();
                for o in self.log.fixes.iter().filter(|o| !o.made && o.fix.asks.is_none()) {
                    if let Some(&idx) = by_check.get(o.check.as_str()) {
                        firsts[idx].2 += 1;
                    } else {
                        let idx = firsts.len();
                        by_check.insert(o.check.as_str(), idx);
                        firsts.push((o.line, o.check.clone(), 1));
                    }
                }
                // Only the lines in sight are laid out (a Verify of a large
                // module says thousands): the others take the room they
                // took when last drawn, or a line's if never, together.
                // (The heights stay when the width changes: those in sight
                // are measured again as they are drawn, and starting over
                // made the scroll bar come and go, each frame the width.)
                let width = ui.available_width();
                let mut heights = std::mem::take(&mut self.log.rows);
                heights.resize(self.log.entries.len(), 0.0);
                // (A line never drawn: as tall as the last one drawn, which
                // a line of one row is; its room is then right when it is
                // drawn, and the list doesn't move.)
                let line =
                    (heights.iter().rev().find(|h| **h > 0.0).copied()).unwrap_or_else(|| {
                        ui.text_style_height(&egui::TextStyle::Monospace)
                            + ui.spacing().item_spacing.y
                    });
                let mut skipped = 0.0;
                for (i, (level, _)) in self.log.entries.iter().enumerate() {
                    let known = if heights[i] > 0.0 { heights[i] } else { line };
                    let top = ui.cursor().top() + skipped;
                    let room = egui::Rect::from_min_size(
                        egui::pos2(ui.cursor().left(), top),
                        egui::vec2(width, known),
                    );
                    if !ui.is_rect_visible(room) {
                        skipped += known;
                        continue;
                    }
                    if skipped > 0.0 {
                        ui.add_space(std::mem::take(&mut skipped));
                    }
                    let before = ui.cursor().top();
                    // (When it was said, before it: the Compiler tab's way.)
                    let text = self.log.shown(i);
                    let text = egui::RichText::new(text).color(level.color(ui)).monospace();
                    // A finding's fix: a button beside it, made when
                    // clicked (Verify Module).
                    let Some(offer) = self.log.fix_at(i) else {
                        // Details under a fold: a button beside the line
                        // opens it, and they follow, indented.
                        match self.log.details.get(&i) {
                            Some(lines) => {
                                let open = self.log.unfolded.contains(&i);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(text);
                                    let button =
                                        ui.add(egui::Button::new("Details").small().selected(open));
                                    let hint = match open {
                                        true => "Hides the details of this message",
                                        false => "Shows the details of this message",
                                    };
                                    if button.on_hover_text(hint).clicked() {
                                        folded = Some(i);
                                    }
                                });
                                if open {
                                    ui.indent(("log-details", i), |ui| {
                                        for l in lines {
                                            let l = egui::RichText::new(l).monospace();
                                            ui.label(l.color(level.color(ui)));
                                        }
                                    });
                                }
                            }
                            None => _ = ui.label(text),
                        }
                        heights[i] = ui.cursor().top() - before;
                        continue;
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(text);
                        if offer.made {
                            let fixed = mg_uikit::IconButton::new(mg_uikit::Icon::Check, "Fixed");
                            ui.add_enabled(false, fixed.small())
                                .on_disabled_hover_text(&offer.fix.label);
                            return;
                        }
                        let button = ui.add(egui::Button::new(&offer.fix.label).small());
                        let resources: Vec<String> =
                            offer.fix.resources().iter().map(ToString::to_string).collect();
                        let hint = match &offer.fix.asks {
                            Some(a) => format!("Runs the plugin's command {} on it", a.command),
                            None => format!("Changes {} (one step to undo)", resources.join(", ")),
                        };
                        if button.on_hover_text(hint).clicked() {
                            clicked = Some(i);
                        }
                        if let Some((_, check, n)) =
                            firsts.iter().find(|(l, _, n)| *l == i && *n > 1)
                        {
                            let all = ui
                                .add(egui::Button::new(format!("Fix All ({n})")).small())
                                .on_hover_text(format!(
                                    "Apply all available {check} fixes in one Undo step"
                                ));
                            if all.clicked() {
                                fix_all = Some(check.clone());
                            }
                        }
                    });
                    heights[i] = ui.cursor().top() - before;
                }
                if skipped > 0.0 {
                    ui.add_space(skipped);
                }
                self.log.rows = heights;
                if let Some(line) = folded {
                    self.log.toggle_fold(line);
                }
                if let Some(check) = fix_all {
                    self.actions.push(Action::ApplyFixesOf(check));
                }
                if let Some(line) = clicked {
                    self.actions.push(Action::ApplyFix(line));
                }
            });
        if clicked_in {
            palette_view::give_keys(ui.ctx(), Keys::Log);
        }
        palette_view::keys_outline(ui, shown.inner_rect, Keys::Log);
    }

    /// Copy Log: the whole log to the clipboard, each line with its time.
    pub(crate) fn copy_log(&mut self, ctx: &egui::Context) {
        ctx.copy_text(self.log.text());
    }

    /// Save Log…: the whole log into a text file, where the builder says.
    pub(crate) fn save_log(&mut self) {
        let dir = self.module_path().and_then(|p| p.parent().map(|d| d.to_path_buf()));
        let suggested = dir.map(|d| d.join("moonglow-log.txt"));
        let Some(path) = self.dialogs.save_file(FileKind::Log, suggested.as_deref()) else {
            return;
        };
        match mg_module::write_replacing(&path, self.log.text().as_bytes()) {
            Ok(()) => self.log.info(format!("Saved the log to {}", path.display())),
            Err(e) => self.log.error(format!("Could not write {}: {e}", path.display())),
        }
    }

    /// Opens a module: the workspace, and the game data with the module's
    /// haks and the module layered in.
    pub fn open_module(&mut self, path: &std::path::Path) {
        match Module::open(path) {
            Ok(m) => {
                match &m.project {
                    Some(p) => self.log.info(format!(
                        "Opened nasher project {}, target {} ({} resources)",
                        p.root().display(),
                        p.target,
                        m.len()
                    )),
                    None => {
                        self.log.info(format!("Opened {} ({} resources)", path.display(), m.len()))
                    }
                }
                let remembered = m.location.as_ref().map(|l| l.path().to_path_buf());
                let on_open = m.project_file.on_open.clone();
                self.use_module(m);
                // (The project's `[commands] on_open`: once the opening is
                // done, `project_commands::on_open_frame`.)
                self.project_commands.on_open = on_open;
                self.take_project_warnings();
                self.log_project_file(false, false);
                let path = remembered.as_deref().unwrap_or(path);
                self.settings.remember(path);
                // The area opened last in it, if it still has it; else the
                // first the module tree lists (remembered from then on).
                let last =
                    self.settings.last_area(path).and_then(|a| a.parse::<mg_core::ResRef>().ok());
                let by_name = self.settings.area_names;
                // (Not when the tabs it had open are opened again.)
                let reopened = self.read_open_tabs();
                if let Some(ws) =
                    self.ws.as_ref().filter(|_| !self.settings.no_last_area && !reopened)
                {
                    let has = |area: &mg_core::ResRef| {
                        ws.module.contains(&ResKey::new(*area, ResType::ARE))
                    };
                    let first = || {
                        let mut areas =
                            mg_module::areas::list_in(&ws.module, text::game_codepage());
                        if by_name {
                            areas.sort_by_cached_key(|a| {
                                let named = !a.name.trim().is_empty();
                                let shown =
                                    if named { a.name.clone() } else { a.resref.to_string() };
                                (shown.to_lowercase(), a.resref)
                            });
                        }
                        areas.first().map(|a| a.resref)
                    };
                    if let Some(area) = last.filter(has).or_else(first) {
                        self.actions.push(Action::OpenTab(Tab::Area(area)));
                    }
                }
            }
            Err(e) => self.log.error(format!("Could not open {}: {e}", path.display())),
        }
    }

    /// Makes a module the open one, with its haks and itself layered into
    /// the game data.
    #[doc(hidden)]
    pub fn use_module(&mut self, m: Module) {
        // (The side editors open now stay open with their documents: a
        // hak is no module's, and one opened with the module, in the same
        // frame, was let go with the last one's tabs.)
        let side: Vec<Tab> = (self.dock.iter_all_tabs())
            .filter(|(_, t)| side_doc::is_side(t) && self.side_doc(t).is_some())
            .map(|(_, t)| t.clone())
            .collect();
        self.close_keeping(&side);
        trace::note(format!(
            "use module: {} resources, haks {:?}; game data {}, shared by {} other(s); install {}",
            m.len(),
            m.haks().unwrap_or_default(),
            if self.game.is_some() { "loaded" } else { "none" },
            self.game.as_ref().map_or(0, |g| Arc::strong_count(g) - 1),
            if self.install.is_some() { "known" } else { "none" },
        ));
        // (The last module's NWSync content forgotten, a Sync of it called
        // off, whether the layers are made now or once the game data is
        // free: `layer_open_module` replaces only what was mounted.)
        self.nwsync_content.module_closed();
        // (Something still reading the game data: the haks are layered
        // once it is free, and the log says so meanwhile.)
        if self.game_free_for(|w| w.layers = true)
            && let (Some(game), Some(gi)) = (exclusive(&mut self.game), &self.install)
        {
            self.nwsync_content.mounted = stack_module(&m, game, gi, &mut self.log);
            game.invalidate();
            text::set_game_codepage(Some(game.codepage()));
            self.haks_layered = m.haks().unwrap_or_default();
            // (The textures drawn are read again from these haks: the last
            // module's were forgotten as it closed, before its layers went.)
            self.forget_drawn_textures();
        }
        let mut m = m;
        self.restore_locks(&mut m);
        self.let_go_of_module_job();
        self.ws = Some(Workspace::new(m));
        // (The last module's tags, and the bytes they were read from, let go.)
        self.tag_cache = Default::default();
        // (The project's plugins first: those allowed act on its opening.)
        self.load_project_plugins();
        self.plugins_module_opened();
        self.outside.forget_module();
        self.area_names = Default::default();
        self.area_contents.clear();
        self.dock = DockState::new(vec![Tab::ModuleProperties]);
        // (The Right Dock as the settings keep it for the editor in front,
        // as each module opens: the owner's ruling of 2026-11-15, the area
        // remembering its tab; the run's choices go.)
        self.right_panel = None;
        self.right_fronts.clear();
        // (The side editors kept by `close_keeping`: their tabs.)
        for tab in side {
            if self.side_doc(&tab).is_some() {
                self.dock.main_surface_mut().push_to_first_leaf(tab);
            }
        }
        self.side_docs_follow_tabs();
        // On the area's tiles, what a new module needs first; or on the
        // palette shown last, where one was chosen.
        if self.settings.palette_type.is_none() {
            self.palette.tiles = true;
        }
        self.custom_tlk = None;
        self.load_custom_tlk();
        self.load_order_changed();
    }

    /// The game data's layers changed: the browser and the read-only
    /// viewers show them anew.
    fn load_order_changed(&mut self) {
        self.load_order += 1;
        // (The haks' places for plugins, a hak written or moved, found anew.)
        *self.hak_places.borrow_mut() = None;
        self.nui_assets.invalidate();
        self.browser.stale = true;
        self.browser.table_views.clear();
        self.browser.pictures.clear();
        self.viewed.clear();
        // (A hak's being edited, the load order its models are drawn
        // from: made again from the new one.)
        for doc in &mut self.haks {
            doc.resources = None;
        }
    }

    /// Cancels any pending plugin or import command held for a Protected
    /// Area prompt, rolling back written haks cleanly.
    pub(crate) fn cancel_pending_protected(&mut self) {
        self.cancel_pending_plugin_apply();
        self.pending_import = None;
    }

    /// Reads the module's custom talk table again (after it was saved).
    pub(crate) fn reload_custom_tlk(&mut self) {
        self.custom_tlk = None;
        self.load_custom_tlk();
    }

    /// Loads the module's custom talk table (from its haks, the module or
    /// the user's `tlk/` folder, as the game looks) when the module names
    /// another one than is loaded.
    fn load_custom_tlk(&mut self) {
        if self.ws.is_none() || !self.game_free_for(|w| w.tlk = true) {
            return;
        }
        let (Some(ws), Some(game)) = (&self.ws, exclusive(&mut self.game)) else { return };
        let name = ws.module.custom_tlk().ok().flatten().filter(|n| !n.trim().is_empty());
        if name == self.custom_tlk {
            return;
        }
        self.custom_tlk = name.clone();
        // (Blueprints' names kept by the editors, and what Advanced Search
        // found, may come from it.)
        self.palette.kept = Default::default();
        self.search_kept = Default::default();
        // (And the names the tree and the tabs list areas and blueprints
        // by: kept by the resource's bytes alone, they showed the talk
        // table's old lines until the module was opened again.)
        self.area_names = Default::default();
        self.area_contents.clear();
        let Some(name) = name else {
            game.set_custom_tlk(None);
            self.tlk_generation += 1;
            return;
        };
        let dirs = self.install.as_ref().map(|i| i.tlk_dirs()).unwrap_or_default();
        // (A nasher project's own, kept as JSON, before the tlk folder's:
        // found as `mg` finds it.)
        use mg_module::talk::Custom;
        let found =
            mg_module::talk::of_module(&ws.module, &game.resman, &dirs, Some(game.language));
        let file = match &found {
            Custom::Found { found, .. } => found.source.file(),
            _ => None,
        };
        let stamp = file.and_then(|path| {
            let t = std::fs::metadata(path).and_then(|m| m.modified()).ok()?;
            Some((path.to_path_buf(), t))
        });
        self.tlk_stamp = stamp;
        let (found, tlk) = found.read();
        let loaded = tlk.is_some();
        game.set_custom_tlk(tlk);
        // (Said as `mg` says it, with a capital.)
        let problem = found.problem().map(|p| format!("C{}", p.strip_prefix('c').unwrap_or(&p)));
        match (&found, problem) {
            _ if loaded => self.log.info(format!("Custom talk table {name} loaded")),
            (Custom::NotFound { .. }, Some(p)) => self.log.warn(p),
            (_, Some(p)) => self.log.error(p),
            (_, None) => {}
        }
        game.invalidate();
        text::set_game_codepage(Some(game.codepage()));
        // (And what is kept of the game's names: the palette's Find, the
        // base items' names. A line renamed and saved was found by its old
        // name until the haks changed.)
        self.tlk_generation += 1;
    }

    /// What names read from the game data are kept for: the load order and
    /// the custom talk table read.
    pub(crate) fn game_names(&self) -> (u64, u64) {
        (self.load_order, self.tlk_generation)
    }

    /// What the module uses of its haks, worked out as a job and shown
    /// above the conflict report: each hak's line and every hak's, as
    /// `mg haks --usage` says them.
    pub(crate) fn hak_usage_job(&mut self) {
        let Some(install) = self.install.clone() else { return };
        let work = move |c: &jobs::Context| -> Result<String, String> {
            let started = std::time::Instant::now();
            let haks = c.module.haks().map_err(|e| e.to_string())?;
            let report = mg_module::haks::hak_report(&install, &haks).map_err(|e| e.to_string())?;
            let walked = mg_preview::usage::hak_usage(&install, &c.module, &report)?;
            let (used, reached) = (&walked.haks, walked.reached);
            let mut text = String::from("What the module uses (in the game a player has):\n");
            for u in used {
                text.push_str(&format!("  {}\n", mg_preview::usage::line(u)));
            }
            text.push_str(&format!("  {}\n", mg_preview::usage::total_line(used)));
            let by_number = mg_preview::usage::by_number_line(&walked.by_number);
            text.push_str(&format!("  {}\n", by_number));
            text.push_str(&format!(
                "The walk reached {reached} resources in {:.1} s; {}.",
                started.elapsed().as_secs_f64(),
                mg_preview::usage::NOT_FOLLOWED
            ));
            Ok(text)
        };
        self.start_job("What the Module Uses", work, |app, made| match made {
            Ok(text) => {
                app.log.info("What the module uses of its haks: in Hak Pak Conflict Analysis");
                if let Some(h) = &mut app.hak_report {
                    h.set_usage(text);
                    dock_reports::bring(app, shell::Panel::HakConflicts);
                }
            }
            Err(e) => app.log.error(format!("What the module uses: {e}")),
        });
    }

    /// Hak Pak Conflict Analysis (Module Properties › Custom Content ›
    /// Check for Conflicts…), as a job: each hak opened and its resources
    /// listed against the game's, its progress told and Cancel there; the
    /// report into its Bottom Dock tab, brought to the front (M4's U28).
    fn hak_report(&mut self) {
        let Some(install) = self.install.clone() else { return };
        let work = move |c: &jobs::Context| -> Option<Result<mg_module::haks::HakReport, String>> {
            let haks = c.module.haks().unwrap_or_default();
            // (A hak at a time: "Reading hak 3 of 40", Cancel stopping it
            // before the next.)
            let mut step = |n: usize, total: usize| {
                c.progress.say(format!("Reading hak {} of {total}", (n + 1).min(total)));
                c.progress.advance(n, total)
            };
            let report = mg_module::haks::hak_report_with(&install, &haks, &mut step);
            report.map_err(|e| e.to_string()).transpose()
        };
        self.start_job("Hak Pak Conflict Analysis", work, |app, made| match made {
            Some(Ok(r)) => {
                app.log.info(format!("{} conflicting hak resources", r.conflicts().count()));
                app.show_hak_report(r);
            }
            Some(Err(e)) => app.log.error(format!("Hak report failed: {e}")),
            // (Called off: nothing to say.)
            None => {}
        });
    }

    /// Whether closing the module now would lose work: unsaved edits, or a
    /// new module never saved.
    pub fn has_unsaved_work(&self) -> bool {
        self.module_unsaved() || self.side_unsaved()
    }

    /// Whether the only unsaved work is in editors beside the module (a
    /// hak, a table or a tileset of its own file).
    fn only_side_unsaved(&self) -> bool {
        !self.module_unsaved() && self.side_unsaved()
    }

    /// Whether the module itself has unsaved work: what its recovery copy
    /// holds ([`Moonglow::module_edited`]), a new module never saved, or
    /// an editable talk table changed.
    fn module_unsaved(&self) -> bool {
        self.module_edited()
            || self.ws.as_ref().is_some_and(|ws| ws.module.location.is_none())
            || self.talk.as_ref().is_some_and(|t| t.is_dirty() && t.editable())
    }

    /// Whether the module is changed from what is saved, as its recovery
    /// copy holds it: edits, and text typed in its scripts' editors (an
    /// untitled script's is not the module's).
    pub(crate) fn module_edited(&self) -> bool {
        self.ws.as_ref().is_some_and(|ws| ws.is_modified())
            || self.scripts.values().any(|b| b.module_dirty())
    }

    /// Asks of each editor beside the module with unsaved changes whether
    /// to save it (its own question, by its name, as when its tab is
    /// closed), and carries on with `then` once every one is answered
    /// (`side_doc::closing_window`; Cancel drops it). With none to ask
    /// of, `then` now.
    fn ask_side_docs(&mut self, then: Action) {
        let mut tabs: Vec<Tab> =
            self.side_docs().filter(|d| d.has_unsaved()).map(|d| d.tab()).collect();
        // (An untitled script typed in: asked of too, as the module's Save
        // does not save it.)
        tabs.extend(self.untitled_unsaved().map(Tab::Script));
        for tab in &tabs {
            self.may_close_side(tab);
        }
        if self.side_closing.is_empty() {
            self.side_then = None;
            self.actions.push(then);
        } else {
            self.side_then = Some(then);
        }
    }

    /// What [`Action::SaveThen`] does once the module is saved and its
    /// haks written (`logged`: the log's length as it began): with the
    /// module's save failed, its question again, saying why; with nothing
    /// unsaved, `next`; with only an editor beside it unsaved (a hak whose
    /// write failed, was canceled, or the module's Save does not write),
    /// that editor's question, then `next`.
    fn saved_then(&mut self, next: Action, logged: usize, written: bool) {
        // (The module's save failed, said in the log: its question
        // again, saying why, rather than nothing and the Exit
        // dropped. Not where nothing failed: Save As's dialog
        // canceled.)
        let failed = (self.log.entries[logged.min(self.log.entries.len())..].iter())
            .rev()
            .find(|(level, _)| *level == Level::Error)
            .map(|(_, m)| m.clone());
        if !written || self.module_unsaved() {
            if let Some(why) = failed {
                self.module_failed = Some(why);
                self.confirm_discard = Some(next);
            }
        } else if !self.side_unsaved() {
            self.run_now(next);
        } else {
            // (Saved, but for an editor beside it that the module's
            // Save does not save, a new hak say, or a hak that could not
            // be written: its question (why, for that one), then what
            // was asked for.)
            self.ask_side_docs(next);
        }
    }

    /// Runs `then` once the module's Save's haks are written (given
    /// whether every one was saved): at once where none is being written.
    pub(crate) fn when_saved(&mut self, then: impl FnOnce(&mut Moonglow, bool) + 'static) {
        match &mut self.saved_waits {
            Some(waits) => waits.push(Box::new(then)),
            None => then(self, true),
        }
    }

    /// Whether a hak is being written (the module's Save's, or the hak
    /// editor's own), said in the log if so: no save starts meanwhile, nor
    /// what would follow it (which would read the file half-written).
    fn refuse_save_under_hak(&mut self) -> bool {
        let writing = self.job.as_ref().filter(|j| j.title == hak_view::SAVE_JOB);
        let Some(title) = writing
            .map(|j| j.title.clone())
            .or_else(|| self.saved_waits.as_ref().map(|_| hak_view::SAVE_JOB.to_string()))
        else {
            return false;
        };
        self.log
            .warn(format!("{title} is still running: wait for it to finish, or cancel it, first"));
        true
    }

    /// The module's Save's haks (`haks`, each with unsaved changes and saved
    /// with it), written one after another as jobs, and then what waits for
    /// them ([`Moonglow::when_saved`]): the plugins told of the save first
    /// (`module_saved`). Written inside the frame, a hak of gigabytes stood
    /// the window still.
    fn save_haks(&mut self, haks: Vec<u32>, module_saved: bool) {
        if !haks.is_empty() && self.saved_waits.is_none() {
            self.saved_waits = Some(Vec::new());
        }
        if module_saved {
            self.when_saved(|app, _| app.plugins_module_saved());
        }
        self.save_next_hak(haks.into(), true);
    }

    /// The next of the module's Save's haks written ([`Moonglow::save_haks`]),
    /// or, with none left, what waited for them, told whether all were
    /// saved (`all`, so far). One that fails or is canceled does not stop the
    /// others.
    fn save_next_hak(&mut self, mut haks: std::collections::VecDeque<u32>, all: bool) {
        match haks.pop_front() {
            Some(id) => hak_view::save_and(
                self,
                id,
                Box::new(move |app, saved| app.save_next_hak(haks, all && saved)),
            ),
            None => {
                for then in self.saved_waits.take().unwrap_or_default() {
                    then(self, all);
                }
            }
        }
    }

    fn new_module(&mut self, name: &str) {
        let Some(game) = &self.game else {
            self.log.error("Creating a module needs the game data");
            return;
        };
        match mg_module::new::new_module(game, name, &mut fastrand::Rng::new()) {
            Ok(m) => {
                self.use_module(m);
                self.log.info(format!("Created module {name}"));
                self.run(Action::AreaWizard);
            }
            Err(e) => self.log.error(format!("Could not create the module: {e}")),
        }
    }

    /// Adds an area through one undoable command.
    fn new_area(&mut self, spec: &AreaSpec) {
        let (Some(ws), Some(game)) = (&mut self.ws, &self.game) else { return };
        if let Err(e) = ws.flush() {
            self.log.error(e.to_string());
            return;
        }
        let mut staged = ws.module.clone();
        let area =
            match mg_module::new::add_area(&mut staged, game, spec, &mut fastrand::Rng::new()) {
                Ok(a) => a,
                Err(e) => {
                    self.log.error(format!("Could not create the area: {e}"));
                    return;
                }
            };
        let edits = ws.edits_to(&staged);
        // (With what the plugins do on a new area, in the same command.)
        let made = plugin_events::Made::resources("wizard", vec![ResKey::new(area, ResType::ARE)]);
        let cmd = plugin_events::with_plugins(
            self,
            Command::new(format!("New area {area}"), edits),
            &made,
        );
        match self.apply(cmd) {
            Ok(()) => {
                self.log.info(format!(
                    "Created area {area} ({}, {}×{})",
                    spec.tileset, spec.width, spec.height
                ));
                // The wizard's last two choices.
                let (viewer, properties) = std::mem::take(&mut self.after_new_area);
                if viewer {
                    self.actions.push(Action::OpenTab(Tab::Area(area)));
                }
                if properties {
                    self.actions.push(Action::OpenTab(Tab::AreaProperties(area)));
                }
            }
            Err(e) => self.log.error(e.to_string()),
        }
        self.refresh_module_layer();
    }

    /// Closes the module (discarding unsaved changes; the caller asks first).
    pub fn close(&mut self) {
        self.close_keeping(&[]);
    }

    /// [`Moonglow::close`], the side editors' tabs `side` kept open with
    /// their documents (another module is being opened).
    fn close_keeping(&mut self, side: &[Tab]) {
        self.cancel_pending_protected();
        // Its tabs, for the next time it is opened.
        self.keep_open_tabs();
        self.open_tabs = Default::default();
        // Closed (saved, or its changes discarded): no recovery copy.
        self.forget_recovery();
        self.let_go_of_module_job();
        self.ws = None;
        // (The plugins' Status Bar lines were the module's. A new map, not
        // the old one emptied: a job of this module still running holds
        // the old one, and what it sets now shows nowhere.)
        self.plugins.statuses = Default::default();
        self.project_commands.on_open = None;
        self.project_commands.forget_view_wait();
        *self.hak_places.borrow_mut() = None;
        // (Quick Open's build of the load order gives up; with no game data
        // there is nothing of it to keep.)
        self.quick_open.index.give_up_build();
        if self.game.is_none() {
            self.quick_open.index.forget_game();
        }
        self.sound_said.clear();
        self.tag_cache = Default::default();
        self.area_holds.clear();
        // (The project's plugins were its own.)
        self.plugins.settings_form = None;
        self.clear_module_plugin_state();
        self.load_project_plugins();
        // (Another module's blueprints of these names look different.)
        self.thumbnails.forget(self.viewport.as_ref());
        self.scripts.clear();
        self.untitled.clear();
        self.script_names = None;
        self.script_picker = None;
        self.game_script_ask = None;
        // (The module's own 2DAs too: kept, the next module's Save would
        // write them into it, and it would look changed from the start.)
        table_view::keep_all_bookmarks(self);
        self.tables.retain(|d| d.home != table_view::Home::Module);
        // (`nwscript.nss` too: Options' reload closes the module, and
        // another install has its own.)
        self.script_tools.spec = None;
        self.script_tools.clear_symbols();
        self.script_tools.seen.clear();
        self.buffers.clear();
        self.held_text = None;
        self.text_typed = None;
        self.command_after_text = None;
        self.closed_tabs.clear();
        self.tabs_recent.clear();
        self.tab_cycle = None;
        self.panes_dropped.clear();
        self.properties_changed.clear();
        self.closing_cancels.clear();
        self.props_popped_out.clear();
        self.right_dock_drag = None;
        self.talk = None;
        self.talk_view = Default::default();
        self.typed.forget();
        // (Its views, kept by name: another module's area, conversation or
        // window of the same name is its own; Jasperre's report.)
        self.let_go_of_view_targets();
        self.area_views.clear();
        self.panel_kept = None;
        self.area_contents.clear();
        self.dialog_views.clear();
        self.dialog_search_forward = None;
        self.dialog_conversation_heights.clear();
        self.nui_views.clear();
        self.nui_build_error = None;
        self.new_nui = None;
        self.nui_import = None;
        self.nui_checks_forward.clear();
        self.nui_widened.clear();
        self.laid_out.clear();
        self.tile_props = None;
        self.tile_mode_areas.clear();
        self.tile_props_aside.clear();
        self.area_stats = None;
        self.used_rows = None;
        self.hak_report = None;
        self.claims = Default::default();
        self.resize_area = None;
        self.resize_steps.clear();
        self.scaling = None;
        self.rotate_area = None;
        self.shift_height = None;
        self.flatten = None;
        self.change_tileset = None;
        self.adjust = None;
        self.light_draft = None;
        self.find_instance = None;
        self.outside.forget_module();
        self.bake = Default::default();
        self.copy_as = None;
        self.rename = None;
        self.builder_code = None;
        self.new_dialog = None;
        self.new_dialog_for = None;
        self.new_script = None;
        self.script_save_as = None;
        self.dialog_save_as = None;
        self.dialog_saves.clear();
        self.update_draft = None;
        self.palette_delete = None;
        self.delete_found = None;
        self.area_chooser = None;
        self.publish = None;
        self.attach = None;
        self.build = None;
        self.project_commands.ask = None;
        if let Some(d) = &mut self.text_replace {
            d.forget_hits();
        }
        // (Build's and Verify's findings are the module's: a click on one
        // would open another module's resource.)
        self.problems.remove(&problems::Source::Build);
        self.problems.remove(&problems::Source::Verify);
        self.area_focus = None;
        self.start_focus = None;
        self.start_pick = None;
        self.area_tour = None;
        self.after_new_area = (false, false);
        self.heard = None;
        self.tree_reveal = None;
        self.tree_area = None;
        self.tree_marked = None;
        self.tree_front = Default::default();
        self.tree_object = None;
        self.tree_object_pending = false;
        self.tree_selected.clear();
        self.tree_anchor = None;
        self.tree_went = None;
        self.tree_kept = None;
        self.tree_objects = None;
        self.tree_objects_anchor = None;
        self.tree_seen_selection = None;
        self.tree_seen_start = None;
        self.tree_cursor = None;
        self.tree_cursor_moved = false;
        self.tree_fold = None;
        self.tree_to_match = false;
        self.area_select = None;
        self.area_adjust = None;
        self.confirm_delete = None;
        // (Windows that hold a place in the module, or a command made of
        // it: left open, their OK was applied to the next module, where
        // it has a resource of that name.)
        self.var_edit = None;
        self.var_preview.clear();
        self.var_preview_next.clear();
        self.blueprint_pages = Default::default();
        self.window_ids.clear();
        self.faction_view = Default::default();
        self.references = Default::default();
        self.search_results = Default::default();
        self.journal_view = Default::default();
        self.welcome.clear_module();
        self.browser.bytes_shown.clear();
        self.loc_edit = None;
        self.var_pages.clear();
        self.picker = None;
        self.open_table = None;
        self.picked.clear();
        self.levelup = None;
        self.store_wizard = None;
        self.popup_text = None;
        self.creature_wizard = None;
        self.blueprint_wizard = None;
        self.script_wizard = None;
        self.placeable_gallery = None;
        self.palette_categories = None;
        self.palette_new = None;
        self.palette_category_delete = None;
        self.tag_clash = None;
        self.import = None;
        self.export = None;
        self.export_ask = None;
        self.dialog_export_ask = None;
        self.prefab_save = None;
        // (New Module's own window is on its way to the next module.)
        if !matches!(self.wizard, Some(Wizard::NewModule { .. })) {
            self.wizard = None;
        }
        // (What was found in it, and what was copied from it by place.)
        self.advanced_search.hits.clear();
        self.advanced_search.ticked.clear();
        self.advanced_search.searched = None;
        self.dialog_clip = None;
        self.dialog_backed_up.clear();
        // (What was read by name from its haks: another module's haks may
        // have another picture of the name, or have one where these had
        // none; and the names its areas and blueprints were listed by.)
        self.pictures = Default::default();
        self.palettes = Default::default();
        self.model_views.clear();
        self.forget_drawn_textures();
        self.area_names = Default::default();
        self.dock = DockState::new(vec![Tab::Welcome]);
        // (The side editors' documents with their tabs: those let go of
        // whose tabs went, a changed one's tab back, those kept for the
        // next module with theirs. What waited for their questions was for
        // this module.)
        for tab in side {
            self.dock.main_surface_mut().push_to_first_leaf(tab.clone());
        }
        self.side_docs_follow_tabs();
        self.side_then = None;
        self.load_order_changed();
        // (Another module's haks may have other tilesets of these names.)
        self.palette.forget_game_data();
        self.search_kept = Default::default();
        self.nwsync_content.module_closed();
        if self.game_free_for(|w| w.layers = true)
            && let Some(game) = exclusive(&mut self.game)
        {
            game.resman.remove_layers(is_module_layer);
            game.invalidate();
            text::set_game_codepage(Some(game.codepage()));
        }
    }

    /// Refreshes the module layer of the game data after edits.
    pub(crate) fn refresh_module_layer(&mut self) {
        let (Some(game), Some(ws)) = (self.game.as_deref(), self.ws.as_mut()) else { return };
        if ws.flush().is_err() {
            return;
        }
        // An unchanged module needs no exclusive access. Replacing it
        // here also dropped game tables and shader previews on every Find.
        let current = game.resman.layers().iter().find(|l| l.label == mg_resman::MODULE_LABEL);
        if !self.game_waits.any()
            && current
                .and_then(|l| l.container.as_mem())
                .is_some_and(|layer| ws.module.matches_container(layer))
        {
            return;
        }
        if !self.game_free_for(|w| w.layers = true) {
            return;
        }
        let (Some(game), Some(ws)) = (exclusive(&mut self.game), &self.ws) else { return };
        // (A texture of the module's own replaced, added or removed since
        // the layer was made, through Import or a plugin: the views draw
        // with it as it is now. Only then: this runs after every build
        // and before every job, and the renderer reads all its textures
        // again once they are forgotten.)
        let layer = game.resman.layer_mut("module").and_then(|l| l.container.as_mem_mut());
        let textures = layer.as_deref().is_some_and(|was| drawn_with_changed(was, &ws.module));
        let sets = layer.as_deref().map(|was| sets_changed(was, &ws.module)).unwrap_or_default();
        game.resman.remove("module");
        game.resman.add(priority::MODULE, "module", LayerClass::Erf, ws.module.container());
        game.invalidate();
        text::set_game_codepage(Some(game.codepage()));
        if textures {
            self.forget_drawn_textures();
        }
        self.module_tilesets_changed(&sets);
        self.load_order_changed();
    }

    /// The game data's module layer with `keys` as the module has them
    /// now, changed in place: built again whole, a large module's layer
    /// took milliseconds of a frame for a few files read again
    /// ([`crate::outside`]). The game data's tables are forgotten only
    /// where a 2DA is among them.
    pub(crate) fn update_module_layer(&mut self, keys: &[ResKey]) {
        if self.ws.is_none() || !self.game_free_for(|w| w.layers = true) {
            return;
        }
        let (Some(game), Some(ws)) = (exclusive(&mut self.game), &mut self.ws) else { return };
        if ws.flush().is_err() {
            return;
        }
        let layer = game.resman.layer_mut("module").and_then(|l| l.container.as_mem_mut());
        let Some(layer) = layer else {
            self.refresh_module_layer();
            return;
        };
        for k in keys {
            match ws.module.shared(k) {
                Some(data) => layer.insert(*k, data.clone()),
                None => {
                    layer.remove(k);
                }
            }
        }
        if keys.iter().any(|k| k.restype == ResType::TWODA) {
            game.invalidate();
            text::set_game_codepage(Some(game.codepage()));
        } else if keys.iter().any(|k| k.restype == ResType::MDL) {
            // (The Appearance lists mark the rows whose model is missing.)
            game.forget_appearance_marks();
        }
        // (A texture of the module's own, or what says how one is drawn,
        // changed outside: the views draw with it as it is now.)
        if keys.iter().any(|k| DRAWN_WITH.contains(&k.restype)) {
            self.forget_drawn_textures();
        }
        let sets: Vec<_> =
            (keys.iter()).filter(|k| k.restype == ResType::SET).map(|k| k.resref).collect();
        self.module_tilesets_changed(&sets);
        self.load_order_changed();
    }

    /// The module's tilesets whose `.set` is not the one in the game
    /// data's module layer (a step undone or redone, a plugin's write):
    /// put in the layer, and the open areas drawn from them read them
    /// again. Only the `.set` files are compared.
    pub(crate) fn follow_module_sets(&mut self) {
        let (Some(game), Some(ws)) = (self.game.as_deref(), self.ws.as_ref()) else { return };
        let layer = game.resman.layers().iter().find(|l| l.label == "module");
        let Some(was) = layer.and_then(|l| l.container.as_mem()) else { return };
        let sets = sets_changed(was, &ws.module);
        if !sets.is_empty() {
            let keys: Vec<ResKey> = sets.iter().map(|s| ResKey::new(*s, ResType::SET)).collect();
            self.update_module_layer(&keys);
        }
    }

    /// Tilesets kept in the module changed (`sets`): the open areas drawn
    /// from one read it again, and the tiles palette and the groups'
    /// pictures made from it are made again, as a tileset changed in a
    /// folder the game data reads is (M5's W5).
    fn module_tilesets_changed(&mut self, sets: &[mg_core::ResRef]) {
        if sets.is_empty() {
            return;
        }
        for view in self.area_views.values_mut() {
            if view.tileset_read().is_some_and(|t| sets.contains(&t)) {
                view.reload();
            }
        }
        self.palette.forget_tilesets(sets);
        self.thumbnails.forget_tilesets(sets, self.viewport.as_ref());
    }

    fn run_actions(&mut self) {
        // (What is left of the batch is kept where what runs before it
        // can see it: a hak opened and then a module in one frame, its tab
        // still to come when the module's resets the dock,
        // `side_docs_follow_tabs`.)
        let outer = std::mem::replace(&mut self.batch_rest, std::mem::take(&mut self.actions));
        while !self.batch_rest.is_empty() {
            let a = self.batch_rest.remove(0);
            self.run(a);
        }
        self.batch_rest = outer;
        // (Windows closed as their Cancel, once what they asked for is
        // done.)
        blueprint::cancel_closed(self);
        // (A tab of the middle closed just now: its place is kept at once.)
        self.keep_middle();
        self.sync_props_popped_out();
    }

    /// Runs one action now. Actions that would discard unsaved work ask
    /// first (see [`Moonglow::confirm_discard`]).
    pub fn run(&mut self, action: Action) {
        // A protected area's ResRef about to change: asked first.
        if claims::asks_first(self, &action) {
            return;
        }
        let discards = match &action {
            // Options discard nothing unless they choose other folders: the
            // module is opened again from its file then.
            Action::ApplyOptions(draft) => self.options_reload(draft),
            // The second step of New Module and of a `.mod` with its
            // folder beside it, whose window does not stop the editor:
            // asked again where the work changed since the first step
            // was let through.
            Action::NewModule(_) | Action::OpenModuleAsIs(_) => {
                self.discard_asked != Some(self.unsaved_mark())
            }
            other => matches!(
                other,
                Action::NewModuleDialog
                    | Action::OpenModuleDialog
                    | Action::OpenFolderDialog
                    | Action::OpenModule(_)
                    | Action::Recover(_)
                    | Action::Close
                    | Action::Quit
                    | Action::RestartGraphics(_)
                    | Action::RestartToUpdate
                    | Action::ProjectCommand(_)
            ),
        };
        // A job under way works on the module as it was when it began, and
        // hands its work to the module open when it ends: nothing replaces
        // or closes the module, or the window, under it. (Its window stops
        // the pointer and the command keys, not a file dropped on the
        // window, a menu's own keys or the window's close button.)
        if let Some(job) = &self.job
            && (discards || matches!(action, Action::CloseWindow | Action::Quit))
        {
            let title = job.title.clone();
            self.log.warn(format!(
                "{title} is still running: wait for it to finish, or cancel it, first"
            ));
            return;
        }
        // (Q and E's turning under way is work to keep, or to ask about.)
        if discards || action == Action::CloseWindow {
            area_view::commit_key_turns(self);
        }
        // The window's X: with unsaved work, the question Exit asks; with
        // none, one of its own, so that a slip of the pointer does not end
        // a session of open areas and scripts.
        let (action, discards) = match action {
            Action::CloseWindow if self.has_unsaved_work() => (Action::Quit, true),
            Action::CloseWindow if self.settings.close_without_asking => (Action::Quit, discards),
            other => (other, discards),
        };
        if discards && self.has_unsaved_work() {
            // (Only an editor beside the module, a hak a file was added to
            // say: its own question, by its name, then what was asked for.
            // The module's named the module, "the new module" with none
            // open, and its Save saved nothing of a new hak.)
            if self.only_side_unsaved() {
                self.ask_side_docs(action);
                return;
            }
            // (Asked anew: no reason from an earlier save.)
            self.module_failed = None;
            self.confirm_discard = Some(action);
            return;
        }
        self.run_now(action);
    }

    fn run_now(&mut self, action: Action) {
        if matches!(
            action,
            Action::NewModuleDialog | Action::OpenModuleDialog | Action::OpenModule(_)
        ) {
            self.discard_asked = Some(self.unsaved_mark());
        }
        if trace::on() {
            trace::note(format!("action {}", trace::brief(&action)));
        }
        if let Action::OpenTab(tab) = &action {
            trace::note(format!(
                "  open tab {tab:?}: docks {}, already open {}, focused pane {:?}",
                tab.docks(),
                self.dock.find_tab(tab).is_some(),
                self.dock.focused_leaf().map(|p| (p.surface.0, p.node.0)),
            ));
        }
        let opened = matches!(action, Action::OpenTab(_));
        self.run_matched(action);
        if opened {
            trace::note(format!("  panes after: {}", self.panes()));
        }
    }

    fn run_matched(&mut self, action: Action) {
        match action {
            Action::NewModuleDialog => {
                self.wizard = Some(Wizard::NewModule { name: "module000".into() });
            }
            Action::NewModule(name) => self.new_module(&name),
            Action::Recover(copy) => {
                self.recoveries.retain(|c| *c != copy);
                self.recover(&copy);
            }
            Action::AreaWizard => {
                let (Some(ws), Some(game)) = (&self.ws, &self.game) else { return };
                let areas = ws.module.keys_of(ResType::ARE).count();
                // (Those the project hides left out of its list.)
                let hidden = &ws.module.project_file.hidden_tilesets;
                let wizard = AreaWizard::new(mg_module::new::tilesets(game), areas).hiding(hidden);
                self.wizard = Some(Wizard::NewArea(wizard));
            }
            Action::NewArea(spec) => self.new_area(&spec),
            Action::SaveThen(next) => self.request_save(None, Some(next)),
            Action::SaveAtThen(loc, next) => self.request_save(Some(loc), Some(next)),
            Action::Proceed(next) if self.side_unsaved() => {
                self.ask_side_docs(Action::Proceed(next));
            }
            Action::Proceed(next) => self.run_now(*next),
            Action::OpenModuleDialog => {
                let start = self.install.as_ref().and_then(|gi| gi.user_folder("modules"));
                if let Some(p) = self.dialogs.open_file(FileKind::Module, start.as_deref()) {
                    module_folder::open(self, &p);
                }
            }
            Action::OpenModule(p) => module_folder::open(self, &p),
            Action::OpenModuleAsIs(p) => self.open_module(&p),
            Action::OpenFolderDialog => {
                if let Some(p) =
                    self.dialogs.pick_folder("Open Module Folder or nasher Project", None)
                {
                    self.open_module(&p);
                }
            }
            Action::SaveAsProjectDialog => {
                if self.ws.is_some()
                    && !self.refuse_save_under_hak()
                    && let Some(root) = self
                        .dialogs
                        .pick_folder("Save As nasher Project", self.module_path().as_deref())
                {
                    self.save_as_chosen(ModuleLocation::Project { root, target: "default".into() });
                }
            }
            Action::FoldPalettes => self.show_panel(commands::Id::ViewPalettes, false),
            Action::ShowPanel(panel) => self.show_dock_panel(panel),
            Action::ShowPreview(tab) => {
                let brought = shell::own_preview(self, Some(&tab)).is_some();
                let floating = self.dock.find_tab(&tab).is_some_and(|at| !at.surface.is_main());
                if brought && self.active_editor() == Some(&tab) {
                    self.show_dock_panel(Panel::Preview);
                } else if !(brought && floating && !self.panes_dropped.contains(&tab)) {
                    // (No Preview of its own drawn: the model's tab.)
                    let model = model_view::Source::of_editor(&tab).map(|s| s.tab());
                    if let Some(model) = model {
                        self.actions.push(Action::OpenTab(model));
                    }
                }
            }
            Action::ShowProperties(area) => {
                self.settings.hide_properties = false;
                self.props_popped_out.remove(&area);
                if self.active_editor() == Some(&Tab::Area(area)) {
                    self.show_dock_panel(Panel::Properties);
                } else if self.panes_dropped.contains(&Tab::Area(area)) {
                    // (Dragged out into a window too narrow for its pane:
                    // the Properties window, as before the panel.)
                    properties_panel::open_in_tab(self, Some(&Tab::Area(area)));
                }
            }
            Action::PopInProperties(tab) => {
                self.set_held_text();
                self.properties_changed.retain(|_, c| c.tab != tab);
                self.closing_cancels.retain(|(_, c)| c.tab != tab);
                let (area, objects, first_path) = match &tab {
                    Tab::Instance { area, path } => {
                        (Some(*area), vec![path.clone()], Some(path.clone()))
                    }
                    // (Its first object's area, and those of its objects in
                    // it: the area whose panel it came from.)
                    Tab::Instances { objects } => match objects.first() {
                        Some((area, first)) => (
                            Some(*area),
                            (objects.iter().filter(|(a, _)| a == area))
                                .map(|(_, p)| p.clone())
                                .collect(),
                            Some(first.clone()),
                        ),
                        None => (None, Vec::new(), None),
                    },
                    _ => (None, Vec::new(), None),
                };
                if let (Some(area), Some(first)) = (area, first_path) {
                    let git = ResKey::new(area, ResType::GIT);
                    if let Some(page) = self.blueprint_pages.get(&(git, first.clone())).copied()
                        && let Some(restype) = blueprint::instance_type(&first)
                    {
                        self.panel_pages.insert(restype, page);
                    }
                }
                // (No longer popped out once its tab is closed: the batch's
                // `sync_props_popped_out` drops it before the next frame,
                // where `show_dock_panel`'s request is met.)
                tabs::close_tabs(&mut self.dock, |t| *t != tab);
                if let Some(area) = area {
                    self.settings.hide_properties = false;
                    let placed: Vec<(mg_area::ObjectKind, usize)> = objects
                        .iter()
                        .filter_map(|p| match p.0.as_slice() {
                            [mg_edit::Step::Item(list, idx)] => {
                                mg_area::ObjectKind::from_list(list).map(|k| (k, *idx))
                            }
                            _ => None,
                        })
                        .collect();
                    if let Some(view) = self.area_views.get_mut(&area)
                        && !placed.is_empty()
                    {
                        view.selection = placed;
                        view.start_selected = false;
                    }
                    if self.dock.find_tab(&Tab::Area(area)).is_some() {
                        self.show_tab(Tab::Area(area));
                    } else {
                        self.actions.push(Action::OpenTab(Tab::Area(area)));
                    }
                    self.show_dock_panel(Panel::Properties);
                }
            }
            Action::PackTarget => _ = self.pack_target(),
            Action::TakeInLeftOut => self.take_in_left_out(),
            Action::ExportDialog(keys) => {
                if self.ws.is_some() {
                    self.export = Some(ExportDraft {
                        selected: keys.into_iter().collect(),
                        dependencies: true,
                        ..Default::default()
                    });
                }
            }
            Action::ExportChangedDialog => self.open_export_changed(),
            Action::Export(draft) => self.run_export(draft),
            Action::ExportFiles { keys, dependencies, scratch } => {
                self.run_export_files(keys, dependencies, scratch);
            }
            Action::ExportConversations { keys, format } => self.export_conversations(keys, format),
            Action::ExportAreaFiles(area) => model_view::export_area_files(self, area),
            Action::ExportObject { area, kind, index } => self.run_export_object(area, kind, index),
            Action::OpenInViewer(source) => open_in_viewer::open(self, &source),
            Action::FinishPluginApply => self.finish_plugin_apply(),
            Action::FinishImport => self.finish_import(),
            Action::ApplySaveFix { plugin, label, cmd, then } => {
                plugin_events::apply_save_fix(self, plugin, label, cmd, *then);
            }
            Action::ImportDialog => self.open_import(),
            Action::ImportFilesDialog => self.open_import_files(false),
            Action::ImportFolderDialog => self.open_import_files(true),
            Action::Import(draft) => self.run_import(draft),
            Action::HakReport => self.hak_report(),
            Action::OptionsDialog => {
                let mut draft = OptionsDraft::from_settings(&self.settings);
                // (Looked for once: it reads Steam's library files.)
                draft.detected = GameInstall::detect();
                // (Test Module's quick start: the open project's character.)
                draft.test_project = self.test_project_key();
                draft.test_character = (draft.test_project.as_ref())
                    .and_then(|k| self.settings.test_characters.get(k).cloned());
                if let Some(user) = self.install.as_ref().and_then(|i| i.user_dir.clone()) {
                    draft.local_characters = test_module::local_characters(&user);
                }
                // The plugins' commands take keys like the rest.
                let commands = self.plugin_commands_cached();
                plugins::register_keys(&mut draft.keymap, &commands);
                draft.plugin_commands = commands
                    .iter()
                    .map(|c| (c.key_id.clone(), format!("{}: {}", c.plugin_name, c.path_title())))
                    .collect();
                // The enabled plugins' checks, for Options › Verify.
                draft.plugin_checks = (self.enabled_plugins().into_iter())
                    .flat_map(|p| {
                        (p.manifest.checks.iter())
                            .map(|c| {
                                let name = plugin_programs::shown_name(&p.manifest);
                                (p.check_id(&c.id), format!("{name}: {}", c.title))
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect();
                // What Verify's Also leave out is found among, and the
                // project's own leave-outs.
                if let Some(ws) = &self.ws {
                    draft.verify_found.project = ws.module.project_file.verify_skip.clone();
                    draft.verify_found.resources = self.game.as_ref().map(|g| {
                        let rm = &g.resman;
                        std::sync::Arc::new((
                            mg_module::doctor::custom_keys(rm),
                            mg_module::doctor::custom_labels(rm),
                        ))
                    });
                }
                // And the project's commands.
                let project = project_commands::commands(self).map(|(_, c)| c);
                project_commands::register_keys(&mut draft.keymap, &project.unwrap_or_default());
                draft.project_commands = project_commands::key_rows(self);
                self.options = Some(draft);
            }
            Action::OptionsDialogAt(page, section) => {
                self.run_matched(Action::OptionsDialog);
                if let Some(draft) = &mut self.options {
                    draft.page = page;
                    draft.scroll_to = Some(section);
                }
            }
            Action::ApplyOptions(draft) => {
                self.apply_options(*draft);
                // (The Viewer looked for again, with the path OK set.)
                self.find_viewer();
            }
            Action::Save => self.request_save(None, None),
            Action::Claim(area) => claims::claim(self, area, false),
            Action::ReleaseClaim(area) => claims::claim(self, area, true),
            Action::ProjectCommand(name) => project_commands::run(self, &name),
            Action::SaveAsFolderDialog => {
                if self.ws.is_none() || self.refuse_save_under_hak() {
                    return;
                }
                let start = self
                    .module_path()
                    .and_then(|p| p.parent().map(PathBuf::from))
                    .or_else(|| self.install.as_ref()?.user_folder("modules"));
                if let Some(dir) = self.dialogs.pick_folder("Save As Folder", start.as_deref()) {
                    self.save_as_chosen(ModuleLocation::Folder(dir));
                }
            }
            Action::SaveAsDialog => {
                if !self.refuse_save_under_hak()
                    && let Some(loc) = self.choose_save_location()
                {
                    self.save_as_chosen(loc);
                }
            }
            Action::SaveAt(loc) => self.request_save(Some(loc), None),
            Action::Close => self.close(),
            Action::Undo | Action::Redo => {
                // (Over a hak's, a 2DA's, a tileset's or the talk table's
                // editor, its own; not Edit Areas Together's Cancel All.)
                if !self.tools.history_only && self.local_undo(action == Action::Redo) {
                    return;
                }
                // (A Ctrl + wheel scaling under way is what Undo takes
                // back: it is not a command yet.)
                if action == Action::Undo && area_view::drop_wheel_scale(self) {
                    return;
                }
                // (So is Q and E's turning, not yet a command.)
                if action == Action::Undo && area_view::drop_key_turn(self) {
                    return;
                }
                // (Nothing to redo while what is typed in the journal's
                // panels waits to be set: `journal_view::typing_pending`.)
                if action == Action::Redo && journal_view::typing_pending(self) {
                    return;
                }
                let Some(ws) = &mut self.ws else { return };
                let next = if action == Action::Undo { ws.peek_undo() } else { ws.peek_redo() };
                // (Where what the open Properties windows show goes.)
                let edits =
                    next.map(|c| blueprint::follow::list_edits(&c.edits)).unwrap_or_default();
                let followed = blueprint::follow::followed(self, &edits);
                let Some(ws) = &mut self.ws else { return };
                let redo = action == Action::Redo;
                // (A step that put text typed into the talk table takes its
                // line out and back with it.)
                let depth = ws.undo_depth();
                if redo && let Err(e) = talk_typed::may_redo(self, depth) {
                    self.log.error(e);
                    return;
                }
                let Some(ws) = &mut self.ws else { return };
                let step = if redo { ws.next_redo_step() } else { ws.last_step() };
                // A plugin's edit and its haks form one step. Check the
                // files before moving either the module or its history.
                if let Some((_, files)) =
                    self.plugins.hak_steps.iter().find(|(s, _)| Some(*s) == step)
                    && let Err(why) =
                        files.iter().try_for_each(|h| hak_view::require_closed(&self.haks, &h.path))
                {
                    self.log.warn(why);
                    return;
                }
                let r = if redo { ws.redo() } else { ws.undo() };
                match r {
                    Ok(Some(label)) => {
                        // Follow the new text even in a background tab. Keep
                        // editor state when its script did not change.
                        self.scripts.retain(|key, buffer| {
                            if buffer.untitled || buffer.is_dirty() {
                                return true;
                            }
                            let Some(bytes) = ws.module.get(key) else { return buffer.from_game };
                            buffer.follow_module(bytes, tree::stored_stamp(ws, key, bytes));
                            true
                        });
                        talk_typed::stepped(self, redo, depth);
                        blueprint::follow::retarget(self, followed);
                        if let Some(step) = step {
                            dialog_view::save_as_stepped(self, step, redo);
                        }
                        // (A plugin's haks written with it, before the
                        // module's haks are layered again; Verify's fixes
                        // made as it.)
                        self.plugin_haks_follow(step, redo);
                        bake_view::follow(self, step, redo);
                        area_reshape::follow(self, step, redo);
                        self.fixes_follow(step, redo);
                        self.sync_haks();
                        self.follow_module_sets();
                        self.log.info(format!(
                            "{} {label}",
                            if action == Action::Undo { "Undid" } else { "Redid" }
                        ));
                    }
                    Ok(None) => {}
                    Err(e) => self.log.error(e.to_string()),
                }
            }
            Action::Apply(cmd) => {
                // (One held for an answer says so in its window.)
                if let Err(e) = self.apply(cmd)
                    && !std::mem::take(&mut self.claims.held)
                {
                    self.log.error(e.to_string());
                }
            }
            Action::ApplyTyped(cmd) => talk_typed::apply(self, cmd),
            Action::ApplyTypedWith(cmd, answers) => talk_typed::apply_with(self, cmd, answers),
            Action::ApplyMade(cmd, made) => plugin_events::apply_made(self, cmd, &made),
            Action::SortFeats(key, path) => blueprint::sort_feats(self, key, &path),
            Action::ApplyFix(line) => self.apply_fix(line),
            Action::ApplyFixesOf(check) => self.apply_fixes_of(&check),
            Action::NewNui(name) => nui_view::create(self, &name),
            Action::ImportNui => nui_view::import(self),
            Action::GenerateNui { name, export } => nui_view::generate(self, &name, export),
            // (The tab alone goes. What it holds is let go of where its close
            // was settled, before this is asked for: OK and Cancel's
            // `forget_side`, the tab's own close (`TabViewer::on_close`,
            // `Moonglow::closed`). Asked for on its own, a table's
            // `TableDoc` stays in `tables` with its References' thread
            // (`panels::Looking`, which runs on to its end: it is stopped as
            // the document goes, or by a change seen in a frame that draws
            // it), until the module closes (a table of the module's), else
            // for the window's life; opened again, that same document comes
            // back with its tab (`table_view::open_doc`). Tests close tabs
            // so; nothing in the window does for a table.)
            Action::CloseTab(tab) => {
                if tab == Tab::Options {
                    self.options = None;
                }
                if let Some(path) = self.dock.find_tab(&tab) {
                    self.dock.remove_tab(path);
                }
            }
            Action::CloseTabs(tabs) => {
                let one = tabs.len() == 1;
                for tab in tabs {
                    if tab.closeable() && self.may_close(&tab) {
                        self.closed(&tab);
                        if let Some(path) = self.dock.find_tab(&tab) {
                            self.dock.remove_tab(path);
                        }
                    } else if one && tab.closeable() {
                        // (A tab that asks first, closed by its close
                        // button or its menu's Close from behind another:
                        // brought to the front, as the question is of it.)
                        self.show_tab(tab);
                    }
                }
            }
            Action::ToggleMaximize(tab) => self.toggle_maximize(&tab),
            Action::MinimizeWindow(tab, minimize) => match self.dock.find_tab(&tab) {
                Some(path) if minimize => self.minimize_window(path.surface),
                Some(path) => self.restore_window(path.surface),
                None => {}
            },
            Action::SplitEditor => self.split_editor(),
            // (A NUI designer's source group opens beside its design, the
            // design first where it is not open: Reopen Closed Tab, a plugin's
            // or a test's OpenTab, as Split source does. M4's U19 review.)
            Action::OpenTab(Tab::NuiSource(key)) => self.open_nui_source(key),
            Action::OpenTab(tab) => {
                if let Tab::Dialog(key) = &tab {
                    self.dialog_keys = Some(*key);
                }
                // The area opened last is opened again with the module.
                if let (Tab::Area(area), Some(module)) = (&tab, self.module_path()) {
                    self.settings.remember_area(&module, &area.to_string());
                }
                // A tab docked in an area's pane (Module Properties, docked
                // when the module opened) moves to a window of its own
                // rather than come to the front over the area.
                if !tab.docks()
                    && self.desktop_of(&tab).is_none()
                    && matches!(self.place_for(&tab), Some(Place::Window | Place::Split(..)))
                    && let Some(path) = self.dock.find_tab(&tab)
                    && let Ok(leaf) = self
                        .dock
                        .leaf(egui_dock::NodePath { surface: path.surface, node: path.node })
                    && leaf.tabs.iter().any(|t| matches!(t, Tab::Area(_)))
                {
                    self.dock.remove_tab(path);
                }
                if self.dock.find_tab(&tab).is_none() {
                    if !tab.docks() {
                        // Where one of its kind was last put, if that pane
                        // is there; else as Options › General › Open
                        // editors says: a tab of the focused editor group,
                        // or a window of its own.
                        let pane = match self.place_for(&tab) {
                            // (A designer among the designs, never in a
                            // source group: M4's U19 review.)
                            None if matches!(tab, Tab::Nui(_)) => self.design_group(),
                            None => self.focused_group(),
                            Some(Place::Window) => None,
                            Some(Place::Middle) => self.middle_pane(),
                            // A pane of its own off that side of the middle,
                            // as large as it was (GitHub issue 22).
                            // (Into the group off that side where there
                            // is one: a group, not one more each time.)
                            Some(Place::Split(side, share)) => self
                                .group_off(side)
                                .or_else(|| self.split_middle(side, share, &tab)),
                        };
                        // A script, with a script's window open: a tab of
                        // that window, not one more window (Options ›
                        // Script Editor).
                        // (And so a Properties window and a
                        // conversation, where their options say so.)
                        let kind = tab.gathers().filter(|kind| match kind {
                            0 => !self.settings.scripts_own_windows,
                            1 => !self.settings.properties_own_windows,
                            2 => !self.settings.dialogs_own_windows,
                            // (NUI windows always.)
                            _ => true,
                        });
                        let beside = kind
                            .and_then(|kind| {
                                self.dock.iter_leaves().find(|(p, leaf)| {
                                    !p.surface.is_main()
                                        && desktop::host(&self.dock, p.surface).is_none()
                                        && leaf.tabs.iter().any(|t| t.gathers() == Some(kind))
                                })
                            })
                            .map(|(p, _)| p);
                        match (pane, beside) {
                            // (Split off for it: there already.)
                            (Some(_), _) if self.dock.find_tab(&tab).is_some() => {
                                self.tab_places.remove(&tab);
                            }
                            (Some(pane), _) => {
                                self.dock.set_focused_node_and_surface(pane);
                                self.dock.push_to_focused_leaf(tab.clone());
                                self.tab_places.remove(&tab);
                            }
                            (None, Some(window)) => {
                                self.dock.set_focused_node_and_surface(window);
                                self.dock.push_to_focused_leaf(tab.clone());
                            }
                            (None, None) => self.open_window(tab.clone()),
                        }
                    } else {
                        // Into the main window: the focused pane, else the
                        // first. (An editor window that has the focus isn't
                        // a place for an area.)
                        let main = |p: &egui_dock::NodePath| p.surface.is_main();
                        let target =
                            self.dock.focused_leaf().filter(main).or_else(|| self.middle_pane());
                        match target {
                            Some(pane) => {
                                self.dock.set_focused_node_and_surface(pane);
                                self.dock.push_to_focused_leaf(tab.clone());
                            }
                            None => self.dock.push_to_first_leaf(tab.clone()),
                        }
                    }
                }
                // Bring it to the front, new or not. (In the main surface,
                // its pane given the focus: the active editor, whose
                // panels the docks show. An area opened from the module
                // tree into its own pane, beside a tool's with the focus,
                // left the docks the tool's.)
                if let Some(path) = self.dock.find_tab(&tab) {
                    // (A minimized window of it shown again.)
                    if !path.surface.is_main() {
                        self.restore_window(path.surface);
                    }
                    let _ = self.dock.set_active_tab(path);
                    if path.surface.is_main() || self.desktop_of(&tab).is_some() {
                        let (surface, node) = (path.surface, path.node);
                        self.dock
                            .set_focused_node_and_surface(egui_dock::NodePath { surface, node });
                    }
                }
            }
            Action::RenameBlueprint { from, to } => blueprint::rename(self, from, to),
            Action::FindReferences(k) => self.find_references(references::Query::Resource(k)),
            Action::FindStrRef(n) => self.find_references(references::Query::StrRef(n)),
            Action::RenameDialog(k) => self.rename_dialog(k),
            Action::RenameResource { from, to, literals } => {
                self.rename_resource(from, to, literals);
            }
            Action::CopyDialog(k) => self.copy_dialog(k, false),
            Action::CopyResource(draft) => copy_as::make(self, &draft),
            Action::PlaceableGallery => {
                // (For the selection: not the placeable it was last opened for.)
                self.placeable_gallery = Some(Default::default());
                self.run_now(Action::OpenTab(Tab::PlaceableGallery));
            }
            Action::RefreshPalette(kind) => palette_view::refresh(self, kind),
            Action::EditScript { name, condition } => self.edit_script(name, condition),
            Action::DeleteDialog(k) => self.confirm_delete = Some(vec![k]),
            Action::DeleteChosenDialog(keys) => self.confirm_delete = Some(keys),
            Action::DeleteResource(k) => self.delete_resources(&[k], false),
            Action::DeleteResources(keys) => self.delete_resources(&keys, false),
            Action::DeleteResourcesAndInstances(keys) => self.delete_resources(&keys, true),
            Action::CompileScripts => self.compile_scripts(),
            Action::CompileModels => self.compile_models(),
            Action::Verify => self.verify(),
            Action::RoundTrip => self.round_trip(),
            Action::TestModule => self.test_module(false),
            Action::TestModuleChoose => self.test_module(true),
            Action::TestFromHere { area, at, facing, choose } => {
                self.test_from_here(area, at, facing, choose)
            }
            Action::ReloadResources => self.reload_resources(true),
            Action::CompileIncluders(key) => self.compile_includers(key),
            Action::NoteCompiled(made) => self.note_compiled(&made),
            Action::SaveScript(key) => {
                script_view::save_script(self, key, script_view::ScriptSave::Save);
            }
            Action::ScriptToScratch { key, compiled, debug } => {
                self.script_to_scratch(key, compiled, debug)
            }
            Action::SaveTalkTable => {
                talk_view::save(self);
            }
            Action::ExportMinimaps { areas, notes } => match areas.as_slice() {
                [area] => self.export_minimap(*area, notes),
                _ => self.export_minimaps(areas, notes),
            },
            Action::StaticPlaceables(areas) => self.static_placeables(&areas),
            Action::RunPluginCommand { plugin, command, selected, values, open } => {
                self.run_plugin_command_open(&plugin, &command, selected, values, open);
            }
            Action::RunPluginEntry { kind, plugin, id } => {
                self.run_plugin_entry(kind, &plugin, &id);
            }
            Action::DynamicPlaceables(areas) => self.dynamic_placeables(&areas),
            Action::TalkCsv(import) => talk_view::transfer(self, import, false),
            Action::TalkJson(import) => talk_view::transfer(self, import, true),
            Action::TalkFile(new) => talk_view::file(self, new),
            Action::GameTalkExport(json) => talk_view::export_game(self, json),
            Action::ShowGameTalk => talk_view::show_game(self),
            Action::ShowModuleTalk => {
                talk_view::hide_game(self);
                self.run_now(Action::OpenTab(Tab::TalkTable));
            }
            Action::NuiSource(key, true) => self.open_nui_source(key),
            Action::NuiSource(key, false) => {
                if let Some(path) = self.dock.find_tab(&Tab::NuiSource(key)) {
                    self.dock.remove_tab(path);
                }
                // (A floating designer's window as wide as it was before.)
                let at = self.tracked_window(&Tab::Nui(key));
                if let (Some((was, given, corner)), Some((tracked, now))) =
                    (self.nui_widened.remove(&key), at)
                {
                    let near = |a: egui::Rect, b: egui::Rect| {
                        (a.min - b.min).length() < 1.5 && (a.size() - b.size()).length() < 1.5
                    };
                    let back = near(now, given);
                    let to = match back {
                        true => was,
                        false => {
                            let added = given.width() - was.width();
                            let width = (now.width() - added).max(was.width().min(now.width()));
                            egui::Rect::from_min_size(now.min, egui::vec2(width, now.height()))
                        }
                    };
                    self.put_window(&tracked, to);
                    // (Put back while still wide, egui holds it inside the
                    // screen: put there again once it is narrow, as a
                    // maximized window's way back is.)
                    if let (true, Some(corner), Some(track)) =
                        (back, corner, self.windows.get_mut(&tracked))
                    {
                        track.aim = Some(corner);
                    }
                }
            }

            Action::SaveResource(key, layer) => {
                browser::save_as(self, key, layer.as_deref(), false)
            }
            Action::SaveModelText(key, layer) => {
                browser::save_as(self, key, layer.as_deref(), true)
            }
            Action::SaveResources(keys) => browser::export(self, &keys),
            Action::OpenResource(key) => {
                let Some(tab) = Tab::for_resource(key) else { return };
                // Options › Script Editor: scripts open in the external
                // editor (once Moonglow's editor has the script).
                if key.restype == ResType::NSS
                    && self.settings.scripts_external
                    && self.settings.external_editor.is_some()
                {
                    // (Alone, where the script's own file can be edited in
                    // place.)
                    if self.settings.scripts_external_only
                        && script_view::open_only_external(self, key)
                    {
                        return;
                    }
                    self.script_tools.open_externally.insert(key);
                }
                self.run_now(Action::OpenTab(tab));
            }
            Action::PlacePrefab(name) => self.place_prefab(&name),
            Action::CloseWindow => self.closing = true,
            Action::RestartGraphics(backend) => {
                renderer_check::restart(self, backend);
                self.run_now(Action::Quit);
            }
            Action::RestartToUpdate => {
                updates::restart(self);
                self.run_now(Action::Quit);
            }
            Action::Quit => {
                // (Test Module's local server and the game joined to it
                // stopped, and waited for: nothing of the test's is left
                // running.)
                self.stop_local_run_and_wait();
                // (What a plugin held for the Protected Area window wrote
                // into haks is taken back, as its Cancel would.)
                self.cancel_pending_protected();
                // Saved or discarded by now: no recovery copy.
                self.forget_recovery();
                self.keep_open_tabs();
                self.quit_requested = true;
            }
        }
    }

    /// Options › General's warnings for a resource a command adds to the
    /// module (scripts, conversations, blueprints): a blueprint in
    /// BioWare's reserved names, a hak has it too (the game uses the
    /// hak's), or it replaces one of the game's own.
    fn warn_shadowing(&mut self, cmd: &Command) {
        let (Some(ws), Some(game)) = (&self.ws, &self.game) else { return };
        let mut warnings = Vec::new();
        for e in &cmd.edits {
            let mg_edit::Edit::SetResource { key, data: Some(_) } = e else { continue };
            let named = matches!(
                key.restype,
                ResType::NSS
                    | ResType::DLG
                    | ResType::UTC
                    | ResType::UTD
                    | ResType::UTE
                    | ResType::UTI
                    | ResType::UTM
                    | ResType::UTP
                    | ResType::UTS
                    | ResType::UTT
                    | ResType::UTW
            );
            if !named || ws.module.contains(key) {
                continue;
            }
            // BioWare's own blueprint names (nw_, x0_ to x3_).
            let name = key.resref.to_lowercase().to_string();
            let reserved = ["nw_", "x0_", "x1_", "x2_", "x3_"].iter().any(|p| name.starts_with(p));
            if !self.settings.no_namespace_warning
                && key.restype != ResType::NSS
                && key.restype != ResType::DLG
                && reserved
            {
                warnings.push(format!(
                    "{key}: blueprint names starting nw_, x0_, x1_, x2_ or x3_ are BioWare's"
                ));
            }
            let in_layers = |hak: bool| {
                let found = game.resman.find_where(key, |l| match hak {
                    true => mg_resman::priority::is_hak(l.priority),
                    false => l.priority < mg_resman::priority::MODULE,
                });
                found.is_some()
            };
            if !self.settings.no_hak_warning && in_layers(true) {
                warnings.push(format!("{key}: a hak has it too, and the game uses the hak's"));
            } else if !self.settings.no_standard_warning && in_layers(false) {
                warnings.push(format!("{key} replaces the game's own"));
            }
        }
        // (An import can bring hundreds: the first few say what to look for.)
        const MOST: usize = 8;
        let more = warnings.len().saturating_sub(MOST);
        for w in warnings.into_iter().take(MOST) {
            self.log.warn(w);
        }
        if more > 0 {
            self.log.warn(format!(
                "… and {more} more like these (Module Properties › Custom Content › \
                 Check for Conflicts lists what haks override)"
            ));
        }
    }

    /// Applies a command to the open module: the one way a change gets
    /// into it, whoever makes it (an editor, a wizard, an import, a build).
    /// It warns of new resources that shadow others, brings the values
    /// derived from what changed up to date as part of the command (an
    /// item's cost, a creature's hit points), and follows a changed hak list
    /// or talk table. On failure nothing is changed.
    pub(crate) fn apply(&mut self, cmd: Command) -> Result<(), mg_edit::EditError> {
        // (Q and E's turning under way goes first: the command may be of
        // what it turned.)
        if self.area_views.values().any(area_view::AreaView::key_turning) {
            area_view::commit_key_turns(self);
        }
        // (So does a Ctrl + wheel scaling: of the objects it was begun
        // on, which the command may take out or move in their list.)
        if self.area_views.values().any(area_view::AreaView::wheel_scaling) {
            area_view::commit_wheel_scales(self);
        }
        self.warn_shadowing(&cmd);
        // Claimed areas kept read-only, protected names asked about.
        claims::gate(self, &cmd)?;
        // (One of Edit Areas Together's: its step kept for its Cancel All.)
        let ours = tool_sections::marked(self, &cmd);
        // (Where what the open Properties windows show goes.)
        let followed = blueprint::follow::followed(self, &cmd.edits);
        let Some(ws) = &mut self.ws else { return Ok(()) };
        // One of the game's blueprints, open to look at: nothing changes it.
        let viewed = |e: &mg_edit::Edit| match e {
            mg_edit::Edit::SetField { key, .. }
            | mg_edit::Edit::InsertItem { key, .. }
            | mg_edit::Edit::RemoveItem { key, .. } => ws.is_viewed(key),
            mg_edit::Edit::SetResource { .. } => false,
        };
        if cmd.edits.iter().any(viewed) {
            return Ok(());
        }
        let custom_tlk = cmd.edits.iter().any(
            |e| matches!(e, mg_edit::Edit::SetField { label, .. } if label == "Mod_CustomTlk"),
        );
        let derived = blueprint::derived_of(&cmd);
        let tagged = (tag_clash::made_by(ws, &cmd.edits), format!("“{}”", cmd.label));
        // (What no longer goes with a step of the history is let go of.)
        self.typed.prune(ws.undo_depth(), ws.redo_depth());
        ws.apply(cmd)?;
        self.typed.applied();
        if ours {
            tool_sections::made(self);
        }
        blueprint::follow::retarget(self, followed);
        blueprint::after_apply(self, derived);
        tag_clash::check(self, &tagged.1, tagged.0, false);
        if custom_tlk && self.ws.as_mut().is_some_and(|ws| ws.flush().is_ok()) {
            self.load_custom_tlk();
        }
        self.sync_haks();
        Ok(())
    }

    /// Puts the script editors' unsaved text into the module (one undoable
    /// command): the scripts it stored.
    pub(crate) fn store_script_text(&mut self) -> Vec<ResKey> {
        if self.ws.is_none() {
            return Vec::new();
        }
        let mut edits = Vec::new();
        for (key, buf) in self.scripts.iter_mut().filter(|(_, b)| b.module_dirty()) {
            edits.push(mg_edit::Edit::SetResource { key: *key, data: Some(buf.mark_saved()) });
            if let Some(w) = buf.unwritable(*key) {
                self.log.warn(w);
            }
        }
        let stored: Vec<ResKey> = edits
            .iter()
            .filter_map(|e| match e {
                mg_edit::Edit::SetResource { key, .. } => Some(*key),
                _ => None,
            })
            .collect();
        if !edits.is_empty() {
            let n = edits.len();
            if let Err(e) = self.apply(Command::new(format!("Save {n} script(s)"), edits)) {
                self.log.error(e.to_string());
            }
        }
        stored
    }

    fn choose_save_location(&mut self) -> Option<ModuleLocation> {
        let suggested = self.module_path().or_else(|| {
            let name = self
                .ws
                .as_ref()?
                .module
                .info()
                .ok()?
                .root
                .locstring("Mod_Name")?
                .text_in(mg_core::Language::ENGLISH, mg_core::Gender::Male, text::game_codepage())?
                .into_owned();
            let dir = self.install.as_ref()?.user_folder("modules")?;
            Some(dir.join(format!("{name}.mod")))
        });
        let path = self.dialogs.save_file(FileKind::Module, suggested.as_deref())?;
        Some(if path.extension().is_some() {
            ModuleLocation::Archive(path)
        } else {
            ModuleLocation::Folder(path)
        })
    }

    /// A Save As dialog can point back to this module, including through a
    /// link. Keep the current nasher target and ask the usual save questions.
    fn save_as_chosen(&mut self, loc: ModuleLocation) {
        let same = self.ws.as_ref().and_then(|w| w.module.location.as_ref()).is_some_and(|old| {
            std::mem::discriminant(old) == std::mem::discriminant(&loc)
                && same_path(old.path(), loc.path())
        });
        self.request_save((!same).then_some(loc), None);
    }

    fn request_save(&mut self, to: Option<ModuleLocation>, next: Option<Box<Action>>) {
        if self.refuse_save_under_hak() {
            return;
        }
        // Choose a new module's location before asking a plugin. A held
        // save must resume with both the same destination and the same
        // action to run after the haks finish.
        let to = if to.is_none() && self.ws.as_ref().is_some_and(|ws| ws.module.location.is_none())
        {
            let Some(loc) = self.choose_save_location() else { return };
            Some(loc)
        } else {
            to
        };
        let resume = || match (&to, &next) {
            (None, None) => Action::Save,
            (None, Some(next)) => Action::SaveThen(next.clone()),
            (Some(loc), None) => Action::SaveAt(loc.clone()),
            (Some(loc), Some(next)) => Action::SaveAtThen(loc.clone(), next.clone()),
        };
        if (to.is_none() && claims::hold_save(self, resume()))
            || plugin_events::hold_save(self, resume())
            || (to.is_none() && bake_view::hold_save(self, resume()))
        {
            return;
        }
        self.module_failed = None;
        let logged = self.log.entries.len();
        // Recheck after Save Anyway and before any side files are written.
        let written = if let Some(ModuleLocation::Folder(dir)) = &to
            && let Some(ws) = &self.ws
            && ws.module.location.as_ref() != to.as_ref()
            && let Err(e) = mg_module::folder::check_new_destination(
                dir,
                !self.settings.no_mod_beside_folder,
                !self.settings.no_backups,
            ) {
            self.log.error(format!("Cannot save to {}: {e}", dir.display()));
            false
        } else {
            self.save(to)
        };
        if let Some(next) = next {
            self.when_saved(move |app, _| app.saved_then(*next, logged, written));
        }
    }

    /// Whether the module write succeeded. Hak writes can still be in progress.
    fn save(&mut self, to: Option<ModuleLocation>) -> bool {
        if self.refuse_save_under_hak() {
            return false;
        }
        // (A Ctrl + wheel scaling still under way is part of what is saved,
        // and so is Q and E's turning.)
        area_view::commit_wheel_scales(self);
        area_view::commit_key_turns(self);
        // (And a NUI designer's field still typed in.)
        nui_view::store_typed(self);
        // Options > General: Build module on save.
        if self.settings.build_on_save && self.ws.is_some() {
            build_view::build_on_save(self);
        }
        // Script editors' unsaved text goes into the module first, as saving
        // everything means; so does the talk table, a file of its own.
        let stored = self.store_script_text();
        // (Compiling on save off: the Compiler tab says they weren't.)
        if !self.settings.auto_compile {
            stored.iter().for_each(|k| self.script_tools.saved_not_compiled(*k));
        }
        // Options › Script Editor › Automatically Compile Scripts on Save:
        // the scripts whose text was just stored are compiled before the
        // module is written (saving the module, not only a script's own
        // Save, is a save).
        let stored = match self.settings.auto_compile && !stored.is_empty() {
            // (With the scripts that include them: theirs are older too.)
            true => self.with_includers(&stored).unwrap_or_default(),
            false => Vec::new(),
        };
        if !stored.is_empty() {
            let (compiled, _) = script_view::compile_stale(self, &stored);
            if !compiled.is_empty() {
                self.log.info(format!("Compiled on save: {}", transfer::listed(&compiled)));
            }
            // (Each failure's error in Compiler, as its own Compile says.)
            let mut failed = Vec::new();
            for k in stored.iter().filter(|k| !compiled.contains(&k.resref.to_string())) {
                if let Some(e) = self.script_failure(*k) {
                    self.note_failure(*k, e);
                    failed.push(k.resref.to_string());
                }
            }
            if !failed.is_empty() {
                self.log.error(format!(
                    "Did not compile (saved as they are; Compile in the script's editor says why): {}",
                    transfer::listed(&failed)
                ));
            }
        }
        // (New Line's lines of the tables saved below go into the talk
        // table first, which is saved before them.)
        for at in 0..self.tables.len() {
            if self.tables[at].has_unsaved()
                && let Err(e) = table_view::add_pending_lines(self, at)
            {
                self.log.error(format!("{}: {e}", self.tables[at].key));
            }
        }
        // (A talk table with lines typed for the module's fields that can't
        // be saved stops the module's save: its fields would name lines
        // the table hasn't.)
        if !talk_view::save(self) && self.talk.as_ref().is_some_and(|t| t.has_typed_unsaved()) {
            self.log.error(
                "The module was not saved: its talk table, which has lines typed for its fields, could not be (see above)",
            );
            return false;
        }
        // (Tables first: one of a hak's is saved into the hak, which is
        // then written; one of the module's is a step saved below. The
        // haks are written last, as jobs: `save_haks`.)
        let haks = self.save_side_docs();
        // (The recovery copy of where it is saved from: named by that
        // place, which Save As leaves.)
        let copy_before = self.recovery_archive();
        let Some(ws) = &mut self.ws else {
            self.save_haks(haks, false);
            return true;
        };
        // The custom palettes, as Aurora keeps them: the entries of the
        // blueprints added, changed or deleted since the module was opened
        // or saved are brought up to date, and nothing else is touched
        // (Build's Palettes makes them anew).
        if let Some(game) = &self.game
            && let Err(e) = ws.update_custom_palettes(game)
        {
            self.log.error(format!("Custom palettes: {e}"));
        }
        // Options › General: the module as it was, kept as
        // `<name>.BackupMod` (Aurora's name) before it is overwritten.
        if !self.settings.no_backups
            && let Some(ModuleLocation::Archive(p)) = to.as_ref().or(ws.module.location.as_ref())
            && p.is_file()
        {
            let backup = p.with_extension("BackupMod");
            if let Err(e) = std::fs::copy(p, &backup) {
                self.log.warn(format!("{}: {e}", backup.display()));
            }
        }
        let result = match to {
            Some(loc) => ws.save_as(&loc),
            None => ws.save(),
        };
        let module_saved = result.is_ok();
        match result {
            Ok(()) => {
                self.properties_changed.values_mut().for_each(|c| c.saved = true);
                let path = self.module_path().unwrap_or_default();
                self.log.info(format!("Saved {}", path.display()));
                self.settings.remember_saved(&path);
                self.forget_recovery();
                // (Saved elsewhere, or a new module's first save: the copy
                // made under its old place holds work that is saved now,
                // and was offered as unsaved at the next start.)
                if let Some((archive, note)) = copy_before {
                    recovery::Copy { archive, note }.remove();
                }
                self.keep_locks();
                self.write_mod_beside_folder();
            }
            Err(e) => {
                self.log.error(format!("Save failed: {e}"));
                if matches!(e, mg_edit::EditError::Module(mg_module::ModuleError::ChangedOnDisk(_)))
                {
                    self.log.warn(
                        "The module was not written. Review the outside changes, reopen the module, \
                         or save a copy elsewhere.",
                    );
                }
            }
        }
        self.take_project_warnings();
        self.refresh_module_layer();
        // (The haks last, as jobs, the module written: a hak's that fails
        // or is canceled leaves the module saved. The plugins are told of
        // the save once they are written, and what the save was for goes
        // on then: `when_saved`.)
        self.save_haks(haks, module_saved);
        module_saved
    }

    /// The file that keeps the locks of the open project, if it is one.
    fn locks_file(&self, m: &Module) -> Option<PathBuf> {
        let root = m.project.as_ref()?.root().to_path_buf();
        Some(mg_module::locks::file(self.locks_dir.as_deref()?, &root))
    }

    /// Puts a project's locked objects back on them: the project's files
    /// don't carry the lock ([`mg_module::locks`]).
    fn restore_locks(&mut self, m: &mut Module) {
        let Some(path) = self.locks_file(m) else { return };
        // (One that can't be read is kept beside it as `.unreadable` and
        // said: its objects come back unlocked.)
        let locks = mg_module::locks::try_read(&path).unwrap_or_else(|e| {
            self.log.warn(format!(
                "The project's locked objects could not be read ({e}): none is locked; the \
                 file is kept as .unreadable"
            ));
            mg_module::locks::read(&path)
        });
        let found = m.restore_locks(&locks);
        if found < locks.len() {
            trace::note(format!("locks: {found} of {} found again", locks.len()));
        }
    }

    /// Keeps the open project's locked objects in Moonglow's folder, after
    /// it was saved (its files don't carry them).
    fn keep_locks(&mut self) {
        let Some(ws) = self.ws.as_ref() else { return };
        let Some(path) = self.locks_file(&ws.module) else { return };
        let root = ws.module.project.as_ref().map(|p| p.root().to_path_buf()).unwrap_or_default();
        let locks = mg_module::locks::module_locks(&ws.module);
        if let Err(e) = mg_module::locks::write(&path, &root, &locks) {
            self.log.warn(format!("The locked objects could not be kept: {}: {e}", path.display()));
        }
    }

    /// A module that is a folder (and no nasher project, which packs its
    /// own target) is written as `<folder>.mod` beside the folder too when
    /// it is saved, as Aurora saves a module directory; unless Options ›
    /// General switches that off.
    fn write_mod_beside_folder(&mut self) {
        let Some(ws) = self.ws.as_ref().filter(|_| !self.settings.no_mod_beside_folder) else {
            return;
        };
        let Some(ModuleLocation::Folder(dir)) = &ws.module.location else { return };
        if ws.module.project.is_some() {
            return;
        }
        // (The .mod of its name there, in any case: `Castle/` beside
        // `castle.mod` is written as `castle.mod`.)
        let path = mg_module::folder::mod_beside(dir);
        // (As saving a .mod: the one there kept as its backup, and the new
        // one written beside it, then moved into its place.)
        if !self.settings.no_backups && path.is_file() {
            let backup = path.with_extension("BackupMod");
            if let Err(e) = std::fs::copy(&path, &backup) {
                self.log.warn(format!("{}: {e}", backup.display()));
            }
        }
        let written = (ws.module.to_archive_bytes().map_err(|e| e.to_string()))
            .and_then(|b| mg_module::write_replacing(&path, &b).map_err(|e| e.to_string()));
        match written {
            Ok(()) => self.log.info(format!("Wrote {}", path.display())),
            Err(e) => self.log.error(format!("{}: {e}", path.display())),
        }
    }

    /// Says in the log that the project file (`moonglow.toml`) was read
    /// (`again`: when it or the files beside it changed; `had`: whether
    /// it was there before), and what in them was not understood.
    pub(crate) fn log_project_file(&mut self, again: bool, had: bool) {
        let Some(ws) = &self.ws else { return };
        let p = &ws.module.project_file;
        // (Beside a .mod, the module's own: `krezk.moonglow.toml`.)
        let name = (p.place().map(|place| place.team_name()))
            .unwrap_or_else(|| mg_module::project_file::FILE_NAME.into());
        match (p.found, again && had) {
            (true, false) => self.log.info(format!("The project's rules are read from {name}")),
            (true, true) => self.log.info(format!("{name} changed: its rules are read again")),
            (false, true) => self.log.info(format!("{name} is gone: no project rules now")),
            (false, false) => {}
        }
        let described = p.variables.described.len();
        let file = p.variables.file();
        if p.variables_found {
            self.log.info(format!(
                "{described} variable{} described in {file}",
                if described == 1 { "" } else { "s" }
            ));
        }
        for e in &p.errors {
            self.log.error(format!("{e} (its rules are left out)"));
        }
        for w in &p.warnings {
            self.log.warn(w.clone());
        }
    }

    /// Logs (and clears) what the open nasher project has to say.
    fn take_project_warnings(&mut self) {
        let Some(ws) = &mut self.ws else { return };
        // (And a module folder's: a resource there under two spellings.)
        if let Some(folder) = ws.module.folder.as_mut() {
            for w in std::mem::take(&mut folder.warnings) {
                self.log.warn(w);
            }
        }
        let Some(project) = ws.module.project.as_mut() else { return };
        // (The left-out files are counted there, and listed in Problems.)
        let left_out = project.left_out_lines();
        for mut w in std::mem::take(&mut project.warnings) {
            if left_out.contains(&w) {
                w = format!("{w} Problems ({}) shows which.", problems::NASHER);
            }
            self.log.warn(w);
        }
    }

    /// Build › Add Left-Out Files to nasher.cfg (see
    /// [`mg_module::nasher::Project::take_in_left_out`]); the files are then
    /// read as files added to the tree.
    fn take_in_left_out(&mut self) {
        let Some(project) = self.ws.as_mut().and_then(|ws| ws.module.project.as_mut()) else {
            return;
        };
        match project.take_in_left_out() {
            Ok(Some(line)) => {
                let said = match line.matches("include = ").count() {
                    1 => line,
                    n => format!("{n} include lines"),
                };
                self.log.info(format!("nasher.cfg: added {said}"));
                self.reload_project_files();
            }
            Ok(None) => self.log.info("The project's include leaves no file out"),
            Err(e) => self.log.error(e.to_string()),
        }
    }

    /// Build › Pack *file*: writes a nasher project's module file (its
    /// target's `file`), scripts compiled, as `nasher pack` would. Returns
    /// where it went.
    fn pack_target(&mut self) -> Option<PathBuf> {
        self.compile_uncompiled();
        let ws = self.ws.as_mut()?;
        if let Err(e) = ws.flush() {
            self.log.error(e.to_string());
            return None;
        }
        // (The models kept as text compiled on the way in, where the
        // project file asks: `[pack] compile_models`.)
        let game = self.game.as_deref();
        let lookup = |name: &str, t: ResType| {
            game.and_then(|g| g.resman.get_named(name, t).ok()).map(|d| d.into_owned())
        };
        match ws.module.target_archive_with(&lookup) {
            Ok(Some((path, bytes, models))) => {
                // (Whole or not at all: the module packed before is not
                // left cut short.)
                let written = mg_module::write_replacing(&path, &bytes);
                match written {
                    Ok(()) => {
                        let what = "the project";
                        if !models.is_empty()
                            && let Some(sorted) =
                                model_view::CompiledModels::sort(&mut self.log, what, models)
                        {
                            sorted.say(&mut self.log);
                        }
                        self.log.info(format!("Packed {}", path.display()));
                        Some(path)
                    }
                    Err(e) => {
                        self.log.error(format!("{}: {e}", path.display()));
                        None
                    }
                }
            }
            Ok(None) => {
                self.log.error("Pack: the module isn't in a nasher project");
                None
            }
            Err(e) => {
                self.log.error(format!("Pack: {e}"));
                None
            }
        }
    }

    /// Compiles the scripts that have no compiled version (a project's tree
    /// holds none).
    fn compile_uncompiled(&mut self) {
        let external = self.external_compiler();
        let debug = self.settings.debug_info;
        // (Noted as compiled, as Compile All notes them: it passes over
        // them next.)
        let file = self.remembered_scripts(external.as_ref());
        let known = self.script_stamps.clone();
        let (Some(ws), Some(game)) = (&mut self.ws, &self.game) else { return };
        let Ok(pass) = ws.derive(|module| {
            let uncompiled = mg_module::build::uncompiled(module);
            mg_module::build::compile_changed(
                module,
                &game.resman,
                external.as_ref(),
                &known,
                Some(uncompiled),
                debug,
            )
        }) else {
            return;
        };
        self.keep_compiled(pass.now, file.as_deref());
        let results = pass.results;
        let failed = results.iter().filter(|r| r.result.is_err()).count();
        if failed > 0 {
            self.log.warn(format!("{failed} script(s) didn't compile; see Build › Compile"));
        }
    }

    /// The external compiler chosen in Options › Script Editor, told where
    /// the game, the user folder and the module's haks are; `None`: the
    /// built-in compiler.
    pub(crate) fn external_compiler(
        &mut self,
    ) -> Option<mg_module::external_compiler::ExternalCompiler> {
        let program = self.settings.external_compiler.clone()?;
        let haks = self.listed_haks();
        let install = self.install.as_ref();
        let haks = haks.iter().filter_map(|h| install?.find_hak(h)).collect();
        Some(mg_module::external_compiler::ExternalCompiler {
            program,
            arguments: self.settings.external_compiler_args.clone(),
            game: install.map(|i| i.root.clone()),
            user: install.and_then(|i| i.user_dir.clone()),
            haks,
            debug: self.settings.debug_info,
        })
    }

    /// Compile All Scripts, as a job: the bytecode that changed is stored
    /// through one undoable command when it is done. A script is passed
    /// over where it, and what it includes, is as it was when this window
    /// last compiled it (its stamp: `mg_module::build::script_stamps`).
    fn compile_scripts(&mut self) {
        self.compile_job(None);
    }

    /// Build › Compile Models, as a job: the module's own models kept as
    /// text are compiled (`mg_module::models`), each against its
    /// supermodel from the module, its haks or the game, and stored as
    /// one undoable command. One that can't be stays as text, and the log
    /// says why.
    fn compile_models(&mut self) {
        if self.ws.is_none() || self.game.is_none() {
            self.log.error("Compiling models needs an open module and the game data");
            return;
        }
        self.start_job(
            "Compile Models",
            |job| {
                let game = job.game.as_deref()?;
                // (Its materials too: a mesh with no render hint takes its
                // material's.)
                let files: Vec<(ResKey, &[u8])> = (job.module.keys_of(ResType::MDL))
                    .chain(job.module.keys_of(ResType::MTR))
                    .filter_map(|k| Some((*k, job.module.get(k)?)))
                    .collect();
                let lookup = |name: &str, t: ResType| {
                    game.resman.get_named(name, t).ok().map(|d| d.into_owned())
                };
                let each = |done: usize, total: usize| job.progress.advance(done, total);
                Some(mg_module::models::compile_models_each(&files, &lookup, &each))
            },
            |app, made| {
                let Some(results) = made else { return };
                let sorted = model_view::CompiledModels::sort(&mut app.log, "the module", results);
                let Some(sorted) = sorted else { return };
                let edits: Vec<_> = (sorted.made.iter())
                    .map(|(key, b)| mg_edit::Edit::SetResource { key: *key, data: Some(b.clone()) })
                    .collect();
                if !edits.is_empty()
                    && let Err(e) = app.apply(Command::new("Compile Models", edits))
                {
                    app.log.error(e.to_string());
                    return;
                }
                sorted.say(&mut app.log);
            },
        );
    }

    /// Forgets what Compile All remembers in this session, as a new
    /// session begins: what is kept in [`compiled_dir`](Self::compiled_dir)
    /// is read at the next compile.
    pub fn forget_compiled(&mut self) {
        self.script_stamps = Default::default();
    }

    /// Makes `now` what is remembered of the compiled scripts, and keeps
    /// it in `file` (what [`remembered_scripts`](Self::remembered_scripts)
    /// gave) for the next session and `mg compile`.
    fn keep_compiled(&mut self, now: mg_module::build::Remembered, file: Option<&std::path::Path>) {
        self.script_stamps = now;
        if let Some(file) = file
            && let Err(e) = self.script_stamps.write(file)
        {
            crate::trace::note(format!("compiled scripts not noted in {file:?}: {e}"));
        }
    }

    /// [`Action::NoteCompiled`]: scripts compiled one by one, noted as
    /// compiled (as Compile All notes those it compiles) where the module
    /// has the compiled script that was made of each, so that the next
    /// Compile All, here or `mg compile`, passes over them.
    pub(crate) fn note_compiled(&mut self, made: &[(ResKey, Vec<u8>)]) {
        let external = self.external_compiler();
        let file = self.remembered_scripts(external.as_ref());
        let Some(ws) = &self.ws else { return };
        let module = &ws.module;
        let stored: Vec<ResKey> = (made.iter())
            .filter(|(k, ncs)| module.get(&ResKey::new(k.resref, ResType::NCS)) == Some(&ncs[..]))
            .map(|(k, _)| *k)
            .collect();
        if stored.is_empty() {
            return;
        }
        let stamps = mg_module::build::script_stamps_of(module, &stored);
        let mut now = self.script_stamps.clone();
        for k in stored {
            now.note(module, &stamps, k);
        }
        self.keep_compiled(now, file.as_deref());
    }

    /// Makes `script_stamps` what is remembered of the module's compiled
    /// scripts for a compile with `external` (the built-in compiler
    /// without): what this session remembers if it was made with the same,
    /// else what is kept from the last session, or by `mg compile`, if
    /// that was, else nothing. Returns the file it is kept in, to write
    /// what the compile adds; None where nothing is kept (or without the
    /// game data, which nothing compiles without).
    pub(crate) fn remembered_scripts(
        &mut self,
        external: Option<&mg_module::external_compiler::ExternalCompiler>,
    ) -> Option<std::path::PathBuf> {
        let game = self.game.as_deref()?;
        // What the stamps were made with: another module, compiler,
        // setting, or game data (the haks and folders as they were read),
        // and every script is compiled again.
        let made_with = mg_module::build::made_with(
            self.module_path().as_deref(),
            external,
            self.install.as_ref().map(|i| i.root.as_path()),
            &game.resman,
        );
        if self.script_stamps.made_with != made_with {
            self.script_stamps = mg_module::build::Remembered::kept(
                self.compiled_dir.as_deref(),
                self.module_path().as_deref(),
                made_with,
            );
        }
        (self.compiled_dir.as_ref().zip(self.module_path()))
            .map(|(dir, module)| mg_module::build::Remembered::file(dir, &module))
    }

    /// Compiles scripts as a job: all of them (`None`: those changed
    /// since they were last compiled here), or those named.
    pub(crate) fn compile_job(&mut self, only: Option<Vec<ResKey>>) {
        if self.ws.is_none() || self.game.is_none() {
            self.log.error("Compiling needs an open module and the game data");
            return;
        }
        let external = self.external_compiler();
        let file = self.remembered_scripts(external.as_ref());
        let known = self.script_stamps.clone();
        let debug = self.settings.debug_info;
        let all = only.is_none();
        let title = if all { "Compile All Scripts" } else { "Compile Scripts" };
        self.start_job(
            title,
            move |job| {
                let game = job.game.as_deref()?;
                let mut staged = job.module.clone();
                let pass = mg_module::build::compile_changed_each(
                    &mut staged,
                    &game.resman,
                    external.as_ref(),
                    &known,
                    only,
                    debug,
                    &|done, total| job.progress.advance(done, total),
                );
                if job.progress.cancelled() {
                    return None;
                }
                let edits: Vec<mg_edit::Edit> = staged
                    .keys()
                    .filter(|k| matches!(k.restype, ResType::NCS | ResType::NDB))
                    .filter(|k| staged.get(k) != job.module.get(k))
                    .map(|k| mg_edit::Edit::SetResource {
                        key: *k,
                        data: staged.get(k).map(<[u8]>::to_vec),
                    })
                    .collect();
                let outcomes = mg_module::build::outcomes(&pass, &job.module, &staged);
                let mg_module::build::Pass { results, now, scripts, .. } = pass;
                Some((results, edits, now, scripts, outcomes))
            },
            move |app, made| {
                let Some((results, edits, now, scripts, outcomes)) = made else { return };
                let failed: Vec<String> = results
                    .iter()
                    .filter_map(|r| r.result.as_ref().err().map(|e| e.message.clone()))
                    .collect();
                for f in &failed {
                    app.log.error(f.clone());
                }
                // (Each once: an include's is said by every includer.)
                for (w, n) in mg_module::build::distinct_warnings(&results) {
                    app.log.warn(match n {
                        1 => w.message.clone(),
                        n => format!("{} (in {n} scripts)", w.message),
                    });
                }
                app.keep_compiled(now, file.as_deref());
                // (Compiled scripts whose bytes changed; debug files said
                // apart, only when there are any.)
                let changed = outcomes.iter().filter(|o| o.compiled.is_changed()).count();
                let debug = outcomes.iter().filter(|o| o.debug.is_changed()).count();
                let debug = match debug {
                    0 => String::new(),
                    n => format!(", {n} debug files changed"),
                };
                if !edits.is_empty()
                    && let Err(e) = app.apply(Command::new("Compile scripts", edits))
                {
                    app.log.error(e.to_string());
                }
                let left = scripts.saturating_sub(results.len());
                let unchanged = match all && left > 0 {
                    true => format!("; {left} as they were when last compiled, left alone"),
                    false => String::new(),
                };
                let details = outcomes.iter().map(mg_module::build::Outcome::line).collect();
                app.log.info_with(
                    format!(
                        "Compiled {} scripts: {} failed, {changed} changed{debug}{unchanged}",
                        results.len(),
                        failed.len()
                    ),
                    details,
                );
            },
        );
    }

    /// Whether a test may write the module `name` and start the game on
    /// it, as to games running that Moonglow did not start (GitHub issue
    /// 6): not under one started on that module (closed first, as one
    /// Moonglow started); under any other, with a warning (one started
    /// from the game's own menu may have it open). Read only: a game is
    /// never stopped.
    fn other_game_allows(&mut self, name: &str) -> bool {
        let others = test_module::other_games();
        if let Some(game) = others.iter().find(|g| g.plays(name) == Some(true)) {
            self.log.warn(format!(
                "A game is running on {name} (process {}), not started by Moonglow: close it, then test again (the test would write the module under it)",
                game.pid
            ));
            return false;
        }
        if !others.is_empty() {
            let pids: Vec<String> = others.iter().map(|g| g.pid.to_string()).collect();
            self.log.warn(format!(
                "A game is running that Moonglow did not start (process {}): if it has {name} open, close it and test again, for the module is written under it",
                pids.join(", ")
            ));
        }
        true
    }

    /// Before Test Module's save, which writes the module where the game
    /// reads it: whether a test may go on, as to the games running (one
    /// Moonglow started for a test, one started otherwise on this module).
    /// A nasher project's packed module is looked at once packed, before
    /// it is copied there.
    pub(crate) fn test_may_start(&mut self) -> bool {
        if self.game_still_running() {
            return false;
        }
        if self.ws.as_ref().is_some_and(|ws| ws.module.project.is_some()) {
            return true;
        }
        let modules = self.install.as_ref().and_then(|gi| gi.user_folder("modules"));
        let name =
            modules.zip(self.module_path()).and_then(|(m, p)| test_module::module_name(&m, &p));
        let Some(name) = name else { return true };
        let allowed = self.other_game_allows(&name);
        self.test_checked = allowed.then_some(name);
        allowed
    }

    /// Whether the game started for the last test is still running, said
    /// in the log if so: no other test starts meanwhile.
    fn game_still_running(&mut self) -> bool {
        if self.local_run_under_way() {
            self.log.warn(
                "Test Module: the local server of the last test is still running: close the game \
                 (or Build › Stop Test Server), then test again",
            );
            return true;
        }
        let running = test_module::game_running();
        if running {
            self.log.warn(
                "The game started for the last test is still running: close it, then test \
                 again (a second test would write the module under it)",
            );
        }
        running
    }

    /// Starts the game on the saved module (Test Module).
    fn test_module(&mut self, choose: bool) {
        if self.game_still_running() {
            return;
        }
        // NUI windows changed since their last build are built first, so the
        // game opens what the Creator shows, and saved with the module (which
        // Test Module saved before this); one that can't be built is named.
        let stale =
            self.ws.as_ref().map(|ws| nui_view::stale_windows(&ws.module)).unwrap_or_default();
        for name in &stale {
            nui_view::generate(self, name, false);
        }
        if !stale.is_empty() {
            if self.save(None) {
                self.when_saved(move |app, saved| {
                    if saved && !app.module_unsaved() {
                        app.test_saved_module(choose);
                    } else {
                        app.log.error(
                            "Test Module: save the module and its haks before starting the game.",
                        );
                    }
                });
            }
            return;
        }
        self.test_saved_module(choose);
    }

    /// Test Module once the module is saved: the game started on it (a
    /// nasher project packed first).
    fn test_saved_module(&mut self, choose: bool) {
        if let Some(ws) = &self.ws {
            let left = nui_view::stale_windows(&ws.module);
            if !left.is_empty() {
                self.log.warn(format!(
                    "NUI windows not built (fix their problems in the NUI Creator): {}; the \
                     game runs what was last built",
                    left.join(", ")
                ));
            }
        }
        // (Options › Test Module: a command of the builder's own, on the
        // module where it is saved, a nasher project's packed.)
        if self.settings.test_starts == settings::TestStarts::Command {
            let path = match self.ws.as_ref().is_some_and(|ws| ws.module.project.is_some()) {
                true => self.pack_target(),
                false => self.module_path(),
            };
            match path {
                Some(path) => self.test_by_command(&path),
                None => self.log.error("Test Module: save the module first"),
            }
            return;
        }
        let Some(install) = self.install.clone() else {
            self.log.error("Test Module needs the game");
            return;
        };
        let Some(client) = test_module::client_binary(install.root.as_path()) else {
            self.log.error(format!(
                "Test Module: no game client in {}",
                install.root.as_path().display()
            ));
            return;
        };
        let (Some(user), Some(modules)) =
            (install.user_dir.clone(), install.user_folder("modules"))
        else {
            self.log.error("Test Module needs the game's user folder (Options › Folders)");
            return;
        };
        let user = user.as_path();
        // A nasher project is packed into the modules folder, as nasher's
        // install does.
        if self.ws.as_ref().is_some_and(|ws| ws.module.project.is_some()) {
            let Some(packed) = self.pack_target() else { return };
            let Some(file) = packed.file_name() else { return };
            let name = packed.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            if !self.other_game_allows(&name) {
                return;
            }
            let dest = modules.join(file);
            let copied = std::fs::create_dir_all(&modules)
                .and_then(|()| std::fs::copy(&packed, &dest).map(|_| ()));
            if let Err(e) = copied {
                self.log.error(format!("Test Module: {}: {e}", dest.display()));
                return;
            }
            self.log.info(format!("Installed {}", dest.display()));
            self.test_with_content(&client, user, &name, choose);
            return;
        }
        let Some(path) = self.module_path() else {
            self.log.error("Test Module: save the module in the game's modules folder first");
            return;
        };
        let Some(name) = test_module::module_name(&modules, &path) else {
            self.log.error(format!(
                "Test Module: the game loads modules from {}; save the module there",
                modules.display()
            ));
            return;
        };
        // (Looked at before Test Module's save; else now.)
        if self.test_checked.take().as_deref() != Some(name.as_str())
            && !self.other_game_allows(&name)
        {
            return;
        }
        self.test_with_content(&client, user, &name, choose);
    }

    /// Test From Here: the module as it is now, not saved, written to the
    /// modules folder as [`test_module::FROM_HERE`] with its start moved,
    /// and the game started on it.
    fn test_from_here(&mut self, area: mg_core::ResRef, at: [f32; 3], facing: f32, choose: bool) {
        if self.game_still_running() {
            return;
        }
        let Some(install) = self.install.clone() else {
            self.log.error("Test From Here needs the game");
            return;
        };
        let (Some(client), Some(user)) =
            (test_module::client_binary(install.root.as_path()), install.user_dir.clone())
        else {
            self.log.error("Test From Here: no game client, or no user folder (Options › Folders)");
            return;
        };
        if !self.other_game_allows(test_module::FROM_HERE) {
            return;
        }
        let bytes = self.test_from_here_archive(area, at, facing);
        let modules = install.user_folder("modules").unwrap_or_else(|| user.join("modules"));
        let dest = modules.join(format!("{}.mod", test_module::FROM_HERE));
        let written = bytes.and_then(|b| {
            mg_module::write_replacing(&dest, &b).map_err(|e| format!("{}: {e}", dest.display()))
        });
        match written {
            Ok(()) => {
                self.log.info(format!(
                    "Testing from {area} ({:.1}, {:.1}): {} has the module as it is now",
                    at[0],
                    at[1],
                    dest.display()
                ));
                if self.settings.test_starts == settings::TestStarts::Command {
                    self.test_by_command(&dest);
                } else {
                    self.test_with_content(&client, &user, test_module::FROM_HERE, choose);
                }
            }
            Err(e) => self.log.error(format!("Test From Here: {e}")),
        }
    }

    /// The module Test From Here plays: as it is now (script editors' text
    /// and uncompiled scripts compiled, nothing saved), its start moved; a
    /// nasher project's packed as its target.
    pub fn test_from_here_archive(
        &mut self,
        area: mg_core::ResRef,
        at: [f32; 3],
        facing: f32,
    ) -> Result<Vec<u8>, String> {
        self.store_script_text();
        self.compile_uncompiled();
        let ws = self.ws.as_mut().ok_or("no module")?;
        ws.flush().map_err(|e| e.to_string())?;
        let mut m = ws.module.clone();
        m.set_start(area, at, facing).map_err(|e| e.to_string())?;
        match m.target_archive().map_err(|e| e.to_string())? {
            Some((_, bytes)) => Ok(bytes),
            None => m.to_archive_bytes().map_err(|e| e.to_string()),
        }
    }

    /// Reads again the haks and the override, development and portrait
    /// folders that changed on disk (and the custom talk table), and
    /// refreshes what was shown from them. Asked for (Tools › Reload
    /// Resources), it says when nothing changed.
    pub fn reload_resources(&mut self, asked: bool) {
        // (A hak written meanwhile: its size and time for plugins found
        // anew, even where the game data is busy or nothing it reads changed.)
        *self.hak_places.borrow_mut() = None;
        if !self.game_free_for(|w| w.reload = Some(asked || w.reload == Some(true))) {
            return;
        }
        let Some(game) = exclusive(&mut self.game) else { return };
        let (mut changed, error) = game.resman.reload_changes(user_content);
        if let Some(e) = &error {
            self.log.error(format!("Reload Resources: {e}"));
        }
        let tlk_now = self.tlk_stamp.as_ref().and_then(|(path, _)| {
            Some((path.clone(), std::fs::metadata(path).ok()?.modified().ok()?))
        });
        if tlk_now.is_some() && tlk_now != self.tlk_stamp {
            changed.push("custom talk table".into());
            self.custom_tlk = None;
            self.load_custom_tlk();
        }
        // (And the talk table editor's, from its own files.)
        talk_view::read_again(self);
        if changed.is_empty() {
            if asked && error.is_none() {
                self.log.info("Reload Resources: nothing changed");
            }
            return;
        }
        self.game_data_changed();
        self.log.info(format!("Reloaded {}", changed.join(", ")));
    }

    /// The 3D views' targets let go of, with egui's textures that show
    /// them (which held them on the GPU after the views were gone).
    fn let_go_of_view_targets(&mut self) {
        self.let_go_of_area_targets();
        let Some(vp) = &mut self.viewport else { return };
        for view in self.model_views.values_mut() {
            view.let_go_of_targets(vp);
        }
    }

    /// The area views' pictures' targets let go of (not while they are
    /// held: [`Moonglow::areas_held`]).
    fn let_go_of_area_targets(&mut self) {
        let Some(vp) = self.viewport.as_mut().filter(|_| !self.areas_held) else { return };
        for view in self.area_views.values_mut() {
            view.let_go_of_targets(vp);
        }
    }

    /// What was shown from the game data is shown anew: its layers changed.
    fn game_data_changed(&mut self) {
        // (Quick Open's part of the load order is read again from it.)
        self.quick_open.index.forget_game();
        if self.game_free_for(|w| w.changed = true)
            && let Some(game) = exclusive(&mut self.game)
        {
            game.invalidate();
            text::set_game_codepage(Some(game.codepage()));
        }
        // (The game's own includes and nwscript may be others now.)
        self.script_stamps = Default::default();
        self.pictures = Default::default();
        self.thumbnails.forget(self.viewport.as_ref());
        self.palettes = Default::default();
        self.palette.forget_game_data();
        self.search_kept = Default::default();
        self.area_names = Default::default();
        self.area_contents.clear();
        self.let_go_of_view_targets();
        self.model_views.clear();
        self.forget_drawn_textures();
        if !self.areas_held {
            for view in self.area_views.values_mut() {
                view.reload();
            }
        }
        self.load_order_changed();
    }

    /// The renderer's textures, which it keeps by name (one found nowhere
    /// too), forgotten: read again as the views are next drawn. For when
    /// the resources of those names may be others: a texture repainted in
    /// the override, one that was missing put there, another module's hak.
    fn forget_drawn_textures(&mut self) {
        if let Some(vp) = self.viewport.as_mut() {
            vp.renderer.clear_textures();
        }
        if !self.areas_held {
            for view in self.area_views.values_mut() {
                view.redraw_picture();
            }
        }
    }

    /// Makes the placeables of `areas` static, as one command, where
    /// nothing is lost by it (`mg_module::areas::static_plan`: not the
    /// Useable ones, those a visual transform changes, those with scripts
    /// and the like, nor those with variables, the project's rules name or
    /// whose tags the module's scripts name), and says in the log what was
    /// left, and why.
    fn static_placeables(&mut self, areas: &[mg_core::ResRef]) {
        let cp = self
            .game
            .as_deref()
            .map_or(mg_core::Codepage::WINDOWS_1252, mg_rules::GameData::text_codepage);
        // (Lights Moonglow made that flicker stay dynamic.)
        let table = self.game.as_deref().and_then(|g| g.table("placeables").ok());
        let Some(ws) = self.ws.as_mut() else { return };
        let mut rules = ws.module.project_file.make_static.clone().with_scripts(&ws.module);
        if let Some(t) = table {
            rules = rules.with_flickering_rows(&t);
        }
        let mut edits = Vec::new();
        let (mut made, mut within) = (0, 0);
        let mut left = mg_module::areas::StaticPlan::default();
        // (The first few kept by a variable or the project, by name.)
        let mut named = Vec::new();
        for &area in areas {
            let key = ResKey::new(area, ResType::GIT);
            let Ok(git) = ws.doc(&key) else { continue };
            let plan = mg_module::areas::static_plan_in(&git.root, &rules, cp);
            let list = git.root.list("Placeable List").unwrap_or(&[]);
            for &i in &plan.convert {
                let path = mg_edit::GffPath::root().item("Placeable List", i);
                for (label, value) in mg_module::areas::static_fields(&list[i]) {
                    edits.push(mg_edit::Edit::SetField {
                        key,
                        path: path.clone(),
                        label: label.into(),
                        value,
                    });
                }
            }
            for (i, why) in &plan.kept {
                use mg_module::areas::Kept;
                if matches!(
                    why,
                    Kept::Variable(_)
                        | Kept::Tag(_)
                        | Kept::ResRef(_)
                        | Kept::Script(..)
                        | Kept::Flickers
                ) {
                    let tag = list[*i].string("Tag").map(text::decode).unwrap_or_default();
                    named.push(format!("{tag} in {area}: {}", why.describe()));
                }
            }
            made += plan.convert.len();
            within += usize::from(!plan.convert.is_empty());
            left.add(&plan);
        }
        let kept = match left.left() {
            l if l.is_empty() => String::new(),
            l => format!(" (left dynamic: {l})"),
        };
        if edits.is_empty() {
            self.log.info(format!("No placeables to make static{kept}"));
        } else {
            match self.apply(Command::new("Make Placeables Static", edits)) {
                Ok(()) => {
                    let s = if made == 1 { "" } else { "s" };
                    let a = if within == 1 { "" } else { "s" };
                    self.log
                        .info(format!("Made {made} placeable{s} static in {within} area{a}{kept}"));
                }
                Err(e) => {
                    self.log.error(e.to_string());
                    return;
                }
            }
        }
        const SHOWN: usize = 8;
        for line in named.iter().take(SHOWN) {
            self.log.info(format!("Left dynamic: {line}"));
        }
        if named.len() > SHOWN {
            self.log.info(format!(
                "Left dynamic: {} more by variables, the project or scripts",
                named.len() - SHOWN
            ));
        }
    }

    /// Makes every static placeable of `areas` dynamic, as one command.
    fn dynamic_placeables(&mut self, areas: &[mg_core::ResRef]) {
        let Some(ws) = self.ws.as_mut() else { return };
        let mut edits = Vec::new();
        let mut within = 0;
        for &area in areas {
            let key = ResKey::new(area, ResType::GIT);
            let Ok(git) = ws.doc(&key) else { continue };
            let before = edits.len();
            for (i, p) in git.root.list("Placeable List").unwrap_or(&[]).iter().enumerate() {
                if p.integer("Static").unwrap_or(0) != 0 {
                    edits.push(mg_edit::Edit::SetField {
                        key,
                        path: mg_edit::GffPath::root().item("Placeable List", i),
                        label: "Static".into(),
                        value: Some(mg_gff::Value::Byte(0)),
                    });
                }
            }
            within += usize::from(edits.len() > before);
        }
        if edits.is_empty() {
            self.log.info("No static placeables to make dynamic");
            return;
        }
        let made = edits.len();
        match self.apply(Command::new("Make Placeables Dynamic", edits)) {
            Ok(()) => {
                let (s, a) = (if made == 1 { "" } else { "s" }, if within == 1 { "" } else { "s" });
                self.log.info(format!("Made {made} placeable{s} dynamic in {within} area{a}"));
            }
            Err(e) => self.log.error(e.to_string()),
        }
    }

    /// The haks Module Properties lists now, unsaved changes included.
    fn listed_haks(&mut self) -> Vec<String> {
        self.ws.as_mut().map(listed_haks).unwrap_or_default()
    }

    /// Closes the module's haks, so that another program may write over
    /// them (a project's command): whether any were closed.
    /// [`Moonglow::sync_haks`] opens them again.
    pub(crate) fn release_haks(&mut self) -> bool {
        if self.haks_layered.is_empty() {
            return false;
        }
        // (Needed now, before the command runs: not kept for later, and not
        // waited for again where other changes wait already.)
        let waiting = self.game_waits.any();
        if !waiting {
            self.release_game_data();
        }
        let Some(game) = exclusive(&mut self.game).filter(|_| !waiting) else {
            self.log.warn(
                "The module's haks stay open while the command runs: the game data is still in \
                 use",
            );
            return false;
        };
        game.resman.remove_layers(is_hak_layer);
        self.haks_layered.clear();
        // (The window takes nothing while the command runs: the area views
        // keep what they show, read again after.)
        self.areas_held = true;
        self.game_data_changed();
        true
    }

    /// Whether the area views are held ([`Moonglow::areas_held`]): for
    /// the tests.
    #[doc(hidden)]
    pub fn areas_held_for_tests(&self) -> bool {
        self.areas_held
    }

    /// The Outliner's keys' cursor, as words: for the tests.
    #[doc(hidden)]
    pub fn outliner_cursor_for_test(&self) -> Option<String> {
        self.outliner.cursor.as_ref().map(|c| format!("{c:?}"))
    }

    /// The area views held while a command had the haks closed
    /// ([`Moonglow::areas_held`]) let go of their pictures and read the
    /// area again, as the game data's change had them do.
    pub(crate) fn hold_areas_end(&mut self) {
        if !std::mem::take(&mut self.areas_held) {
            return;
        }
        self.let_go_of_area_targets();
        for view in self.area_views.values_mut() {
            view.redraw_picture();
            view.reload();
        }
    }

    /// Layers the module's haks as Module Properties lists them, when the
    /// list changed (an edit, an undo): no reopening needed.
    pub(crate) fn sync_haks(&mut self) {
        let listed = self.listed_haks();
        if listed == self.haks_layered {
            return;
        }
        // (The haks' places for plugins, found anew with the list.)
        *self.hak_places.borrow_mut() = None;
        let baked = self.ws.as_ref().and_then(|ws| ws.module.project_file.baked_rows().ok());
        if !self.game_free_for(|w| w.layers = true) {
            return;
        }
        let (Some(game), Some(gi)) = (exclusive(&mut self.game), &self.install) else { return };
        game.resman.remove_layers(is_hak_layer);
        let (missing, error) = game.resman.mount_haks(gi, &listed);
        for h in &missing {
            self.log.warn(text::capitalized(&gi.hak_not_found(h)));
        }
        if let Some(e) = &error {
            self.log.error(format!("Could not open a module hak: {e}"));
        }
        // (The bake's pending rows, over the haks' table as it is now.)
        mg_module::bake::layer_pending(&mut game.resman, Default::default(), baked.as_ref());
        self.haks_layered = listed;
        self.game_data_changed();
        self.reload_custom_tlk();
        if missing.is_empty() && error.is_none() {
            self.log.info("The haks changed: the game data now has them as listed");
        }
    }

    /// Lays the walkmesh bake's rows the haks' placeables.2da lacks yet
    /// over the game data again (`mg_module::bake::layer_pending`), from
    /// the rows file as the project file last read it: after it changed.
    pub(crate) fn sync_bake_rows(&mut self) {
        let baked = self.ws.as_ref().and_then(|ws| ws.module.project_file.baked_rows().ok());
        let Some(game) = self.game.as_deref() else { return };
        // (Nothing pending, before or now: the game data stays as it is.)
        let had = game.resman.layers().iter().any(|l| l.label == mg_module::bake::PENDING_LABEL);
        let now = baked
            .as_ref()
            .and_then(|r| mg_module::bake::pending_layer(&game.resman, Default::default(), r));
        if !had && now.is_none() {
            return;
        }
        if !self.game_free_for(|w| w.layers = true) {
            return;
        }
        let Some(game) = exclusive(&mut self.game) else { return };
        mg_module::bake::layer_pending(&mut game.resman, Default::default(), baked.as_ref());
        self.game_data_changed();
    }

    /// Every few seconds, with Options › General's reloading on: the haks
    /// and folders that changed. With it off, the project file
    /// (`moonglow.toml`) alone, as frames are drawn: a few small files,
    /// and the rules the module is worked by.
    fn reload_timer(&mut self, ui: &egui::Ui) {
        // A look at the module's files under way: taken once it is done
        // (its thread asks for the frame then; this is in case it can't).
        // (Not a frame every 50 ms while it goes on: where a frame is
        // thought to take longer, as in the UI tests, that was a frame at
        // once, frame after frame, until it was done.)
        if self.take_looked(ui.ctx()) {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
        }
        // (Whether blueprints read again changed their palettes.)
        if self.look_at_palettes() {
            ui.ctx().request_repaint();
        }
        // (The tilesets open in their editor, changed outside: with or
        // without game data, as their watch heard it.)
        self.reload_changed_tilesets(ui.ctx());
        // (Not under a job, which reads the game data and the module.)
        if self.busy() {
            return;
        }
        // (Scripts read again from outside, compiled a few a frame.)
        if self.compile_outside_step() {
            ui.ctx().request_repaint();
        }
        let every = std::time::Duration::from_secs(3);
        let now = std::time::Instant::now();
        let off = self.settings.no_auto_reload || self.game.is_none();
        // (A watch asks for a frame when it hears a change, which is
        // looked at then, not when the few seconds' look is due.)
        self.outside.repaint = Some((ui.ctx().clone(), self.background_jobs));
        let heard = !off && self.heard_outside();
        if self.reload_checked.is_some_and(|t| now.duration_since(t) < every) && !heard {
            if !off {
                ui.ctx().request_repaint_after(every);
            }
            return;
        }
        if !heard {
            self.reload_checked = Some(now);
        }
        // (The project's own plugins changed on disk: read again, and
        // asked about where they are not as they were allowed.)
        self.project_plugins_changed();
        if off {
            self.reread_project_file();
            return;
        }
        self.reload_changed_content();
        self.reload_changed_files();
        ui.ctx().request_repaint_after(every);
    }

    /// Options › Test Module's command run on the module at `path` (its
    /// file or folder, named by its stem), and the game joining its server
    /// where Then start the game is on ([`test_command`]).
    fn test_by_command(&mut self, path: &std::path::Path) {
        let line = self.settings.test_command.trim().to_string();
        if line.is_empty() {
            self.log.error("Test Module: Options › Test Module has no command to run");
            return;
        }
        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let join = if self.settings.test_joins {
            let install = self.install.as_ref();
            let client = install.and_then(|i| test_module::client_binary(i.root.as_path()));
            let user = install.and_then(|i| i.user_dir.clone());
            let (Some(client), Some(user)) = (client, user) else {
                self.log.error(
                    "Test Module: no game client, or no user folder (Options › Folders), to \
                     join the server with",
                );
                return;
            };
            if !self.other_game_allows(&name) {
                return;
            }
            let address = match self.settings.test_address.trim() {
                "" => test_module::DEFAULT_ADDRESS.to_string(),
                typed => typed.to_string(),
            };
            Some(test_command::Join {
                client,
                user,
                address,
                password: self.settings.test_password.clone(),
                steam: self.settings.test_through_steam(),
            })
        } else {
            None
        };
        test_command::start(self, &line, path, &name, join);
    }

    /// Starts the game for a test ([`Moonglow::launch_test`]). For a
    /// module whose project names an NWSync server, the game can't read
    /// that content on a module of its own: the haks the server hands out
    /// are written from it first (a job: the first time, gigabytes; then
    /// only a hak a newer manifest changed), and the game is given a user
    /// directory of Moonglow's that is the player's own but for its hak
    /// and talk table folders ([`test_module::content_user_dir`]).
    fn test_with_content(
        &mut self,
        client: &std::path::Path,
        user: &std::path::Path,
        name: &str,
        choose: bool,
    ) {
        let uses =
            (self.ws.as_ref()).is_some_and(|ws| ws.module.project_file.nwsync_settings().is_some());
        let Some(install) = self.install.clone().filter(|_| uses) else {
            self.launch_test(client, user, name, choose);
            return;
        };
        let Some(dir) =
            mg_module::build::cache_dir().map(|d| d.join(test_module::CONTENT_USER_DIR))
        else {
            self.log.error("Test Module: no cache folder to write the module's NWSync haks into");
            return;
        };
        let (client, real, name) = (client.to_path_buf(), user.to_path_buf(), name.to_string());
        self.start_job(
            test_module::WRITE_TITLE,
            move |ctx| -> Result<(std::path::PathBuf, String), String> {
                let progress = |p: mg_nwsync::haks::Progress| {
                    ctx.progress.step((p.bytes >> 20) as usize, (p.of_bytes >> 20) as usize);
                    ctx.progress.say(format!(
                        "writing haks: {} of {}, {} of {} MB",
                        p.haks,
                        p.of_haks,
                        p.bytes >> 20,
                        p.of_bytes >> 20
                    ));
                };
                let stop = || ctx.progress.cancelled();
                let o = mg_module::nwsync_content::WriteOptions {
                    progress: &progress,
                    stop: &stop,
                    ..Default::default()
                };
                let said = test_module::with_content(&ctx.module, &install, &real, &dir, &o)?;
                Ok((dir, said))
            },
            move |app, made| match made {
                Ok((dir, said)) => {
                    // (What was written, then each file on disk used over
                    // the manifest: an entry each.)
                    for line in said.lines() {
                        app.log.info(format!("Test Module: {line}"));
                    }
                    app.launch_test(&client, &dir, &name, choose);
                }
                Err(e) => app.log.error(format!("Test Module: the module's NWSync content: {e}")),
            },
        );
    }

    fn launch_test(
        &mut self,
        client: &std::path::Path,
        user: &std::path::Path,
        name: &str,
        choose: bool,
    ) {
        // (A command of Options › Test Module still running from the last
        // test: stopped first, as the next test of its own would.)
        test_command::stop_last(self);
        // (Through Steam where Moonglow reads the Workshop too: the test
        // and the views show the same content.)
        let steam = self.settings.test_through_steam();
        // (A project that uses NWNX: served by a local server with it.)
        if self.test_on_local_server(client, user, name, steam) {
            return;
        }
        match test_module::command(client, user, name, choose, steam).spawn() {
            Ok(game) => {
                test_module::let_game_run(game);
                self.log.info(format!("Testing {name}"));
                if let Some(line) = test_module::steam_line(client, steam) {
                    self.log.info(line);
                }
                // Options > General: Minimize Toolset on test module.
                self.minimize_requested = self.settings.minimize_on_test;
            }
            Err(e) => self.log.error(format!("Test Module: {}: {e}", client.display())),
        }
    }

    /// Test Module for a project whose `[nwnx]` uses NWNX, on Linux: the
    /// module served by a private server with NWNX in a folder of
    /// Moonglow's ([`test_module::LocalRun`]), and the game joining it at
    /// the character list once the module is loaded. Whether it was taken
    /// this way (or stopped by an error, said in the Log); `false`: the
    /// game tests the module itself, as without NWNX.
    fn test_on_local_server(
        &mut self,
        client: &std::path::Path,
        user: &std::path::Path,
        name: &str,
        steam: bool,
    ) -> bool {
        use mg_module::nwnx;
        let Some(ws) = self.ws.as_ref() else { return false };
        let project = &ws.module.project_file;
        if project.nwnx.use_nwnx != Some(true) {
            return false;
        }
        let resolved = nwnx::resolve(
            project,
            &nwnx::Options { module: Some(&ws.module), live: true, ..Default::default() },
        );
        let root = ws.module.location.as_ref().and_then(|l| {
            mg_module::project_file::ProjectFile::root_of(l).map(std::path::Path::to_path_buf)
        });
        for n in &resolved.notes {
            let text = format!("Test Module: {}", text::capitalized(&n.text));
            match n.level {
                nwnx::Level::Error => self.log.error(text),
                nwnx::Level::Warning if n.text == nwnx::LINUX_ONLY => {
                    if !std::mem::replace(&mut self.nwnx_linux_said, true) {
                        self.log.warn(text);
                    }
                }
                nwnx::Level::Warning => self.log.warn(text),
                nwnx::Level::Info => self.log.info(text),
            }
        }
        if resolved.failed() {
            self.log.error("Test Module: the game was not started (NWNX, see above)");
            return true;
        }
        let Some(nwnx) = resolved.nwnx else { return false };
        let Some(install) = self.install.clone() else { return false };
        let Some(server) = mg_serve::server_binary(install.root.as_path()) else {
            self.log.error(format!("Test Module: {}", mg_serve::no_server(install.root.as_path())));
            return true;
        };
        let modules = install.user_folder("modules").unwrap_or_else(|| user.join("modules"));
        let module = [modules.join(format!("{name}.mod")), modules.join(name)]
            .into_iter()
            .find(|p| p.exists())
            .unwrap_or_else(|| modules.join(format!("{name}.mod")));
        let Some(dir) = test_module::local::server_dir(name) else {
            self.log.error("Test Module: no cache folder for the local server");
            return true;
        };
        let prepare = test_module::local::prepare_module(install, module, root, dir.clone());
        let join = self.quick_start_join();
        let mut plan = test_module::LocalPlan::new(server, dir, prepare, join);
        plan.nwnx = Some(nwnx);
        plan.cdkey = Some(user.join("cdkey.ini")).filter(|p| p.is_file());
        let game = test_module::join_command(client, user, &plan.address(), &plan.password, steam);
        self.log.info(format!(
            "Test Module: {name} on a local server with NWNX ({}), the game joining it",
            plan.address()
        ));
        let run = test_module::LocalRun::start(plan, game);
        self.local_run = Some((run, "Preparing the local server".into()));
        true
    }

    /// The open project's key in `Settings::test_characters`: its folder
    /// (where its `moonglow.toml` is), else the module's own path.
    fn test_project_key(&self) -> Option<std::path::PathBuf> {
        let location = self.ws.as_ref()?.module.location.as_ref()?;
        Some(
            mg_module::project_file::ProjectFile::root_of(location)
                .unwrap_or_else(|| location.path())
                .to_path_buf(),
        )
    }

    /// How the game joins Test Module's local server
    /// ([`test_module::quick_start_join`]), said in the Log.
    fn quick_start_join(&mut self) -> test_module::Join {
        let key = self.test_project_key();
        let chosen = key.and_then(|k| self.settings.test_characters.get(&k).cloned());
        let (join, said) =
            test_module::quick_start_join(self.settings.test_quick_start, chosen.as_deref());
        match said {
            Some((Level::Warning, text)) => self.log.warn(text),
            Some((_, text)) => self.log.info(text),
            None => {}
        }
        join
    }

    /// Whether Test Module's local server runs (its run not over).
    pub fn local_run_under_way(&self) -> bool {
        self.local_run.as_ref().is_some_and(|(run, _)| !run.ended())
    }

    /// Build › Stop Test Server: Test Module's local server told to stop
    /// (and the game joined to it); the run says in the Log when it has.
    /// (Only this safety stop: Test Module's own controls are elsewhere.)
    pub fn stop_local_run(&mut self) {
        let Some((run, status)) = self.local_run.as_mut().filter(|(r, _)| !r.ended()) else {
            return;
        };
        run.stop();
        *status = "Stopping the local server".into();
        self.log.info("Test Module: stopping the local server");
    }

    /// As Moonglow closes: the local run stopped and waited for (at most
    /// [`test_module::local::STOP_WAIT`]), what it said put in the Log.
    fn stop_local_run_and_wait(&mut self) {
        let Some((run, _)) = self.local_run.as_mut() else { return };
        if !run.stop_and_wait(test_module::local::STOP_WAIT) {
            self.log.warn("Test Module: the local run had not ended as Moonglow closed");
        }
        self.poll_local_run(&egui::Context::default());
    }

    /// What Test Module's local server said since the last frame, in the
    /// Log, and what the status bar says of it.
    fn poll_local_run(&mut self, ctx: &egui::Context) {
        let Some((run, status)) = self.local_run.as_mut() else { return };
        let mut lines = Vec::new();
        for p in run.poll() {
            use test_module::Progress;
            match p {
                Progress::Preparing => *status = "Preparing the local server".into(),
                Progress::Starting { port } => {
                    *status = format!("Starting the local server (port {port})");
                }
                Progress::Loaded { seconds } => {
                    *status = "The module is loaded".into();
                    lines.push((Level::Info, format!("module loaded in {seconds:.1} s")));
                }
                Progress::Joining => {
                    *status = "The game is joining the local server".into();
                    lines.push((Level::Info, "the game is joining".into()));
                }
                Progress::Log(line) => {
                    let (level, text) = if let Some(t) = line.strip_prefix("error: ") {
                        (Level::Error, t.to_string())
                    } else if let Some(t) = line.strip_prefix("warning: ") {
                        (Level::Warning, t.to_string())
                    } else {
                        (Level::Info, line)
                    };
                    lines.push((level, text));
                }
                Progress::Ended { how, failed } => {
                    lines.push((if failed { Level::Error } else { Level::Info }, how));
                }
            }
        }
        let ended = run.ended();
        if ended {
            self.local_run = None;
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        for (level, line) in lines {
            let line = format!("Test Module: {line}");
            match level {
                Level::Info => self.log.info(line),
                Level::Warning => self.log.warn(line),
                Level::Error => self.log.error(line),
            }
        }
    }

    /// Makes the fix offered beside line `line` of the log, as one undoable
    /// command: only while what it changes is as Verify found it
    /// ([`mg_edit::fix::Guard`]); else the log says to verify again.
    fn apply_fix(&mut self, line: usize) {
        let Some(offer) = self.log.fix_at(line).filter(|o| !o.made).cloned() else { return };
        // A fix that asks: the plugin's command, run on what the finding
        // is about (its edits are its own step, as a command's are).
        if let Some(asks) = &offer.fix.asks {
            let selected = (asks.on.iter())
                .map(|(key, path)| crate::plugins::selected_at(*key, path))
                .collect();
            self.actions.push(Action::RunPluginCommand {
                plugin: asks.plugin.clone(),
                command: asks.command.clone(),
                selected,
                values: Default::default(),
                open: None,
            });
            return;
        }
        if self.make_fix(line) {
            let resources: Vec<String> =
                offer.fix.resources().iter().map(|k| k.to_string()).collect();
            self.log.info(format!("Fixed: {} ({})", offer.fix.label, resources.join(", ")));
        }
    }

    /// Makes the fix offered beside line `line`, as a command of its own:
    /// whether it was made (else the log says why).
    fn make_fix(&mut self, line: usize) -> bool {
        let Some(offer) = self.log.fix_at(line).filter(|o| !o.made).cloned() else { return false };
        let Some(ws) = self.ws.as_mut() else { return false };
        // (Its paths following what other fixes took out.)
        let now = match self.log.fix_guard.check(ws, &offer.fix) {
            Ok(now) => now,
            Err(why) => {
                self.log.error(format!("{}: {why}", offer.fix.label));
                return false;
            }
        };
        if let Err(e) = self.apply(now.command()) {
            self.log.error(format!("{}: {e}", offer.fix.label));
            return false;
        }
        let Some(ws) = self.ws.as_mut() else { return false };
        let step = ws.last_step();
        let record = self.log.fix_guard.made(ws, &offer.fix);
        if let Some(o) = self.log.fixes.iter_mut().find(|o| o.line == line) {
            o.made = true;
            o.step = step;
            o.record = Some(record);
        }
        self.log.fixes_revision += 1;
        true
    }

    /// Makes every fix offered of check `check` (that edits), as one step
    /// of Undo.
    fn apply_fixes_of(&mut self, check: &str) {
        let mut lines = Vec::new();
        for o in &self.log.fixes {
            if o.check == check && !o.made && o.fix.asks.is_none() {
                lines.push(o.line);
            }
        }
        let made: Vec<usize> = lines.into_iter().filter(|l| self.make_fix(*l)).collect();
        let Some(ws) = self.ws.as_mut() else { return };
        if made.len() > 1 && ws.join_last(made.len(), format!("Fix All: {check}")) {
            let step = ws.last_step();
            for o in self.log.fixes.iter_mut().filter(|o| made.contains(&o.line)) {
                o.step = step;
            }
        }
        self.log.info(format!("Fixed {} of {check}'s findings (one step to undo)", made.len()));
    }

    /// After Undo (`redo`: Redo) of step `step`: the fixes made as it are
    /// offered again (their guard as before them), or made again.
    pub(crate) fn fixes_follow(&mut self, step: Option<u64>, redo: bool) {
        let Some(step) = step else { return };
        self.log.fixes_revision += 1;
        let at: Vec<usize> = (self.log.fixes.iter().enumerate())
            .filter(|(_, o)| o.step == Some(step))
            .map(|(i, _)| i)
            .collect();
        if redo {
            for i in at {
                let fix = self.log.fixes[i].fix.clone();
                let Some(ws) = self.ws.as_mut() else { return };
                let record = self.log.fix_guard.made(ws, &fix);
                let o = &mut self.log.fixes[i];
                (o.made, o.record) = (true, Some(record));
            }
        } else {
            for i in at.into_iter().rev() {
                let o = &mut self.log.fixes[i];
                o.made = false;
                if let Some(record) = o.record.take() {
                    self.log.fix_guard.unmade(&record);
                }
            }
        }
    }

    /// Build › Round-Trip Check, as a job: the module as it is (unsaved
    /// changes too) saved to a copy of its own and read back, and its GFFs
    /// and 2DAs written anew; what doesn't come back as it was is said in
    /// the log. The module and its file are not touched.
    fn round_trip(&mut self) {
        if self.ws.is_none() {
            return;
        }
        // (In the run's own folder: a name anyone could guess in the
        // system's temporary folder could be made, or linked, first.)
        let copy = match mg_module::build::own_scratch_dir() {
            Ok(dir) => dir.join("roundtrip.mod"),
            Err(e) => {
                self.log.error(format!("Round-Trip Check: no folder for its copy: {e}"));
                return;
            }
        };
        self.start_job(
            "Round-Trip Check",
            move |job| {
                job.progress.say("Saving a copy and reading it back");
                let progress = |done, total| job.progress.advance(done, total);
                mg_module::roundtrip::check(&job.module, &copy, false, &progress)
            },
            |app, report| match report {
                Ok(r) => {
                    for (k, why) in &r.unread {
                        app.log.warn(format!(
                            "Round trip: {k} cannot be read ({why}): kept as it is, never written \
                             anew"
                        ));
                    }
                    for (k, what) in &r.differences {
                        app.log.error(format!("Round trip: {k}: {what}"));
                    }
                    match r.differences.is_empty() {
                        true => app.log.info(format!("Round trip: {}", r.summary())),
                        false => app.log.error(format!("Round trip: {}", r.summary())),
                    }
                }
                // (Called off: nothing to say, as Verify.)
                Err(e) if e == "stopped" => {}
                Err(e) => app.log.error(format!("Round trip: {e}")),
            },
        );
    }

    /// Verify Module, as a job: what is missing, and what is wrong with the
    /// custom content, into the log.
    fn verify(&mut self) {
        if self.ws.is_none() {
            return;
        }
        if self.game.is_none() {
            self.log.error(
                "Verify Module needs the game data. Check the game folder in Options › Folders.",
            );
            self.show_panel(commands::Id::ViewLog, true);
            return;
        }
        // The enabled plugins' checks run with the doctor's, each with its
        // settings.
        let checking: Vec<mg_plugin::Plugin> = self
            .enabled_plugins()
            .into_iter()
            .filter(|p| !p.manifest.checks.is_empty())
            .cloned()
            .collect();
        let plugins: Vec<(mg_plugin::Plugin, mg_plugin::Settings)> = checking
            .into_iter()
            .filter_map(|p| {
                let p = self.cleared_to_run(p)?;
                let settings = self.plugin_settings(&p);
                Some((p, settings))
            })
            .collect();
        // What is left out: Options › Verify's and the project's
        // (`[verify] skip`).
        let mut skip = mg_module::doctor::Skip::read(&self.settings.verify_skip);
        if let Some(ws) = &self.ws {
            let project = &ws.module.project_file.verify_skip;
            skip.extend(project, mg_module::doctor::Given::Project);
        }
        // (The shader programs that compiled kept where the views keep
        // theirs, and what was found of the haks' models beside them.)
        let cache = (self.shader_cache_dir.as_deref())
            .and_then(std::path::Path::parent)
            .map(mg_module::doctor::Cache::new);
        self.start_job(
            "Verify Module",
            move |job| {
                use mg_module::doctor::Group;
                let game = job.game.as_deref()?;
                // (Each resource word found among the module's and its
                // custom content's resources; one that leaves nothing out
                // is said.)
                let mut skip = skip.clone();
                skip.resolve(&game.resman);
                // (As is a word of the project's that couldn't be read.)
                let mut unmatched = job.module.project_file.verify_refused_warnings();
                unmatched.extend(skip.unmatched_warnings());
                // (A project's scripts compiled, in a copy, for the
                // references: its compiled scripts are build output. A
                // group left out isn't checked.)
                let compiled = (job.module.project.is_some() && !skip.group(Group::References))
                    .then(|| {
                        let mut m = job.module.clone();
                        mg_module::build::compiled_for_checks(&mut m, &game.resman);
                        m
                    });
                let tlk = mg_module::doctor::TalkTables {
                    base: game.tlk().entries.len(),
                    custom: game.custom_tlk().map(|t| t.entries.len()),
                };
                // What is missing, and the custom content's problems: put
                // together where `mg verify` puts them together.
                let asked = mg_module::verify::Verify {
                    module: &job.module,
                    compiled: compiled.as_ref(),
                    resman: &game.resman,
                    tlk,
                    custom_tlk: game.custom_tlk(),
                    codepage: game.codepage(),
                    palette_name: &|n| n.text(game),
                    skip: &skip,
                    cache: cache.as_ref(),
                    references: None,
                };
                let mut times = mg_module::doctor::Timings::default();
                let (missing, mut findings) =
                    mg_module::verify::run(asked, &mut times, &mut |part| {
                        job.progress.say(part);
                        !job.progress.cancelled()
                    })?;
                // (What the plugins would say of themselves goes with them.)
                let (theirs, said) = if skip.group(Group::Plugins) {
                    (Vec::new(), Vec::new())
                } else {
                    plugins::check_findings(&plugins, &skip, job)
                };
                findings.extend(theirs.iter().map(|f| f.finding.clone()));
                let mut missing = missing;
                skip.leave_out(&mut missing, &mut findings);
                let left = skip.named();
                // Each finding with its fix, if it has one; and what the
                // fixes were worked out on.
                let found =
                    mg_edit::fix::attach_on(&job.module, Some(&game.resman), findings, &theirs);
                let fixes = found.iter().filter_map(|f| f.fix.as_ref());
                let guard = mg_edit::fix::Guard::new(&job.module, fixes);
                Some((missing, found, said, left, unmatched, guard))
            },
            |app, made| {
                let Some((missing, found, said, left, unmatched, guard)) = made else { return };
                for (level, text) in said {
                    app.log.said(level, text);
                }
                for w in unmatched {
                    app.log.warn(format!("Verify: {w}"));
                }
                // (The last Verify's fixes alone are offered.)
                app.log.fixes.clear();
                app.log.fixes_revision += 1;
                app.log.fix_guard = guard;
                // (Its errors and warnings to Problems too, each with its
                // place and the log's line of its fix: the owner's Q5.)
                let mut places = verify_places(&missing, &found).into_iter();
                let mut problems = Vec::new();
                for (level, text, fix) in verify_report_fixes(&missing, &found) {
                    let severity = match level {
                        LogLevel::Error => Some(mg_module::doctor::Severity::Error),
                        LogLevel::Warn => Some(mg_module::doctor::Severity::Warning),
                        LogLevel::Info => None,
                    };
                    if let Some(severity) = severity {
                        let (key, check) = places.next().unzip();
                        let at = key.map(|k| k.to_string()).unwrap_or_default();
                        let go = key.map(problems::Go::Resource);
                        // (Problems' font has no right arrow, the log's has:
                        // M4's U28 review saw a box in its place.)
                        let said = text.replace(" \u{2192} ", " › ");
                        let mut p = problems::Problem::new(severity, at, said, go);
                        p.fix = fix.is_some().then_some(app.log.entries.len());
                        p.check = check.unwrap_or_default();
                        problems.push(p);
                    }
                    if let Some(fix) = fix {
                        let line = app.log.entries.len();
                        let check = (found.iter())
                            .find(|x| x.fix.as_ref() == Some(&fix))
                            .map(|x| x.finding.check.to_string())
                            .unwrap_or_default();
                        let offer = OfferedFix {
                            line,
                            text: text.clone(),
                            fix,
                            made: false,
                            check,
                            step: None,
                            record: None,
                        };
                        app.log.fixes.push(offer);
                    }
                    match level {
                        LogLevel::Error => app.log.error(text),
                        LogLevel::Warn => app.log.warn(text),
                        LogLevel::Info => app.log.info(text),
                    }
                }
                let found_any = !problems.is_empty();
                let checked = app.ws.as_ref().map(|ws| ws.revision());
                app.problems.replace(problems::Source::Verify, problems, checked);
                app.problems.ask_forward(found_any);
                app.problems.take_keys = found_any;
                let findings: Vec<&mg_module::doctor::Finding> =
                    found.iter().map(|f| &f.finding).collect();
                let errors = missing.iter().filter(|m| m.is_error()).count()
                    + findings
                        .iter()
                        .filter(|f| f.severity == mg_module::doctor::Severity::Error)
                        .count();
                let gone = missing.iter().filter(|m| m.placed_from_gone_blueprint()).count();
                let warnings = missing.len() + findings.len() - errors - gone;
                let gone = match gone {
                    0 => String::new(),
                    n => format!("; {n} object(s) placed from blueprints the module no longer has"),
                };
                // (Verify writes no file: where its findings are, said,
                // 5.2's W4.)
                let listed = if found_any { problems::LISTED } else { "" };
                app.log.info(format!(
                    "Verify: {errors} error(s), {warnings} warning(s) ({} missing reference(s), {} content problem(s){gone}){}{listed}",
                    missing.len(),
                    findings.len(),
                    left_out(&left),
                ));
            },
        );
    }

    /// Options › Conversation Editor: backs the open conversations up
    /// every so many minutes (Aurora's default: 5).
    fn backup_timer(&mut self, ui: &egui::Ui) {
        if self.settings.dialog_no_backup {
            return;
        }
        let minutes = u64::from(self.settings.dialog_backup_every().max(1));
        let every = std::time::Duration::from_secs(60 * minutes);
        let now = std::time::Instant::now();
        let since = *self.dialog_backup_at.get_or_insert(now);
        if now.duration_since(since) >= every {
            self.backup_conversations();
            self.dialog_backup_at = Some(now);
        }
        ui.ctx().request_repaint_after(every);
    }

    /// Writes each conversation open in an editor, while the module has
    /// unsaved changes, as `<name>.bak` (Aurora's name; its backups go in
    /// the module's working folder) in [`Self::conversation_backups`]'
    /// folder for the module, unless it is as last backed up. The files
    /// written.
    pub fn backup_conversations(&mut self) -> Vec<std::path::PathBuf> {
        let keys: Vec<ResKey> = self
            .dock
            .iter_all_tabs()
            .filter_map(|(_, t)| match t {
                Tab::Dialog(k) => Some(*k),
                _ => None,
            })
            .collect();
        let Some(ws) = self.ws.as_mut() else { return Vec::new() };
        if keys.is_empty() || !ws.is_modified() {
            return Vec::new();
        }
        let module = ws
            .module
            .location
            .as_ref()
            .and_then(|l| l.path().file_stem())
            .map_or_else(|| "untitled".to_string(), |s| s.to_string_lossy().into_owned());
        let docs: Vec<(ResKey, Vec<u8>)> =
            keys.into_iter().filter_map(|k| Some((k, ws.doc(&k).ok()?.to_bytes().ok()?))).collect();
        let Some(backups) = &self.conversation_backups else { return Vec::new() };
        let dir = backups.join(module);
        let mut written = Vec::new();
        for (key, bytes) in docs {
            if self.dialog_backed_up.get(&key) == Some(&bytes) {
                continue;
            }
            let path = match transfer::named_in(&dir, &key.resref, "bak") {
                Ok(path) => path,
                Err(e) => {
                    self.log.error(format!("No backup of {key}: {e}"));
                    self.dialog_backed_up.insert(key, bytes);
                    continue;
                }
            };
            // (Whole or not at all: a write that stops leaves the backup
            // before it, the last good one.)
            match mg_module::write_replacing(&path, &bytes) {
                Ok(()) => {
                    self.dialog_backed_up.insert(key, bytes);
                    written.push(path);
                }
                Err(e) => self.log.error(format!("Backup of {}: {e}", key.resref)),
            }
        }
        written
    }

    /// Whether these options make another game install: another game or
    /// user folder (not while `--user-dir` chooses this run's), another
    /// language edited that the game has, the Workshop, userpatch.ini's
    /// haks or nwn.ini's aliases read or not. The game's data is read
    /// again then, and the module with it. (The three switches were kept
    /// and read only at the next start.)
    fn options_reload(&self, draft: &OptionsDraft) -> bool {
        let settings = draft.apply(&self.settings);
        settings.game_root != self.settings.game_root
            || settings.install() != self.settings.install()
    }

    /// Settings another Moonglow window saved, taken in at once
    /// ([`Settings::taking`], the owner's ruling on review 5.16's SH1).
    /// Those that make another game install, or another language edited,
    /// go as Options › OK takes them (the game's data read again, after
    /// asking about unsaved work); the others are held at once.
    pub fn take_settings(&mut self, new: Settings) {
        let mut draft = OptionsDraft::from_settings(&new);
        if draft.moves_game(&self.settings) || new.edit_language != self.settings.edit_language {
            let game = game_settings(&new);
            let asked = self.game_taken.as_ref() == Some(&game);
            self.game_taken = Some(game);
            let now = &self.settings;
            let held = Settings {
                game_root: now.game_root.clone(),
                user_dir: now.user_dir.clone(),
                read_workshop: now.read_workshop,
                read_userpatch: now.read_userpatch,
                no_nwn_aliases: now.no_nwn_aliases,
                edit_language: now.edit_language,
                ..new
            };
            draft.opened = Some(Box::new(held.clone()));
            self.settings = held;
            if asked {
                return;
            }
            self.log.info(
                "Another Moonglow window changed the game's folders or the language edited: \
                 this window reads the game again",
            );
            self.actions.push(Action::ApplyOptions(Box::new(draft)));
        } else {
            self.game_taken = None;
            self.settings = new;
        }
        self.options_applied += 1;
    }

    /// Options › OK. The module stays open: only another game or user
    /// folder has the game's data read again, and then the module is opened
    /// again from its file (the caller has asked about unsaved work).
    fn apply_options(&mut self, draft: OptionsDraft) {
        self.options_applied += 1;
        let reload = self.options_reload(&draft);
        let settings = draft.apply(&self.settings);
        let language = settings.edit_language != self.settings.edit_language;
        set_edit_language(mg_core::Language(settings.edit_language.unwrap_or(0)));
        if language {
            // Text fields showing the other language's text are read again.
            self.buffers.clear();
        }
        if !reload {
            self.settings = settings;
            if language {
                // Names are shown in the language chosen: read them again.
                self.area_names = Default::default();
                self.area_contents.clear();
                self.palette.forget_game_data();
                self.search_kept = Default::default();
            }
            return;
        }
        let module = self.module_path();
        self.close();
        self.settings = settings;
        self.install = self.settings.install();
        self.game = load_game(self.install.as_ref(), &mut self.log);
        self.load_order_changed();
        if let Some(path) = module {
            self.open_module(&path);
            // (Opened again by the window, not the builder: the project's
            // `[commands] on_open` is not run for it.)
            self.project_commands.on_open = None;
        }
    }

    /// The scripts the compile memory holds: compiled here (Compile All,
    /// a Build, a rename), passed over while they are as compiled.
    pub fn compiled_scripts(&self) -> Vec<ResKey> {
        self.script_stamps.scripts.keys().copied().collect()
    }

    /// A script editor's current text.
    pub fn script_text(&self, key: ResKey) -> Option<String> {
        self.scripts.get(&key).map(|b| b.text.clone())
    }

    /// A script editor's bookmarked lines (0-based).
    pub fn script_bookmarks(&self, key: ResKey) -> Vec<usize> {
        self.scripts.get(&key).map(|b| b.bookmarks.iter().copied().collect()).unwrap_or_default()
    }

    /// A script editor's numbered bookmarks: number and line (0-based).
    pub fn script_numbered_bookmarks(&self, key: ResKey) -> Vec<(usize, usize)> {
        self.scripts
            .get(&key)
            .map(|b| b.numbered.iter().enumerate().filter_map(|(n, l)| Some((n, (*l)?))).collect())
            .unwrap_or_default()
    }
}

/// Two spellings of the same path, including links to an existing file.
fn same_path(a: &std::path::Path, b: &std::path::Path) -> bool {
    a == b || a.canonicalize().is_ok_and(|p| b.canonicalize().is_ok_and(|q| p == q))
}

pub(crate) use mg_module::build::user_content;

/// How long the window waits for what reads the game data on a thread of
/// its own to let go of it, before its layers are changed
/// ([`Moonglow::release_game_data`]).
const RELEASE_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

impl Moonglow {
    /// An open area view's terrain tools on `tileset`: the tileset as the
    /// view read it, its tiles' index and rules.
    pub(crate) fn open_tileset(&self, tileset: mg_core::ResRef) -> Option<&terrain_mode::Tools> {
        (self.area_views.values().filter_map(|v| v.terrain.as_ref())).find(|t| t.tileset == tileset)
    }

    /// Tileset `tileset`: as an open area's view has it, else read from
    /// the game (`None`: there is none, or it can't be read).
    pub fn tileset(&self, tileset: mg_core::ResRef) -> Option<Arc<mg_set::Tileset>> {
        if let Some(open) = self.open_tileset(tileset) {
            return Some(open.set.clone());
        }
        let game = self.game.as_deref()?;
        mg_area::tileset(game, tileset).ok().map(Arc::new)
    }

    /// Has what reads the game data apart from the window let go of it, so
    /// that it can be changed ([`exclusive`], called after this): the 3D
    /// views' texture readers (taken again when an area view next draws);
    /// and, ten seconds at most, what still reads it on a thread (an area
    /// of a module just closed, read on). Not a job: the window waits for
    /// none while one runs (its game data is changed once it is done).
    pub(crate) fn release_game_data(&mut self) {
        // (Quick Open's build of the load order lets go at once, rather
        // than be waited for: begun again when Quick Open next opens.)
        self.quick_open.index.give_up_build();
        let Some(game) = &self.game else { return };
        if Arc::strong_count(game) == 1 {
            return;
        }
        // (The panels' renders hold it: stopped, to be drawn again.)
        self.plugins.stop_panels();
        self.plugins.layers.stop();
        let interrupting = self.previews.interrupt();
        let Some(game) = &self.game else { return };
        if let Some(vp) = &mut self.viewport {
            vp.release_game_data();
        }
        // (And a hak's being edited, the load order its models are drawn
        // from, made again as they are.)
        for doc in &mut self.haks {
            doc.resources = None;
        }
        // (And the pictures' models waiting to be read apart.)
        self.thumbnails.let_go();
        if self.busy() {
            return;
        }
        let started = std::time::Instant::now();
        // (A layer's run told to stop ends at once, or else is not waited
        // for: the window never stands still for it.)
        let wait = match interrupting || self.plugins.layers.holding() {
            true => std::time::Duration::from_millis(50),
            false => self.release_wait,
        };
        while Arc::strong_count(game) > 1 && started.elapsed() < wait {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        // (Said where it was waited for: the views let go at every edit.)
        let (others, waited) = (Arc::strong_count(game) - 1, started.elapsed());
        if others > 0 || waited.as_millis() >= 10 {
            let still =
                if others > 0 { format!(", still shared by {others} other(s)") } else { "".into() };
            trace::note(format!("game data released in {waited:.0?}{still}"));
        }
    }

    /// Whether the game data may be changed now ([`exclusive`] then gives
    /// it): the window lets go of it first ([`Moonglow::release_game_data`]),
    /// unless a change waits already. Where it is still held, or a change
    /// waits, what `wait` marks is kept, to be made once it is free
    /// ([`Moonglow::make_waiting_game_changes`]), and the log says so, once:
    /// not lost, as it was, and not waited for again by every change after.
    pub(crate) fn game_free_for(&mut self, wait: impl FnOnce(&mut GameWaits)) -> bool {
        if self.game.is_none() {
            return false;
        }
        if !self.game_waits.any() {
            self.release_game_data();
            if exclusive(&mut self.game).is_some() {
                return true;
            }
        }
        wait(&mut self.game_waits);
        trace::note(format!("game data still held: {} wait", self.game_waits.said()));
        if !std::mem::replace(&mut self.game_waits_told, true) {
            self.log.warn(format!(
                "The game data is still in use (read on another thread, or by a job): {} will \
                 be updated once it is free",
                self.game_waits.said()
            ));
        }
        false
    }

    /// Each frame: the changes to the game data that wait for it
    /// ([`Moonglow::game_free_for`]) made once it is free, as the window
    /// has things then (the module open now, its haks as listed now: not
    /// as they were when asked). Never waits: where a job or a thread
    /// still holds it, asks again in a while. Where only the 3D views and
    /// the haks' model views hold it, it is let go of here.
    pub(crate) fn make_waiting_game_changes(&mut self, ctx: &egui::Context) {
        if !self.game_waits.any() {
            return;
        }
        if self.game.is_none() {
            (self.game_waits, self.game_waits_told) = Default::default();
            return;
        }
        if exclusive(&mut self.game).is_none() && !self.busy() && !self.game_data_held() {
            self.release_game_data();
        }
        if exclusive(&mut self.game).is_none() {
            self.frame_after(ctx, std::time::Duration::from_millis(250));
            return;
        }
        let waits = std::mem::take(&mut self.game_waits);
        self.game_waits_told = false;
        trace::note(format!("game data free: {} made", waits.said()));
        if waits.layers {
            self.layer_open_module();
        }
        if let Some(asked) = waits.reload {
            self.reload_resources(asked);
        }
        if waits.layers || waits.tlk {
            self.reload_custom_tlk();
        }
        if waits.layers || waits.changed {
            self.game_data_changed();
        }
        // (The browser's and the views' load order is another: a Sync's
        // newer manifest, another module's haks.)
        if waits.layers {
            self.load_order_changed();
        }
        self.log.info(format!("The game data is free again: {} updated", waits.said()));
    }

    /// The game data's module layers (its haks, the walkmesh bake's rows
    /// and the module itself) made as the open module has them now, the
    /// last module's taken out: none with no module open. The game data
    /// must be free.
    fn layer_open_module(&mut self) {
        let Some(game) = exclusive(&mut self.game) else { return };
        game.resman.remove_layers(is_module_layer);
        // (What was mounted replaced, nothing else of the NWSync window:
        // this is reached after edits and before jobs that read the game,
        // and a Sync under way goes on. Closing or opening a module
        // forgets the rest, `NwSyncContent::module_closed`.)
        self.nwsync_content.mounted = None;
        let mut layered = Vec::new();
        match (&mut self.ws, &self.install) {
            (Some(ws), Some(gi)) => {
                // (Module Properties' hak list as it is now, unsaved
                // changes included.)
                let _ = ws.flush();
                self.nwsync_content.mounted = stack_module(&ws.module, game, gi, &mut self.log);
                layered = ws.module.haks().unwrap_or_default();
            }
            // (No game install: the module's own layer alone, as
            // `refresh_module_layer` makes it.)
            (Some(ws), None) => {
                let _ = ws.flush();
                let c = ws.module.container();
                game.resman.add(priority::MODULE, mg_resman::MODULE_LABEL, LayerClass::Erf, c);
            }
            (None, _) => {
                mg_module::bake::layer_pending(&mut game.resman, Default::default(), None);
            }
        }
        game.invalidate();
        text::set_game_codepage(Some(game.codepage()));
        self.haks_layered = layered;
    }

    /// Whether changes to the game data wait for it to be free
    /// ([`Moonglow::game_free_for`]).
    #[doc(hidden)]
    pub fn game_changes_waiting(&self) -> bool {
        self.game_waits.any()
    }

    /// How many times the load order has changed (for the tests).
    #[doc(hidden)]
    pub fn load_orders(&self) -> u64 {
        self.load_order
    }

    /// Whether something other than the window reads the game data (a job,
    /// an area read on a thread): not the 3D views, which let go of it to
    /// have it changed ([`Moonglow::release_game_data`]).
    pub(crate) fn game_data_held(&self) -> bool {
        let Some(game) = &self.game else { return false };
        let views = self.viewport.as_ref().is_some_and(|vp| vp.holds(game));
        // (Each hak being edited whose model is drawn holds it once, let
        // go with the views: `hak_view::resources`.)
        let haks = self.haks.iter().filter(|d| d.holds_game()).count();
        Arc::strong_count(game) - 1 > usize::from(views) + haks
    }
}

/// Changes to the game data that could not be made when they were asked
/// for, something else reading it still: made once it is free
/// ([`Moonglow::make_waiting_game_changes`]), worked out from what the
/// window has then.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct GameWaits {
    /// The module's haks, the walkmesh bake's rows and the module's own
    /// layer, made as the open module has them (none with none open).
    pub(crate) layers: bool,
    /// The module's custom talk table, read again.
    pub(crate) tlk: bool,
    /// Tools › Reload Resources (`Some(asked)`: said when nothing changed).
    pub(crate) reload: Option<bool>,
    /// The game's tables and names, read again from its layers.
    pub(crate) changed: bool,
}

impl GameWaits {
    pub(crate) fn any(&self) -> bool {
        *self != Self::default()
    }

    /// What waits, in a few words, for the log.
    pub(crate) fn said(&self) -> String {
        let mut what = Vec::new();
        if self.layers {
            what.push("the module's haks and resources");
        }
        if self.tlk {
            what.push("the custom talk table");
        }
        if self.reload.is_some() {
            what.push("the reloaded resources");
        }
        if self.changed && !self.layers {
            what.push("the game's tables");
        }
        match what.split_last() {
            Some((last, [])) => (*last).into(),
            Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
            None => "nothing".into(),
        }
    }
}

/// The module's haks as Module Properties lists them, unsaved changes
/// included ([`mg_module::haks_of`], as the module's saved haks are read).
pub(crate) fn listed_haks(ws: &mut mg_edit::Workspace) -> Vec<String> {
    ws.doc(&module_props::info_key()).map(|info| mg_module::haks_of(&info.root)).unwrap_or_default()
}

/// What is kept for windows of `tab`'s kind (a size, a place), or for its
/// kind as it was called before ([`Tab::kind_before`]).
fn kept_by_kind<'a, T>(kept: &'a [(String, T)], tab: &Tab) -> Option<&'a (String, T)> {
    let kind = tab.kind();
    kept.iter()
        .find(|(k, _)| k == kind)
        .or_else(|| tab.kind_before().and_then(|b| kept.iter().find(|(k, _)| k == b)))
}

/// Whether a layer of the load order is one of the module's haks (as
/// `ResMan::add_haks` labels them).
fn is_hak_layer(layer: &mg_resman::Layer) -> bool {
    layer.label.starts_with("hak:")
}

/// A layer the open module put in: its own, its haks', its NWSync content's.
fn is_module_layer(layer: &mg_resman::Layer) -> bool {
    layer.priority == priority::MODULE
        || is_hak_layer(layer)
        || mg_module::nwsync_content::is_nwsync_layer(layer)
}

/// Mount the module and report the same hak and NWSync diagnostics on open and reload.
fn stack_module(
    module: &Module,
    game: &mut GameData,
    install: &GameInstall,
    log: &mut Log,
) -> Option<mg_module::nwsync_content::Mounted> {
    let mg_module::Stacked { missing, wrong, nwsync } = module.stack(&mut game.resman, install);
    for hak in missing {
        log.warn(text::capitalized(&install.hak_not_found(&hak)));
    }
    if let Some(e) = wrong {
        log.error(format!("Could not open the module's haks: {e}"));
    }
    if let Some(mounted) = &nwsync {
        if let Some(line) = mounted.summary() {
            log.info(line);
        }
        for warning in mounted.warnings() {
            log.warn(format!("NWSync content: {warning}"));
        }
    }
    nwsync
}

/// The game data to change (its layers, its talk table): only while
/// nothing else reads it, which is whenever the window takes input once
/// what reads it apart has let go of it ([`Moonglow::release_game_data`],
/// called first).
pub(crate) fn exclusive(game: &mut Option<Arc<GameData>>) -> Option<&mut GameData> {
    game.as_mut().and_then(Arc::get_mut)
}

/// What Verify's summary says it left out (a group by its title, the rest
/// by its word: a check's id, a hak, a resource), and where to have them
/// back.
fn left_out(left: &[String]) -> String {
    if left.is_empty() {
        return String::new();
    }
    format!("; left out, not checked: {}", left.join(", "))
}

/// How a line of Verify's report is said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
}

/// Verify Module's report, as the log shows it: errors first, then
/// warnings; and objects placed from a blueprint that is gone, one line a
/// blueprint, last, said for what they are (each object was a line of its
/// own, among the first, a builder's report: some 200 of them, read as
/// errors).
pub fn verify_report(
    missing: &[mg_module::verify::Missing],
    findings: &[mg_module::doctor::Finding],
) -> Vec<(LogLevel, String)> {
    let found: Vec<mg_edit::fix::Found> = findings.iter().cloned().map(Into::into).collect();
    verify_report_fixes(missing, &found).into_iter().map(|(l, t, _)| (l, t)).collect()
}

/// The resource each error and warning of [`verify_report_fixes`] is
/// about, in its order (Problems' places): a missing reference's, where it
/// is made; a finding's resource. With it, the id of the check that found
/// it (a finding's; none of a missing reference), which Problems' filter
/// finds.
fn verify_places(
    missing: &[mg_module::verify::Missing],
    found: &[mg_edit::fix::Found],
) -> Vec<(ResKey, String)> {
    use mg_module::doctor::Severity;
    let missing: Vec<_> = missing.iter().filter(|m| !m.placed_from_gone_blueprint()).collect();
    let of = |s: Severity| {
        (found.iter().filter(move |x| x.finding.severity == s))
            .map(|x| (x.finding.resource, x.finding.check.to_string()))
    };
    let from = |m: &&mg_module::verify::Missing| (m.reference.from, String::new());
    let mut out: Vec<_> = missing.iter().filter(|m| m.is_error()).map(from).collect();
    out.extend(of(Severity::Error));
    out.extend(missing.iter().filter(|m| !m.is_error()).map(from));
    out.extend(of(Severity::Warning));
    out
}

/// [`verify_report`], each finding's line with the fix it offers.
pub fn verify_report_fixes(
    missing: &[mg_module::verify::Missing],
    found: &[mg_edit::fix::Found],
) -> Vec<(LogLevel, String, Option<mg_edit::fix::Fix>)> {
    use mg_module::doctor::Severity;
    let reference = |m: &mg_module::verify::Missing| {
        let what = format!("is {}", m.what());
        format!(
            "{:?}: {}{} → {} {} {what}",
            m.category,
            m.reference.from,
            m.reference.path,
            m.reference.kind.name(),
            m.reference.target
        )
    };
    let finding = |x: &mg_edit::fix::Found| {
        let f = &x.finding;
        let at = if f.at.is_empty() { String::new() } else { format!(" › {}", f.at) };
        format!("{} › {}{at}: {}", f.source, f.resource, f.message)
    };
    let (gone, missing): (Vec<_>, Vec<_>) =
        missing.iter().partition(|m| m.placed_from_gone_blueprint());
    let mut out = Vec::new();
    let of = |severity: Severity, level: LogLevel| {
        (found.iter().filter(move |x| x.finding.severity == severity))
            .map(move |x| (level, finding(x), x.fix.clone()))
    };
    out.extend(
        missing.iter().filter(|m| m.is_error()).map(|m| (LogLevel::Error, reference(m), None)),
    );
    out.extend(of(Severity::Error, LogLevel::Error));
    out.extend(
        missing.iter().filter(|m| !m.is_error()).map(|m| (LogLevel::Warn, reference(m), None)),
    );
    out.extend(of(Severity::Warning, LogLevel::Warn));
    // By blueprint: how many are placed from it, and in which areas.
    let mut by_blueprint: std::collections::BTreeMap<String, (usize, Vec<String>)> =
        Default::default();
    for m in &gone {
        let r = &m.reference;
        let name = match r.kind {
            mg_module::refs::RefKind::Blueprint(t) => {
                format!("{}.{}", r.target, t.extension().unwrap_or("?"))
            }
            _ => r.target.to_string(),
        };
        let entry = by_blueprint.entry(name).or_default();
        entry.0 += 1;
        let area = r.from.resref.to_string();
        if !entry.1.contains(&area) {
            entry.1.push(area);
        }
    }
    if !by_blueprint.is_empty() {
        out.push((
            LogLevel::Info,
            format!(
                "{} object(s) are placed from {} blueprint(s) the module no longer has: they \
                 work as they are (each holds all it needs, as in many of BioWare's modules); \
                 only placing more of them and Update Instances need the blueprint",
                gone.len(),
                by_blueprint.len()
            ),
            None,
        ));
        for (blueprint, (count, areas)) in by_blueprint {
            out.push((
                LogLevel::Info,
                format!("  {blueprint}: {count} placed, in {}", areas.join(", ")),
                None,
            ));
        }
    }
    out
}

/// Loads the game data of an install, logging the outcome.
fn load_game(install: Option<&GameInstall>, log: &mut Log) -> Option<Arc<GameData>> {
    match install {
        Some(gi) => match GameData::open(gi) {
            Ok(g) => {
                log_game_loaded(gi, log);
                Some(Arc::new(g))
            }
            Err(e) => {
                log.error(format!("Could not load the game data from {}: {e}", gi.root.display()));
                None
            }
        },
        None => {
            log.warn("No Neverwinter Nights installation found; choose it in Tools › Options.");
            None
        }
    }
}

fn log_game_loaded(gi: &GameInstall, log: &mut Log) {
    log.info(format!("Game data loaded from {}", gi.root.display()));
    if let Some(user) = gi.user_dir.as_ref().filter(|u| !u.is_dir()) {
        log.warn(format!(
            "The NWN user folder {} doesn't exist: no hak, talk table or override \
             is found there (Tools › Options › Folders)",
            user.display()
        ));
    }
}

/// The kinds of resource the renderer keeps by name once read: the
/// textures, and what says how one is drawn.
const DRAWN_WITH: [ResType; 5] =
    [ResType::DDS, ResType::TGA, ResType::PLT, ResType::MTR, ResType::TXI];

/// Whether the module's textures (and their MTR and TXI files) are others
/// than the module's layer of the game data was made with (`was`): one
/// set again (the module holds another `Arc` for it), added or removed.
/// The tilesets kept in the module whose `.set` is not the one the game
/// data's module layer `was` made with: changed, added or removed.
fn sets_changed(was: &mg_resman::MemContainer, module: &Module) -> Vec<mg_core::ResRef> {
    use mg_resman::Container;
    let before = was.keys().filter(|k| k.restype == ResType::SET);
    let now = module.keys_of(ResType::SET).copied();
    let mut sets: Vec<mg_core::ResRef> = (before.chain(now))
        .filter(|k| match (was.shared(k), module.shared(k)) {
            (Some(a), Some(b)) => !Arc::ptr_eq(a, b),
            _ => true,
        })
        .map(|k| k.resref)
        .collect();
    sets.sort();
    sets.dedup();
    sets
}

fn drawn_with_changed(was: &mg_resman::MemContainer, module: &Module) -> bool {
    use mg_resman::Container;
    let now = || DRAWN_WITH.iter().flat_map(|t| module.keys_of(*t));
    let before = was.keys().filter(|k| DRAWN_WITH.contains(&k.restype)).count();
    before != now().count()
        || now().any(|k| match (was.shared(k), module.shared(k)) {
            (Some(a), Some(b)) => !Arc::ptr_eq(a, b),
            _ => true,
        })
}

/// The settings that make another game install or language edited, as
/// [`Moonglow::take_settings`] tells them apart.
type GameSettings = (Option<PathBuf>, Option<PathBuf>, bool, bool, bool, Option<u32>);

fn game_settings(s: &Settings) -> GameSettings {
    (
        s.game_root.clone(),
        s.user_dir.clone(),
        s.read_workshop,
        s.read_userpatch,
        s.no_nwn_aliases,
        s.edit_language,
    )
}

#[cfg(test)]
mod tests {

    /// Problems' places for Verify's lines, in their order: each finding's
    /// resource with its check's id (Problems' filter finds it: BR57),
    /// errors first as the lines are; a missing reference's with none.
    #[test]
    fn verify_places_pair_each_line_with_its_resource_and_check() {
        use mg_module::doctor::{Finding, Severity};
        let f = |severity, check: &'static str, resref: &str| Finding {
            severity,
            check: check.into(),
            source: "module".into(),
            resource: ResKey::parse(resref, ResType::UTP).unwrap(),
            at: String::new(),
            message: "wrong".into(),
        };
        let found: Vec<mg_edit::fix::Found> =
            vec![f(Severity::Warning, "tag", "w_one"), f(Severity::Error, "set-model", "e_one")]
                .into_iter()
                .map(Into::into)
                .collect();
        let places = verify_places(&[], &found);
        let lines = verify_report_fixes(&[], &found);
        assert_eq!(places.len(), lines.len());
        let e = ResKey::parse("e_one", ResType::UTP).unwrap();
        let w = ResKey::parse("w_one", ResType::UTP).unwrap();
        assert_eq!(places, [(e, "set-model".to_string()), (w, "tag".to_string())]);
        assert!(lines[0].1.contains("e_one.utp") && lines[1].1.contains("w_one.utp"));
    }
    use super::*;

    /// Where an editor opens with no place kept for its kind, in each mode
    /// (Options › General › Open editors), and the place of its kind kept
    /// when one is moved: a window of its own kept in As Tabs (where it is
    /// not where one opens anyway), not in As Floating Windows; a group of
    /// the editor area kept in both, in As Tabs only for a tab moved by
    /// hand; a kept place opens there in both modes; Tile Properties and
    /// the model views open in windows in both.
    #[test]
    fn the_window_place_is_kept_where_editors_open_as_tabs() {
        use settings::OpenEditors::{Floating, Tabs};
        let ctx = egui::Context::default();
        let model = Tab::Model(ResKey::parse("c_dragon", ResType::MDL).unwrap());
        for mode in [Tabs, Floating] {
            let mut app = Moonglow::new(None, Box::new(NoDialogs::default()));
            app.settings.open_editors = mode;
            let default = (mode == Floating).then_some(Place::Window);
            assert_eq!(app.place_for(&Tab::Factions), default, "{mode:?}");
            assert_eq!(app.place_for(&model), Some(Place::Window), "{mode:?} {model:?}");
            // Opened in the main window, then moved to a window of its own
            // (as Move to New Window does).
            app.dock.push_to_first_leaf(Tab::Factions);
            app.remember_window_places(&ctx);
            assert!(app.settings.window_places.is_empty());
            let at = app.dock.find_tab(&Tab::Factions).unwrap();
            app.dock.remove_tab(at);
            app.dock.add_window(vec![Tab::Factions]);
            app.remember_window_places(&ctx);
            let window = vec![("factions".to_string(), "window".to_string())];
            match mode {
                Tabs => assert_eq!(app.settings.window_places, window),
                Floating => assert!(app.settings.window_places.is_empty()),
            }
            assert_eq!(app.place_for(&Tab::Factions), Some(Place::Window), "{mode:?}");
            // Back into the main window: kept in both, in As Tabs only when
            // moved by hand.
            let at = app.dock.find_tab(&Tab::Factions).unwrap();
            app.dock.remove_tab(at);
            app.dock.push_to_first_leaf(Tab::Factions);
            app.remember_window_places(&ctx);
            let middle = vec![("factions".to_string(), "middle".to_string())];
            match mode {
                Tabs => assert_eq!(app.settings.window_places, window, "not moved by hand"),
                Floating => assert_eq!(app.settings.window_places, middle),
            }
            let at = app.dock.find_tab(&Tab::Factions).unwrap();
            app.dock.remove_tab(at);
            app.dock.add_window(vec![Tab::Factions]);
            app.remember_window_places(&ctx);
            let at = app.dock.find_tab(&Tab::Factions).unwrap();
            app.dock.remove_tab(at);
            app.dock.push_to_first_leaf(Tab::Factions);
            app.moved_by_hand(&Tab::Factions);
            app.remember_window_places(&ctx);
            assert_eq!(app.settings.window_places, middle, "{mode:?}");
            assert_eq!(app.place_for(&Tab::Factions), Some(Place::Middle));
            // The hand's move noted once: forgotten with the button up.
            assert!(app.moved_by_hand.is_empty());
        }
    }

    /// The module's layer is made again after every build and before
    /// every job: the renderer's textures are forgotten with it only
    /// where one of the module's own (or its MTR, its TXI) was set again,
    /// added or removed since. (None was: a texture replaced through
    /// Import was drawn as before until the next reload.)
    #[test]
    fn a_module_s_textures_changed_are_told_from_its_other_resources() {
        let key = |n: &str, t| ResKey::parse(n, t).unwrap();
        let mut m = Module::new();
        m.set(key("wall", ResType::TGA), b"old".to_vec());
        m.set(key("wall", ResType::TXI), b"bumpyshinytexture x".to_vec());
        m.set(key("start", ResType::ARE), b"area".to_vec());
        let was = m.container();
        assert!(!drawn_with_changed(&was, &m));
        // Another kind of resource set again, added: not the textures'.
        m.set(key("start", ResType::ARE), b"area, changed".to_vec());
        m.set(key("more", ResType::NSS), b"void main() {}".to_vec());
        assert!(!drawn_with_changed(&was, &m));
        // A texture replaced (the same bytes too: it was set again).
        m.set(key("wall", ResType::TGA), b"old".to_vec());
        assert!(drawn_with_changed(&was, &m));
        let was = m.container();
        m.set(key("floor", ResType::DDS), b"new".to_vec());
        assert!(drawn_with_changed(&was, &m), "one added");
        let was = m.container();
        m.remove(&key("wall", ResType::TXI));
        assert!(drawn_with_changed(&was, &m), "one removed");
        // (One removed and another added: as many, but others.)
        let was = m.container();
        m.remove(&key("floor", ResType::DDS));
        m.set(key("roof", ResType::DDS), b"new".to_vec());
        assert!(drawn_with_changed(&was, &m));
        assert!(!drawn_with_changed(&m.container(), &m));
    }

    #[test]
    fn close_keeping_and_load_order_changed_clear_module_and_browser_caches() {
        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        let key = ResKey::parse("hello", ResType::NSS).unwrap();

        app.closed_tabs.push(Tab::ModuleProperties);
        app.confirm_delete = Some(vec![key]);
        app.claims.held = true;
        app.browser.bytes_shown.insert((key, None));
        app.browser.pictures.insert((key, None), 1.0);
        app.log.info("existing entry");

        app.load_order_changed();
        assert!(app.browser.pictures.is_empty());
        assert!(!app.browser.bytes_shown.is_empty());

        // A module dropped over a picker can replace its workspace.
        // The old picker must not apply an answer to the new one.
        let mut module = mg_module::Module::new();
        module.set(ResKey::new(key.resref, ResType::TWODA), b"2DA V2.0\n\nX\n0 a\n".to_vec());
        app.ws = Some(mg_edit::Workspace::new(module));
        crate::table_view::open_table_window(&mut app);
        crate::palette_categories::open_new(&mut app, mg_rules::ObjectKind::Item);
        app.open_script_picker(crate::script_field::Purpose::Select(egui::Id::unique("field")), "");
        app.game_script_ask = Some(key);
        assert!(
            app.open_table.is_some() && app.palette_new.is_some() && app.script_picker.is_some()
        );
        app.close_keeping(&[]);
        assert!(
            app.open_table.is_none() && app.palette_new.is_none() && app.script_picker.is_none()
        );
        assert!(app.game_script_ask.is_none());
        assert!(app.closed_tabs.is_empty());
        assert!(app.confirm_delete.is_none());
        assert!(!app.claims.held);
        assert!(app.browser.bytes_shown.is_empty());
    }

    #[test]
    fn faction_view_and_references_distinguish_swapped_workspaces() {
        let script_key = ResKey::parse("target_sc", ResType::NSS).unwrap();
        let fac_key = ResKey::parse("repute", ResType::FAC).unwrap();
        let make_ws = |faction_name: &str, referer: &str| {
            let mut m = mg_module::Module::new();
            let mut fac = mg_module::factions::Factions::of_module(&m).to_gff();
            if let Some(mg_gff::Value::List(list)) = fac.root.get_mut("FactionList") {
                let mut row = list[0].clone();
                row.set("FactionName", mg_gff::Value::String(faction_name.as_bytes().to_vec()));
                list.push(row);
            }
            m.set(fac_key, fac.to_bytes().unwrap());
            m.set(script_key, b"void main() {}".to_vec());
            m.set(
                ResKey::parse(referer, ResType::NSS).unwrap(),
                b"#include \"target_sc\"\nvoid main() {}".to_vec(),
            );
            mg_edit::Workspace::new(m)
        };

        let ws_a = make_ws("AlphaGuild", "caller_a");
        let ws_b = make_ws("BetaGuild", "caller_b");
        assert_ne!(ws_a.identity(), ws_b.identity());

        let mut app = Moonglow::new(None, Box::new(crate::NoDialogs::default()));
        app.ws = Some(ws_a);
        let (names_a, _) = crate::faction_view::outline(&mut app).expect("factions A");
        assert!(names_a.iter().any(|n| n == "AlphaGuild"), "{names_a:?}");
        assert!(app.names_of(&[script_key], &Default::default()).is_some());
        let named_a = app.references.named.clone().expect("named A");
        assert!(named_a.usages.iter().any(|u| u.from.resref.as_str() == Some("caller_a")));

        // Replace workspace with another fresh workspace at revision == 0 without close_keeping.
        app.ws = Some(ws_b);
        let (names_b, _) = crate::faction_view::outline(&mut app).expect("factions B");
        assert!(names_b.iter().any(|n| n == "BetaGuild"), "{names_b:?}");
        assert!(!names_b.iter().any(|n| n == "AlphaGuild"), "{names_b:?}");
        assert!(app.names_of(&[script_key], &Default::default()).is_some());
        let named_b = app.references.named.clone().expect("named B");
        assert!(named_b.usages.iter().any(|u| u.from.resref.as_str() == Some("caller_b")));
        assert!(!named_b.usages.iter().any(|u| u.from.resref.as_str() == Some("caller_a")));
    }
}
