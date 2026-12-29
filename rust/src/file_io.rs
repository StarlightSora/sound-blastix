use std::collections::HashMap;
use std::collections::VecDeque;
use std::io::Read;
use std::ops::Deref;

use godot::classes::file_access::ModeFlags;
use godot::prelude::*;
use serde::Deserialize;
use serde::Serialize;

pub const HOLD_DEFAULT: f64 = 0.0;
pub const HIT_LENIENCY_DEFAULT: f64 = 1.0;
pub const SCORE_MULT_DEFAULT: f64 = 1.0;
pub const CURRENT_CHART_VERSION: &str = "0.1.2";
pub const DEFAULT_AUDIO_TITLE: &str = "UNTITLED";
pub const DEFAULT_AUDIO_LOCALE: &str = "en-US";

pub mod conv {
    use super::*;

    pub fn opt_string_to_gstring(opt_string: Option<&String>) -> GString {
        match opt_string {
            Some(s) => s.to_gstring(),
            None => "".to_gstring(),
        }
    }
    pub fn gstring_to_opt_string(gstring: &GString) -> Option<String> {
        let stringified = gstring.to_string();
        match stringified.as_str() {
            "" => None,
            _ => Some(stringified),
        }
    }
    pub fn defaultable_t_to_opt_t<T: PartialEq>(value: T, r#default: T) -> Option<T> {
        if value == r#default {
            None
        } else {
            Some(value)
        }
    }
    pub fn opt_t_to_defaultable_t<T>(value: Option<T>, r#default: T) -> T {
        value.unwrap_or(r#default)
    }
    pub fn opt_t_to_defaultable_t_from_closure<T, U: FnOnce() -> T>(
        value: Option<T>,
        closure: U,
    ) -> T {
        value.unwrap_or_else(closure)
    }
}

// Rust <-> Godot Boundary //

#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct GdChartData {
    base: Base<Resource>,
    #[export]
    pub header: Option<Gd<GdChartHeader>>,
    #[export]
    pub body: Option<Gd<GdChartBody>>,
    #[export]
    pub footer: Option<Gd<GdChartFooter>>,
}
impl From<Chart> for Gd<GdChartData> {
    fn from(value: Chart) -> Self {
        Gd::from_init_fn(|base| GdChartData {
            base,
            header: Some(value.header.into()),
            body: Some(value.body.into()),
            footer: Some(value.footer.into()),
        })
    }
}
#[godot_api]
impl GdChartData {
    #[func]
    pub fn from_cfg_path(file_path: GString) -> Option<Gd<Self>> {
        match GFile::open(&file_path, ModeFlags::READ) {
            Ok(mut file) => {
                let mut chart = String::new();
                match file.read_to_string(&mut chart) {
                    Ok(_) => match toml::from_str::<Chart>(&chart) {
                        Ok(chart) => Some(chart.into()),
                        Err(err) => {
                            godot_error!("Serde returned error: {}", err.message());
                            None
                        }
                    },
                    Err(err) => {
                        godot_error!(
                            "Failed to read file: {}, error: {}",
                            &file_path,
                            err.to_string()
                        );
                        None
                    }
                }
            }
            Err(err) => {
                godot_error!(
                    "Failed to open file: {}, error: {}",
                    &file_path,
                    err.to_string(),
                );
                None
            }
        }
    }
    #[func]
    pub fn to_cfg_path(&self, file_path: GString) -> bool {
        let rustified: Chart = self.into();
        match toml::to_string(&rustified) {
            Ok(tomlfied) => match GFile::open(&file_path, ModeFlags::WRITE) {
                Ok(mut file) => match file.write_gstring(&tomlfied) {
                    Ok(()) => true,
                    Err(err) => {
                        godot_error!(
                            "Failed to write to file: {}, error: {}",
                            &file_path,
                            err.to_string()
                        );
                        false
                    }
                },
                Err(err) => {
                    godot_error!(
                        "Failed to open file: {}, error: {}",
                        &file_path,
                        err.to_string()
                    );
                    false
                }
            },
            Err(err) => {
                godot_error!("Serde returned error: {}", err);
                false
            }
        }
    }
}

