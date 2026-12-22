use godot::prelude::*;

pub mod chart_helpers;
pub mod dataclasses;
pub mod db_access;
pub mod file_io;
pub mod game_path;
pub mod hit_data;
pub mod ksh_kson_translation;

struct MainRustExt;

#[gdextension]
unsafe impl ExtensionLibrary for MainRustExt {}
