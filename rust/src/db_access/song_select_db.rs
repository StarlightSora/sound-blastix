use std::{
    io::Read,
    path::{Path, PathBuf},
    str::FromStr,
};

use godot::{
    classes::{FileAccess, file_access::ModeFlags},
    prelude::*,
};
use rusqlite::Connection;

const SONG_SELECT_CACHE_FILE_NAME: &str = "song_select_cache.db3";
const SONG_SELECT_CACHE_TABLE_NAME: &str = "ss_cache";

mod ss_connection {
    use std::ops::{Deref, DerefMut};

    use super::Connection;
    #[derive(Debug, Default)]
    /// Has to hold `Option<Connection>` internally because of godot derive macros
    /// wanting `Default` and `Connection` doesn't `impl Default`
    ///
    /// If we only ever instantiate this through `Self::new`, then this invariant should be upheld
    ///
    /// **NEVER** use `Self::default`, you will crash downstream!
    pub struct SsConnection(Option<Connection>);
    impl SsConnection {
        pub fn new(conn: Connection) -> Self {
            Self(Some(conn))
        }
    }
    impl From<SsConnection> for Connection {
        /// # Panics
        ///
        /// If `SsConnection`'s inner value is `None`.
        /// This should not happen as long as it was created through `Self::new`.
        fn from(value: SsConnection) -> Self {
            value.0.expect("SsConnection should always be Some")
        }
    }
    impl Deref for SsConnection {
        type Target = Connection;
        /// # Panics
        ///
        /// If `SsConnection`'s inner value is `None`.
        /// This should not happen as long as it was created through `Self::new`.
        fn deref(&self) -> &Self::Target {
            self.0.as_ref().expect("SsConnection should always be Some")
        }
    }
    impl DerefMut for SsConnection {
        /// # Panics
        ///
        /// If `SsConnection`'s inner value is `None`.
        /// This should not happen as long as it was created through `Self::new`.
        fn deref_mut(&mut self) -> &mut Self::Target {
            self.0.as_mut().expect("SsConnection should always be Some")
        }
    }
}
use ss_connection::SsConnection;

use crate::{db_access::DbAccessHelper, file_io::conv::opt_string_to_gstring};

#[derive(Debug, GodotClass)]
#[class(base=RefCounted, init)]
pub struct SsDbCache {
    base: Base<RefCounted>,
    data: SsDbCacheData,
}
#[godot_api]
impl SsDbCache {
    pub fn from_data(data: SsDbCacheData) -> Gd<Self> {
        Gd::from_init_fn(|base| Self { base, data })
    }
    #[func]
    pub fn to_godot_dict(&self) -> Dictionary<StringName, Variant> {
        dict! {
            "file_hash" => &DbAccessHelper::bytes_to_hex_string(&self.data().file_hash).to_gstring(),
            "rel_path" => &self.data().rel_path.to_gstring(),
            "jacket_path" => &self.data().jacket_path.to_gstring(),
            "jacket_artist" => &opt_string_to_gstring(self.data().jacket_artist.as_ref()),
            "audio_path" => &self.data().audio_path.to_gstring(),
            "audio_title_original" => &self.data().audio_title_original.to_gstring(),
            "audio_artist" => &opt_string_to_gstring(self.data().audio_artist.as_ref()),
            "star_difficulty" => self.data().star_difficulty,
            "min_bpm" => self.data().min_bpm,
            "max_bpm" => self.data().max_bpm,
            "last_updated" => self.data().last_updated,
            "last_size" => self.data().last_size,
        }
    }
    pub fn data(&self) -> &SsDbCacheData {
        &self.data
    }
}

#[derive(Debug, Default)]
pub struct SsDbCacheData {
    pub file_hash: [u8; 32],
    pub rel_path: String,
    pub jacket_path: String,
    pub jacket_artist: Option<String>,
    pub audio_path: String,
    pub audio_title_original: String,
    pub audio_artist: Option<String>,
    pub star_difficulty: f64,
    pub min_bpm: f64,
    pub max_bpm: f64,
    pub last_updated: i64,
    pub last_size: i64,
}

