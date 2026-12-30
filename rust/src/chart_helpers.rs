use std::collections::VecDeque;

use crate::file_io::{GdChartVarBpm, GdChartVarSv, GdChartVarTimeSignature};
use godot::prelude::*;

#[derive(GodotClass, Debug)]
#[class(base=Resource, init)]
pub struct TimingOffsets {
    base: Base<Resource>,
    // global
    #[export]
    pub global_timing_offset_ms: f64, // by player
    #[export]
    pub global_input_offset_ms_down: f64, // by player
    #[export]
    pub global_input_offset_ms_up: f64, // by player

    // per-song (local)
    #[export]
    pub local_timing_offset_ms: f64, // by player
    #[export]
    pub local_input_offset_ms: f64, // by player
    #[export]
    pub local_song_beat_offset_ms: f64, // by chart

    // hardware
    #[export]
    pub hardware_offset_ms: f64, // by internal
    #[export]
    pub mix_offset_ms: f64, // by internal
}

#[godot_api]
impl TimingOffsets {
    #[func]
    #[must_use]
    pub fn blank() -> Gd<Self> {
        Gd::from_init_fn(|base| Self {
            base,
            global_timing_offset_ms: 0.0,
            global_input_offset_ms_down: 0.0,
            global_input_offset_ms_up: 0.0,
            local_timing_offset_ms: 0.0,
            local_input_offset_ms: 0.0,
            local_song_beat_offset_ms: 0.0,
            hardware_offset_ms: 0.0,
            mix_offset_ms: 0.0,
        })
    }
    #[func]
    #[must_use]
    pub fn get_audio_offset_ms(&self, playback_speed: f64) -> f64 {
        self.global_timing_offset_ms - self.hardware_offset_ms - self.mix_offset_ms
            + playback_speed * (self.local_song_beat_offset_ms + self.local_timing_offset_ms)
    }
    #[func]
    #[must_use]
    pub fn get_input_offset_ms_down(&self, _playback_speed: f64) -> f64 {
        self.global_input_offset_ms_down + self.local_input_offset_ms
    }
    #[func]
    #[must_use]
    pub fn get_input_offset_ms_up(&self, _playback_speed: f64) -> f64 {
        self.global_input_offset_ms_up + self.local_input_offset_ms
    }
}

#[derive(GodotClass, Debug)]
#[class(base=RefCounted, init)]
pub struct GdChartHelper {
    base: Base<RefCounted>,
}

