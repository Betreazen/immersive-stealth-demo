extends SceneTree
## Интеграционные тесты: запускают настоящую главную сцену без окна и проверяют механики в сборе.
##
## Запуск: godot --headless --path game -s res://tests/run_tests.gd
## Код возврата 0 — все тесты прошли, 1 — есть падения.

const MAIN_SCENE := "res://main.tscn"
const SETTLE_FRAMES := 5

var _failures: Array[String] = []
var _passed: int = 0
var _test_name: String = ""
var _test_failed: bool = false


func _initialize() -> void:
	_run_all.call_deferred()


func _run_all() -> void:
	var tests: Array[Callable] = [
		test_config_loads,
		test_level_boots_with_guards_on_patrol,
		test_guard_spots_player_in_the_open,
		test_wall_blocks_sight,
		test_noise_makes_guard_suspicious,
		test_blink_lands_on_low_roof,
		test_blink_hangs_on_far_ledge,
		test_mantle_onto_crate,
		test_full_mission_by_takedown_and_extraction,
		test_level_routes_are_traversable,
	]
	for test in tests:
		_test_name = test.get_method()
		_test_failed = false
		var completed: Variant = await test.call()
		if completed != true:
			_check(false, "тест прервался ошибкой выполнения")
		await _teardown()
		if _test_failed:
			print("  FAIL ", _test_name)
		else:
			_passed += 1
			print("  ok   ", _test_name)
	print("\n%d passed, %d failed" % [_passed, _failures.size()])
	for failure in _failures:
		print("  - ", failure)
	quit(1 if not _failures.is_empty() else 0)


# --- Тесты ---------------------------------------------------------------------------------------

func test_config_loads() -> bool:
	var config := GameConfig.load_from("res://data/tuning")
	_check(config != null, "настройки загружаются")
	if config != null:
		_check(config.camera().fov_deg > 0.0, "камера получила поле зрения из настроек")
		_check(config.has_archetype(&"guard"), "есть архетип guard")
	return true


func test_level_boots_with_guards_on_patrol() -> bool:
	var main := await _boot()
	_check(main.context.guards.size() == 6, "на уровне 6 персонажей, найдено %d" % main.context.guards.size())
	_check(main.context.stealth.sensor_count() == 6, "все датчики зарегистрированы")
	var courtyard := _guard(main, "CourtyardGuard")
	var start := courtyard.global_position
	await _frames(60 * 5)
	_check(courtyard.global_position.distance_to(start) > 1.0, "охранник двора пошёл по маршруту (навигация работает)")
	return true


func test_guard_spots_player_in_the_open() -> bool:
	var main := await _boot()
	var guard := _guard(main, "GateGuardOutside")
	_place_player(main, guard.global_position + Vector3(0.0, 0.0, -2.5))
	var reached_alert := await _wait_for(
		func() -> bool: return guard.sensor.state() == StealthSensor.STATE_ALERTED, 60 * 3
	)
	_check(reached_alert, "игрок прямо перед охранником вызывает тревогу")
	var mission_failed := await _wait_for(func() -> bool: return main.get_node("%Mission").is_finished(), 60 * 3)
	_check(mission_failed, "поднявший тревогу охранник хватает игрока")
	return true


func test_wall_blocks_sight() -> bool:
	var main := await _boot()
	var guard := _guard(main, "GateGuardOutside")
	# За стеной усадьбы, прямо по линии взгляда охранника.
	_place_player(main, Vector3(guard.global_position.x, 0.0, -18.5))
	await _frames(60 * 2)
	_check(guard.sensor.state() == StealthSensor.STATE_UNAWARE, "стена закрывает обзор")
	return true


func test_noise_makes_guard_suspicious() -> bool:
	var main := await _boot()
	var guard := _guard(main, "GateGuardOutside")
	_place_player(main, Vector3(0.0, 0.0, 37.0))
	var behind := guard.global_position + Vector3(0.0, 1.0, 3.0)
	main.context.stealth.emit_noise(behind, 6.0, &"test")
	var reacted := await _wait_for(
		func() -> bool: return guard.sensor.state() != StealthSensor.STATE_UNAWARE, 30
	)
	_check(reacted, "шум за спиной настораживает охранника")
	_check(guard.sensor.has_focus() and guard.sensor.focus().distance_to(behind) < 0.01, "внимание на источнике шума")
	return true


func test_blink_lands_on_low_roof() -> bool:
	var main := await _boot()
	var feet := Vector3(-2.0, 0.0, 18.0)
	var plan := _plan_blink(main, feet, Vector3(-9.0, 5.3, 18.0))
	_check(plan != null, "телепорт на крышу возможен")
	if plan != null:
		_check(plan.outcome == TraversalSolver.OUTCOME_STAND, "встаёт на крышу (исход %d)" % plan.outcome)
		_check(absf(plan.feet.y - 6.0) < 0.05, "ступни на высоте крыши: %.2f" % plan.feet.y)
	return true


