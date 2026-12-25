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
const MIGRATE_LOOK_FOR_EXT_FULL: [&str; 9] = [
    ".ksh", ".kson", ".ogg", ".mp3", ".wav", ".png", ".jpg", ".webp", ".bmp",
];
const MIGRATE_LOOK_FOR_EXT_CHARTS_ONLY: [&str; 2] = [".ksh", ".kson"];
const MIGRATE_LOOK_FOR_EXT_ALL_MEDIA: [&str; 7] =
    [".ogg", ".mp3", ".wav", ".png", ".jpg", ".webp", ".bmp"];
const MIGRATE_LOOK_FOR_EXT_IMAGES_ONLY: [&str; 4] = [".png", ".jpg", ".webp", ".bmp"];
const MIGRATE_LOOK_FOR_EXT_AUDIO_ONLY: [&str; 3] = [".ogg", ".mp3", ".wav"];

enum DirAccessFailure {
    MkdirFailure,
    CdFailure,
}

#[derive(Debug, Clone, Default, Var, Export, GodotConvert)]
#[godot(via = u32)]
pub enum MigrationIteratorResult {
    #[default]
    Success,
    Finished,
    MkdirFailure,
    ReadFailure,
    WriteFailure,
    SerdeFailure,
    LockFailure,
    UnknownFileExt,
}

#[derive(Debug, Clone, Default, Var, Export, GodotConvert)]
#[godot(via = u32)]
pub enum MigrationMode {
    #[default]
    Full,
    ChartsOnly,
    AllMedia,
    ImagesOnly,
    AudioOnly,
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
        // protect from divison by zero
        if self.starting_size() == 0 {
            return 1.0;
        }
        1.0 - (self.size() as f64 / self.starting_size() as f64)
    }
    #[func]
    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }
    #[func]
    pub fn advance(&mut self) -> MigrationIteratorResult {
        self.next().unwrap_or(MigrationIteratorResult::Finished)
    }
    #[func]
    pub fn drain(&mut self, continue_anyway_if_iteration_failed: bool) -> MigrationIteratorResult {
        while !self.is_empty() {
            match self.eval() {
                MigrationIteratorResult::Success => (),
                err => {
                    if !continue_anyway_if_iteration_failed {
                        return err;
                    }
                }
            }
        }
        MigrationIteratorResult::Success
    }
    #[func]
    pub fn get_dir_from_pth(&self) -> GString {
        self.directory_from.clone()
    }
    #[func]
    pub fn get_dir_to_pth(&self) -> GString {
        self.directory_to.clone()
    }

    fn eval(&mut self) -> MigrationIteratorResult {
        if let Some((from_abs_pth, to_abs_pth)) = self.jobs.pop_front() {
            let verbose = self.verbose;
            match DirAccess::make_dir_recursive_absolute(&to_abs_pth.get_base_dir()) {
                godot::global::Error::OK => (),
                _err => {
                    return MigrationIteratorResult::MkdirFailure;
                }
            }
            match GFile::open(&to_abs_pth, godot::classes::file_access::ModeFlags::WRITE) {
                Ok(mut fa_to) => {
                    match GFile::open(&from_abs_pth, godot::classes::file_access::ModeFlags::READ) {
                        Ok(mut fa_from) => {
                            if verbose {
                                godot_print!("Migrating: {} -> {}", &from_abs_pth, &to_abs_pth);
                            }
                            if let Some(ext) = from_abs_pth.split(".").to_vec().last() {
                                match ext.to_string().as_str() {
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
                                                            Err(_err) => {
                                                                return MigrationIteratorResult::WriteFailure;
                                                            }
                                                        }
                                                    }
                                                    Err(_err) => {
                                                        return MigrationIteratorResult::SerdeFailure;
                                                    }
                                                }
                                            }
                                            Err(_err) => {
                                                return MigrationIteratorResult::ReadFailure;
                                            }
                                        }
                                    }
                                    _ => {
                                        // byte copy
                                        let mut buf = Vec::new();
                                        if fa_from.read_to_end(&mut buf).is_ok() {
                                            if fa_to.write(&buf).is_err() {
                                                return MigrationIteratorResult::WriteFailure;
                                            }
                                        } else {
                                            return MigrationIteratorResult::ReadFailure;
                                        }
                                    }
                                }
                            } else {
                                return MigrationIteratorResult::UnknownFileExt;
                            }
                        }
                        Err(_err) => {
                            return MigrationIteratorResult::LockFailure;
                        }
                    }
                }
                Err(_err) => {
                    return MigrationIteratorResult::LockFailure;
                }
            }
            MigrationIteratorResult::Success
        } else {
            MigrationIteratorResult::Finished
        }
    }
}