#[godot_api]
impl GdChartHelper {
    #[func]
    #[must_use]
    pub fn get_min_max_bpm(var_bpm: Array<Gd<GdChartVarBpm>>) -> Array<f64> {
        let mut min_bpm = f64::MAX;
        let mut max_bpm = 0.0;
        for entry in var_bpm.iter_shared() {
            if entry.bind().bpm < min_bpm {
                min_bpm = entry.bind().bpm;
            }
            if entry.bind().bpm > max_bpm {
                max_bpm = entry.bind().bpm;
            }
        }
        array![min_bpm, max_bpm]
    }
    #[must_use]
    pub fn min_max_bpm(var_bpm: &[crate::file_io::VarBpm]) -> (f64, f64) {
        let mut min_bpm = f64::MAX;
        let mut max_bpm = 0.0;
        for entry in var_bpm.iter() {
            if entry.bpm < min_bpm {
                min_bpm = entry.bpm;
            }
            if entry.bpm > max_bpm {
                max_bpm = entry.bpm;
            }
        }
        (min_bpm, max_bpm)
    }
    #[func]
    #[must_use]
    pub fn ms_to_s(ms: f64) -> f64 {
        ms / 1000.0
    }
    #[func]
    #[must_use]
    pub fn s_to_ms(s: f64) -> f64 {
        s * 1000.0
    }
    #[func]
    #[must_use]
    pub fn bpm_to_delta_s(bpm: f64) -> f64 {
        1.0 / (bpm / 60.0)
    }
    #[func]
    #[must_use]
    pub fn undilate_offset_time(offset: f64, playback_speed: f64) -> f64 {
        offset / playback_speed
    }
    #[func]
    #[must_use]
    /// # Panics
    /// If `var_bpm`'s length is less than 1.
    pub fn get_current_bpm_from_current_beat(
        cur_beat: f64,
        var_bpm: Array<Gd<GdChartVarBpm>>,
    ) -> f64 {
        for entry in var_bpm.iter_shared() {
            if cur_beat <= entry.bind().beat {
                return entry.bind().bpm;
            }
        }
        var_bpm
            .back()
            .expect("var_bpm should be at least a length of 1")
            .bind()
            .bpm
    }
    #[func]
    #[must_use]
    /// # Panics
    /// If `var_sv`'s length is less than 1.
    pub fn get_current_sv_from_current_beat(cur_beat: f64, var_sv: Array<Gd<GdChartVarSv>>) -> f64 {
        for entry in var_sv.iter_shared() {
            if cur_beat <= entry.bind().beat {
                return entry.bind().mult;
            }
        }
        var_sv
            .back()
            .expect("var_sv should be at least a length of 1")
            .bind()
            .mult
    }
    #[func]
    #[must_use]
    pub fn get_scroll_position_from_current_beat(
        mut current_beat: f64,
        var_bpm: Array<Gd<GdChartVarBpm>>,
        var_sv: Array<Gd<GdChartVarSv>>,
        playback_speed: f64,
        timing_offset_inst: Gd<TimingOffsets>,
    ) -> f64 {
        let mut merged: VecDeque<VarPoint> = VecDeque::new();
        let mut cur_bpm_ident = None;
        let mut cur_sv_ident = None;
        for bpm_point in var_bpm.iter_shared() {
            if cur_bpm_ident.is_some() {
                merged.push_back(VarPoint::Bpm(bpm_point));
            } else {
                cur_bpm_ident = Some(bpm_point);
            }
        }
        for sv_point in var_sv.iter_shared() {
            if cur_sv_ident.is_some() {
                merged.push_back(VarPoint::Sv(sv_point));
            } else {
                cur_sv_ident = Some(sv_point);
            }
        }
        merged.make_contiguous().sort_unstable_by(|a, b| {
            let va = match a {
                VarPoint::Sv(a) => a.bind().beat,
                VarPoint::Bpm(a) => a.bind().beat,
            };
            let vb = match b {
                VarPoint::Sv(b) => b.bind().beat,
                VarPoint::Bpm(b) => b.bind().beat,
            };
            va.total_cmp(&vb)
        });
        let mut accum_chart_pos = 0.0;
        let beat_offset_sec = Self::ms_to_s(
            timing_offset_inst
                .bind()
                .get_audio_offset_ms(playback_speed),
        );
        if current_beat < 0.0 {
            if let Some(first) = cur_bpm_ident {
                let bpm = first.bind().bpm;
                let mut delta_sec = current_beat * GdChartHelper::bpm_to_delta_s(bpm);
                if let Some(first) = cur_sv_ident {
                    delta_sec *= first.bind().mult;
                }
                delta_sec + beat_offset_sec
            } else {
                0.0
            }
        } else {
            loop {
                if current_beat <= 0.0 {
                    break;
                }
                if let (Some(some_bpm_ident), Some(some_sv_ident)) =
                    (cur_bpm_ident.as_ref(), cur_sv_ident.as_ref())
                {
                    if let Some(next_entry) = merged.pop_front() {
                        let bpm = some_bpm_ident.bind().bpm;
                        let bpm_as_dt = GdChartHelper::bpm_to_delta_s(bpm);
                        let (delta_beats, delta_time) = {
                            let delta_beats_base = next_entry.beat()
                                - some_bpm_ident.bind().beat.max(some_sv_ident.bind().beat);
                            let delta_time_base = delta_beats_base * bpm_as_dt;
                            if current_beat >= delta_beats_base {
                                (delta_beats_base, delta_time_base)
                            } else {
                                (current_beat, current_beat * bpm_as_dt)
                            }
                        };
                        accum_chart_pos += delta_time * some_sv_ident.bind().mult;
                        current_beat -= delta_beats;
                        match next_entry {
                            VarPoint::Sv(sv) => cur_sv_ident = Some(sv),
                            VarPoint::Bpm(bpm) => cur_bpm_ident = Some(bpm),
                        }
                    } else {
                        let bpm = some_bpm_ident.bind().bpm;
                        let delta_sec = current_beat * GdChartHelper::bpm_to_delta_s(bpm);
                        accum_chart_pos += delta_sec * some_sv_ident.bind().mult;
                        //current_beat -= current_beat;
                        break;
                    }
                } else {
                    godot_warn!(
                        "var_bpm and/or var_sv array was empty, so cannot perform calculation"
                    );
                    break;
                }
            }
            accum_chart_pos
        }
    }
    #[func]
    #[must_use]
    pub fn get_current_beat_from_play_position_s(
        mut play_position_s: f64,
        var_bpm: Array<Gd<GdChartVarBpm>>,
        playback_speed: f64,
        timing_offset_inst: Gd<TimingOffsets>,
    ) -> f64 {
        let beat_offset_sec = Self::ms_to_s(
            timing_offset_inst
                .bind()
                .get_audio_offset_ms(playback_speed),
        );
        play_position_s -= beat_offset_sec;
        let mut accum_beat = 0.0;
        let mut peekable = var_bpm.iter_shared().peekable();
        if play_position_s < 0.0 {
            if let Some(first) = peekable.next() {
                let bpm = first.bind().bpm;
                play_position_s / GdChartHelper::bpm_to_delta_s(bpm)
            } else {
                0.0
            }
        } else {
            loop {
                if play_position_s <= 0.0 {
                    break;
                }
                if let Some(cur_elem) = peekable.next() {
                    if let Some(next_elem) = peekable.peek() {
                        let bpm = cur_elem.bind().bpm;
                        let bpm_as_dt = GdChartHelper::bpm_to_delta_s(bpm);
                        let (delta_beats, delta_time) = {
                            let delta_beats_base = next_elem.bind().beat - accum_beat;
                            let delta_time_base = delta_beats_base * bpm_as_dt;
                            if play_position_s >= delta_time_base {
                                (delta_beats_base, delta_time_base)
                            } else {
                                (play_position_s / bpm_as_dt, play_position_s)
                            }
                        };
                        accum_beat += delta_beats;
                        play_position_s -= delta_time;
                    } else {
                        let bpm = cur_elem.bind().bpm;
                        let delta_beats = play_position_s / GdChartHelper::bpm_to_delta_s(bpm);
                        accum_beat += delta_beats;
                        //play_position_s -= play_position_s;
                        break;
                    }
                } else {
                    break;
                }
            }

            accum_beat
        }
    }
    #[func]
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "we keep beats in floats, so this is necessary"
    )]
    pub fn beats_in_ts(upper: i64, lower: i64) -> f64 {
        (upper as f64) / (lower as f64) * 4.0
    }
    #[func]
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "we keep beats in floats, so this is necessary"
    )]
    // globally, one 1/4 note is equal to 1 beat
    pub fn transpose_global_beat_to_measures_beats(
        mut current_beat: f64,
        var_ts: Array<Gd<GdChartVarTimeSignature>>,
    ) -> Array<f64> {
        let mut peekable = var_ts.iter_shared().peekable();
        let mut measures: i64 = 0;
        let mut local_beats: f64 = 0.0;
        if current_beat < 0.0 {
            if let Some(first) = peekable.peek() {
                let beats_in_ts = Self::beats_in_ts(first.bind().upper, first.bind().lower);
                measures = f64::floor(current_beat / beats_in_ts) as i64;
                local_beats = current_beat.rem_euclid(beats_in_ts);
                array![measures as f64, local_beats]
            } else {
                array![0.0, 0.0]
            }
        } else {
            loop {
                if current_beat <= 0.0 {
                    break;
                }
                if let Some(cur_elem) = peekable.next() {
                    if let Some(next_elem) = peekable.peek() {
                        let (delta_beats, delta_measures, remainder_beats) = {
                            let beats_in_ts =
                                Self::beats_in_ts(cur_elem.bind().upper, cur_elem.bind().lower);
                            let delta_beats_base = next_elem.bind().beat - cur_elem.bind().beat;
                            if current_beat >= delta_beats_base {
                                (
                                    delta_beats_base,
                                    f64::floor(delta_beats_base / beats_in_ts) as i64,
                                    delta_beats_base.rem_euclid(beats_in_ts),
                                )
                            } else {
                                (
                                    current_beat,
                                    f64::floor(current_beat / beats_in_ts) as i64,
                                    current_beat.rem_euclid(beats_in_ts),
                                )
                            }
                        };
                        current_beat -= delta_beats;
                        measures += delta_measures;
                        local_beats = remainder_beats;
                    } else {
                        let beats_in_ts =
                            Self::beats_in_ts(cur_elem.bind().upper, cur_elem.bind().lower);
                        measures += f64::floor(current_beat / beats_in_ts) as i64;
                        local_beats = current_beat.rem_euclid(beats_in_ts);
                        break;
                    }
                } else {
                    break;
                }
            }
            array![measures as f64, local_beats]
        }
    }
    #[func]
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "we keep beats in floats, so this is necessary"
    )]
    /// # Panics
    ///
    /// if `measures_beats.len() < 2`.
    pub fn transpose_measures_beat_to_global_beats(
        measures_beats: Array<f64>,
        var_ts: Array<Gd<GdChartVarTimeSignature>>,
    ) -> f64 {
        let mut peekable = var_ts.iter_shared().peekable();
        let mut measures: i64 = measures_beats.at(0) as i64;
        let local_beats: f64 = measures_beats.at(1);
        let mut global_beats: f64 = 0.0;
        if measures < 0 {
            if let Some(first) = peekable.peek() {
                let beats_in_ts = Self::beats_in_ts(first.bind().upper, first.bind().lower);
                (measures as f64) * beats_in_ts + local_beats
            } else {
                0.0
            }
        } else {
            loop {
                if (measures <= 0 && local_beats <= 0.0) || measures < 0 {
                    break;
                }
                if let Some(cur_elem) = peekable.next() {
                    if let Some(next_elem) = peekable.peek() {
                        let beats_in_ts =
                            Self::beats_in_ts(cur_elem.bind().upper, cur_elem.bind().lower);
                        let measures_in_segment = f64::floor(
                            (next_elem.bind().beat - cur_elem.bind().beat) / beats_in_ts,
                        ) as i64;
                        if measures > measures_in_segment {
                            measures -= measures_in_segment;
                            global_beats += (measures_in_segment as f64) * beats_in_ts;
                        } else {
                            global_beats += (measures as f64) * beats_in_ts + local_beats;
                            break;
                        }
                    } else {
                        let beats_in_ts =
                            Self::beats_in_ts(cur_elem.bind().upper, cur_elem.bind().lower);
                        global_beats += (measures as f64) * beats_in_ts + local_beats;
                        break;
                    }
                } else {
                    break;
                }
            }
            global_beats
        }
    }
    #[func]
    #[must_use]
    pub fn get_play_position_s_from_current_beat(
        mut current_beat: f64,
        var_bpm: Array<Gd<GdChartVarBpm>>,
        playback_speed: f64,
        timing_offset_inst: Gd<TimingOffsets>,
    ) -> f64 {
        let beat_offset_sec = Self::ms_to_s(
            timing_offset_inst
                .bind()
                .get_audio_offset_ms(playback_speed),
        );
        let mut accum_pp = 0.0;
        let mut peekable = var_bpm.iter_shared().peekable();
        if current_beat < 0.0 {
            if let Some(first) = peekable.next() {
                let bpm = first.bind().bpm;
                let delta_sec = current_beat * GdChartHelper::bpm_to_delta_s(bpm);
                delta_sec + beat_offset_sec
            } else {
                0.0
            }
        } else {
            loop {
                if current_beat <= 0.0 {
                    break;
                }
                if let Some(cur_elem) = peekable.next() {
                    if let Some(next_elem) = peekable.peek() {
                        let bpm = cur_elem.bind().bpm;
                        let bpm_as_dt = GdChartHelper::bpm_to_delta_s(bpm);
                        let (delta_beats, delta_time) = {
                            let delta_beats_base = next_elem.bind().beat - cur_elem.bind().beat;
                            let delta_time_base = delta_beats_base * bpm_as_dt;
                            if current_beat >= delta_beats_base {
                                (delta_beats_base, delta_time_base)
                            } else {
                                (current_beat, current_beat * bpm_as_dt)
                            }
                        };
                        accum_pp += delta_time;
                        current_beat -= delta_beats;
                    } else {
                        let bpm = cur_elem.bind().bpm;
                        let delta_sec = current_beat * GdChartHelper::bpm_to_delta_s(bpm);
                        accum_pp += delta_sec;
                        //current_beat -= current_beat;
                        break;
                    }
                } else {
                    break;
                }
            }

            accum_pp + beat_offset_sec
        }
    }
}

enum VarPoint {
    Sv(Gd<GdChartVarSv>),
    Bpm(Gd<GdChartVarBpm>),
}
impl VarPoint {
    #[must_use]
    fn beat(&self) -> f64 {
        match self {
            Self::Sv(x) => x.bind().beat,
            Self::Bpm(x) => x.bind().beat,
        }
    }
}
