use std::{
    collections::VecDeque,
    io::{Read, Write},
};

use godot::{
    classes::{DirAccess, Os, ProjectSettings},
    global,
    prelude::*,
};

use crate::ksh_kson_translation::KshKsonTranslator;

const SONG_DIR: &str = "songs";
const MIGRATE_DIR: &str = "migrate";
const SONGS_LOOK_FOR_EXT: [&str; 1] = [".sbc"]; // as in "Sound Blastex Chart" (TOML)
const MIGRATE_LOOK_FOR_EXT: [&str; 5] = [".ksh", ".kson", ".ogg", ".mp3", ".wav"];

enum DirAccessFailure {
    MkdirFailure,
    CdFailure,
}

#[derive(Debug, GodotClass)]
#[class(base=RefCounted, init)]
pub struct KshKsonMigrationIterator {
    base: Base<RefCounted>,
    /// absolute path (from, to)
    jobs: VecDeque<(GString, GString)>,
    starting_size: usize,
    /// absolute path
    directory_from: GString,
    /// absolute path
    directory_to: GString,
    #[export]
    pub verbose: bool,
}

#[godot_api]
impl KshKsonMigrationIterator {
    pub fn from_job_list(
        jobs: VecDeque<(GString, GString)>,
        directory_from: GString,
        directory_to: GString,
    ) -> Gd<Self> {
        Gd::from_init_fn(|base| Self {
            base,
            starting_size: jobs.len(),
            jobs,
            directory_from,
            directory_to,
            verbose: false,
        })
    }
    #[func]
    #[expect(
        clippy::cast_possible_wrap,
        reason = "negligible possibility, the starting size should never be that big in practice"
    )]
    pub fn get_starting_size(&self) -> i64 {
        self.starting_size() as i64
    }
    pub fn starting_size(&self) -> usize {
        self.starting_size
    }
    #[func]
    #[expect(
        clippy::cast_possible_wrap,
        reason = "negligible possibility, the starting size should never be that big in practice"
    )]
    pub fn get_size(&self) -> i64 {
        self.size() as i64
    }
    pub fn size(&self) -> usize {
        self.jobs.len()
    }
    #[func]
    #[expect(
        clippy::cast_precision_loss,
        reason = "negligible possibility, the starting size should never be that big in practice"
    )]
    pub fn progress(&self) -> f64 {
        1.0 - (self.size() as f64 / self.starting_size() as f64)
    }
    #[func]
    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }
    #[func]
    #[expect(
        clippy::semicolon_if_nothing_returned,
        reason = "this function is meant to return whatever the inner function returns"
    )]
    pub fn next(&mut self) {
        self.eval()
    }
    #[func]
    pub fn drain(&mut self) {
        while !self.is_empty() {
            self.eval();
        }
    }
    #[func]
    pub fn get_dir_from_pth(&self) -> GString {
        self.directory_from.clone()
    }
    #[func]
    pub fn get_dir_to_pth(&self) -> GString {
        self.directory_to.clone()
    }

    // TODO: return a meaningful Result
    fn eval(&mut self) {
        if let Some((from_abs_pth, to_abs_pth)) = self.jobs.pop_front() {
            let verbose = self.verbose;
            match DirAccess::make_dir_recursive_absolute(&to_abs_pth.get_base_dir()) {
                godot::global::Error::OK => (),
                err => {
                    godot_warn!("Failed to make directory {}: {:?}", &to_abs_pth, err);
                }
            }
            match GFile::open(&to_abs_pth, godot::classes::file_access::ModeFlags::WRITE) {
                Ok(mut fa_to) => {
                    match GFile::open(&from_abs_pth, godot::classes::file_access::ModeFlags::READ) {
                        Ok(mut fa_from) => {
                            if verbose {
                                godot_print!("Migrating: {} -> {}", &from_abs_pth, &to_abs_pth);
                            }
                            match from_abs_pth.split(".").to_vec().last() {
                                Some(ext) => match ext.to_string().as_str() {
                                    "ksh" | "kson" => {
                                        // translate
                                        let fa_from_inner = fa_from.into_inner();
                                        match KshKsonTranslator::interpret_as_either(&fa_from_inner)
                                        {
                                            Ok(kson_chart) => {
                                                let chart = KshKsonTranslator::translate_kson_chart_to_sbc_chart(kson_chart, Some(&fa_from_inner)).map_err(|op| {
                                                godot_warn!("KsonChart -> SbcChart translation had warnings generated");
                                                op.deconstruct().0
                                            }).unwrap_or_else(|e| e);
                                                match toml::to_string(&chart) {
                                                    Ok(tomlfied) => {
                                                        match fa_to.write_gstring(&tomlfied) {
                                                            Ok(()) => (),
                                                            Err(err) => {
                                                                godot_warn!(
                                                                    "Write to TOML failed: {:?}",
                                                                    err
                                                                );
                                                            }
                                                        }
                                                    }
                                                    Err(err) => {
                                                        godot_warn!(
                                                            "TOML serialization failed: {:?}",
                                                            err
                                                        );
                                                    }
                                                }
                                            }
                                            Err(err) => {
                                                godot_warn!("KsonChart read failed: {:?}", err);
                                            }
                                        }
                                    }
                                    _ => {
                                        // byte copy
                                        let mut buf = Vec::new();
                                        match fa_from.read_to_end(&mut buf) {
                                            Ok(_) => match fa_to.write(&buf) {
                                                Ok(_) => (),
                                                Err(_) => {
                                                    godot_warn!(
                                                        "Byte write failure: {}",
                                                        &to_abs_pth
                                                    );
                                                }
                                            },
                                            Err(_) => {
                                                godot_warn!("Byte read failure: {}", &from_abs_pth);
                                            }
                                        }
                                    }
                                },
                                None => {
                                    godot_warn!(
                                        "Cannot parse file extension from file: {}",
                                        &from_abs_pth
                                    );
                                }
                            }
                        }
                        Err(err) => {
                            godot_warn!(
                                "FileAccess failed to get handle: {}, {}",
                                &from_abs_pth,
                                err
                            );
                        }
                    }
                }
                Err(err) => {
                    godot_warn!("FileAccess failed to get handle: {}, {}", &to_abs_pth, err);
                }
            }
        }
    }
}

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
    /// Scans for charts (and associated assets) to be migrated,
    /// and returns an iterator that can be used to incrementally run the
    /// processing job.
    ///
    /// This function may take a non-trivial amount of time to execute
    /// (in the order of miliseconds to under a second in extreme cases), as it needs to
    /// interact with file I/O. However, the job discovery process (what calling this eagerly does)
    /// takes magnitudes less time than the work process done by the iterator.
    pub fn migrate_ksh_kson_folder(
        da: Option<Gd<DirAccess>>,
        target_da: Option<Gd<DirAccess>>,
    ) -> Option<Gd<KshKsonMigrationIterator>> {
        da.map_or_else(
            || {
                if let Some(mut da) = Self::get_dir_access_of_game_directory() {
                    match Self::to_dir(&mut da, MIGRATE_DIR) {
                        Ok(()) => (),
                        Err(_) => return None,
                    }
                    let mut found_charts_pth: Array<GString> = Array::new();
                    Self::recurse_dir(
                        da.clone(),
                        &mut found_charts_pth,
                        MIGRATE_LOOK_FOR_EXT.iter(),
                    );
                    Some((found_charts_pth, da))
                } else {
                    None
                }
            },
            |da| {
                let mut found_charts_pth: Array<GString> = Array::new();
                Self::recurse_dir(
                    da.clone(),
                    &mut found_charts_pth,
                    MIGRATE_LOOK_FOR_EXT.iter(),
                );
                Some((found_charts_pth, da))
            },
        )
        .and_then(|(files_list_from, from_da)| {
            target_da
                .map_or_else(
                    || {
                        if let Some(mut da) = Self::get_dir_access_of_game_directory() {
                            match Self::to_dir(&mut da, SONG_DIR) {
                                Ok(()) => (),
                                Err(_) => return None,
                            }
                            match Self::to_dir(&mut da, MIGRATE_DIR) {
                                Ok(()) => (),
                                Err(_) => return None,
                            }
                            Some(da)
                        } else {
                            None
                        }
                    },
                    Some,
                )
                .and_then(|target_da| {
                    let mut jobs = VecDeque::new();
                    for entry in files_list_from.iter_shared() {
                        let mut rel_pth = entry.trim_prefix(&from_da.get_current_dir_ex().done());
                        let file_ext = rel_pth.split(".").to_vec();
                        let file_ext = file_ext.last();
                        match file_ext {
                            Some(file_ext) => {
                                match file_ext.to_string().as_str() {
                                    "kson" | "ksh" => {
                                        // what the heck is this????
                                        let mut pck_arr = PackedStringArray::new();
                                        pck_arr.push(&rel_pth.trim_suffix(file_ext));
                                        pck_arr.push(&"sbc".to_gstring());
                                        rel_pth = "".to_gstring().join(&pck_arr);
                                        // godot_print!("{}", &rel_pth);
                                    }
                                    _ => (),
                                }
                                jobs.push_back((
                                    entry,
                                    target_da.get_current_dir().path_join(&rel_pth),
                                ));
                            }
                            None => {
                                godot_warn!("File extension cannot be parsed: {}", &rel_pth);
                            }
                        }
                    }
                    Some(KshKsonMigrationIterator::from_job_list(
                        jobs,
                        from_da.get_current_dir(),
                        target_da.get_current_dir(),
                    ))
                })
        })
    }
    #[func]
    pub fn get_charts_pth(da: Option<Gd<DirAccess>>) -> Array<GString> {
        da.map_or_else(
            || {
                if let Some(mut da) = Self::get_dir_access_of_game_directory() {
                    match Self::to_dir(&mut da, SONG_DIR) {
                        Ok(()) => (),
                        Err(_) => return Array::new(),
                    }
                    let mut found_charts_pth: Array<GString> = Array::new();
                    Self::recurse_dir(da, &mut found_charts_pth, SONGS_LOOK_FOR_EXT.iter());
                    found_charts_pth
                } else {
                    Array::new()
                }
            },
            |da| {
                let mut found_charts_pth: Array<GString> = Array::new();
                Self::recurse_dir(da, &mut found_charts_pth, SONGS_LOOK_FOR_EXT.iter());
                found_charts_pth
            },
        )
    }
    fn to_dir(da: &mut Gd<DirAccess>, dir_name: &str) -> Result<(), DirAccessFailure> {
        let err = da.change_dir(dir_name);
        if err != global::Error::OK {
            let err = da.make_dir(dir_name);
            if err != global::Error::OK {
                godot_error!("Failed to make directory");
                return Err(DirAccessFailure::MkdirFailure);
            }
            let err = da.change_dir(dir_name);
            if err != global::Error::OK {
                godot_error!("Failed to change directory");
                return Err(DirAccessFailure::CdFailure);
            }
        }
        Ok(())
    }
    fn recurse_dir(
        from: Gd<DirAccess>,
        list: &mut Array<GString>,
        look_for_ext: std::slice::Iter<&str>,
    ) {
        let ps = ProjectSettings::singleton();
        let dirs = from.get_directories();
        let fils = from.get_files();
        let globalized_dir_pth = ps.globalize_path(&from.get_current_dir());
        for fil in fils.to_vec().iter() {
            for ext in look_for_ext.clone() {
                if fil.to_lower().ends_with(*ext) {
                    let globalized_file_pth = globalized_dir_pth.path_join(fil);
                    list.push(&globalized_file_pth);
                }
            }
        }
        for dir in dirs.to_vec().iter() {
            let new_pth = globalized_dir_pth.path_join(dir);
            if let Some(da) = DirAccess::open(&new_pth) {
                Self::recurse_dir(da, list, look_for_ext.clone());
            } else {
                godot_error!("Directory could not be resolved: {}", &new_pth);
            }
        }
    }
}
