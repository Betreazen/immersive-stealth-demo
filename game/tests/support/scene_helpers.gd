class_name SceneHelpers
extends RefCounted
## Общие помощники тестов на сцене: загрузка уровня, ожидание кадров, уборка, доступ к актёрам.
## Вынесены из `tests/run_tests.gd` без изменения логики (шаг М0, ADR-0021). Ими пользуются
## `run_tests.gd`, позже — GUT-тесты (М1, М12). Переезд `harbor_level_tests.gd` — М11в.


## Загружает сцену `scene_path` (корень — `Main`), добавляет в `tree.root` и ждёт `settle_frames`
## физических кадров.
static func boot(tree: SceneTree, scene_path: String, settle_frames: int) -> Main:
	var main := (load(scene_path) as PackedScene).instantiate() as Main
	tree.root.add_child(main)
	await frames(tree, settle_frames)
	return main


## Удаляет все `Main` из `tree.root` и ждёт два кадра, пока они освободятся.
static func teardown(tree: SceneTree) -> void:
	for child in tree.root.get_children():
		if child is Main:
			child.queue_free()
	await tree.process_frame
	await tree.process_frame


## Охранник `guard_name` из узла `Actors` уровня; ошибка Godot, если такого узла нет.
static func guard(main: Main, guard_name: String) -> Guard:
	return main.level.get_node("Actors/" + guard_name) as Guard


## Ставит игрока ступнями в `feet` через `Player.place_at`: скорость и движение сброшены, камера
## и интерполяция подтянуты к телу.
static func place_player(main: Main, feet: Vector3) -> void:
	main.context.player.place_at(feet)


## Ждёт `count` физических кадров.
static func frames(tree: SceneTree, count: int) -> void:
	for i in count:
		await tree.physics_frame


## Ждёт, пока `condition` вернёт true, не дольше `max_frames` физических кадров.
## Возвращает значение условия на выходе.
static func wait_for(tree: SceneTree, condition: Callable, max_frames: int) -> bool:
	for i in max_frames:
		if condition.call():
			return true
		await tree.physics_frame
	return bool(condition.call())
