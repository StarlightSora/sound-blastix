use std::collections::HashMap;

use godot::prelude::*;
use serde::{Deserialize, Serialize};

use crate::db_access::DbAccessHelper;

#[derive(GodotClass, Debug)]
#[class(base=Resource, init)]
pub struct JudgementProviderFromRs {
    base: Base<Resource>,
    config: JudgementConfig,
}

#[godot_api]
impl JudgementProviderFromRs {
    const INVALID_TIMING_WINDOW: f64 = 16_777_216.0;
    const STAR_DIFFICULTY_COLOR_MAP: [Color; 13] = [
        Color::from_rgb(1.0, 1.0, 1.0),
        Color::from_rgb(0.5, 0.75, 1.0),
        Color::from_rgb(0.5, 1.0, 0.85),
        Color::from_rgb(0.5, 1.0, 0.5),
        Color::from_rgb(1.0, 1.0, 0.5),
        Color::from_rgb(1.0, 0.75, 0.5),
        Color::from_rgb(1.0, 0.5, 0.5),
        Color::from_rgb(1.0, 0.5, 0.75),
        Color::from_rgb(1.0, 0.5, 1.0),
        Color::from_rgb(0.75, 0.5, 1.0),
        Color::from_rgb(0.5, 0.5, 1.0),
        Color::from_rgb(0.25, 0.25, 0.5),
        Color::from_rgb(0.0, 0.0, 0.0),
    ];
    const STAR_DIFFICULTY_POS_MAP: [f32; 13] = [
        0.0, 1.0, 2.0, 2.5, 3.5, 4.0, 4.5, 5.25, 6.0, 6.5, 7.0, 8.0, 10.0,
    ];
    #[func(virtual)]
    pub fn write_toml_string(&mut self, toml_string: GString) -> bool {
        self.write_toml_string_default(toml_string)
    }
    #[func]
    pub fn write_toml_string_default(&mut self, toml_string: GString) -> bool {
        match toml::from_str(toml_string.to_string().as_str()) {
            Ok(config) => {
                self.config = config;
                true
            }
            Err(err) => {
                godot_warn!("Failed to interpret TOML: {:?}", err);
                false
            }
        }
    }
    #[func]
    /// Final
    pub fn get_invalid_timing_window() -> f64 {
        Self::INVALID_TIMING_WINDOW
    }
    #[func]
    /// Final
    pub fn is_invalid_timing_window(diff_ms: f64) -> bool {
        diff_ms.abs() >= (Self::INVALID_TIMING_WINDOW - 1.0)
    }

