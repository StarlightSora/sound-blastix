use crate::file_io::{Body, Chart as SbcChart, Footer, Header, Note, NotesPerLane, VarBpm, VarSv};
use godot::{classes::FileAccess, prelude::*};
use kson::Chart as KsonChart;
use kson::{Ksh, KshReadError};
use std::collections::VecDeque;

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

const TICK_RES: u32 = 240;

#[godot_api]
impl KshKsonTranslator {
    pub fn ticks_to_beats(tick: u32) -> f64 {
        (tick as f64) / (TICK_RES as f64)
    }
    pub fn beats_to_ticks(beat: f64) -> u32 {
        (beat * (TICK_RES as f64)) as u32
    }
    pub fn f64_to_maybe_positive_f64(f: f64) -> Option<f64> {
        if f > 0.0 { Some(f) } else { None }
    }
    pub fn interpret_as_ksh(handle: Gd<FileAccess>) -> Result<KsonChart, KshReadError> {
        let data = handle.get_as_text().to_string(); // Assumes file is UTF-8
        KsonChart::from_ksh(&data)
    }
    pub fn interpret_as_kson(handle: Gd<FileAccess>) -> Result<KsonChart, serde_json::Error> {
        let data = handle.get_as_text().to_string(); // Assumes file is UTF-8
        serde_json::from_str(&data)
    }
    pub fn interpret_as_either(handle: Gd<FileAccess>) -> Result<KsonChart, TranslatorError> {
        let pth = handle.get_path_absolute();
        if pth.ends_with(".ksh") {
            Self::interpret_as_ksh(handle).map_err(|e| TranslatorError::Ksh(e))
        } else if pth.ends_with(".kson") {
            Self::interpret_as_kson(handle).map_err(|e| TranslatorError::Kson(e))
        } else if pth.ends_with(".sbc") {
            Err(TranslatorError::AlreadySbc)
        } else {
            Err(TranslatorError::UnknownType)
        }
    }
    pub fn translate_kson_chart_to_sbc_chart(input: KsonChart) -> Result<SbcChart, ()> {
        let header = Header::new(
            "0.0.2".to_string(),
            0.0,
            input.audio.bgm.offset as f64,
            120.0, // TODO: Where do we get the duration from??
            input.meta.jacket_filename,
            input.audio.bgm.filename,
        );
        let mut var_bpm_arr = Vec::new();
        let mut var_sv_arr = Vec::new();
        for entry in input.beat.bpm.iter() {
            // TODO: 3rd and 4th args are WIP, SBC doesn't really concern with the signature anyways so not critical
            var_bpm_arr.push(VarBpm::new(Self::ticks_to_beats(entry.0), entry.1, 4, 4));
        }
        for entry in input.beat.scroll_speed.iter() {
            var_sv_arr.push(VarSv::new(Self::ticks_to_beats(entry.y), entry.v));
        }

        let mut footer = Footer::new(var_bpm_arr, var_sv_arr, Vec::new());
        let res = footer.ensure_valid();
        if res {
            // TODO: incorporate this within Err(...)
            eprintln!("Footer was invalid, so it was automatically corrected");
        }

        let mut notes_per_lane = NotesPerLane::default();
        // Translate BT-A, B, C, D into a, b, c ,d
        for lane_num in 0..=3 {
            let lane;
            match lane_num {
                0 => lane = "a".to_string(),
                1 => lane = "b".to_string(),
                2 => lane = "c".to_string(),
                3 => lane = "d".to_string(),
                _ => unreachable!("For loop in this scope only loops until 3"),
            }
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
        notes_per_lane
            .fm
            .make_contiguous()
            .sort_unstable_by(|a, b| a.beat.total_cmp(&b.beat));
        // Translate left/right laser
        for lane_num in 0..1 {
            let lane = match lane_num {
                0 => "ll".to_string(),
                1 => "lr".to_string(),
                _ => unreachable!("For loop in this scope goes up to 1"),
            };
            // TODO
        }
        // Laser remapping TODO

        let chart = SbcChart::new(
            header,
            Body::new(notes_per_lane.cleanup_lanes(None).into()),
            footer,
        );

        Ok(chart)
    }

    #[func]
    pub fn interpret_file_to_gdchart(
        handle: Gd<FileAccess>,
    ) -> Option<Gd<crate::file_io::GdChartData>> {
        match Self::interpret_as_either(handle) {
            Ok(kson_chart) => Some(
                Self::translate_kson_chart_to_sbc_chart(kson_chart)
                    .expect(
                        "There is no failure condition set upstream yet, so this should not return Err",
                    )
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
    pub fn cleanup_lanes(mut self, _max_iterations: Option<u32>) -> Self {
        let _max_iterations = _max_iterations.unwrap_or(16); // TODO
        self.a = Self::cleanup_bt_lane(self.a);
        self.b = Self::cleanup_bt_lane(self.b);
        self.c = Self::cleanup_bt_lane(self.c);
        self.d = Self::cleanup_bt_lane(self.d);
        self.fm = Self::cleanup_bt_lane(self.fm);
        self
    }
    fn cleanup_las(ll: VecDeque<Note>, lr: VecDeque<Note>) -> (VecDeque<Note>, VecDeque<Note>) {}
    fn cleanup_bt_lane(mut lane: VecDeque<Note>) -> VecDeque<Note> {
        let mut new_dq = VecDeque::new();
        while let Some(cur) = lane.pop_front() {
            let from_beat = cur.beat;
            let mut group = vec![cur];
            loop {
                if let Some(nex) = lane.get(0) {
                    if nex.beat == from_beat {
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
                                } else {
                                    let end_beat = nex.beat + nex.hold.unwrap_or(0.0);
                                    if end_beat > longest_end_beat {
                                        longest_inst.hold = Some(end_beat - from_beat);
                                        longest_end_beat = end_beat;
                                    }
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