func test_blink_hangs_on_far_ledge() -> bool:
	var main := await _boot()
	var feet := Vector3(2.0, 0.0, 18.0)
	var plan := _plan_blink(main, feet, Vector3(-9.0, 5.5, 18.0))
	_check(plan != null, "телепорт к дальнему уступу возможен")
	if plan != null:
		_check(plan.outcome == TraversalSolver.OUTCOME_HANG, "дальности не хватает — вис (исход %d)" % plan.outcome)
		_check(plan.ledge != null and absf(plan.ledge.edge.y - 6.0) < 0.05, "край уступа на высоте крыши")
	return true


func test_mantle_onto_crate() -> bool:
	var main := await _boot()
	var ledge := main.context.traversal.find_mantle(
		main.context.player, Vector3(-3.9, 0.0, 20.0), Vector3.LEFT, main.context.player.exclusions()
	)
	_check(ledge != null, "на ящик можно забраться")
	if ledge != null:
		_check(absf(ledge.top_feet.y - 1.2) < 0.05, "встаёт на верх ящика: %.2f" % ledge.top_feet.y)
	return true


func test_full_mission_by_takedown_and_extraction() -> bool:
	var main := await _boot()
	var mission: MissionDirector = main.get_node("%Mission")
	var target := _guard(main, "OverseerGraves")
	_check(mission.current_objective().kind == ObjectiveDefinition.Kind.ELIMINATE_TARGETS, "первая задача — устранить цель")

	_place_player(main, target.global_position + Vector3(0.0, 0.0, 1.2))
	await _frames(2)
	_check(target.can_be_taken_down_from(main.context.player.global_position), "цель можно устранить со спины")
	main.context.player.start_takedown(target)
	await _frames(SETTLE_FRAMES)
	_check(target.is_incapacitated(), "цель устранена")
	_check(mission.current_objective().kind == ObjectiveDefinition.Kind.REACH_EXTRACTION, "следующая задача — эвакуация")

	await _frames(60 * 2)
	_place_player(main, Vector3(0.0, 0.0, 41.0))
	var done := await _wait_for(func() -> bool: return mission.is_finished(), 60)
	_check(done, "в зоне эвакуации миссия завершается")
	return true


func test_level_routes_are_traversable() -> bool:
	var main := await _boot()
	var traversal := main.context.traversal
	var player := main.context.player
	var skip := player.exclusions()

	# Восточный лаз под стеной усадьбы: только в приседе.
	var crawl := Vector3(26.5, 0.0, -29.0)
	_check(traversal.body_fits(player, crawl, true, skip), "в лаз можно пролезть в приседе")
	_check(not traversal.body_fits(player, crawl, false, skip), "в полный рост в лаз не пройти")

	# Наземный маршрут к цели: ящик → высокий ящик → терраса.
	var steps: Array[Vector3] = [Vector3(3.75, 0.0, -24.9), Vector3(3.75, 1.2, -26.0), Vector3(3.75, 2.4, -28.1)]
	var heights: Array[float] = [1.2, 2.4, 4.1]
	for i in steps.size():
		var ledge := traversal.find_mantle(player, steps[i], Vector3.FORWARD, skip)
		_check(ledge != null and absf(ledge.top_feet.y - heights[i]) < 0.05, "ступень %d к террасе проходима" % i)

	# У патрулей на крыше и на террасе есть навигация.
	for guard_name: String in ["RooftopGuard", "OverseerGraves"]:
		var guard := _guard(main, guard_name)
		var route := guard.patrol_route.points()
		var map := guard.get_world_3d().navigation_map
		var path := NavigationServer3D.map_get_path(map, route[0].global_position, route[1].global_position, true)
		_check(path.size() >= 2, "у %s есть путь по маршруту" % guard_name)
	return true


# --- Помощники -----------------------------------------------------------------------------------

func _boot() -> Main:
	var main := (load(MAIN_SCENE) as PackedScene).instantiate() as Main
	root.add_child(main)
	await _frames(SETTLE_FRAMES)
	return main


func _teardown() -> void:
	for child in root.get_children():
		if child is Main:
			child.queue_free()
	await process_frame
	await process_frame


func _guard(main: Main, guard_name: String) -> Guard:
	return main.level.get_node("Actors/" + guard_name) as Guard


func _place_player(main: Main, feet: Vector3) -> void:
	var player := main.context.player
	player.global_position = feet
	player.velocity = Vector3.ZERO


func _plan_blink(main: Main, feet: Vector3, aim_at: Vector3) -> BlinkPlanView:
	var player := main.context.player
	var eye := feet + Vector3(0.0, main.context.config.body().stand_eye_height, 0.0)
	return main.context.traversal.plan_blink(player, feet, eye, (aim_at - eye).normalized(), player.exclusions())


func _frames(count: int) -> void:
	for i in count:
		await physics_frame


func _wait_for(condition: Callable, max_frames: int) -> bool:
	for i in max_frames:
		if condition.call():
			return true
		await physics_frame
	return bool(condition.call())


func _check(condition: bool, message: String) -> void:
	if condition:
		return
	_test_failed = true
	_failures.append("%s: %s" % [_test_name, message])
