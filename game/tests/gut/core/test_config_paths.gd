extends GutTest
## Все пути настроек, которые запрашивает GDScript, существуют (ADR-0006).
##
## Скрипты объявляют пути константами `*_PATH` вверху файла; тест собирает их простым разбором текста
## во всех `.gd` проекта (кроме `addons/` и `.godot/`) и спрашивает каждый у `GameConfig.get`.
## Пути, собранные из частей (архетип → профиль), проверяются по своим константам-префиксам.

const TUNING_DIRECTORY := "res://data/tuning"
const SKIPPED_DIRECTORIES: Array[String] = ["res://addons", "res://.godot"]
const PATH_CONSTANT := "(?m)^const\\s+([A-Z0-9_]+_PATH)\\s*(?::=|:\\s*String\\s*=)\\s*\"([^\"]+)\""


func test_every_tuning_path_in_scripts_exists() -> void:
	var config := GameConfig.load_from(TUNING_DIRECTORY)
	assert_not_null(config, "настройки загружаются")
	if config == null:
		return
	var paths := _collect_paths("res://")
	assert_gt(paths.size(), 0, "в скриптах есть пути настроек")
	for path: String in paths:
		assert_not_null(config.get(path), "настройка «%s» (%s)" % [path, paths[path]])


func test_get_returns_numbers_and_section_returns_tables() -> void:
	var config := GameConfig.load_from(TUNING_DIRECTORY)
	assert_eq(typeof(config.get("player.locomotion.walk_speed")), TYPE_FLOAT, "число — float")
	assert_eq(typeof(config.get("simulation.perception.max_sensor_updates_per_tick")), TYPE_INT, "целое — int")
	var camera := config.section("player.camera")
	assert_true(camera.has("fov_deg"), "раздел камеры содержит fov_deg")
	assert_eq(camera["fov_deg"], config.get("player.camera.fov_deg"), "раздел и путь дают одно значение")


## Путь → «файл: константа» для всех констант `*_PATH` в скриптах под `directory`.
func _collect_paths(directory: String) -> Dictionary:
	var found := {}
	var regex := RegEx.create_from_string(PATH_CONSTANT)
	for file: String in _scripts(directory):
		var text := FileAccess.get_file_as_string(file)
		for m: RegExMatch in regex.search_all(text):
			found[m.get_string(2)] = "%s: %s" % [file, m.get_string(1)]
	return found


func _scripts(directory: String) -> Array[String]:
	var files: Array[String] = []
	for name: String in DirAccess.get_files_at(directory):
		if name.get_extension() == "gd":
			files.append(directory.path_join(name))
	for name: String in DirAccess.get_directories_at(directory):
		var child := directory.path_join(name)
		if child not in SKIPPED_DIRECTORIES:
			files.append_array(_scripts(child))
	return files
