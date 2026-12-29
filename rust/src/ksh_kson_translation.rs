use crate::file_io::{
    AsArrayWithBeats, Body, Chart as SbcChart, Footer, Header, Note, NotesPerLane, VarBpm, VarSv,
    VarTimeSignature,
};
use godot::{classes::FileAccess, prelude::*};
use kson::Chart as KsonChart;
use kson::{Ksh, KshReadError};
use std::collections::VecDeque;
use std::fmt::Debug;

#[derive(Debug, GodotClass)]
#[class(base=RefCounted, init)]
pub struct KshKsonTranslator {
    base: Base<RefCounted>,
}

#[derive(Debug, Default)]
pub enum TranslatorError {
    #[default]
    UnknownType,
    AlreadySbc,
    Ksh(KshReadError),
    Kson(serde_json::Error),
}

#[derive(Debug, Clone)]
pub enum TranslatorWarning {
    UnknownAudioFileExt,
    NoAudioFileExt,
    AudioDurationCalcFailure,
    FooterAutoCorrected,
}

#[derive(Debug, Clone)]
pub struct SbcChartWithWarnings {
    chart: Box<SbcChart>,
    warnings: Vec<TranslatorWarning>,
}
impl SbcChartWithWarnings {
    pub fn deconstruct(self) -> (SbcChart, Vec<TranslatorWarning>) {
        (*self.chart, self.warnings)
    }
}

const TICK_RES: u32 = 240;

