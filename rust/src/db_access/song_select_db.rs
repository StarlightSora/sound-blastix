use std::{
    io::Read,
    path::{Path, PathBuf},
    str::FromStr,
};

use godot::{classes::file_access::ModeFlags, prelude::*};
use rusqlite::{Connection, OptionalExtension};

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

use crate::{chart_helpers::GdChartHelper, db_access::DbAccessHelper};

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
    pub difficulty_text: Option<String>,
}
impl SsDbCacheData {
    #[expect(
        clippy::type_complexity,
        reason = "needed as convenience method for interop with rusqlite"
    )]
    pub fn deconstruct(
        self,
    ) -> (
        [u8; 32],
        String,
        String,
        Option<String>,
        String,
        String,
        Option<String>,
        f64,
        f64,
        f64,
        i64,
        i64,
        Option<String>,
    ) {
        (
            self.file_hash,
            self.rel_path,
            self.jacket_path,
            self.jacket_artist,
            self.audio_path,
            self.audio_title_original,
            self.audio_artist,
            self.star_difficulty,
            self.min_bpm,
            self.max_bpm,
            self.last_updated,
            self.last_size,
            self.difficulty_text,
        )
    }
    pub fn to_godot_dict(self) -> Dictionary<StringName, Variant> {
        dict! {
            "file_hash" => &DbAccessHelper::bytes_to_hex_string(&self.file_hash).to_gstring(),
            "rel_path" => self.rel_path,
            "jacket_path" => self.jacket_path,
            "jacket_artist" => self.jacket_artist.unwrap_or_default(),
            "audio_path" => self.audio_path,
            "audio_title_original" => self.audio_title_original,
            "audio_artist" => self.audio_artist.unwrap_or_default(),
            "star_difficulty" => self.star_difficulty,
            "min_bpm" => self.min_bpm,
            "max_bpm" => self.max_bpm,
            "last_updated" => self.last_updated,
            "last_size" => self.last_size,
            "difficulty_text" => self.difficulty_text.unwrap_or_default(),
        }
    }
    pub fn to_godot_vdict(self) -> VarDictionary {
        vdict! {
            "file_hash" => &DbAccessHelper::bytes_to_hex_string(&self.file_hash).to_gstring(),
            "rel_path" => self.rel_path,
            "jacket_path" => self.jacket_path,
            "jacket_artist" => self.jacket_artist.unwrap_or_default(),
            "audio_path" => self.audio_path,
            "audio_title_original" => self.audio_title_original,
            "audio_artist" => self.audio_artist.unwrap_or_default(),
            "star_difficulty" => self.star_difficulty,
            "min_bpm" => self.min_bpm,
            "max_bpm" => self.max_bpm,
            "last_updated" => self.last_updated,
            "last_size" => self.last_size,
            "difficulty_text" => self.difficulty_text.unwrap_or_default(),
        }
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "done on purpose, difficulty_rating should be 1..=20 anyway"
    )]
    /// This will internally read the contents of the file.
    ///
    /// # Errors
    ///
    /// If any calls inside the function body fails, which can be
    /// `GFile::read_to_string` or `Chart::from_str`.
    pub fn file_pth_to_dbcache_form(
        abs_pth: &GString,
        rel_pth: &GString,
        timestamp: u64,
        filesize: u64,
    ) -> anyhow::Result<Self> {
        let mut chart_handle = GFile::open(abs_pth, ModeFlags::READ)?;
        let mut chart_plaintext = String::new();
        let _ = chart_handle.read_to_string(&mut chart_plaintext)?;
        let file_hash = DbAccessHelper::str_to_sha256_bytes(&chart_plaintext);
        let chart = crate::file_io::Chart::from_str(&chart_plaintext)?;
        let (min_bpm, max_bpm) = GdChartHelper::min_max_bpm(&chart.footer.var_bpm);
        let dbcache_form = SsDbCacheData {
            file_hash,
            rel_path: rel_pth.to_string(),
            jacket_path: chart.header.jacket_path,
            jacket_artist: chart.header.jacket_artist,
            audio_path: chart.header.audio_path,
            audio_title_original: chart.header.audio_title_original,
            audio_artist: chart.header.audio_artist,
            star_difficulty: chart
                .header
                .difficulty_rating
                .map_or(0.0, |a| (a as f64) * 0.35), // FIXME: Hardcoded for now
            min_bpm,
            max_bpm,
            last_updated: timestamp.cast_signed(),
            last_size: filesize.cast_signed(),
            difficulty_text: chart.header.difficulty_text,
        };
        Ok(dbcache_form)
    }
}

