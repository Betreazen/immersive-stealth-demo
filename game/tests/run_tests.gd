extends SceneTree
## Интеграционные тесты: запускают настоящую главную сцену без окна и проверяют механики в сборе.
##
## Запуск: godot --headless --path game -s res://tests/run_tests.gd
## Код возврата 0 — все тесты прошли, 1 — есть падения.

const MAIN_SCENE := "res://main.tscn"
const SETTLE_FRAMES := 5
## Пустое место за пределами квартала: тестовые лестницы и бордюры строятся здесь.
const TEST_RIG_ORIGIN := Vector3(200.0, 0.0, 0.0)
## Лестница из спецификации: 6 ступеней по 0,25 м, глубина 0,3 м.
const STAIR_COUNT := 6
const STAIR_RISE := 0.25
const STAIR_DEPTH := 0.3
const CURB_HEIGHT := 0.3
## Подкат: отдельная площадка и низкий потолок (стоя 1,8 м не пройти, в приседе 1,1 м — можно).
const SLIDE_RIG_ORIGIN := Vector3(224.0, 0.0, 0.0)
const LOW_CEILING_HEIGHT := 1.4
## Разгон бегом перед подкатом: 1 с — скорость бега установилась.
const RUN_UP_FRAMES := 60
## Подход к охраннику сзади-сбоку: в секторе «со спины», мимо стены за его спиной.
const BEHIND_SIDE_DEG := 40.0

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
		test_camera_is_interpolated_and_decoupled,
		test_stairs_are_climbed_and_descended_smoothly,
		test_curb_is_stepped_onto_without_jumping,
		test_blink_into_sky_does_not_launch,
		test_takedown_is_forgiving_with_buffered_press,
		test_takedown_blocked_through_fence,
		test_slide_outruns_sneak_and_stays_under_low_ceiling,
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
	# Громкий звук вплотную за спиной. Тихие шаги поодиночке теперь охрану не настораживают.
	var behind := guard.global_position + Vector3(0.0, 1.0, 1.5)
	main.context.stealth.emit_noise(behind, 20.0, &"landing")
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


func test_camera_is_interpolated_and_decoupled() -> bool:
	var main := await _boot()
	_check(
		ProjectSettings.get_setting("physics/common/physics_interpolation") == true,
		"интерполяция физики включена"
	)
	var camera := main.context.player.camera.view_camera()
	_check(camera.top_level, "камера показа — top_level")
	_check(
		camera.physics_interpolation_mode == Node.PHYSICS_INTERPOLATION_MODE_OFF,
		"у камеры показа своя интерполяция (встроенная выключена)"
	)
	# Прицел для геймплея не зависит от покачивания: глаза — над ступнями на высоте глаз.
	var player := main.context.player
	var eye := player.camera.eye_position()
	var flat_offset := Vector2(eye.x - player.global_position.x, eye.z - player.global_position.z)
	_check(flat_offset.length() < 1e-3, "глаза для геймплея над ступнями (без покачивания)")
	return true


func test_stairs_are_climbed_and_descended_smoothly() -> bool:
	var main := await _boot()
	var player := main.context.player
	var origin := TEST_RIG_ORIGIN
	_build_stairs(main, origin, STAIR_COUNT, STAIR_RISE, STAIR_DEPTH)
	var start := origin + Vector3(0.0, 0.0, 1.5)
	player.place_at(start)
	player.rotation.y = 0.0
	await _frames(2)

	# Подъём: вперёд 3 с.
	_drive(main, func(input: PlayerInput) -> void: input.move = Vector2(0.0, -1.0))
	var slow_streak := 0
	var worst_streak := 0
	var first_step_z := origin.z - STAIR_DEPTH
	var walk := 0.0
	for i in 180:
		await physics_frame
		var flat_speed := Vector2(player.velocity.x, player.velocity.z).length()
		if player.global_position.z > origin.z:
			walk = maxf(walk, flat_speed)  # скорость ходьбы на ровном полу перед лестницей
		if player.global_position.z < first_step_z and player.global_position.y < STAIR_RISE * STAIR_COUNT - 0.01:
			slow_streak = slow_streak + 1 if flat_speed < walk * 0.5 else 0
			worst_streak = maxi(worst_streak, slow_streak)
	var risen := player.global_position.y - start.y
	_check(risen >= 1.4, "поднялся по лестнице: %.2f м" % risen)
	_check(worst_streak <= 2, "на ступенях не застревает: %d кадров подряд медленнее половины ходьбы" % worst_streak)

	# Спуск: развернуться и идти вперёд.
	player.rotation.y = PI
	var on_floor_frames := 0
	var max_fall := 0.0
	var frames := 240  # 4 с: площадка наверху и шесть ступеней
	for i in frames:
		await physics_frame
		on_floor_frames += int(player.is_on_floor())
		max_fall = maxf(max_fall, -player.velocity.y)
	_drive(main, Callable())
	_check(player.global_position.y < 0.05, "спустился вниз: %.2f" % player.global_position.y)
	_check(float(on_floor_frames) / frames >= 0.95, "на спуске на полу %d из %d кадров" % [on_floor_frames, frames])
	_check(max_fall < 3.0, "на спуске нет «полёта»: %.2f м/с вниз" % max_fall)
	return true


