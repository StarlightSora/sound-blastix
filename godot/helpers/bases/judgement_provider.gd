class_name JudgementProvider
extends JudgementProviderFromRs

func write_toml_string(toml_string: String) -> bool:
	return self.write_toml_string_default(toml_string)

func diff_ms_to_hit_grade(diff_ms: float) -> StringName:
	return self.diff_ms_to_hit_grade_default(diff_ms)

func get_hit_grade_timing_windows() -> Array[Array]:
	return self.get_hit_grade_timing_windows_default()

func get_data_of_hit_grade(hit_grade: StringName) -> Dictionary[String, Variant]:
	return self.get_data_of_hit_grade_default(hit_grade)

func get_all_hit_grade_data() -> Dictionary[StringName, Dictionary]:
	return self.get_all_hit_grade_data_default()

func get_timing_for_too_early_ms() -> float:
	return self.get_timing_for_too_early_ms_default()

func get_timing_for_too_late_ms() -> float:
	return self.get_timing_for_too_late_ms_default()
