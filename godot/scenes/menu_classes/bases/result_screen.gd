class_name ResultScreen
extends Node

@export var judgement_provider: JudgementProvider ## Needs to be set before _ready; call inject_data
@export var chart_data: GdChartData ## Needs to be set before _ready; call inject_data
## Array<T<StringName, Variant>>
##
## where T: Dictionary, and has the following fields:
##
## &"orig_time": float
##
## &"diff": float
##
## &"hit_data": NoteHitData
##
## Needs to be set before _ready; call inject_data
@export var notes_hit_history: Array[Dictionary]
@export var chart_pth: String
@export var cfg_modifiers: Dictionary[StringName, Variant]
@export var gauge_info: Dictionary[StringName, Variant]


func inject_data(
	judgement_provider_: JudgementProvider,
	chart_data_: GdChartData,
	notes_hit_history_: Array[Dictionary],
	chart_pth_: String,
	cfg_modifiers_: Dictionary[StringName, Variant],
	gauge_info_: Dictionary[StringName, Variant],
) -> ResultScreen:
	judgement_provider = judgement_provider_
	chart_data = chart_data_
	notes_hit_history = notes_hit_history_
	chart_pth = chart_pth_
	cfg_modifiers = cfg_modifiers_
	gauge_info = gauge_info_
	return self


## This should be call_deferred in _ready
func then_boot() -> void:
	# do work here
	pass
