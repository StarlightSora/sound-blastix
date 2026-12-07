use godot::{
    classes::{DirAccess, Os, ProjectSettings},
    global,
    prelude::*,
};

#[derive(Debug, GodotClass)]
#[class(base=RefCounted, init)]
pub struct GamePathHelper {
    base: Base<RefCounted>,
}

#[godot_api]
impl GamePathHelper {
    #[func]
    pub fn get_abs_game_directory() -> GString {
        let os = Os::singleton();
        if os.has_feature("editor") {
            let ps = ProjectSettings::singleton();
            let pth = ps.globalize_path("res://").to_string();
            pth.trim_suffix('/').trim_end_matches(|c| c != '/').into()
        } else {
            os.get_executable_path().get_base_dir()
        }
    }
    #[func]
    pub fn get_dir_access_of_game_directory() -> Option<Gd<DirAccess>> {
        let dir = Self::get_abs_game_directory();
        if let Some(da) = DirAccess::open(&dir) {
            Some(da)
        } else {
            godot_error!("Directory could not be resolved: {}", dir);
            None
        }
    }
    #[func]
    pub fn get_charts_pth() -> Array<GString> {
        if let Some(mut da) = Self::get_dir_access_of_game_directory() {
            let mut err = da.change_dir("songs");
            if err != global::Error::OK {
                err = da.make_dir("songs");
                if err != global::Error::OK {
                    godot_error!("Failed to make songs directory");
                    return Array::new();
                }
                err = da.change_dir("songs");
                if err != global::Error::OK {
                    godot_error!("Failed to change directory to songs");
                    return Array::new();
                }
            }
            let mut found_charts_pth: Array<GString> = Array::new();
            Self::recurse_song_dir(da, &mut found_charts_pth);
            found_charts_pth
        } else {
            Array::new()
        }
    }
    fn recurse_song_dir(from: Gd<DirAccess>, list: &mut Array<GString>) -> () {
        let ps = ProjectSettings::singleton();
        let dirs = from.get_directories();
        let fils = from.get_files();
        let globalized_dir_pth = ps.globalize_path(&from.get_current_dir());
        for fil in fils.to_vec().iter() {
            // as in "Sound Blastex Chart" (TOML)
            if fil.ends_with(".sbc") {
                let globalized_file_pth = globalized_dir_pth.path_join(fil);
                list.push(&globalized_file_pth);
            }
        }
        for dir in dirs.to_vec().iter() {
            let new_pth = globalized_dir_pth.path_join(dir);
            if let Some(da) = DirAccess::open(&new_pth) {
                Self::recurse_song_dir(da, list);
            } else {
                godot_error!("Directory could not be resolved: {}", &new_pth);
            }
        }
    }
}
