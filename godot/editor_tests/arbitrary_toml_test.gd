@tool
extends EditorScript


func _run() -> void:
	var tcdt := TomlCompatDateTime.from_date_time_offset(
		TomlCompatDate.from_year_month_dat(
			2026, 12, 26
		),
		TomlCompatTime.from_h_m_s_ns(6, 46, 15, 0),
		null
	)
	var toml_string := AnyTomlConverter.dict_to_toml_string_pretty({
		"my_int": 1234,
		"my_float": 12.34,
		"my_string": "meow",
		"my_bool": true,
		"my_time": tcdt,
		"my_array": [
			42,
			6.7,
			"test",
			false,
			{
				"something": 12,
				"some_time": tcdt,
			}
		],
		"array_of_tables": [
			{"qwerty": true, "sample": "somestring"},
			{"qwerty": false, "sample": "otherstring"}
		]
	})
	print(toml_string)
	print(AnyTomlConverter.arbitrary_toml_to_dict(toml_string))
