use crate::file_io::GdChartVarBpm;
use godot::prelude::*;

#[derive(GodotClass, Debug)]
#[class(base=Node, init)]
pub struct GdChartHelper {
    base: Base<Node>,
}

#[godot_api]
impl GdChartHelper {
    #[func]
    pub fn ms_to_s(ms: f64) -> f64 {
        ms / 1000.0
    }
    #[func]
    pub fn s_to_ms(s: f64) -> f64 {
        s * 1000.0
    }
    #[func]
    pub fn bpm_to_delta_s(bpm: f64) -> f64 {
        1.0 / (bpm / 60.0)
    }
    #[func]
    // FIXME: Doesn't seem to work?
    pub fn get_current_beat_from_play_position_s(
        mut play_position_s: f64,
        var_bpm: Array<Gd<GdChartVarBpm>>,
        playback_speed: f64,
        beat_offset_ms: f64,
    ) -> f64 {
        let beat_offset_sec = Self::ms_to_s(beat_offset_ms);
        play_position_s -= beat_offset_sec;
        let mut accum_beat = 0.0;
        let mut peekable = var_bpm.iter_shared().peekable();
        if play_position_s < 0.0 {
            if let Some(first) = peekable.next() {
                let bpm = first.bind().bpm * playback_speed;
                let delta_beats = play_position_s / GdChartHelper::bpm_to_delta_s(bpm);
                delta_beats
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
                        let bpm = cur_elem.bind().bpm * playback_speed;
                        let bpm_as_dt = GdChartHelper::bpm_to_delta_s(bpm);
                        let (delta_beats, delta_time) = {
                            let delta_beats_base = next_elem.bind().beat - accum_beat;
                            let delta_time_base = delta_beats_base / bpm_as_dt;
                            if play_position_s >= delta_time_base {
                                (delta_beats_base, delta_time_base)
                            } else {
                                (bpm_as_dt * play_position_s, play_position_s)
                            }
                        };
                        accum_beat += delta_beats;
                        play_position_s -= delta_time;
                    } else {
                        let bpm = cur_elem.bind().bpm * playback_speed;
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
    pub fn get_play_position_s_from_current_beat(
        mut current_beat: f64,
        var_bpm: Array<Gd<GdChartVarBpm>>,
        playback_speed: f64,
        beat_offset_ms: f64,
    ) -> f64 {
        let beat_offset_sec = Self::ms_to_s(beat_offset_ms);
        let mut accum_pp = 0.0;
        let mut peekable = var_bpm.iter_shared().peekable();
        if current_beat < 0.0 {
            if let Some(first) = peekable.next() {
                let bpm = first.bind().bpm * playback_speed;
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
                        let bpm = cur_elem.bind().bpm * playback_speed;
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
                        let bpm = cur_elem.bind().bpm * playback_speed;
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