#[derive(Debug, Clone, Default, Var, Export, GodotConvert)]
#[godot(via = u32)]
pub enum CacheWriteResult {
    #[default]
    Inserted,
    Skipped,
    Failed,
}
#[derive(Debug, Clone, Default, Var, Export, GodotConvert)]
#[godot(via = u32)]
pub enum BulkCacheWriteResult {
    #[default]
    Committed,
    NothingToCommit,
    AbortedFromFailure,
}

#[derive(Debug, GodotClass)]
#[class(base=RefCounted, init)]
/// # TODO:
///
/// We still don't have logic to purge stale cache
pub struct SongSelectDbHandle {
    base: Base<RefCounted>,
    connection: SsConnection,
    ref_dir: GString,
}
#[godot_api]
impl SongSelectDbHandle {
    #[func]
    #[must_use]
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
    #[must_use]
    pub fn get_ref_dir(&self) -> GString {
        self.ref_dir.clone()
    }
    #[func]
    #[must_use]
    pub fn make_abs_pth_from_rel_pth(&self, rel_pth: GString) -> GString {
        self.get_ref_dir().path_join(&rel_pth)
    }
    /// # Errors
    ///
    /// If `DbAccessHelper::timestamp_filesize_from_pth` fails.
    pub fn does_file_pth_needs_rechecking(
        &self,
        abs_pth: GString,
        rel_pth: GString,
    ) -> anyhow::Result<(bool, Option<(u64, u64)>)> {
        if let Some(existing) = self.get_cache_from_pth(rel_pth.clone())? {
            let (timestamp, filesize) = DbAccessHelper::timestamp_filesize_from_pth(&abs_pth)?;
            if timestamp == existing.last_updated.cast_unsigned()
                && filesize == existing.last_size.cast_unsigned()
            {
                Ok((false, Some((timestamp, filesize))))
            } else {
                Ok((true, Some((timestamp, filesize))))
            }
        } else {
            Ok((true, None))
        }
    }
    /// # Errors
    ///
    /// If `connection.execute` fails.
    fn connection_execute_insert(
        connection: &Connection,
        dbcache_form: SsDbCacheData,
    ) -> anyhow::Result<CacheWriteResult> {
        connection.execute(
            &format!(
                "INSERT OR REPLACE INTO {SONG_SELECT_CACHE_TABLE_NAME} (
                    file_hash, rel_path, jacket_path, jacket_artist, audio_path,
                    audio_title_original, audio_artist, star_difficulty, min_bpm, max_bpm,
                    last_updated, last_size, difficulty_text
                ) VALUES (
                    ?1, ?2, ?3, ?4, ?5,
                    ?6, ?7, ?8, ?9, ?10,
                    ?11, ?12, ?13
                )"
            ),
            dbcache_form.deconstruct(),
        )?;
        Ok(CacheWriteResult::Inserted)
    }
    #[func]
    #[must_use]
    pub fn write_cache_from_pth(&self, rel_pth: GString, force_write: bool) -> CacheWriteResult {
        let result = (|| -> anyhow::Result<CacheWriteResult> {
            let needs_writing;
            let abs_pth = self.make_abs_pth_from_rel_pth(rel_pth.clone());
            let mut timestamp_filesize = None;
            if force_write {
                needs_writing = true;
            } else {
                (needs_writing, timestamp_filesize) =
                    self.does_file_pth_needs_rechecking(abs_pth.clone(), rel_pth.clone())?;
            }
            if needs_writing {
                let (timestamp, filesize) = timestamp_filesize
                    .map_or_else(|| DbAccessHelper::timestamp_filesize_from_pth(&abs_pth), Ok)?;
                let dbcache_form = SsDbCacheData::file_pth_to_dbcache_form(
                    &abs_pth, &rel_pth, timestamp, filesize,
                )?;
                Self::connection_execute_insert(&self.connection, dbcache_form)
            } else {
                Ok(CacheWriteResult::Skipped)
            }
        })();

        match result {
            Ok(b) => b,
            Err(e) => {
                godot_warn!("Error during write_cache_from_pth: {e:#}");
                CacheWriteResult::Failed
            }
        }
    }
    #[func]
    #[must_use]
    /// NOTE: If this fails in the middle of execution,
    /// then *all* writes will be cancelled!
    pub fn bulk_write_cache_from_pth_array(
        &mut self,
        rel_pths: PackedStringArray,
        force_write: bool,
    ) -> BulkCacheWriteResult {
        let result = (|| -> anyhow::Result<BulkCacheWriteResult> {
            let mut to_actually_write = Vec::new();
            // Not sure if the memory overhead of this is worth it?
            // Most entries will be ignored when the cache is already populated!
            //to_actually_write.reserve(rel_pths.len());
            for i in 0..rel_pths.len() {
                let rel_pth = &rel_pths[i];
                let needs_writing;
                let abs_pth = self.make_abs_pth_from_rel_pth(rel_pth.clone());
                let mut timestamp_filesize = None;
                if force_write {
                    needs_writing = true;
                } else {
                    (needs_writing, timestamp_filesize) =
                        self.does_file_pth_needs_rechecking(abs_pth.clone(), rel_pth.clone())?;
                }
                if needs_writing {
                    to_actually_write.push((abs_pth, rel_pth, timestamp_filesize));
                }
            }
            if to_actually_write.is_empty() {
                return Ok(BulkCacheWriteResult::NothingToCommit);
            }
            let tx = self.connection.transaction()?;
            for entry in to_actually_write.iter() {
                let (timestamp, filesize) = entry
                    .2
                    .map_or_else(|| DbAccessHelper::timestamp_filesize_from_pth(&entry.0), Ok)?;
                let dbcache_form = SsDbCacheData::file_pth_to_dbcache_form(
                    &entry.0, entry.1, timestamp, filesize,
                )?;
                Self::connection_execute_insert(&tx, dbcache_form)?;
            }
            tx.commit()?;
            Ok(BulkCacheWriteResult::Committed)
        })();

        match result {
            Ok(b) => b,
            Err(e) => {
                godot_warn!("Error during bulk_write_cache_from_pth_array: {e:#}");
                BulkCacheWriteResult::AbortedFromFailure
            }
        }
    }
    #[func]
    #[must_use]
    pub fn get_all_pths_into_arr(&self) -> PackedStringArray {
        match self.get_all_pths() {
            Ok(o) => {
                let mut pck = PackedStringArray::new();
                let len = o.len();
                pck.resize(len);
                for i in 0..len {
                    let entry = &o[i];
                    pck[i] = entry.to_gstring();
                }
                pck
            }
            Err(e) => {
                godot_warn!("get_all_pths_into_arr failed: {e:#}");
                PackedStringArray::new()
            }
        }
    }
    /// # Errors
    ///
    /// If `rusqlite` fails for any reason.
    pub fn get_all_pths(&self) -> rusqlite::Result<Vec<String>> {
        let mut stmt = self.connection.prepare(&format!(
            "SELECT rel_path FROM {SONG_SELECT_CACHE_TABLE_NAME}"
        ))?;
        let mapped_rows = stmt.query_map([], |row| row.get(0))?;
        let mut pths = Vec::new();
        let (sz_lower, sz_upper) = mapped_rows.size_hint();
        pths.reserve(sz_upper.unwrap_or(sz_lower));
        for entry in mapped_rows {
            pths.push(entry?);
        }
        Ok(pths)
    }
    #[func]
    #[must_use]
    /// Will be an empty dictionary if the operation failed, or no cache for the given `rel_pth` existed.
    pub fn get_cache_from_pth_into_dict(
        &self,
        rel_pth: GString,
    ) -> Dictionary<StringName, Variant> {
        match self.get_cache_from_pth(rel_pth) {
            Ok(o) => o.map_or_else(Dictionary::new, SsDbCacheData::to_godot_dict),
            Err(e) => {
                godot_warn!("get_cache_from_pth failed: {e:#}");
                Dictionary::new()
            }
        }
    }
    /// # Errors
    ///
    /// If `Statement::query_map` fails, or DB values are of incorrect types.
    pub fn get_cache_from_pth(&self, rel_pth: GString) -> anyhow::Result<Option<SsDbCacheData>> {
        let mut stmt = self.connection.prepare(&format!(
            "SELECT
                file_hash, rel_path, jacket_path, jacket_artist, audio_path,
                audio_title_original, audio_artist, star_difficulty, min_bpm, max_bpm,
                last_updated, last_size, difficulty_text
            FROM {SONG_SELECT_CACHE_TABLE_NAME}
            WHERE rel_path = ?1"
        ))?;
        let result = stmt
            .query_row([rel_pth.to_string()], |row| {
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
                    difficulty_text: row.get(12)?,
                })
            })
            .optional()?;

        Ok(result)
    }
    #[func]
    #[must_use]
    /// Will be an empty dictionary if the operation failed.
    pub fn get_all_cache_into_dict(&self) -> Dictionary<GString, VarDictionary> {
        match self.get_all_cache() {
            Ok(o) => {
                let mut dict = Dictionary::new();
                for entry in o {
                    dict.get_or_insert(&entry.0, &SsDbCacheData::to_godot_vdict(entry.1));
                }
                dict
            }
            Err(e) => {
                godot_warn!("get_all_cache failed: {e:#}");
                Dictionary::new()
            }
        }
    }
    /// # Errors
    ///
    /// If `Statement::query_map` fails, or DB values are of incorrect types.
    pub fn get_all_cache(&self) -> anyhow::Result<Vec<(String, SsDbCacheData)>> {
        let mut stmt = self.connection.prepare(&format!(
            "SELECT
                rel_path, file_hash, rel_path, jacket_path, jacket_artist,
                audio_path, audio_title_original, audio_artist, star_difficulty, min_bpm,
                max_bpm, last_updated, last_size, difficulty_text
            FROM {SONG_SELECT_CACHE_TABLE_NAME}"
        ))?;
        let result = stmt.query_map([], |row| {
            Ok((
                row.get(0)?,
                SsDbCacheData {
                    file_hash: row.get(1)?,
                    rel_path: row.get(2)?,
                    jacket_path: row.get(3)?,
                    jacket_artist: row.get(4)?,
                    audio_path: row.get(5)?,
                    audio_title_original: row.get(6)?,
                    audio_artist: row.get(7)?,
                    star_difficulty: row.get(8)?,
                    min_bpm: row.get(9)?,
                    max_bpm: row.get(10)?,
                    last_updated: row.get(11)?,
                    last_size: row.get(12)?,
                    difficulty_text: row.get(13)?,
                },
            ))
        })?;
        let mut vecified = Vec::new();
        for entry in result {
            vecified.push(entry?);
        }

        Ok(vecified)
    }
    #[func]
    pub fn clear_cache_gd(&self) -> BulkCacheWriteResult {
        match self.clear_cache() {
            Ok(o) => o,
            Err(e) => {
                godot_warn!("clear cache failed: {e:#}");
                BulkCacheWriteResult::AbortedFromFailure
            }
        }
    }
    /// # Errors
    ///
    /// If `rustqlite` fails to call `execute`.
    pub fn clear_cache(&self) -> rusqlite::Result<BulkCacheWriteResult> {
        self.connection
            .execute(&format!("DELETE FROM {SONG_SELECT_CACHE_TABLE_NAME};"), [])?;
        Ok(BulkCacheWriteResult::Committed)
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
                    star_difficulty REAL NOT NULL,
                    min_bpm REAL NOT NULL,
                    max_bpm REAL NOT NULL,
                    
                    last_updated INTEGER NOT NULL,
                    last_size INTEGER NOT NULL,
                    difficulty_text TEXT
                ) STRICT
                "
            ),
            [],
        )?;

        Ok(conn)
    }
}