func test_curb_is_stepped_onto_without_jumping() -> bool:
	var main := await _boot()
	var player := main.context.player
	var origin := TEST_RIG_ORIGIN + Vector3(12.0, 0.0, 0.0)
	_build_stairs(main, origin, 1, CURB_HEIGHT, 3.0)
	player.place_at(origin + Vector3(0.0, 0.0, 0.6))
	player.rotation.y = 0.0
	await _frames(2)
	_drive(main, func(input: PlayerInput) -> void: input.move = Vector2(0.0, -1.0))
	var on_curb := await _wait_for(
		func() -> bool: return player.global_position.y > CURB_HEIGHT - 0.02 and player.is_on_floor(), 30
	)
	_drive(main, Callable())
	_check(on_curb, "на бордюре %.2f м за 0,5 с: высота %.2f" % [CURB_HEIGHT, player.global_position.y])
	return true


func test_blink_into_sky_does_not_launch() -> bool:
	var main := await _boot()
	var spawn := main.level.player_spawn.global_position
	var player := main.context.player
	var eye := spawn + Vector3(0.0, main.context.config.body().stand_eye_height, 0.0)
	for aim: Vector3 in [Vector3.UP, Vector3(0.0, 0.7, -0.7).normalized()]:
		var plan := main.context.traversal.plan_blink(player, spawn, eye, aim, player.exclusions())
		var ok := plan == null or plan.feet.y <= spawn.y + 1.0 + 1e-3
		_check(ok, "прицел %s не уносит в небо: %s" % [aim, "нет плана" if plan == null else str(plan.feet)])
	return true


func test_takedown_is_forgiving_with_buffered_press() -> bool:
	var main := await _boot()
	var player := main.context.player
	var guard := _guard(main, "GateGuardOutside")
	var tuning := _takedown_tuning(main)
	var guard_radius := ((guard.get_node("%Collision") as CollisionShape3D).shape as CapsuleShape3D).radius
	_check(
		guard_radius + main.context.config.body().radius <= tuning.pose_distance,
		"в позе убийства капсулы не пересекаются"
	)
	# Нажатие за 0,1 с до входа в зону: игрок ещё дальше engage_distance.
	# Кадр физики n видит позицию, поставленную после n-го пробуждения теста; нажатие — на первом
	# кадре, вход в зону — через 6 кадров (0,1 с).
	var frame: Array[int] = [0]
	var calls: Array[int] = [0]
	var entry_frame := 7
	_drive(main, func(input: PlayerInput) -> void:
		input.interact_pressed = calls[0] == 0
		calls[0] += 1
	)
	while frame[0] <= entry_frame and not guard.is_incapacitated():
		var distance := tuning.engage_distance + 0.2 if frame[0] < entry_frame else 2.2
		_stand_behind(main, guard, distance)
		await physics_frame
		frame[0] += 1
	_check(guard.is_incapacitated(), "буферизованное нажатие срабатывает при входе в зону")
	_check(frame[0] == entry_frame + 1, "не раньше входа в зону (кадр %d)" % frame[0])
	_drive(main, Callable())
	await _frames(ceili(tuning.snap_time * 60.0) + 2)
	var flat := guard.global_position - player.global_position
	flat.y = 0.0
	_check(absf(flat.length() - tuning.pose_distance) < 0.1, "игрок подтянут в позу: %.2f м" % flat.length())
	return true


