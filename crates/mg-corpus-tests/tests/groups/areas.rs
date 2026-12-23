//! Areas and tilesets of the shipped modules (the area tests open a GPU device).
//!
//! One test binary for these files: each is a module here, so that they are
//! linked once and their tests run side by side. A new test file is named
//! in a group (`every_test_file_is_in_a_group` in `formats` says so).

#[path = "../area_common/mod.rs"]
mod area_common;
#[path = "../shared_game/mod.rs"]
mod shared_game;

#[path = "../area_values.rs"]
mod area_values;
#[path = "../areas.rs"]
mod areas;
#[path = "../cutaway.rs"]
mod cutaway;
#[path = "../effects_sweep.rs"]
mod effects_sweep;
#[path = "../fills_game_shaders.rs"]
mod fills_game_shaders;
#[path = "../hlsl.rs"]
mod hlsl;
#[path = "../live_scenes.rs"]
mod live_scenes;
#[path = "../live_timing.rs"]
mod live_timing;
#[path = "../minimaps.rs"]
mod minimaps;
#[path = "../object_walkmeshes.rs"]
mod object_walkmeshes;
#[path = "../tile_textures.rs"]
mod tile_textures;
#[path = "../tile_updates.rs"]
mod tile_updates;
#[path = "../tiles.rs"]
mod tiles;
#[path = "../tileset_authoring.rs"]
mod tileset_authoring;
