extends JudgementProvider

static var judgement_timings_ms: Array[Array] = [
	[34.0, &"S"],
	[64.0, &"A"],
	[117.0, &"B"],
	[184.0, &"C"],
	[267.0, &"D"],
	[351.0, &"E"],
	[INF, &"F"],
]
static var timing_for_bad_ms: float = -351.0
static var timing_for_miss_ms: float = 201.0
static var judgement_grade_data: Dictionary[StringName, Dictionary] = {
	&"S": {
		"ident": "S-CRITICAL",
		"col": Color(1.0, 1.0, 1.0),
		"accuracy_percent": 101.0,
		"should_keep_chain": true,
		"gradient_cpy": null, # TODO
	},
	&"A": {
		"ident": "CRITICAL",
		"col": Color(1.0, 1.0, 0.7),
		"accuracy_percent": 100.0,
		"should_keep_chain": true,
	},
	&"B": {
		"ident": "HIT",
		"col": Color(1.0, 0.7, 1.0),
		"accuracy_percent": 75.0,
		"should_keep_chain": true,
	},
	&"C": {
		"ident": "NEAR",
		"col": Color(0.7, 1.0, 1.0),
		"accuracy_percent": 50.0,
		"should_keep_chain": true,
	},
	&"D": {
		"ident": "FAR",
		"col": Color(0.7, 1.0, 0.7),
		"accuracy_percent": 25.0,
		"should_keep_chain": true,
	},
	&"E": {
		"ident": "ERROR",
		"col": Color(1.0, 0.5, 0.5),
		"accuracy_percent": 0.0,
		"should_keep_chain": false,
	},
	&"F": {
		"ident": "ERROR",
		"col": Color(1.0, 0.5, 0.5),
		"accuracy_percent": 0.0,
		"should_keep_chain": false,
	},
}


func diff_ms_to_hit_grade(diff_ms: float) -> StringName:
	if diff_ms > timing_for_miss_ms:
		return judgement_timings_ms[judgement_timings_ms.size() - 1][1]
	var abs_diff_ms := absf(diff_ms)
	for entry in judgement_timings_ms:
		if abs_diff_ms <= entry[0]:
			return entry[1]
	return judgement_timings_ms[judgement_timings_ms.size() - 1][1]

func get_hit_grade_timing_windows() -> Array[Array]:
	return judgement_timings_ms

func get_data_of_hit_grade(hit_grade: StringName) -> Dictionary[String, Variant]:
	return judgement_grade_data[hit_grade]

func get_all_hit_grade_data() -> Dictionary[StringName, Dictionary]:
	return judgement_grade_data

func get_timing_for_bad_ms() -> float:
	return timing_for_bad_ms

func get_timing_for_miss_ms() -> float:
	return timing_for_miss_ms