impl Iterator for KshKsonMigrationIterator {
    type Item = MigrationIteratorResult;
    fn next(&mut self) -> Option<Self::Item> {
        match self.eval() {
            MigrationIteratorResult::Finished => None,
            something_else => Some(something_else),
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
    pub fn localize_pth_as_parts(
        global_path: GString,
        reference_path: GString,
    ) -> PackedStringArray {
        let mut pck = PackedStringArray::new();
        let glb_slice = global_path.split("/");
        let ref_slice = reference_path.split("/");
        let mut common_depth = 0;
        for i in 0..ref_slice.len() {
            if glb_slice[i] == ref_slice[i] {
                common_depth += 1;
            } else {
                break;
            }
        }
        for _ in common_depth..ref_slice.len() {
            pck.push("..");
        }
        for i in common_depth..glb_slice.len() {
            pck.push(&glb_slice[i]);
        }
        pck
    }
    #[func]
    pub fn localize_pth_as_gstring(global_path: GString, reference_path: GString) -> GString {
        "/".to_gstring()
            .join(&Self::localize_pth_as_parts(global_path, reference_path))
    }
    #[func]
    pub fn localize_pths_as_packed(
        global_paths: PackedStringArray,
        reference_path: GString,
    ) -> PackedStringArray {
        let mut conv = PackedStringArray::new();
        for i in 0..global_paths.len() {
            let pth = &global_paths[i];
            conv.push(&Self::localize_pth_as_gstring(
                pth.clone(),
                reference_path.clone(),
            ));
        }
        conv
    }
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
    /// recursively interact with file I/O to fetch file paths.
    /// However, the job discovery process (what calling this eagerly does)
    /// takes magnitudes less time than the work process done by the returned iterator.
    pub fn migrate_ksh_kson_folder(
        da: Option<Gd<DirAccess>>,
        target_da: Option<Gd<DirAccess>>,
        migration_mode: MigrationMode,
    ) -> Option<Gd<KshKsonMigrationIterator>> {
        let migrate_look_for_iter = match migration_mode {
            MigrationMode::Full => MIGRATE_LOOK_FOR_EXT_FULL.iter(),
            MigrationMode::ChartsOnly => MIGRATE_LOOK_FOR_EXT_CHARTS_ONLY.iter(),
            MigrationMode::AllMedia => MIGRATE_LOOK_FOR_EXT_ALL_MEDIA.iter(),
            MigrationMode::ImagesOnly => MIGRATE_LOOK_FOR_EXT_IMAGES_ONLY.iter(),
            MigrationMode::AudioOnly => MIGRATE_LOOK_FOR_EXT_AUDIO_ONLY.iter(),
        };
        da.map_or_else(
            || {
                if let Some(mut da) = Self::get_dir_access_of_game_directory() {
                    match Self::to_dir(&mut da, MIGRATE_DIR) {
                        Ok(()) => (),
                        Err(_) => return None,
                    }
                    let mut found_charts_pth = PackedStringArray::new();
                    Self::recurse_dir(
                        da.clone(),
                        &mut found_charts_pth,
                        migrate_look_for_iter.clone(),
                    );
                    Some((found_charts_pth, da))
                } else {
                    None
                }
            },
            |da| {
                let mut found_charts_pth = PackedStringArray::new();
                Self::recurse_dir(
                    da.clone(),
                    &mut found_charts_pth,
                    migrate_look_for_iter.clone(),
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
                .map(|target_da| {
                    let mut jobs = VecDeque::new();
                    for idx in 0..files_list_from.len() {
                        let entry = &files_list_from[idx];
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
                                    entry.clone(),
                                    target_da.get_current_dir().path_join(&rel_pth),
                                ));
                            }
                            None => {
                                godot_warn!("File extension cannot be parsed: {}", &rel_pth);
                            }
                        }
                    }
                    KshKsonMigrationIterator::from_job_list(
                        jobs,
                        from_da.get_current_dir(),
                        target_da.get_current_dir(),
                    )
                })
        })
    }
    #[func]
    pub fn get_charts_pth(da: Option<Gd<DirAccess>>) -> PackedStringArray {
        da.map_or_else(
            || {
                if let Some(mut da) = Self::get_dir_access_of_game_directory() {
                    match Self::to_dir(&mut da, SONG_DIR) {
                        Ok(()) => (),
                        Err(_) => return PackedStringArray::new(),
                    }
                    let mut found_charts_pth = PackedStringArray::new();
                    Self::recurse_dir(da, &mut found_charts_pth, SONGS_LOOK_FOR_EXT.iter());
                    found_charts_pth
                } else {
                    PackedStringArray::new()
                }
            },
            |da| {
                let mut found_charts_pth = PackedStringArray::new();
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
        list: &mut PackedStringArray,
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