#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct GdChartHeader {
    base: Base<Resource>,
    #[export]
    pub chart_version: GString,
    #[export]
    pub start_offset_ms: f64,
    #[export]
    pub beat_offset_ms: f64,
    #[export]
    pub duration_s: f64,
    #[export]
    pub jacket_path: GString,
    #[export]
    pub jacket_artist: GString,
    #[export]
    pub audio_path: GString,
    #[export]
    pub audio_artist: GString,
    #[export]
    pub audio_title_original: GString,
    #[export]
    pub audio_title_locale: GString,
    #[export]
    pub audio_title_translated: Dictionary<GString, GString>,
    #[export]
    pub effect_author: GString,
    #[export]
    pub difficulty_rating: i64,
    #[export]
    pub difficulty_text: GString,
}
impl From<Header> for Gd<GdChartHeader> {
    fn from(value: Header) -> Self {
        Gd::from_init_fn(|base| GdChartHeader {
            base,
            chart_version: value.chart_version.to_gstring(),
            start_offset_ms: value.start_offset_ms,
            beat_offset_ms: value.beat_offset_ms,
            duration_s: value.duration_s,
            jacket_path: value.jacket_path.to_gstring(),
            audio_path: value.audio_path.to_gstring(),
            audio_artist: conv::opt_string_to_gstring(value.audio_artist.as_ref()),
            audio_title_original: value.audio_title_original.to_gstring(),
            audio_title_locale: value.audio_title_locale.to_gstring(),
            audio_title_translated: {
                let mut dict = Dictionary::new();
                for (k, v) in
                    conv::opt_t_to_defaultable_t_from_closure(value.audio_title_translated, || {
                        HashMap::new()
                    })
                    .drain()
                {
                    let _ = dict.insert(&k.to_gstring(), &v.to_gstring());
                }
                dict
            },
            effect_author: conv::opt_string_to_gstring(value.effect_author.as_ref()),
            jacket_artist: conv::opt_string_to_gstring(value.jacket_artist.as_ref()),
            difficulty_rating: conv::opt_t_to_defaultable_t(value.difficulty_rating, 0),
            difficulty_text: conv::opt_string_to_gstring(value.difficulty_text.as_ref()),
        })
    }
}

#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct GdChartBody {
    base: Base<Resource>,
    #[export]
    pub notes: Array<Gd<GdChartNote>>,
}
impl From<Body> for Gd<GdChartBody> {
    fn from(mut value: Body) -> Self {
        Gd::from_init_fn(|base| {
            let mut notes = Array::new();
            let len = value.notes.iter().len();
            for _ in 0..len {
                let inner: Gd<GdChartNote> =
                    value.notes.pop_front().expect("Should always exist").into();
                notes.push(&inner);
            }
            GdChartBody { base, notes }
        })
    }
}

#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct GdChartNote {
    base: Base<Resource>,
    #[export]
    pub lane: StringName,
    #[export]
    pub beat: f64,
    #[export]
    pub hold: f64,
    #[export]
    pub vfx_id: StringName,
    #[export]
    pub hit_leniency_mult: f64,
    #[export]
    pub score_mult: f64,
}
impl From<Note> for Gd<GdChartNote> {
    fn from(value: Note) -> Self {
        Gd::from_init_fn(|base| GdChartNote {
            base,
            lane: value.lane.to_string_name(),
            beat: value.beat,
            hold: conv::opt_t_to_defaultable_t(value.hold, HOLD_DEFAULT),
            vfx_id: value.vfx_id.unwrap_or_default().to_string_name(),
            hit_leniency_mult: conv::opt_t_to_defaultable_t(
                value.hit_leniency_mult,
                HIT_LENIENCY_DEFAULT,
            ),
            score_mult: conv::opt_t_to_defaultable_t(value.score_mult, SCORE_MULT_DEFAULT),
        })
    }
}