func test_takedown_blocked_through_fence() -> bool:
	var main := await _boot()
	var guard := _guard(main, "GateGuardOutside")
	_stand_behind(main, guard, 2.0)
	await _frames(2)
	_check(main.context.player.takedown.candidate == guard, "без забора охранник — кандидат (контроль)")
	var back := guard.global_basis.z
	back.y = 0.0
	back = back.normalized().rotated(Vector3.UP, deg_to_rad(BEHIND_SIDE_DEG))
	var fence := Block.new()
	fence.size = Vector3(3.0, 2.5, 0.1)
	main.level.add_child(fence)
	fence.global_position = guard.global_position + back * 1.4
	fence.global_rotation.y = atan2(back.x, back.z)
	await _frames(2)
	_drive(main, func(input: PlayerInput) -> void: input.interact_pressed = true)
	for i in 30:
		_stand_behind(main, guard, 2.0)
		await physics_frame
	_drive(main, Callable())
	_check(not guard.is_incapacitated(), "через забор тихое убийство невозможно")
	return true


## Бег → присед: подкат уходит дальше, чем присед за то же время; под низким потолком игрок
## не встаёт, даже отпустив присед.
func test_slide_outruns_sneak_and_stays_under_low_ceiling() -> bool:
	var main := await _boot()
	var player := main.context.player
	var origin := SLIDE_RIG_ORIGIN
	_add_block(main, origin + Vector3(0.0, -1.0, -10.0), Vector3(10.0, 1.0, 40.0))
	var tunnel_start := origin.z - 14.0
	_add_block(main, origin + Vector3(0.0, LOW_CEILING_HEIGHT, tunnel_start - 4.0), Vector3(3.0, 0.3, 8.0))
	var start := origin + Vector3(0.0, 0.0, 8.0)

	# Подкат на открытом месте: разгон бегом, затем присед.
	await _settle_at(main, start)
	_drive(main, _run_input.bind(false))
	await _frames(RUN_UP_FRAMES)
	_drive(main, _run_input.bind(true))
	await physics_frame
	_check(player.motor.is_sliding(), "присед на бегу начинает подкат")
	var slide_from := player.global_position
	var slide_frames := 1
	while player.motor.is_sliding() and slide_frames < 120:
		await physics_frame
		slide_frames += 1
	_check(not player.motor.is_sliding(), "подкат кончается сам: %d кадров" % slide_frames)
	var slide_distance := _flat_distance(slide_from, player.global_position)

	# Присед с места столько же времени.
	await _settle_at(main, start)
	_drive(main, func(input: PlayerInput) -> void:
		input.move = Vector2(0.0, -1.0)
		input.crouch = true
	)
	var sneak_from := player.global_position
	await _frames(slide_frames)
	var sneak_distance := _flat_distance(sneak_from, player.global_position)
	_check(
		slide_distance > sneak_distance * 1.5,
		"подкат %.2f м против приседа %.2f м за %d кадров" % [slide_distance, sneak_distance, slide_frames]
	)

	# Подкат под низкий потолок, внутри присед отпущен. Разбег — 6 м до точки, где жмём присед.
	await _settle_at(main, Vector3(origin.x, 0.0, tunnel_start + 8.0))
	_drive(main, _run_input.bind(false))
	var near_tunnel := await _wait_for(func() -> bool: return player.global_position.z <= tunnel_start + 2.0, 120)
	_check(near_tunnel, "добежал до низкого потолка")
	_drive(main, _run_input.bind(true))
	var inside := await _wait_for(func() -> bool: return player.global_position.z <= tunnel_start - 1.0, 60)
	_check(inside, "въехал подкатом под низкий потолок")
	_drive(main, _run_input.bind(false))
	var stood_up := 0
	for i in 60:
		await physics_frame
		if player.global_position.z < tunnel_start - 0.5 and not player.motor.is_crouching():
			stood_up += 1
	_drive(main, Callable())
	_check(stood_up == 0, "под потолком не встаёт: %d кадров стоя" % stood_up)
	_check(not player.motor.is_sliding(), "отпущенный присед кончает подкат")
	_check(absf(player.global_position.y) < 0.05, "тело на полу, а не в потолке: %.2f" % player.global_position.y)
	return true