#[godot_api]
impl KshKsonTranslator {
    #[must_use]
    pub fn ticks_to_beats(tick: u32) -> f64 {
        f64::from(tick) / f64::from(TICK_RES)
    }
    #[must_use]
    #[expect(clippy::cast_sign_loss, reason = "bounds checking done manually")]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "bounds checking done manually"
    )]
    pub fn beats_to_ticks(beat: f64) -> u32 {
        if beat < f64::from(u32::MIN) {
            godot_warn!("beat was smaller than u32::MIN: {}", beat);
            0
        } else if beat > f64::from(u32::MAX) {
            godot_warn!("beat was bigger than u32::MAX: {}", beat);
            u32::MAX
        } else {
            (beat * f64::from(TICK_RES)) as u32
        }
    }
    #[must_use]
    pub fn f64_to_maybe_positive_f64(f: f64) -> Option<f64> {
        if f > 0.0 { Some(f) } else { None }
    }
    /// # Errors
    /// If file didn't follow KSH specifications.
    pub fn interpret_as_ksh(handle: &Gd<FileAccess>) -> Result<KsonChart, KshReadError> {
        let data = handle.get_as_text().to_string(); // Assumes file is UTF-8
        KsonChart::from_ksh(&data)
    }
    /// # Errors
    /// If file didn't follow KSON specifications.
    pub fn interpret_as_kson(handle: &Gd<FileAccess>) -> Result<KsonChart, serde_json::Error> {
        let data = handle.get_as_text().to_string(); // Assumes file is UTF-8
        serde_json::from_str(&data)
    }
    /// # Errors
    /// If file didn't follow KSH/KSON specifications.
    pub fn interpret_as_either(handle: &Gd<FileAccess>) -> Result<KsonChart, TranslatorError> {
        let pth = handle.get_path_absolute();
        if pth.ends_with(".ksh") {
            Self::interpret_as_ksh(handle).map_err(TranslatorError::Ksh)
        } else if pth.ends_with(".kson") {
            Self::interpret_as_kson(handle).map_err(TranslatorError::Kson)
        } else if pth.ends_with(".sbc") {
            Err(TranslatorError::AlreadySbc)
        } else {
            Err(TranslatorError::UnknownType)
        }
    }
    /// # Errors
    /// If the translation process generates warnings.
    ///
    /// You can still deconstruct the resulting `SbcChartWithWarnings` for a usable chart.
    /// # Panics
    /// If `input` was malformed.
    #[expect(
        clippy::too_many_lines,
        reason = "the logic here is tightly coupled to this function and no other method really needs them"
    )]
    pub fn translate_kson_chart_to_sbc_chart(
        input: KsonChart,
        handle: Option<&Gd<FileAccess>>,
    ) -> Result<SbcChart, SbcChartWithWarnings> {
        // {
        //     let mut fh = FileAccess::open(
        //         "res://dump.json",
        //         godot::classes::file_access::ModeFlags::WRITE,
        //     )
        //     .expect("Debug code, don't really care");
        //     let json = serde_json::to_string_pretty(&input).expect("Debug, don't care");
        //     fh.store_string(&json);
        // }
        let mut warnings_generated = Vec::new();
        let audio_length = handle.and_then(|handle| {
            let pth = handle
                .get_path_absolute()
                .get_base_dir()
                .path_join(&input.audio.bgm.filename);
            let file_ext = input.audio.bgm.filename.split('.').next_back();
            if let Some(file_ext) = file_ext {
                match file_ext.to_lowercase().as_str() {
                    "mp3" => godot::classes::AudioStreamMp3::load_from_file(&pth)
                        .map(|stream| stream.get_length()),
                    "ogg" => godot::classes::AudioStreamOggVorbis::load_from_file(&pth)
                        .map(|stream| stream.get_length()),
                    "wav" => godot::classes::AudioStreamWav::load_from_file(&pth)
                        .map(|stream| stream.get_length()),
                    _ => {
                        godot_warn!("Unrecognized audio file extension");
                        warnings_generated.push(TranslatorWarning::UnknownAudioFileExt);
                        None
                    }
                }
            } else {
                godot_warn!("Audio file had no file extension");
                warnings_generated.push(TranslatorWarning::UnknownAudioFileExt);
                None
            }
        });

        // Hiragana covers 0x3040..=0x309F, and Katakana covers 0x30A0..=0x30FF.
        // We ignore Kanji for simplicity (it overlaps with Chinese).
        //
        // see https://en.wikipedia.org/wiki/Unicode_block for more information
        let mut best_guess_locale = crate::file_io::DEFAULT_AUDIO_LOCALE.to_string();
        for char in input.meta.title.chars() {
            let utf8_bytes: u32 = char.into();
            if (0x3040..=0x30FF).contains(&utf8_bytes) {
                best_guess_locale = "ja-JP".to_string();
                break;
            }
        }

        let mut var_bpm_arr = Vec::new();
        let mut var_sv_arr = Vec::new();
        let mut var_ts_arr = Vec::new();
        for entry in input.beat.bpm.iter() {
            var_bpm_arr.push(VarBpm::new(Self::ticks_to_beats(entry.0), entry.1));
        }
        var_bpm_arr.sort_asc();
        for entry in input.beat.scroll_speed.iter() {
            var_sv_arr.push(VarSv::new(Self::ticks_to_beats(entry.y), entry.v));
        }
        var_sv_arr.sort_asc();
        for entry in input.beat.time_sig.iter() {
            var_ts_arr.push(VarTimeSignature::new(
                Self::ticks_to_beats(input.measure_to_tick(entry.0)),
                entry.1.0.into(),
                entry.1.1.into(),
            ));
        }
        var_ts_arr.sort_asc();

        let header = Header::new(
            crate::file_io::HeaderMetaSection {
                chart_version: crate::file_io::CURRENT_CHART_VERSION.to_string(),
                effect_author: Some(input.meta.chart_author),
                difficulty_rating: Some(i64::from(input.meta.level)),
                difficulty_text: Some(match input.meta.difficulty {
                    0 => "Easy".to_string(),
                    1 => "Normal".to_string(),
                    2 => "Hard".to_string(),
                    _ => "Insane".to_string(),
                }),
            },
            crate::file_io::HeaderOffsetsSection {
                start_offset_ms: 0.0,
                beat_offset_ms: input.audio.bgm.offset.into(),
                duration_s: audio_length.unwrap_or_else(|| {
                    godot_warn!("Audio duration could not be calculated, assuming 120.0");
                    warnings_generated.push(TranslatorWarning::AudioDurationCalcFailure);
                    120.0
                }),
            },
            crate::file_io::HeaderAudioSection {
                audio_path: input.audio.bgm.filename,
                audio_artist: Some(input.meta.artist),
                audio_title_original: input.meta.title,
                audio_title_locale: best_guess_locale,
                audio_title_translated: None, // kson crate does NOT expose title_translit
            },
            crate::file_io::HeaderJacketSection {
                jacket_path: input.meta.jacket_filename,
                jacket_artist: Some(input.meta.jacket_author),
            },
        );

        let mut footer = Footer::new(var_bpm_arr, var_sv_arr, var_ts_arr, Vec::new());
        let res = footer.ensure_valid();
        if res {
            godot_warn!("Footer was invalid, so it was automatically corrected");
            warnings_generated.push(TranslatorWarning::FooterAutoCorrected);
        }

        let mut notes_per_lane = NotesPerLane::default();
        // Translate BT-A, B, C, D into a, b, c ,d
        for lane_num in 0..=3 {
            let lane = match lane_num {
                0 => "a".to_string(),
                1 => "b".to_string(),
                2 => "c".to_string(),
                3 => "d".to_string(),
                _ => unreachable!("For loop in this scope only loops until 3"),
            };
            for ksh_bt in input
                .note
                .bt
                .get(lane_num)
                .expect("bt array should be a length of 4")
                .iter()
            {
                let note = Note::new_simple(
                    lane.clone(),
                    Self::ticks_to_beats(ksh_bt.y),
                    Self::f64_to_maybe_positive_f64(Self::ticks_to_beats(ksh_bt.l)),
                );
                match lane_num {
                    0 => notes_per_lane.a.push_back(note),
                    1 => notes_per_lane.b.push_back(note),
                    2 => notes_per_lane.c.push_back(note),
                    3 => notes_per_lane.d.push_back(note),
                    _ => unreachable!("For loop in this scope only loops until 3"),
                }
            }
        }
        // Translate FX-L and FX-R to fm
        for lane_num in 0..=1 {
            let lane = "fm".to_string();
            for ksh_fx in input
                .note
                .fx
                .get(lane_num)
                .expect("fx array should be a length of 2")
                .iter()
            {
                notes_per_lane.fm.push_back(Note::new_simple(
                    lane.clone(),
                    Self::ticks_to_beats(ksh_fx.y),
                    Self::f64_to_maybe_positive_f64(Self::ticks_to_beats(ksh_fx.l)),
                ));
            }
        }
        notes_per_lane.fm.sort_asc();
        // Translate left/right laser
        for lane_num in 0..=1 {
            for ksh_las_blob in input
                .note
                .laser
                .get(lane_num)
                .expect("laser array should be a length of 2")
                .iter()
            {
                let get_abs_beat =
                    |local_tick: u32| -> f64 { Self::ticks_to_beats(ksh_las_blob.0 + local_tick) };
                for ksh_las_node in ksh_las_blob.1.iter() {
                    let ry = ksh_las_node.ry;
                    let v = ksh_las_node.v;
                    // vf present -> does an immediate change -> interpreted as a slam
                    if let Some(vf) = ksh_las_node.vf {
                        let diff = vf - v;
                        if diff > 0.0 {
                            // left to right
                            notes_per_lane.lr.push_back(Note::new_simple(
                                "lr".to_string(),
                                get_abs_beat(ry),
                                None,
                            ));
                        } else if diff < 0.0 {
                            // right to left
                            notes_per_lane.ll.push_back(Note::new_simple(
                                "ll".to_string(),
                                get_abs_beat(ry),
                                None,
                            ));
                        }
                    }
                }
            }
        }
        notes_per_lane.ll.sort_asc();
        notes_per_lane.lr.sort_asc();

        let chart = SbcChart::new(
            header,
            Body::new(notes_per_lane.cleanup_lanes().into()),
            footer,
        );
        if warnings_generated.is_empty() {
            Ok(chart)
        } else {
            Err(SbcChartWithWarnings {
                chart: Box::new(chart),
                warnings: warnings_generated,
            })
        }
    }

    #[func]
    #[must_use]
    pub fn interpret_file_to_gdchart(
        handle: Gd<FileAccess>,
    ) -> Option<Gd<crate::file_io::GdChartData>> {
        match Self::interpret_as_either(&handle) {
            Ok(kson_chart) => Some(
                Self::translate_kson_chart_to_sbc_chart(kson_chart, Some(&handle))
                    // yes, we don't do anything about the warnings at the moment
                    .unwrap_or_else(|d| d.deconstruct().0)
                    .into(),
            ),
            Err(err) => {
                godot_error!("File interpretation failed: {:?}", err);
                None
            }
        }
    }
}