#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct GdChartFooter {
    base: Base<Resource>,
    #[export]
    pub var_bpm: Array<Gd<GdChartVarBpm>>,
    #[export]
    pub var_sv: Array<Gd<GdChartVarSv>>,
    #[export]
    pub var_ts: Array<Gd<GdChartVarTimeSignature>>,
    #[export]
    pub vfx_ids: Array<Gd<GdChartVfxId>>,
}
impl From<Footer> for Gd<GdChartFooter> {
    fn from(value: Footer) -> Self {
        Gd::from_init_fn(|base| {
            let mut vfx_ids = Array::new();
            for a in value.vfx_ids {
                vfx_ids.push(&<Gd<GdChartVfxId> as From<_>>::from(a));
            }
            let mut var_sv = Array::new();
            for a in value.var_sv {
                var_sv.push(&<Gd<GdChartVarSv> as From<_>>::from(a));
            }
            let mut var_bpm = Array::new();
            for a in value.var_bpm {
                var_bpm.push(&<Gd<GdChartVarBpm> as From<_>>::from(a));
            }
            let mut var_ts = Array::new();
            for a in value.var_ts {
                var_ts.push(&<Gd<GdChartVarTimeSignature> as From<_>>::from(a));
            }
            GdChartFooter {
                base,
                var_bpm,
                var_sv,
                var_ts,
                vfx_ids,
            }
        })
    }
}

#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct GdChartVarBpm {
    base: Base<Resource>,
    #[export]
    pub beat: f64,
    #[export]
    pub bpm: f64,
}
impl From<VarBpm> for Gd<GdChartVarBpm> {
    fn from(value: VarBpm) -> Self {
        Gd::from_init_fn(|base| GdChartVarBpm {
            base,
            beat: value.beat,
            bpm: value.bpm,
        })
    }
}

#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct GdChartVarSv {
    base: Base<Resource>,
    #[export]
    pub beat: f64,
    #[export]
    pub mult: f64,
}
impl From<VarSv> for Gd<GdChartVarSv> {
    fn from(value: VarSv) -> Self {
        Gd::from_init_fn(|base| GdChartVarSv {
            base,
            beat: value.beat,
            mult: value.mult,
        })
    }
}

#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct GdChartVarTimeSignature {
    base: Base<Resource>,
    #[export]
    pub beat: f64,
    #[export]
    pub upper: i64,
    #[export]
    pub lower: i64,
}
impl From<VarTimeSignature> for Gd<GdChartVarTimeSignature> {
    fn from(value: VarTimeSignature) -> Self {
        Gd::from_init_fn(|base| GdChartVarTimeSignature {
            base,
            beat: value.beat,
            upper: value.upper,
            lower: value.lower,
        })
    }
}

#[derive(Debug, GodotClass)]
#[class(base=Resource, init)]
pub struct GdChartVfxId {
    base: Base<Resource>,
    #[export]
    pub key: StringName,
}
impl From<VfxId> for Gd<GdChartVfxId> {
    fn from(value: VfxId) -> Self {
        Gd::from_init_fn(|base| GdChartVfxId {
            base,
            key: value.key.to_string_name(),
        })
    }
}

// Toml <-> Rust Boundary //