func test_full_mission_by_takedown_and_extraction() -> bool:
	var main := await _boot()
	var mission: MissionDirector = main.get_node("%Mission")
	var target := _guard(main, "OverseerGraves")
	_check(mission.current_objective().kind == ObjectiveDefinition.Kind.ELIMINATE_TARGETS, "первая задача — устранить цель")

	_stand_behind(main, target, 1.2)
	await _frames(2)
	_check(target.can_be_taken_down_from(main.context.player.global_position), "цель можно устранить со спины")
	var presses: Array[int] = [0]
	_drive(main, func(input: PlayerInput) -> void:
		input.interact_pressed = presses[0] == 0
		presses[0] += 1
	)
	await _frames(SETTLE_FRAMES)
	_check(target.is_incapacitated(), "цель устранена по нажатию")
	_drive(main, Callable())
	var lock_frames := ceili((_takedown_tuning(main).snap_time + _takedown_tuning(main).duration) * 60.0) + 2
	await _frames(lock_frames)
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
	main.context.player.place_at(feet)


## Подменяет ввод игрока: `modifier` получает пустой ввод кадра и заполняет его. Пустой — без ввода.
func _drive(main: Main, modifier: Callable) -> void:
	if not modifier.is_valid():
		main.context.player.input_source = PlayerInput.idle
		return
	main.context.player.input_source = func() -> PlayerInput:
		var input := PlayerInput.new()
		modifier.call(input)
		return input


## Ставит игрока за спиной охранника на `distance` м лицом к нему, со смещением на `side_deg`
## от направления «прямо за спиной» (за спиной у охранника у ворот стоит низкая стена).
func _stand_behind(main: Main, guard: Guard, distance: float, side_deg: float = BEHIND_SIDE_DEG) -> void:
	var back := guard.global_basis.z
	back.y = 0.0
	back = back.normalized().rotated(Vector3.UP, deg_to_rad(side_deg))
	var player := main.context.player
	player.place_at(guard.global_position + back * distance)
	player.rotation.y = atan2(back.x, back.z)


## Ставит игрока в `feet` лицом к −Z и даёт телу постоять без ввода.
func _settle_at(main: Main, feet: Vector3) -> void:
	_drive(main, Callable())
	main.context.player.place_at(feet)
	main.context.player.rotation.y = 0.0
	await _frames(3)


## Бег вперёд; `crouch` — с зажатым приседом (на бегу это подкат).
func _run_input(input: PlayerInput, crouch: bool) -> void:
	input.move = Vector2(0.0, -1.0)
	input.run = true
	input.crouch = crouch


func _flat_distance(a: Vector3, b: Vector3) -> float:
	return Vector2(a.x - b.x, a.z - b.z).length()


func _takedown_tuning(main: Main) -> TakedownTuningView:
	return main.context.config.takedown()


## Строит у точки `origin` пол, лестницу из `count` ступеней (подъём `rise`, глубина `depth`) вдоль −Z
## и длинную площадку наверху.
func _build_stairs(main: Main, origin: Vector3, count: int, rise: float, depth: float) -> void:
	_add_block(main, origin + Vector3(0.0, -1.0, 4.0), Vector3(10.0, 1.0, 30.0))
	for i in count:
		_add_block(main, origin + Vector3(0.0, 0.0, -(i + 0.5) * depth), Vector3(3.0, rise * (i + 1), depth))
	var top_length := 12.0
	_add_block(main, origin + Vector3(0.0, 0.0, -(count * depth + top_length * 0.5)), Vector3(3.0, rise * count, top_length))


func _add_block(main: Main, bottom_center: Vector3, size: Vector3) -> void:
	var block := Block.new()
	block.size = size
	main.level.add_child(block)
	block.global_position = bottom_center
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