    #[func(virtual)]
    /// Gets the color of the given star difficulty.
    pub fn get_star_difficulty_color(&self, star_difficulty: f64) -> Color {
        self.get_star_difficulty_color_default(star_difficulty)
    }
    #[func]
    /// # Panics
    ///
    /// It should not panic; proven at compile time.
    #[expect(clippy::cast_possible_truncation, reason = "Intended downcast")]
    pub fn get_star_difficulty_color_default(&self, star_difficulty: f64) -> Color {
        DbAccessHelper::interpolate_color_from_slices(
            &Self::STAR_DIFFICULTY_COLOR_MAP,
            &Self::STAR_DIFFICULTY_POS_MAP,
            star_difficulty as f32,
        )
        .expect("These two arrays are known to be is_none() == false at comptime")
    }
    #[func(virtual)]
    /// `StringName` identifiers supported by the standard:
    /// `&"S"`, `&"A"`, `&"B"`, `&"C"`, `&"D"`, `&"E"`, `&"F"`
    ///
    /// Other identifiers are allowed, but not part of the standard.
    ///
    /// `&"E"` is reserved for "way too early", and `&"F"` is reserved for "way too late".
    /// These two identifiers ***must*** be the second-to-last and last timing windows.
    ///
    /// Note that not *all* of the possible identifiers have to be returned
    /// (that is, some identifiers can be left unused).
    ///
    /// The standard identifiers *roughly* map out to these osu mania equivalents:
    ///
    /// `&"S"`: Perfect, `&"A"`: Great, `&"B"`: Good, `&"C"`: Ok,
    /// `&"D"`: Meh, `&"E"`: Miss (too early), `&"F"`: Miss (too late)
    ///
    /// Or these SDVX equivalents:
    ///
    /// `&"S"`, `&"A"`: Critical, `&"B"`, `&"C"`, `&"D"`: Near,
    /// `&"E"`: Error (too early), `&"F"`: Error (too late)
    ///
    /// # Panics
    ///
    /// if `judgement_timings_ms` has a length of 0.
    pub fn diff_ms_to_hit_grade(&self, diff_ms: f64) -> StringName {
        self.diff_ms_to_hit_grade_default(diff_ms)
    }
    #[func]
    /// # Panics
    ///
    /// if `judgement_timings_ms` has a length of 0.
    pub fn diff_ms_to_hit_grade_default(&self, diff_ms: f64) -> StringName {
        let last_elem = || {
            self.config
                .judgement_timings_ms
                .last()
                .expect("judgement_timings_ms should be at least a length of 1")
                .judgement_grade_id
                .to_string_name()
        };
        if diff_ms > self.config.timing_for_auto_miss_ms {
            // Way too late (standard F)
            return last_elem().to_string_name();
        } else if diff_ms < -self.config.timing_for_auto_miss_ms {
            // Way too early (standard E)
            return self
                .config
                .judgement_timings_ms
                // Get the standard E identifier (or fall back to F, if len() == 1)
                .iter()
                .rev()
                .nth(1)
                .map_or_else(last_elem, |entry| entry.judgement_grade_id.to_string_name());
        }
        let abs_diff_ms = f64::abs(diff_ms);
        for entry in self.config.judgement_timings_ms.iter() {
            if abs_diff_ms <= entry.timing_window_ms {
                return entry.judgement_grade_id.to_string_name();
            }
        }
        last_elem().to_string_name()
    }
    #[func(virtual)]
    /// Each inner array must have the following:
    ///
    /// Entry 0: `f64` -> `float` # Timing window (ms)
    ///
    /// Entry 1: `String` -> `GString` # Judgement identifier
    ///
    /// The outer array must be sorted in ascending order
    /// according to the 0th entry of each inner array.
    pub fn get_hit_grade_timing_windows(&self) -> Array<VarArray> {
        self.get_hit_grade_timing_windows_default()
    }
    #[func]
    pub fn get_hit_grade_timing_windows_default(&self) -> Array<VarArray> {
        self.config.judgement_timings_ms.ref_into_godot()
    }
    #[func(virtual)]
    /// Dictionary must have the following fields
    /// (extra fields are allowed, but not part of the standard):
    ///
    /// `"frontend_ident"`: `String` -> `GString` # Frontend identifier of the judgement grade (i.e. "Perfect")
    ///
    /// `"frontend_color"`: `[u8; 3]` -> `Color` # Frontend color code of the judgement grade (8-bit RGB)
    ///
    /// `"accuracy_percent"`: `f64` -> `float` # Typically `0.0` to `100.0`, but allowed to be bigger than `100.0`.
    ///
    /// `"should_keep_chain"`: `bool` -> `bool` # `false` if this judgement grade should break a chain (combo)
    ///
    /// (TODO: NOT IMPLEMENTED YET) `"gradient_cpy"`: `Texture2D?` # Nullable. Frontend texture overlay of the judgement grade, if any.
    /// Techinically this can be any `Texture2D`, but in practice it's recommended for this to be a `GradientTexture2D`.
    ///
    /// For `StringName` identifiers supported by the standard, see `diff_ms_to_hit_grade`
    ///
    /// Note that for all standard identifiers, they all *must* return syntatically valid
    /// dictionaries, even if `diff_ms_to_hit_grade` never returns a certain standard identifier.
    /// It is allowed for the returned dictionary to be a meaningless placeholder
    /// as long as it has all the required fields.
    pub fn get_data_of_hit_grade(&self, hit_grade: StringName) -> Dictionary<GString, Variant> {
        self.get_data_of_hit_grade_default(hit_grade)
    }
    #[func]
    pub fn get_data_of_hit_grade_default(
        &self,
        hit_grade: StringName,
    ) -> Dictionary<GString, Variant> {
        match self
            .config
            .judgement_grade_id_data
            .get(&hit_grade.to_string())
        {
            Some(inner) => inner.ref_into_godot(),
            None => Dictionary::new(),
        }
    }
    #[func(virtual)]
    /// Returns a dictionary whose keys are `StringName`s of all the judgement identifiers
    /// and values are the corresponding data (`Dictionary<String, Variant>`) of the judgement grade.
    pub fn get_all_hit_grade_data(&self) -> Dictionary<StringName, VarDictionary> {
        self.get_all_hit_grade_data_default()
    }
    #[func]
    pub fn get_all_hit_grade_data_default(&self) -> Dictionary<StringName, VarDictionary> {
        self.config.judgement_grade_id_data.ref_into_godot()
    }
    #[func(virtual)]
    /// This is the threshold where an input gets accepted with the next note in the lane
    /// is closer than this timing.
    ///
    /// The input acceptance threshold is a negative timing offset.
    /// Its absolute value should exceed the largest finite judgement window,
    /// allowing excessively early inputs to be registered as E before the input becomes a no-op.
    ///
    /// Generally, this value should be equal to the negative value of the timing window for the
    /// E judgement grade.
    pub fn get_timing_for_input_acceptance_ms(&self) -> f64 {
        self.get_timing_for_input_acceptance_ms_default()
    }
    #[func]
    pub fn get_timing_for_input_acceptance_ms_default(&self) -> f64 {
        self.config.timing_for_input_acceptance_ms
    }
    #[func(virtual)]
    /// This is the threshold where notes should automatically be registered as a F
    /// if the next note in the lane is more behind than this timing,
    /// or as an E if it was more ahead than this timing.
    ///
    /// This value should be equal to the timing window for the D judgement grade.
    pub fn get_timing_for_auto_miss_ms(&self) -> f64 {
        self.get_timing_for_auto_miss_ms_default()
    }
    #[func]
    pub fn get_timing_for_auto_miss_ms_default(&self) -> f64 {
        self.config.timing_for_auto_miss_ms
    }
    #[func(virtual)]
    /// The threshold for early/late warnings to be displayed on `GameplayVisual` skins,
    /// if the skin decides to support displaying it.
    ///
    /// If the absolute value of the milisecond offset is greater than this,
    /// then it should show an early or late warning (depending on sign).
    /// Otherwise, it should not show an early/late warning.
    pub fn get_timing_for_close_enough_to_center_ms(&self) -> f64 {
        self.get_timing_for_close_enough_to_center_ms_default()
    }
    #[func]
    pub fn get_timing_for_close_enough_to_center_ms_default(&self) -> f64 {
        self.config.timing_for_close_enough_to_center_ms
    }
    #[func(virtual)]
    /// An array of accuracy grade letters, in descending order.
    ///
    /// For each entry, the accuracy must be no less than `required_accuracy` to be eligible.
    ///
    /// Each entry have the following fields:
    ///
    /// `required_accuracy`: `f64` -> `float`
    ///
    /// `letter_grade`: `String` -> `GString`
    ///
    /// `frontend_color`: `[u8; 3]` -> `Color`
    pub fn get_accuracy_grade_letter_list(&self) -> Array<VarDictionary> {
        self.get_accuracy_grade_letter_list_default()
    }
    #[func]
    pub fn get_accuracy_grade_letter_list_default(&self) -> Array<VarDictionary> {
        self.config.accuracy_letter_grade_data.ref_into_godot()
    }
    #[func(virtual)]
    /// # Panics
    ///
    /// if `accuracy_letter_grade_data` has a length of 0.
    pub fn get_accuracy_grade_entry_from_accuracy(
        &self,
        accuracy: f64,
    ) -> Dictionary<GString, Variant> {
        self.get_accuracy_grade_entry_from_accuracy_default(accuracy)
    }
    #[func]
    /// # Panics
    ///
    /// if `accuracy_letter_grade_data` has a length of 0.
    pub fn get_accuracy_grade_entry_from_accuracy_default(
        &self,
        accuracy: f64,
    ) -> Dictionary<GString, Variant> {
        for entry in self.config.accuracy_letter_grade_data.iter() {
            if accuracy >= entry.required_accuracy {
                return entry.ref_into_godot();
            }
        }
        self.config
            .accuracy_letter_grade_data
            .last()
            .expect("accuracy_letter_grade_data should be at least a length of 1")
            .ref_into_godot()
    }
    #[func(virtual)]
    /// `accuracy_ratio` of 1 means 100% accuracy. This value is *allowed* to be bigger than 1.
    pub fn get_bforce_from_star_difficulty_and_accuracy(
        &self,
        star_difficulty: f64,
        accuracy_ratio: f64,
    ) -> f64 {
        self.get_bforce_from_star_difficulty_and_accuracy_default(star_difficulty, accuracy_ratio)
    }
    #[func]
    pub fn get_bforce_from_star_difficulty_and_accuracy_default(
        &self,
        star_difficulty: f64,
        accuracy_ratio: f64,
    ) -> f64 {
        star_difficulty * accuracy_ratio * accuracy_ratio
    }

