use std::collections::VecDeque;
use std::io::Read;
use std::ops::Deref;

use godot::classes::file_access::ModeFlags;
use godot::prelude::*;
use serde::Deserialize;
use serde::Serialize;

const HOLD_DEFAULT: f64 = 0.0;
const HIT_LENIENCY_DEFAULT: f64 = 1.0;
const SCORE_MULT_DEFAULT: f64 = 1.0;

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
                    Ok(_) => true,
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
    pub audio_path: GString,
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
            hold: value.hold.unwrap_or(HOLD_DEFAULT),
            vfx_id: value
                .vfx_id
                .unwrap_or_else(|| "".to_string())
                .to_string_name(),
            hit_leniency_mult: value.hit_leniency_mult.unwrap_or(HIT_LENIENCY_DEFAULT),
            score_mult: value.score_mult.unwrap_or(SCORE_MULT_DEFAULT),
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
    pub vfx_ids: Array<Gd<GdChartVfxId>>,
}
impl From<Footer> for Gd<GdChartFooter> {
    fn from(mut value: Footer) -> Self {
        Gd::from_init_fn(|base| {
            let mut vfx_ids = Array::new();
            let len = value.vfx_ids.iter().len();
            for _ in 0..len {
                // forcibly consuming the vec so we are doing a index based for loop
                let inner: Gd<GdChartVfxId> =
                    value.vfx_ids.pop().expect("Should always exist").into();
                vfx_ids.push(&inner);
            }
            let mut var_sv = Array::new();
            let len = value.var_sv.iter().len();
            for _ in 0..len {
                let inner: Gd<GdChartVarSv> =
                    value.var_sv.pop().expect("Should always exist").into();
                var_sv.push(&inner);
            }
            let mut var_bpm = Array::new();
            let len = value.var_bpm.iter().len();
            for _ in 0..len {
                let inner: Gd<GdChartVarBpm> =
                    value.var_bpm.pop().expect("Should always exist").into();
                var_bpm.push(&inner);
            }
            GdChartFooter {
                base,
                var_bpm,
                var_sv,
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
    #[export]
    pub time_sig_up: i64,
    #[export]
    pub time_sig_low: i64,
}
impl From<VarBpm> for Gd<GdChartVarBpm> {
    fn from(value: VarBpm) -> Self {
        Gd::from_init_fn(|base| GdChartVarBpm {
            base,
            beat: value.beat,
            bpm: value.bpm,
            time_sig_up: value.time_sig_up,
            time_sig_low: value.time_sig_low,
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

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Chart {
    pub header: Header,
    pub body: Body,
    pub footer: Footer,
}
impl TryFrom<&str> for Chart {
    type Error = toml::de::Error;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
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
impl Default for Chart {
    fn default() -> Self {
        Self {
            header: Header::default(),
            body: Body::default(),
            footer: Footer::default(),
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Header {
    /// Valid values: [0-9]\*\\\.[0-9]\*\\\.[0-9]\*
    ///
    /// Does NOT strictly abide to SemVer
    ///
    /// Current latest version is 0.0.2
    pub chart_version: String,
    /// Delay before music in audio_path starts playing
    pub start_offset_ms: f64,
    /// Delay before the beat at position 0.0 reaches the judgement line;
    /// Positive value means notes appear later, negative means notes appear sooner
    pub beat_offset_ms: f64,
    /// How long the track lasts, from start_offset_ms
    pub duration_s: f64,
    /// Path to chart icon relative to the folder this chart config file is located
    pub jacket_path: String,
    /// Path to the song file relative to the folder this chart config file is located
    pub audio_path: String,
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
        }
    }
}
impl Header {
    pub fn new(
        chart_version: String,
        start_offset_ms: f64,
        beat_offset_ms: f64,
        duration_s: f64,
        jacket_path: String,
        audio_path: String,
    ) -> Self {
        Self {
            chart_version,
            start_offset_ms,
            beat_offset_ms,
            duration_s,
            jacket_path,
            audio_path,
        }
    }
}
impl Default for Header {
    fn default() -> Self {
        Self {
            chart_version: "0.0.0".to_string(),
            start_offset_ms: 0.0,
            beat_offset_ms: 0.0,
            duration_s: 60.0,
            jacket_path: String::new(),
            audio_path: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct NotesPerLane {
    pub a: VecDeque<Note>,
    pub b: VecDeque<Note>,
    pub c: VecDeque<Note>,
    pub d: VecDeque<Note>,
    pub fm: VecDeque<Note>,
    pub ll: VecDeque<Note>,
    pub lr: VecDeque<Note>,
}
impl Default for NotesPerLane {
    fn default() -> Self {
        Self {
            a: VecDeque::new(),
            b: VecDeque::new(),
            c: VecDeque::new(),
            d: VecDeque::new(),
            fm: VecDeque::new(),
            ll: VecDeque::new(),
            lr: VecDeque::new(),
        }
    }
}
impl From<VecDeque<Note>> for NotesPerLane {
    fn from(mut value: VecDeque<Note>) -> Self {
        let mut npl = Self::default();
        loop {
            if let Some(entry) = value.pop_front() {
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
                        npl.a.push_back(entry);
                    }
                    "ll" => {
                        npl.ll.push_back(entry);
                    }
                    "lr" => {
                        npl.lr.push_back(entry);
                    }
                    invalid => {
                        eprintln!("Invalid lane: {}, this will be ignored!", invalid)
                    }
                }
            } else {
                break;
            }
        }
        npl
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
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
impl Default for Body {
    fn default() -> Self {
        Self {
            notes: VecDeque::new(),
        }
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
        let vfx_id = value.vfx_id.to_string();
        Self {
            lane: value.lane.to_string(),
            beat: value.beat,
            hold: {
                if value.hold == HOLD_DEFAULT {
                    None
                } else {
                    Some(value.hold)
                }
            },
            vfx_id: match vfx_id.as_str() {
                "" => None,
                _ => Some(vfx_id),
            },
            hit_leniency_mult: {
                if value.hit_leniency_mult == HIT_LENIENCY_DEFAULT {
                    None
                } else {
                    Some(value.hit_leniency_mult)
                }
            },
            score_mult: {
                if value.score_mult == SCORE_MULT_DEFAULT {
                    None
                } else {
                    Some(value.score_mult)
                }
            },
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
                    if h < 0.0 { false } else { true }
                } else {
                    true
                }
            }
            _ => false,
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Footer {
    /// Must have at least one entry at beat 0.0
    pub var_bpm: Vec<VarBpm>,
    /// Must have at least one entry at beat 0.0
    pub var_sv: Vec<VarSv>,
    pub vfx_ids: Vec<VfxId>,
}
impl From<&GdChartFooter> for Footer {
    fn from(value: &GdChartFooter) -> Self {
        let mut var_bpm = Vec::new();
        let mut var_sv = Vec::new();
        let mut vfx_ids = Vec::new();
        for v in value.var_bpm.iter_shared() {
            var_bpm.push(v.bind().deref().into());
        }
        for v in value.var_sv.iter_shared() {
            var_sv.push(v.bind().deref().into());
        }
        for v in value.vfx_ids.iter_shared() {
            vfx_ids.push(v.bind().deref().into());
        }
        Self {
            var_bpm,
            var_sv,
            vfx_ids,
        }
    }
}
impl Footer {
    pub fn new(var_bpm: Vec<VarBpm>, var_sv: Vec<VarSv>, vfx_ids: Vec<VfxId>) -> Self {
        Self {
            var_bpm,
            var_sv,
            vfx_ids,
        }
    }
    pub fn is_valid(&self) -> bool {
        self.var_bpm.len() > 0 && self.var_sv.len() > 0
    }
    /// Returns true if footer was mutated as it was invalid beforehand
    pub fn ensure_valid(&mut self) -> bool {
        if !self.is_valid() {
            if self.var_bpm.len() <= 0 {
                self.var_bpm.push(VarBpm::new(0.0, 120.0, 4, 4));
            }
            if self.var_sv.len() <= 0 {
                self.var_sv.push(VarSv::new(0.0, 1.0));
            }
            true
        } else {
            false
        }
    }
}
impl Default for Footer {
    fn default() -> Self {
        Self {
            var_bpm: Vec::new(),
            var_sv: Vec::new(),
            vfx_ids: Vec::new(),
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct VarBpm {
    pub beat: f64,
    pub bpm: f64,
    pub time_sig_up: i64,
    pub time_sig_low: i64,
}
impl From<&GdChartVarBpm> for VarBpm {
    fn from(value: &GdChartVarBpm) -> Self {
        Self {
            beat: value.beat,
            bpm: value.bpm,
            time_sig_up: value.time_sig_up,
            time_sig_low: value.time_sig_low,
        }
    }
}
impl VarBpm {
    pub fn new(beat: f64, bpm: f64, time_sig_up: i64, time_sig_low: i64) -> Self {
        Self {
            beat,
            bpm,
            time_sig_up,
            time_sig_low,
        }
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
    fn sort_asc(&mut self) -> ();
}
impl AsArrayWithBeats for VecDeque<Note> {
    fn sort_asc(&mut self) -> () {
        self.make_contiguous()
            .sort_unstable_by(|a, b| a.beat.total_cmp(&b.beat));
    }
}
impl AsArrayWithBeats for Vec<VarSv> {
    fn sort_asc(&mut self) -> () {
        self.sort_unstable_by(|a, b| a.beat.total_cmp(&b.beat))
    }
}
impl AsArrayWithBeats for Vec<VarBpm> {
    fn sort_asc(&mut self) -> () {
        self.sort_unstable_by(|a, b| a.beat.total_cmp(&b.beat))
    }
}