#[derive(Deserialize, Serialize, Debug, Clone, Default)]
pub struct Chart {
    pub header: Header,
    pub body: Body,
    pub footer: Footer,
}
impl core::str::FromStr for Chart {
    type Err = toml::de::Error;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        toml::from_str(value)
    }
}
impl From<&GdChartData> for Chart {
    fn from(value: &GdChartData) -> Self {
        Self {
            header: value
                .header
                .as_ref()
                .expect("Header should always exist")
                .bind()
                .deref()
                .into(),
            body: value
                .body
                .as_ref()
                .expect("Body should always exist")
                .bind()
                .deref()
                .into(),
            footer: value
                .footer
                .as_ref()
                .expect("Footer should always exist")
                .bind()
                .deref()
                .into(),
        }
    }
}
impl Chart {
    pub fn new(header: Header, body: Body, footer: Footer) -> Self {
        Self {
            header,
            body,
            footer,
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Header {
    /// Valid values: [0-9]\*\\\.[0-9]\*\\\.[0-9]\*
    ///
    /// Does NOT abide to `SemVer`. It works as the following:
    ///
    /// If new OPTIONAL parameters are added that won't break deserialization of older chart files,
    /// then the PATCH version is incremented.
    ///
    /// If new REQUIRED parameters are added that would break deserialization of older chart files,
    /// but can be trivially fixed with a simple algorithm or manually,
    /// then the MINOR version is incremented.
    ///
    /// If the format was overhauled in such a way that deserialization of older chart files
    /// require non-trivial manual effort of algorithms,
    /// then the MAJOR version ins incremented.
    ///
    /// Current latest version is 0.1.0
    pub chart_version: String, // update const CURRENT_CHART_VERSION whenever it changes
    /// Delay before music in `audio_path` starts playing
    pub start_offset_ms: f64,
    /// Delay before the beat at position 0.0 reaches the judgement line;
    /// Positive value means notes appear later, negative means notes appear sooner
    pub beat_offset_ms: f64,
    /// How long the track lasts, from `start_offset_ms`
    pub duration_s: f64,
    /// Path to chart icon relative to the folder this chart config file is located
    pub jacket_path: String,
    /// The artist name of the jacket.
    pub jacket_artist: Option<String>,
    /// Path to the song file relative to the folder this chart config file is located
    pub audio_path: String,
    /// The artist name of the song.
    pub audio_artist: Option<String>,
    /// The original title of the song.
    pub audio_title_original: String,
    /// The locale of the original song title. It should be in POSIX format (i.e. `ja-JP`).
    pub audio_title_locale: String,
    /// The translated names of the songs. The key is the locale in POSIX format (i.e. `en-US`), the value is the title.
    /// It can be transliterated, or semantically translated.
    pub audio_title_translated: Option<HashMap<String, String>>,
    /// The author who charted the song.
    pub effect_author: Option<String>,
    /// The supposed difficulty of the chart. Should range from 1 to 20, but not strictly so.
    ///
    /// This field is meant as a temporary measure until a just-in-time difficulty calculation module is made.
    /// It will be deprecated in the future.
    pub difficulty_rating: Option<i64>,
    /// The supposed difficulty of the chart, in a human-readable way (i.e. "Easy", "Hard").
    pub difficulty_text: Option<String>,
}
impl From<&GdChartHeader> for Header {
    fn from(value: &GdChartHeader) -> Self {
        Self {
            chart_version: value.chart_version.to_string(),
            start_offset_ms: value.start_offset_ms,
            beat_offset_ms: value.beat_offset_ms,
            duration_s: value.duration_s,
            jacket_path: value.jacket_path.to_string(),
            audio_path: value.audio_path.to_string(),
            audio_artist: conv::gstring_to_opt_string(&value.audio_artist),
            audio_title_original: value.audio_title_original.to_string(),
            audio_title_locale: value.audio_title_locale.to_string(),
            audio_title_translated: {
                let mut hshmp = HashMap::new();
                for (k, v) in value.audio_title_translated.iter_shared() {
                    hshmp.insert(k.to_string(), v.to_string());
                }
                match hshmp.len() {
                    0 => None,
                    _ => Some(hshmp),
                }
            },
            jacket_artist: conv::gstring_to_opt_string(&value.jacket_artist),
            effect_author: conv::gstring_to_opt_string(&value.effect_author),
            difficulty_rating: conv::defaultable_t_to_opt_t(value.difficulty_rating, 0),
            difficulty_text: conv::gstring_to_opt_string(&value.difficulty_text),
        }
    }
}

pub struct HeaderAudioSection {
    pub audio_path: String,
    pub audio_artist: Option<String>,
    pub audio_title_original: String,
    pub audio_title_locale: String,
    pub audio_title_translated: Option<HashMap<String, String>>,
}
pub struct HeaderOffsetsSection {
    pub start_offset_ms: f64,
    pub beat_offset_ms: f64,
    pub duration_s: f64,
}
pub struct HeaderJacketSection {
    pub jacket_path: String,
    pub jacket_artist: Option<String>,
}
pub struct HeaderMetaSection {
    pub chart_version: String,
    pub effect_author: Option<String>,
    pub difficulty_rating: Option<i64>,
    pub difficulty_text: Option<String>,
}

impl Header {
    pub fn new(
        meta_section: HeaderMetaSection,
        offsets_section: HeaderOffsetsSection,
        audio_section: HeaderAudioSection,
        jacket_section: HeaderJacketSection,
    ) -> Self {
        Self {
            chart_version: meta_section.chart_version,
            effect_author: meta_section.effect_author,
            start_offset_ms: offsets_section.start_offset_ms,
            beat_offset_ms: offsets_section.beat_offset_ms,
            duration_s: offsets_section.duration_s,
            audio_path: audio_section.audio_path,
            audio_artist: audio_section.audio_artist,
            audio_title_original: audio_section.audio_title_original,
            audio_title_locale: audio_section.audio_title_locale,
            audio_title_translated: audio_section.audio_title_translated,
            jacket_path: jacket_section.jacket_path,
            jacket_artist: jacket_section.jacket_artist,
            difficulty_rating: meta_section.difficulty_rating,
            difficulty_text: meta_section.difficulty_text,
        }
    }
}
impl Default for Header {
    fn default() -> Self {
        Self {
            chart_version: CURRENT_CHART_VERSION.to_string(),
            start_offset_ms: 0.0,
            beat_offset_ms: 0.0,
            duration_s: 120.0,
            jacket_path: String::new(),
            audio_path: String::new(),
            audio_artist: None,
            audio_title_original: DEFAULT_AUDIO_TITLE.to_string(),
            audio_title_locale: DEFAULT_AUDIO_LOCALE.to_string(),
            audio_title_translated: None,
            effect_author: None,
            jacket_artist: None,
            difficulty_rating: None,
            difficulty_text: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
// we store this as VecDeques instead of Vec so we can treat the lanes like a queue at will
/// Intermediate data type to handle lanes with better convenience
pub struct NotesPerLane {
    pub a: VecDeque<Note>,
    pub b: VecDeque<Note>,
    pub c: VecDeque<Note>,
    pub d: VecDeque<Note>,
    pub fm: VecDeque<Note>,
    pub ll: VecDeque<Note>,
    pub lr: VecDeque<Note>,
}
impl From<VecDeque<Note>> for NotesPerLane {
    fn from(mut value: VecDeque<Note>) -> Self {
        let mut npl = Self::default();
        while let Some(entry) = value.pop_front() {
            match entry.lane.as_str() {
                "a" => {
                    npl.a.push_back(entry);
                }
                "b" => {
                    npl.b.push_back(entry);
                }
                "c" => {
                    npl.c.push_back(entry);
                }
                "d" => {
                    npl.d.push_back(entry);
                }
                "fm" => {
                    npl.fm.push_back(entry);
                }
                "ll" => {
                    npl.ll.push_back(entry);
                }
                "lr" => {
                    npl.lr.push_back(entry);
                }
                invalid => {
                    godot_warn!("Invalid lane: {}, this will be ignored!", invalid);
                }
            }
        }
        npl
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Default)]
pub struct Body {
    /// This should always be sorted in ascending order, according to `beat` of each note!
    pub notes: VecDeque<Note>,
}
impl From<&GdChartBody> for Body {
    fn from(value: &GdChartBody) -> Self {
        let mut notes = VecDeque::new();
        for v in value.notes.iter_shared() {
            notes.push_back(v.bind().deref().into());
        }
        Self { notes }
    }
}
impl From<NotesPerLane> for VecDeque<Note> {
    fn from(mut value: NotesPerLane) -> Self {
        let mut vecdq = value.a;
        vecdq.append(&mut value.b);
        vecdq.append(&mut value.c);
        vecdq.append(&mut value.d);
        vecdq.append(&mut value.fm);
        vecdq.append(&mut value.ll);
        vecdq.append(&mut value.lr);
        vecdq.sort_asc();
        vecdq
    }
}
impl Body {
    pub fn new(notes: VecDeque<Note>) -> Self {
        Self { notes }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
pub struct Note {
    /// Valid values: "a", "b", "c", "d", "ll", "lr", "fm"
    pub lane: String,
    pub beat: f64,
    /// Valid values: Some(0..inf), None
    pub hold: Option<f64>,
    pub vfx_id: Option<String>,
    pub hit_leniency_mult: Option<f64>,
    pub score_mult: Option<f64>,
}
impl From<&GdChartNote> for Note {
    fn from(value: &GdChartNote) -> Self {
        Self {
            lane: value.lane.to_string(),
            beat: value.beat,
            hold: conv::defaultable_t_to_opt_t(value.hold, HOLD_DEFAULT),
            vfx_id: conv::gstring_to_opt_string(&value.vfx_id.to_gstring()),
            hit_leniency_mult: conv::defaultable_t_to_opt_t(
                value.hit_leniency_mult,
                HIT_LENIENCY_DEFAULT,
            ),
            score_mult: conv::defaultable_t_to_opt_t(value.score_mult, SCORE_MULT_DEFAULT),
        }
    }
}
impl Note {
    pub fn new(
        lane: String,
        beat: f64,
        hold: Option<f64>,
        vfx_id: Option<String>,
        hit_leniency_mult: Option<f64>,
        score_mult: Option<f64>,
    ) -> Self {
        Self {
            lane,
            beat,
            hold,
            vfx_id,
            hit_leniency_mult,
            score_mult,
        }
    }
    pub fn new_simple(lane: String, beat: f64, hold: Option<f64>) -> Self {
        Self::new(lane, beat, hold, None, None, None)
    }
    pub fn is_valid(&self) -> bool {
        match self.lane.as_str() {
            "a" | "b" | "c" | "d" | "fm" | "ll" | "lr" => {
                if let Some(h) = self.hold {
                    h >= 0.0
                } else {
                    true
                }
            }
            _ => false,
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, Default)]
pub struct Footer {
    /// Must have at least one entry at beat 0.0
    pub var_bpm: Vec<VarBpm>,
    /// Must have at least one entry at beat 0.0
    pub var_sv: Vec<VarSv>,
    /// Must have at least one entry at beat 0.0
    pub var_ts: Vec<VarTimeSignature>,
    pub vfx_ids: Vec<VfxId>,
}
impl From<&GdChartFooter> for Footer {
    fn from(value: &GdChartFooter) -> Self {
        let mut var_bpm = Vec::new();
        let mut var_sv = Vec::new();
        let mut var_ts = Vec::new();
        let mut vfx_ids = Vec::new();
        for v in value.var_bpm.iter_shared() {
            var_bpm.push(v.bind().deref().into());
        }
        for v in value.var_sv.iter_shared() {
            var_sv.push(v.bind().deref().into());
        }
        for v in value.var_ts.iter_shared() {
            var_ts.push(v.bind().deref().into());
        }
        for v in value.vfx_ids.iter_shared() {
            vfx_ids.push(v.bind().deref().into());
        }
        Self {
            var_bpm,
            var_sv,
            var_ts,
            vfx_ids,
        }
    }
}
impl Footer {
    pub fn new(
        var_bpm: Vec<VarBpm>,
        var_sv: Vec<VarSv>,
        var_ts: Vec<VarTimeSignature>,
        vfx_ids: Vec<VfxId>,
    ) -> Self {
        Self {
            var_bpm,
            var_sv,
            var_ts,
            vfx_ids,
        }
    }
    pub fn is_valid(&self) -> bool {
        !self.var_bpm.is_empty() && !self.var_sv.is_empty() && !self.var_bpm.is_empty()
    }
    /// Returns true if footer was mutated as it was invalid beforehand
    pub fn ensure_valid(&mut self) -> bool {
        #[expect(clippy::if_not_else, reason = "makes more sense semantically")]
        if !self.is_valid() {
            if self.var_bpm.is_empty() {
                self.var_bpm.push(VarBpm::new(0.0, 120.0));
            }
            if self.var_sv.is_empty() {
                self.var_sv.push(VarSv::new(0.0, 1.0));
            }
            if self.var_ts.is_empty() {
                self.var_ts.push(VarTimeSignature::new(0.0, 4, 4));
            }
            true
        } else {
            false
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct VarBpm {
    pub beat: f64,
    pub bpm: f64,
}
impl From<&GdChartVarBpm> for VarBpm {
    fn from(value: &GdChartVarBpm) -> Self {
        Self {
            beat: value.beat,
            bpm: value.bpm,
        }
    }
}
impl VarBpm {
    pub fn new(beat: f64, bpm: f64) -> Self {
        Self { beat, bpm }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct VarSv {
    pub beat: f64,
    pub mult: f64,
}
impl From<&GdChartVarSv> for VarSv {
    fn from(value: &GdChartVarSv) -> Self {
        Self {
            beat: value.beat,
            mult: value.mult,
        }
    }
}
impl VarSv {
    pub fn new(beat: f64, mult: f64) -> Self {
        Self { beat, mult }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct VarTimeSignature {
    pub beat: f64,
    pub upper: i64,
    pub lower: i64,
}
impl From<&GdChartVarTimeSignature> for VarTimeSignature {
    fn from(value: &GdChartVarTimeSignature) -> Self {
        Self {
            beat: value.beat,
            upper: value.upper,
            lower: value.lower,
        }
    }
}
impl VarTimeSignature {
    pub fn new(beat: f64, upper: i64, lower: i64) -> Self {
        Self { beat, upper, lower }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
/// STUB
pub struct VfxId {
    pub key: String,
}
impl From<&GdChartVfxId> for VfxId {
    fn from(value: &GdChartVfxId) -> Self {
        Self {
            key: value.key.to_string(),
        }
    }
}
impl VfxId {
    pub fn new(key: String) -> Self {
        Self { key }
    }
}

pub trait AsArrayWithBeats {
    fn sort_asc(&mut self);
}
impl AsArrayWithBeats for VecDeque<Note> {
    fn sort_asc(&mut self) {
        self.make_contiguous()
            .sort_unstable_by(|a, b| a.beat.total_cmp(&b.beat));
    }
}
impl AsArrayWithBeats for Vec<VarSv> {
    fn sort_asc(&mut self) {
        self.sort_unstable_by(|a, b| a.beat.total_cmp(&b.beat));
    }
}
impl AsArrayWithBeats for Vec<VarBpm> {
    fn sort_asc(&mut self) {
        self.sort_unstable_by(|a, b| a.beat.total_cmp(&b.beat));
    }
}
impl AsArrayWithBeats for Vec<VarTimeSignature> {
    fn sort_asc(&mut self) {
        self.sort_unstable_by(|a, b| a.beat.total_cmp(&b.beat));
    }
}
