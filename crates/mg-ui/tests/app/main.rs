//! UI flows driven through the accessibility tree (egui_kittest), on small
//! modules built by the tests; those that need the game's data skip
//! without it.
//!
//! One test binary: each subject is a module here, so that they are
//! linked once and their tests run side by side. A new test goes in the
//! module of its subject; what several share goes in `common`.

mod common;
mod desktop;
#[path = "../support/editor_sources.rs"]
mod editor_sources;
// (Moonglow's cache folder the tests' own, set before `main`.)
#[path = "../support/own_cache.rs"]
mod own_cache;
mod paint_fill;
mod paint_off_walkable;
mod paste_doors;
mod paste_height;
mod paste_steps;
mod ruler;
mod sky_box_list;
mod traps;
mod uuids;
mod waypoint_routes;

mod alignment_guides;
mod appearance_tab;
mod area_header;
mod area_input_fixes;
mod area_menus;
mod area_reread;
mod area_toolbar;
mod area_tools;
mod area_view;
mod areas;
mod areas_height;
mod bake;
mod blueprints;
mod board_builds;
mod build_module_state;
mod colored_icons;
mod conversation_lines;
mod conversation_outliner;
mod conversation_panels;
mod conversations;
mod creature_challenge;
mod creature_combat;
mod destination;
mod dialog_lists;
mod dialog_looks;
mod dialog_pattern;
mod dialog_pictures;
mod dialogs;
mod doc_tabs;
mod dock_pictures;
mod dock_tabs;
mod drag_outside;
mod drawing;
mod fields;
mod fill_tiles;
mod filtered_folds;
mod find_in_palette;
mod flatten_tiles;
mod focus_frames;
mod form_columns;
mod form_pages;
mod free_doors;
mod galleries;
mod gallery_creature;
mod gallery_keys;
mod game_data_holders;
mod gpu_memory;
mod grid;
mod hak_closing;
mod hak_drops;
mod hak_panels;
mod hak_tab_names;
mod handles;
mod hide_no_model;
mod icon_tips;
mod inventories;
mod inventory_keys;
mod inventory_layout;
mod journal_factions;
mod lists_together;
mod looks;
mod menu_groups;
mod menu_scroll;
mod menus;
mod minimized_windows;
mod module_panel;
mod modules;
mod new_blueprint_properties;
mod nui_panels;
mod open_editors;
mod open_in_viewer;
mod options_and_keys;
mod options_window;
mod outline_color;
mod outliner;
mod palette_new;
mod palette_source;
mod palettes;
mod part_emitters;
mod player_light;
mod plugin_kinds;
mod plugin_layers;
mod plugin_pages;
mod plugin_previews;
#[cfg(unix)]
mod plugin_programs;
mod plugins;
mod preview_panel;
mod problems_filter;
mod project_fields;
mod project_variables;
mod projects;
mod properties_panel;
mod quick_open;
mod read_only;
mod recent_modules;
mod renderer_check;
mod resize_area;
mod resources;
mod resources_panel;
mod right_dock;
mod script_bottom;
mod script_fields;
mod script_find;
mod script_header;
mod script_help;
mod script_keys;
mod scripts;
mod search;
mod selection_boxes;
mod shell;
mod shift_height;
mod sky_box_gallery;
mod snapping;
mod sounds;
mod status_bar;
mod status_hints;
mod stick_to_ground;
mod table_panels;
mod tables;
mod talk_panels;
mod test_module_local;
mod tile_edges;
mod tile_properties;
mod tile_swaps;
mod tiles;
mod tileset_panels;
mod tool_section_keys;
mod tool_sections;
mod transition_setup;
mod transition_triggers;
mod tree;
mod trigger_corners;
mod typed_text;
mod updates;
mod user_themes;
mod view_picture;
mod welcome;
mod window_pane_sizes;
mod windows;
mod wizard_keys;
mod wrap_lines;
mod yields;

/// A file of this folder not named above as a module is not compiled: its
/// tests would pass by not running.
#[test]
fn every_test_file_is_a_module() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app");
    let left_out = mg_testkit::unlisted_modules(&dir);
    assert!(left_out.is_empty(), "not in tests/app/main.rs: {left_out:?}");
}