impl NotesPerLane {
    #[must_use]
    pub fn cleanup_lanes(mut self) -> Self {
        self.a = Self::cleanup_bt_lane(self.a);
        self.b = Self::cleanup_bt_lane(self.b);
        self.c = Self::cleanup_bt_lane(self.c);
        self.d = Self::cleanup_bt_lane(self.d);
        self.fm = Self::cleanup_bt_lane(self.fm);

        // merge ll with lr so they can be parsed at once
        self.ll.append(&mut self.lr);
        self.ll.sort_asc();
        let las_merged = Self::cleanup_las_lane(self.ll);

        // seperate them again
        let tmp: NotesPerLane = las_merged.into();
        self.ll = tmp.ll;
        self.lr = tmp.lr;

        self
    }
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "the logic here is tightly coupled to this function and no other method really needs them"
    )]
    #[expect(
        clippy::match_bool,
        reason = "it is semantically more readable in this case"
    )]
    fn cleanup_las_lane(mut lane: VecDeque<Note>) -> VecDeque<Note> {
        let mut new_dq = VecDeque::new();
        while let Some(cur) = lane.pop_front() {
            let cur_beat = cur.beat;
            let mut group = vec![cur];
            loop {
                if let Some(nex) = lane.front() {
                    if (nex.beat - cur_beat).abs() <= f64::EPSILON {
                        group.push(lane.pop_front().expect("Peeked above"));
                    } else {
                        let last_in_group = group.pop().expect("Starts with at least 1 element");
                        let mut is_identical_directions = true;
                        for note in group.iter() {
                            if last_in_group.lane != note.lane {
                                is_identical_directions = false;
                                break;
                            }
                        }
                        if is_identical_directions {
                            // simply just push the first in group and discard the rest
                            new_dq.push_back(last_in_group);
                        } else {
                            // we will give it an invalid identifier and do a second pass to correct them later
                            // this is a bit messy, but whatever
                            let mut last_in_group = last_in_group;
                            last_in_group.lane = "lx".to_string();
                            new_dq.push_back(last_in_group);
                        }
                        break;
                    }
                } else {
                    new_dq.push_back(group.pop().expect("Starts with at least 1 element"));
                    break;
                }
            }
        }
        let max_length = new_dq.iter().len();
        let mut needs_next_pass = false;
        #[expect(
            clippy::items_after_statements,
            reason = "hardcoded limit, makes semanic sense to put it here"
        )]
        const MAX_REFINEMENT_PASSES: usize = 16;
        for _ in 0..MAX_REFINEMENT_PASSES {
            needs_next_pass = false;
            for dq_ptr in 0..max_length {
                let entry = new_dq.get(dq_ptr).expect(
                    "new_dq's length doesn't change in this loop and is bounded to 0..max_length",
                );
                if entry.lane == "lx" {
                    needs_next_pass = true;
                    let maybe_behind = {
                        if dq_ptr == 0 {
                            None
                        } else {
                            new_dq.get(dq_ptr - 1)
                        }
                    };
                    let maybe_forward = new_dq.get(dq_ptr + 1);
                    let mut new_lane = None;
                    if let (Some(behind), Some(forward)) = (maybe_behind, maybe_forward) {
                        if behind.lane == forward.lane {
                            // go against to its surroundings
                            match behind.lane.as_str() {
                                "ll" => new_lane = Some("lr".to_string()),
                                "lr" => new_lane = Some("ll".to_string()),
                                _ => (), // lx and other garbage
                            }
                        } else {
                            // prefer assimilating to the one that is closer
                            if behind.lane != "lx" && forward.lane != "lx" {
                                let diff_behind = entry.beat - behind.beat;
                                let diff_forward = forward.beat - entry.beat;
                                if diff_forward < diff_behind {
                                    new_lane = Some(forward.lane.clone());
                                } else {
                                    new_lane = Some(behind.lane.clone());
                                }
                            } else if behind.lane != "lx" {
                                new_lane = Some(behind.lane.clone());
                            } else if forward.lane != "lx" {
                                new_lane = Some(forward.lane.clone());
                            }
                        }
                    } else if let Some(behind) = maybe_behind {
                        if behind.lane != "lx" {
                            new_lane = Some(behind.lane.clone());
                        }
                    } else if let Some(forward) = maybe_forward {
                        if forward.lane != "lx" {
                            new_lane = Some(forward.lane.clone());
                        }
                    } else {
                        // we are somehow in a vacuum with literally no other slam notes, so we will just assume left
                        new_lane = Some("ll".to_string());
                    }
                    if let Some(new_lane) = new_lane {
                        new_dq
                            .get_mut(dq_ptr)
                            .expect("get() on this was called earlier")
                            .lane = new_lane;
                    }
                }
            }
            if !needs_next_pass {
                break;
            }
        }
        // refinement pass limit is reached, but upstream code still demands further refinements
        // so just brute force it one last time stupidly
        if needs_next_pass {
            godot_warn!("MAX_REFINEMENT_PASSES reached while running cleanup_las_lane");
            let mut is_ll = false;
            for entry in new_dq.iter_mut() {
                if entry.lane == "lx" {
                    entry.lane = match is_ll {
                        true => "ll".to_string(),
                        false => "lr".to_string(),
                    };
                    is_ll = !is_ll;
                }
            }
        }
        new_dq
    }
    #[must_use]
    fn cleanup_bt_lane(mut lane: VecDeque<Note>) -> VecDeque<Note> {
        let mut new_dq = VecDeque::new();
        while let Some(cur) = lane.pop_front() {
            let from_beat = cur.beat;
            let mut group = vec![cur];
            loop {
                if let Some(nex) = lane.front() {
                    if (nex.beat - from_beat).abs() <= f64::EPSILON {
                        group.push(lane.pop_front().expect("Peeked above"));
                    } else {
                        // get longest note in group
                        let mut longest_inst: Note =
                            group.pop().expect("Starts with at least 1 element");
                        let mut longest_len: f64 = longest_inst.hold.unwrap_or(0.0);
                        while let Some(nt) = group.pop() {
                            let hold_dur = nt.hold.unwrap_or(0.0);
                            if hold_dur > longest_len {
                                longest_inst = nt;
                                longest_len = hold_dur;
                            }
                        }
                        // scan for overlap
                        let mut longest_end_beat = from_beat + longest_len;
                        loop {
                            if let Some(nex) = lane.pop_front() {
                                if nex.beat > longest_end_beat {
                                    new_dq.push_back(longest_inst);
                                    // we push it back into the front of the source deque so it gets picked up again next iteration
                                    lane.push_front(nex);
                                    break;
                                }
                                let end_beat = nex.beat + nex.hold.unwrap_or(0.0);
                                if end_beat > longest_end_beat {
                                    longest_inst.hold = Some(end_beat - from_beat);
                                    longest_end_beat = end_beat;
                                }
                            } else {
                                new_dq.push_back(longest_inst);
                                break;
                            }
                        }
                        break;
                    }
                } else {
                    new_dq.push_back(group.pop().expect("Starts with at least 1 element"));
                    break;
                }
            }
        }
        new_dq
    }
}
