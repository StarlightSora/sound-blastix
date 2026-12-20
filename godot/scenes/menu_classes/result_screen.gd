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

func inject_data(
	_judgement_provider: JudgementProvider,
	_chart_data: GdChartData,
	_notes_hit_history: Array[Dictionary]
) -> ResultScreen:
	judgement_provider = _judgement_provider
	chart_data = _chart_data
	notes_hit_history = _notes_hit_history
	return self

## This should be call_deferred
func then_boot() -> void:
	# do work here
	pass