#[derive(Debug, GodotClass)]
#[class(base=RefCounted, init)]
pub struct SongSelectDbHandle {
    base: Base<RefCounted>,
    connection: SsConnection,
    ref_dir: GString,
}
#[godot_api]
impl SongSelectDbHandle {
    #[func]
    /// `from_directory` should be an absolute path.
    ///
    /// Always use this instead of `new` in `GDScript` or else this will panic downstream.
    pub fn from_dir_pth(from_directory: GString) -> Option<Gd<Self>> {
        match Self::get_db_connection(from_directory.to_string()) {
            Ok(conn) => Some(Gd::from_init_fn(|base| Self {
                base,
                connection: SsConnection::new(conn),
                ref_dir: from_directory,
            })),
            Err(err) => {
                godot_warn!("Failed to get DB connection: {:?}", err);
                None
            }
        }
    }
    #[func]
    pub fn get_ref_dir(&self) -> GString {
        self.ref_dir.clone()
    }
    #[func]
    pub fn make_abs_pth_from_rel_pth(&self, rel_pth: GString) -> GString {
        self.get_ref_dir().path_join(&rel_pth)
    }
    #[func]
    #[expect(
        clippy::too_many_lines,
        reason = "should prob refactor later to be cleaner"
    )]
    #[expect(
        clippy::cast_precision_loss,
        reason = "done on purpose, incoming value should be 1-20 anyway"
    )]
    pub fn write_cache_from_pth(&self, rel_pth: GString, force_write: bool) -> bool {
        let mut needs_writing = true;
        let abs_pth = self.make_abs_pth_from_rel_pth(rel_pth.clone());
        let mut timestamp = None;
        let mut filesize = None;
        if let Some(existing) = self.get_cache_from_pth(rel_pth.clone()) {
            let timestamp_inter = FileAccess::get_modified_time(&abs_pth).cast_signed();
            if timestamp_inter == 0 {
                godot_warn!("FileAccess::get_modified_time failed!");
                return false;
            }
            let filesize_inter = FileAccess::get_size(&abs_pth);
            if filesize_inter == -1 {
                godot_warn!("FileAccess::get_size failed!");
                return false;
            }
            if timestamp_inter == existing.bind().data().last_updated
                && filesize_inter == existing.bind().data().last_size
            {
                needs_writing = false;
            }
            timestamp = Some(timestamp_inter);
            filesize = Some(filesize_inter);
        }
        if force_write {
            needs_writing = true;
        }
        if needs_writing {
            let timestamp =
                timestamp.unwrap_or_else(|| FileAccess::get_modified_time(&abs_pth).cast_signed());
            let filesize = filesize.unwrap_or_else(|| FileAccess::get_size(&abs_pth));
            if timestamp == 0 {
                godot_warn!("FileAccess::get_modified_time failed!");
                return false;
            }
            if filesize == -1 {
                godot_warn!("FileAccess::get_size failed!");
                return false;
            }
            match GFile::open(&abs_pth, ModeFlags::READ) {
                Ok(mut chart_handle) => {
                    let mut chart_plaintext = String::new();
                    let _ = chart_handle.read_to_string(&mut chart_plaintext);
                    let file_hash = DbAccessHelper::str_to_sha256_bytes(&chart_plaintext);
                    match crate::file_io::Chart::from_str(&chart_plaintext) {
                        Ok(chart) => {
                            let result = (|| -> rusqlite::Result<bool> {
                                let mut min_bpm = f64::MAX;
                                let mut max_bpm = 0.0;
                                for entry in chart.footer.var_bpm.iter() {
                                    if entry.bpm < min_bpm {
                                        min_bpm = entry.bpm;
                                    }
                                    if entry.bpm > max_bpm {
                                        max_bpm = entry.bpm;
                                    }
                                }

                                self.connection.execute(
                                    &format!(
                                        "
                                    INSERT INTO {SONG_SELECT_CACHE_TABLE_NAME} (
                                        file_hash,
                                        rel_path,
                                        jacket_path,
                                        jacket_artist,
                                        audio_path,
                                        audio_title_original,
                                        audio_artist,
                                        star_difficulty,
                                        min_bpm,
                                        max_bpm,
                                        last_updated,
                                        last_size
                                    ) VALUES (
                                        ?1, ?2, ?3, ?4, ?5,
                                        ?6, ?7, ?8, ?9, ?10,
                                        ?11, ?12
                                    )
                                        "
                                    ),
                                    (
                                        file_hash,
                                        rel_pth.to_string(),
                                        chart.header.jacket_path,
                                        chart.header.jacket_artist,
                                        chart.header.audio_path,
                                        chart.header.audio_title_original,
                                        chart.header.audio_artist,
                                        chart
                                            .header
                                            .difficulty_rating
                                            .map_or_else(|| 0.0, |a| (a as f64) * 0.3), // FIXME: Hardcoded for now
                                        min_bpm,
                                        max_bpm,
                                        timestamp,
                                        filesize,
                                    ),
                                )?;

                                Ok(true)
                            })();

                            match result {
                                Ok(res) => res,
                                Err(err) => {
                                    godot_warn!("SQLite execute failed: {:?}", err);
                                    false
                                }
                            }
                        }
                        Err(err) => {
                            godot_warn!("Chart::from_str failed: {:?}", err);
                            false
                        }
                    }
                }
                Err(err) => {
                    godot_warn!("File I/O error: {:?}", err);
                    false
                }
            }
        } else {
            false
        }
    }
    #[func]
    pub fn get_cache_from_pth(&self, rel_pth: GString) -> Option<Gd<SsDbCache>> {
        let result = (|| -> rusqlite::Result<Option<Gd<SsDbCache>>> {
            let mut stmt = self.connection.prepare(&format!(
                "
            SELECT
                file_hash,
                rel_path,
                jacket_path,
                jacket_artist,
                audio_path,
                audio_title_original,
                audio_artist,
                star_difficulty,
                min_bpm,
                max_bpm,
                last_updated,
                last_size
            FROM {SONG_SELECT_CACHE_TABLE_NAME}
            WHERE rel_path = ?1
            "
            ))?;

            let path = rel_pth.to_string();

            let mut rows = stmt.query_map([&path], |row| {
                Ok(SsDbCacheData {
                    file_hash: row.get(0)?,
                    rel_path: row.get(1)?,
                    jacket_path: row.get(2)?,
                    jacket_artist: row.get(3)?,
                    audio_path: row.get(4)?,
                    audio_title_original: row.get(5)?,
                    audio_artist: row.get(6)?,
                    star_difficulty: row.get(7)?,
                    min_bpm: row.get(8)?,
                    max_bpm: row.get(9)?,
                    last_updated: row.get(10)?,
                    last_size: row.get(11)?,
                })
            })?;

            let Some(first) = rows.next() else {
                return Ok(None);
            };

            let first = first?;

            if rows.next().transpose()?.is_some() {
                godot_warn!("get_cache_from_pth returned multiple entries for {path}");
            }

            Ok(Some(SsDbCache::from_data(first)))
        })();

        match result {
            Ok(cache) => cache,
            Err(err) => {
                godot_warn!("get_cache_from_pth failed: {err}");
                None
            }
        }
    }
    /// # Errors
    ///
    /// If the DB file fails to open.
    pub fn get_db_connection(
        from_directory: impl AsRef<Path>,
    ) -> Result<Connection, rusqlite::Error> {
        let mut pth = PathBuf::new();
        pth.push(&from_directory);
        pth.push(SONG_SELECT_CACHE_FILE_NAME);
        let conn = Connection::open(pth)?;

        conn.execute(
            &format!(
                "
                CREATE TABLE IF NOT EXISTS {SONG_SELECT_CACHE_TABLE_NAME} (
                    file_hash BLOB PRIMARY KEY,
                    rel_path TEXT NOT NULL UNIQUE,
                    jacket_path TEXT NOT NULL,
                    jacket_artist TEXT,
                    audio_path TEXT NOT NULL,
                    audio_title_original TEXT NOT NULL,
                    audio_artist TEXT,
                    star_difficulty DOUBLE NOT NULL,
                    min_bpm DOUBLE NOT NULL,
                    max_bpm DOUBLE NOT NULL,
                    last_updated BIGINT NOT NULL,
                    last_size BIGINT NOT NULL
                )
                "
            ),
            [],
        )?;

        Ok(conn)
    }
}
