@tool
extends EditorScript


# Called when the script is executed (using File -> Run in Script Editor).
func _run() -> void:
	# NOTE: this still freezes, in game we should cache the iterator and call .advance() incrementally
	GamePathHelper.migrate_ksh_kson_folder(null, null, 0).drain(true)
	