    pub fn config(&self) -> &JudgementConfig {
        &self.config
    }
    pub fn config_mut(&mut self) -> &mut JudgementConfig {
        &mut self.config
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JudgementConfig {
    pub timing_for_close_enough_to_center_ms: f64,
    pub timing_for_input_acceptance_ms: f64,
    pub timing_for_auto_miss_ms: f64,
    pub judgement_timings_ms: Vec<JudgementTimingEntry>,
    pub judgement_grade_id_data: HashMap<String, JudgementGradeIdDataEntry>,
    pub accuracy_letter_grade_data: Vec<AccuracyLetterGradeEntry>,
}
impl Default for JudgementConfig {
    fn default() -> Self {
        Self {
            timing_for_close_enough_to_center_ms: 17.0,
            timing_for_input_acceptance_ms: -500.0,
            timing_for_auto_miss_ms: 351.0,
            judgement_timings_ms: vec![JudgementTimingEntry::default()],
            judgement_grade_id_data: {
                let mut hm = HashMap::new();
                let _ = hm.insert("F".to_string(), JudgementGradeIdDataEntry::default());
                hm
            },
            accuracy_letter_grade_data: vec![AccuracyLetterGradeEntry::default()],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JudgementTimingEntry {
    pub timing_window_ms: f64,
    pub judgement_grade_id: String,
}
impl Default for JudgementTimingEntry {
    fn default() -> Self {
        Self {
            timing_window_ms: f64::INFINITY,
            judgement_grade_id: "F".to_string(),
        }
    }
}
pub trait AsVecJudgementTimingEntry {
    fn ref_into_godot(&self) -> Array<VarArray>;
}
impl AsVecJudgementTimingEntry for Vec<JudgementTimingEntry> {
    fn ref_into_godot(&self) -> Array<VarArray> {
        let mut arr = Array::new();
        for entry in self.iter() {
            arr.push(&varray!(
                entry.timing_window_ms,
                &entry.judgement_grade_id.to_string_name()
            ));
        }
        arr
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JudgementGradeIdDataEntry {
    pub frontend_ident: String,
    /// 8-bit RGB format
    pub frontend_color: [u8; 3],
    pub accuracy_percent: f64,
    pub should_keep_chain: bool,
}
impl JudgementGradeIdDataEntry {
    pub fn ref_into_godot(&self) -> Dictionary<GString, Variant> {
        dict! {
            "frontend_ident" => self.frontend_ident.clone(),
            "frontend_color" => Color::from_rgba8(self.frontend_color[0], self.frontend_color[1], self.frontend_color[2], 255),
            "accuracy_percent" => self.accuracy_percent,
            "should_keep_chain" => self.should_keep_chain,
        }
    }
    pub fn ref_into_godot_vdict(&self) -> VarDictionary {
        vdict! {
            "frontend_ident" => self.frontend_ident.clone(),
            "frontend_color" => Color::from_rgba8(self.frontend_color[0], self.frontend_color[1], self.frontend_color[2], 255),
            "accuracy_percent" => self.accuracy_percent,
            "should_keep_chain" => self.should_keep_chain,
        }
    }
}
impl Default for JudgementGradeIdDataEntry {
    fn default() -> Self {
        Self {
            frontend_ident: "Unknown".to_string(),
            frontend_color: [255, 255, 255],
            accuracy_percent: 0.0,
            should_keep_chain: false,
        }
    }
}
pub trait AsDictionaryJudgementGradeIdDataEntry {
    fn ref_into_godot(&self) -> Dictionary<StringName, VarDictionary>;
}
#[expect(
    clippy::implicit_hasher,
    reason = "this is basically application-specific code, we do not care"
)]
impl AsDictionaryJudgementGradeIdDataEntry for HashMap<String, JudgementGradeIdDataEntry> {
    /// # Panics
    ///
    /// If self is malformed.
    fn ref_into_godot(&self) -> Dictionary<StringName, VarDictionary> {
        let mut dict = Dictionary::new();
        for (key, entry) in self.iter() {
            let gd_entry = entry.ref_into_godot_vdict();
            let _ = dict.insert(&key.to_string_name(), &gd_entry);
        }
        dict
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccuracyLetterGradeEntry {
    pub required_accuracy: f64,
    pub letter_grade: String,
    pub frontend_color: [u8; 3],
}
impl AccuracyLetterGradeEntry {
    pub fn ref_into_godot(&self) -> Dictionary<GString, Variant> {
        dict!(
            "required_accuracy" => self.required_accuracy,
            "letter_grade" => &self.letter_grade.to_gstring(),
            "frontend_color" => Color::from_rgba8(self.frontend_color[0], self.frontend_color[1], self.frontend_color[2], 255),
        )
    }
    pub fn ref_into_godot_vdict(&self) -> VarDictionary {
        vdict!(
            "required_accuracy" => self.required_accuracy,
            "letter_grade" => &self.letter_grade.to_gstring(),
            "frontend_color" => Color::from_rgba8(self.frontend_color[0], self.frontend_color[1], self.frontend_color[2], 255),
        )
    }
}
impl Default for AccuracyLetterGradeEntry {
    fn default() -> Self {
        Self {
            required_accuracy: f64::NEG_INFINITY,
            letter_grade: "NIL".to_string(),
            frontend_color: [127, 0, 127],
        }
    }
}
pub trait AsVecAccuracyLetterGradeEntry {
    fn ref_into_godot(&self) -> Array<VarDictionary>;
}
impl AsVecAccuracyLetterGradeEntry for Vec<AccuracyLetterGradeEntry> {
    fn ref_into_godot(&self) -> Array<VarDictionary> {
        let mut arr = Array::new();
        for entry in self.iter() {
            arr.push(&entry.ref_into_godot_vdict());
        }
        arr
    }
}
