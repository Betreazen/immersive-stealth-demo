extends SceneTree
## Интеграционные тесты: запускают настоящую главную сцену без окна и проверяют механики в сборе.
##
## Запуск: godot --headless --path game -s res://tests/run_tests.gd
## Код возврата 0 — все тесты прошли, 1 — есть падения.

const MAIN_SCENE := "res://main.tscn"
## Настройки, которые читают тесты (ADR-0006: пути — константами, их проверяет test_config_paths.gd).
const FOV_PATH := "player.camera.fov_deg"
const BODY_RADIUS_PATH := "player.body.radius"
const CROUCH_HEIGHT_PATH := "player.body.crouch_height"
const STAND_EYE_HEIGHT_PATH := "player.body.stand_eye_height"
const SLOW_WALK_SPEED_PATH := "player.locomotion.slow_walk_speed"
const WALK_SPEED_PATH := "player.locomotion.walk_speed"
const RUN_SPEED_PATH := "player.locomotion.run_speed"
const JUMP_VELOCITY_PATH := "player.locomotion.jump_velocity"
const GRAVITY_PATH := "player.locomotion.gravity"
const FALL_DAMAGE_MIN_HEIGHT_PATH := "player.fall_damage.min_height"
const FALL_DAMAGE_LETHAL_HEIGHT_PATH := "player.fall_damage.lethal_height"
const BLINK_MAX_RISE_PATH := "abilities.blink.max_rise"
const BLINK_COOLDOWN_PATH := "abilities.blink.cooldown"
const MANTLE_CLEARANCE_PATH := "abilities.mantle.clearance"
const MANTLE_OPENING_WIDTH_MARGIN_PATH := "abilities.mantle.opening_width_margin"
const GRAB_FALL_SPEED_HIGH_PATH := "abilities.mantle.grab_fall_speed_high"
const GRAB_FALL_SPEED_MAX_PATH := "abilities.mantle.grab_fall_speed_max"
const TAKEDOWN_ENGAGE_DISTANCE_PATH := "abilities.takedown.engage_distance"
const TAKEDOWN_POSE_DISTANCE_PATH := "abilities.takedown.pose_distance"
const TAKEDOWN_SNAP_TIME_PATH := "abilities.takedown.snap_time"
const TAKEDOWN_DURATION_PATH := "abilities.takedown.duration"
const SETTLE_FRAMES := 5
## Пустое место за пределами квартала: тестовые лестницы и бордюры строятся здесь.
const TEST_RIG_ORIGIN := Vector3(200.0, 0.0, 0.0)
## Лестница из спецификации: 6 ступеней по 0,25 м, глубина 0,3 м.
const STAIR_COUNT := 6
const STAIR_RISE := 0.25
const STAIR_DEPTH := 0.3
const CURB_HEIGHT := 0.3
## Подкат: отдельная площадка и низкий потолок: стоя (1,8 м) не пройти, в приседе (1,2 м,
## `player.toml` → `[body] crouch_height`) — можно.
const SLIDE_RIG_ORIGIN := Vector3(224.0, 0.0, 0.0)
const LOW_CEILING_HEIGHT := 1.4
## Разгон бегом перед подкатом: 1 с — скорость бега установилась.
const RUN_UP_FRAMES := 60
## Подход к охраннику сзади-сбоку: в секторе «со спины», мимо стены за его спиной.
const BEHIND_SIDE_DEG := 40.0
## Площадка для проверок перемещения (Р40, Р52, Р53): ровный пол 40 × 40 м за пределами квартала.
const MOVE_RIG_ORIGIN := Vector3(280.0, 0.0, 0.0)
const MOVE_RIG_SIZE := 40.0
## Допуски интеграционных проверок: скорость после разгона, высота прыжка.
const SPEED_TOLERANCE := 0.05
const APEX_TOLERANCE := 0.12
## Кадров на установление скорости режима (1,5 с) и на разгон до 98 % (не дольше 0,25 с).
const SETTLE_SPEED_FRAMES := 90
const TIME_TO_SPEED_LIMIT := 0.25
## Окно-вход по правилу сессии уровня: стена не тоньше 0,5 м, проём 1,3 × 0,9 м.
const WINDOW_NICHE_DEPTH := 0.5
const WINDOW_OPENING := Vector2(0.9, 1.3)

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
		test_speed_modes_and_time_to_speed,
		test_direction_penalty_slows_strafe_and_backpedal,
		test_jump_reaches_two_meters_and_lands_silently,
		test_mantle_type_by_height_and_low_opening_ends_crouched,
		test_in_fall_grab_depends_on_fall_speed,
		test_blink_cooldown_is_one_second,
		test_fall_damage_thresholds,
		test_window_niche_climb_in_and_step_down,
	]
	# `-- --only=имя_теста` — прогнать один тест (отладка).
	var only := ""
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--only="):
			only = arg.trim_prefix("--only=")
	for test in tests:
		if not only.is_empty() and test.get_method() != only:
			continue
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
		_check(float(config.value(FOV_PATH)) > 0.0, "камера получила поле зрения из настроек")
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


## Р40: телепорт поднимает ступни не выше `blink.max_rise` (5 м) над стартом. На крышу 6 м с земли —
## вис на краю (раньше — «встать»); с высоты 1,2 м (ящик) та же крыша в пределе — встаёт.
func test_blink_lands_on_low_roof() -> bool:
	var main := await _boot()
	var max_rise := _tuning(main, BLINK_MAX_RISE_PATH)
	var from_ground := _plan_blink(main, Vector3(-2.0, 0.0, 18.0), Vector3(-9.0, 5.3, 18.0))
	_check(from_ground != null, "с земли к крыше 6 м телепорт возможен")
	if from_ground != null:
		_check(from_ground.outcome == TraversalSolver.OUTCOME_HANG, "с земли — вис (исход %d)" % from_ground.outcome)
		_check(from_ground.feet.y <= max_rise + 1e-3, "ступни не выше %.1f м: %.2f" % [max_rise, from_ground.feet.y])
		_check(from_ground.ledge != null and absf(from_ground.ledge.edge.y - 6.0) < 0.05, "край на высоте крыши")
	var from_crate := _plan_blink(main, Vector3(-2.0, 1.2, 18.0), Vector3(-9.0, 5.3, 18.0))
	_check(from_crate != null, "с высоты 1,2 м телепорт на крышу возможен")
	if from_crate != null:
		_check(from_crate.outcome == TraversalSolver.OUTCOME_STAND, "встаёт на крышу (исход %d)" % from_crate.outcome)
		_check(absf(from_crate.feet.y - 6.0) < 0.05, "ступни на высоте крыши: %.2f" % from_crate.feet.y)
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
		main.context.player, Vector3(-3.9, 0.0, 20.0), Vector3.LEFT, 0.0, main.context.player.exclusions()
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
	var eye := spawn + Vector3(0.0, _tuning(main, STAND_EYE_HEIGHT_PATH), 0.0)
	for aim: Vector3 in [Vector3.UP, Vector3(0.0, 0.7, -0.7).normalized()]:
		var plan := main.context.traversal.plan_blink(player, spawn, eye, aim, player.exclusions())
		var ok := plan == null or plan.feet.y <= spawn.y + 1.0 + 1e-3
		_check(ok, "прицел %s не уносит в небо: %s" % [aim, "нет плана" if plan == null else str(plan.feet)])
	return true


func test_takedown_is_forgiving_with_buffered_press() -> bool:
	var main := await _boot()
	var player := main.context.player
	var guard := _guard(main, "GateGuardOutside")
	var pose_distance := _tuning(main, TAKEDOWN_POSE_DISTANCE_PATH)
	var guard_radius := ((guard.get_node("%Collision") as CollisionShape3D).shape as CapsuleShape3D).radius
	_check(
		guard_radius + _tuning(main, BODY_RADIUS_PATH) <= pose_distance,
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
		var distance := _tuning(main, TAKEDOWN_ENGAGE_DISTANCE_PATH) + 0.2 if frame[0] < entry_frame else 2.2
		_stand_behind(main, guard, distance)
		await physics_frame
		frame[0] += 1
	_check(guard.is_incapacitated(), "буферизованное нажатие срабатывает при входе в зону")
	_check(frame[0] == entry_frame + 1, "не раньше входа в зону (кадр %d)" % frame[0])
	_drive(main, Callable())
	await _frames(ceili(_tuning(main, TAKEDOWN_SNAP_TIME_PATH) * 60.0) + 2)
	var flat := guard.global_position - player.global_position
	flat.y = 0.0
	_check(absf(flat.length() - pose_distance) < 0.1, "игрок подтянут в позу: %.2f м" % flat.length())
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
	while player.motor.is_sliding() and slide_frames < 180:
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


# --- Перемещение (Р40, Р52, Р53) --------------------------------------------------------------------

## Медленный шаг 2, ход 4 (по умолчанию), бег 6,6 м/с; разгон до хода — не дольше 0,25 с.
func test_speed_modes_and_time_to_speed() -> bool:
	var main := await _boot()
	var player := main.context.player
	_build_move_rig(main)
	var modes := [
		[false, true, _tuning(main, SLOW_WALK_SPEED_PATH), "медленный шаг"],
		[false, false, _tuning(main, WALK_SPEED_PATH), "ход"],
		[true, false, _tuning(main, RUN_SPEED_PATH), "бег"],
	]
	for mode: Array in modes:
		await _settle_at(main, MOVE_RIG_ORIGIN)
		var run: bool = mode[0]
		var slow: bool = mode[1]
		var expected: float = mode[2]
		_drive(main, func(input: PlayerInput) -> void:
			input.move = Vector2(0.0, -1.0)
			input.run = run
			input.slow = slow
		)
		var reached_at := -1
		for frame in SETTLE_SPEED_FRAMES:
			await physics_frame
			if reached_at < 0 and _horizontal_speed(player) >= expected * 0.98:
				reached_at = frame + 1
		var speed := _horizontal_speed(player)
		_check(absf(speed - expected) < SPEED_TOLERANCE, "%s: %.2f м/с вместо %.2f" % [mode[3], speed, expected])
		var time := reached_at / float(Engine.physics_ticks_per_second)
		_check(reached_at > 0 and time <= TIME_TO_SPEED_LIMIT, "%s: 98 %% скорости за %.2f с" % [mode[3], time])
	_drive(main, Callable())
	return true


## Вбок ×0,7, назад ×0,8 от хода.
func test_direction_penalty_slows_strafe_and_backpedal() -> bool:
	var main := await _boot()
	var player := main.context.player
	var walk := _tuning(main, WALK_SPEED_PATH)
	_build_move_rig(main)
	for case: Array in [[Vector2(1.0, 0.0), 0.7, "вбок"], [Vector2(0.0, 1.0), 0.8, "назад"]]:
		await _settle_at(main, MOVE_RIG_ORIGIN)
		var move: Vector2 = case[0]
		_drive(main, func(input: PlayerInput) -> void: input.move = move)
		await _frames(SETTLE_SPEED_FRAMES)
		var expected: float = walk * float(case[1])
		var speed := _horizontal_speed(player)
		_check(absf(speed - expected) < SPEED_TOLERANCE, "%s: %.2f м/с вместо %.2f" % [case[2], speed, expected])
	_drive(main, Callable())
	return true


## Прыжок ≈ 2 м при своей гравитации игрока; приземление на тот же уровень бесшумно.
func test_jump_reaches_two_meters_and_lands_silently() -> bool:
	var main := await _boot()
	var player := main.context.player
	_build_move_rig(main)
	await _settle_at(main, MOVE_RIG_ORIGIN)
	var start_y := player.global_position.y
	var frames: Array[int] = [0]
	_drive(main, func(input: PlayerInput) -> void:
		input.jump_pressed = frames[0] == 0
		frames[0] += 1
	)
	var apex := start_y
	var landing_noise := 0.0
	var left_floor := false
	for i in 120:
		await physics_frame
		apex = maxf(apex, player.global_position.y)
		left_floor = left_floor or not player.is_on_floor()
		landing_noise = maxf(landing_noise, player.motor.landing_radius())
		if left_floor and player.is_on_floor():
			break
	_drive(main, Callable())
	var jump_velocity := _tuning(main, JUMP_VELOCITY_PATH)
	var expected := jump_velocity * jump_velocity / (2.0 * _tuning(main, GRAVITY_PATH))
	_check(absf(expected - 2.0) < 0.1, "вершина прыжка по настройкам ≈ 2 м: %.2f" % expected)
	_check(absf(apex - start_y - expected) < APEX_TOLERANCE, "прыжок на %.2f м вместо %.2f" % [apex - start_y, expected])
	_check(left_floor and player.is_on_floor(), "приземлился")
	_check(landing_noise == 0.0, "обычный прыжок бесшумен: радиус %.2f" % landing_noise)
	return true


## Тип подъёма по высоте края; в низкий проём (наименьший — из тела) — забирание кончается в приседе.
func test_mantle_type_by_height_and_low_opening_ends_crouched() -> bool:
	var main := await _boot()
	var player := main.context.player
	var traversal := main.context.traversal
	_build_move_rig(main)
	var cases := [[0.9, TraversalSolver.MANTLE_LOW], [1.4, TraversalSolver.MANTLE_MID], [1.9, TraversalSolver.MANTLE_HIGH]]
	for i in cases.size():
		var height: float = cases[i][0]
		var feet := MOVE_RIG_ORIGIN + Vector3(-12.0 + 4.0 * i, 0.0, 12.0)
		_add_block(main, feet + Vector3(0.0, 0.0, -1.6), Vector3(2.0, height, 2.0))
		await _frames(2)
		var ledge := traversal.find_mantle(player, feet, Vector3.FORWARD, 0.0, player.exclusions())
		_check(ledge != null, "край %.1f м: забраться можно" % height)
		if ledge != null:
			_check(ledge.kind == cases[i][1], "край %.1f м: тип %d" % [height, ledge.kind])
			_check(not ledge.crouch_only, "край %.1f м: встаёт во весь рост" % height)

	# Низкий проём в толстой стене: чуть больше наименьшего, который выводится из тела.
	var opening_h := _tuning(main, CROUCH_HEIGHT_PATH) + _tuning(main, MANTLE_CLEARANCE_PATH) + 0.04
	var opening_w := 2.0 * _tuning(main, BODY_RADIUS_PATH) + _tuning(main, MANTLE_OPENING_WIDTH_MARGIN_PATH) + 0.04
	var sill := 0.9
	var feet := MOVE_RIG_ORIGIN + Vector3(8.0, 0.0, 12.0)
	_build_low_opening(main, feet, sill, opening_h, opening_w)
	await _settle_at(main, feet)
	var opening := traversal.find_mantle(player, feet, Vector3.FORWARD, 0.0, player.exclusions())
	_check(opening != null and opening.crouch_only, "в проём %.2f × %.2f м — только в приседе" % [opening_h, opening_w])
	if opening == null:
		return true
	var presses: Array[int] = [0]
	_drive(main, func(input: PlayerInput) -> void:
		input.jump_pressed = presses[0] == 0
		presses[0] += 1
	)
	await _frames(ceili(opening.duration * Engine.physics_ticks_per_second) + 10)
	_drive(main, Callable())
	_check(absf(player.global_position.y - sill) < 0.05, "забрался на подоконник: %.2f" % player.global_position.y)
	_check(player.motor.is_crouching(), "в проёме — в приседе")
	_check(not player.can_stand(), "встать в проёме негде")
	return true


## В падении быстрее 10 м/с ловятся только края от 1,5 м, быстрее 20 м/с — никакие.
func test_in_fall_grab_depends_on_fall_speed() -> bool:
	var main := await _boot()
	var player := main.context.player
	var traversal := main.context.traversal
	var grab_high := _tuning(main, GRAB_FALL_SPEED_HIGH_PATH)
	var grab_max := _tuning(main, GRAB_FALL_SPEED_MAX_PATH)
	_build_move_rig(main)
	var low_feet := MOVE_RIG_ORIGIN + Vector3(-12.0, 0.0, -10.0)
	var high_feet := MOVE_RIG_ORIGIN + Vector3(-6.0, 0.0, -10.0)
	_add_block(main, low_feet + Vector3(0.0, 0.0, -1.6), Vector3(2.0, 1.0, 2.0))
	_add_block(main, high_feet + Vector3(0.0, 0.0, -1.6), Vector3(2.0, 1.9, 2.0))
	await _frames(2)
	var skip := player.exclusions()
	var slow := grab_high - 2.0
	var fast := (grab_high + grab_max) * 0.5
	var too_fast := grab_max + 2.0
	_check(traversal.find_mantle(player, low_feet, Vector3.FORWARD, slow, skip) != null, "медленно — низкий край ловится")
	_check(traversal.find_mantle(player, low_feet, Vector3.FORWARD, fast, skip) == null, "быстро — низкий не ловится")
	_check(traversal.find_mantle(player, high_feet, Vector3.FORWARD, fast, skip) != null, "быстро — высокий ловится")
	_check(traversal.find_mantle(player, high_feet, Vector3.FORWARD, too_fast, skip) == null, "очень быстро — никакой")
	return true


## Перезарядка телепорта 1 с: второй рывок через 0,5 с не начинается, через 1,2 с — начинается.
func test_blink_cooldown_is_one_second() -> bool:
	var main := await _boot()
	var player := main.context.player
	var cooldown := _tuning(main, BLINK_COOLDOWN_PATH)
	_check(absf(cooldown - 1.0) < 1e-6, "перезарядка 1 с: %.2f" % cooldown)
	_build_move_rig(main)
	await _settle_at(main, MOVE_RIG_ORIGIN + Vector3(0.0, 0.0, 15.0))
	# Взгляд вниз: прицел попадает в пол площадки в нескольких метрах впереди.
	player.camera.apply_look(Vector2(0.0, 200.0), player)
	var tick := Engine.physics_ticks_per_second
	var presses: Array[int] = [0, ceili(0.5 * tick), ceili(1.2 * tick)]
	var frame: Array[int] = [0]
	_drive(main, func(input: PlayerInput) -> void:
		input.blink_held = frame[0] in presses
		frame[0] += 1
	)
	var started: Array[bool] = [false, false, false]
	for i: int in presses[2] + 6:
		await physics_frame
		if player.is_in_state(player.traverse_state):
			for p in presses.size():
				if frame[0] - 1 >= presses[p] and frame[0] - 1 <= presses[p] + 4:
					started[p] = true
	_drive(main, Callable())
	player.camera.apply_look(Vector2(0.0, -200.0), player)
	_check(started[0], "первый рывок начался")
	_check(not started[1], "через 0,5 с рывка нет (перезарядка)")
	_check(started[2], "через 1,2 с рывок снова доступен")
	return true


## Урон от падения (Р53): 5 м — ничего, 10 м — ранен, 20 м — смерть и провал миссии.
func test_fall_damage_thresholds() -> bool:
	var config := GameConfig.load_from("res://data/tuning")
	var min_height: float = config.value(FALL_DAMAGE_MIN_HEIGHT_PATH)
	var lethal_height: float = config.value(FALL_DAMAGE_LETHAL_HEIGHT_PATH)
	_check(absf(min_height - 8.0) < 1e-6 and absf(lethal_height - 17.0) < 1e-6, "пороги 8 / 17 м")
	for case: Array in [[5.0, 0, false], [10.0, 1, false], [20.0, 0, true]]:
		var main := await _boot()
		var player := main.context.player
		var mission: MissionDirector = main.get_node("%Mission")
		_build_move_rig(main)
		var hurts: Array[float] = []
		var fail_keys: Array[StringName] = []
		player.fall_hurt.connect(func(severity: float) -> void: hurts.append(severity))
		mission.failed.connect(func(key: StringName) -> void: fail_keys.append(key))
		_drive(main, Callable())
		player.place_at(MOVE_RIG_ORIGIN + Vector3(0.0, float(case[0]), 0.0))
		# Сразу после переноса `is_on_floor()` ещё старый (стоял на точке появления): ждём полёта.
		await _wait_for(func() -> bool: return not player.is_on_floor(), 10)
		await _wait_for(func() -> bool: return player.is_on_floor(), 180)
		await _frames(2)
		var height: float = case[0]
		_check(player.is_on_floor(), "%.0f м: приземлился (высота %.2f)" % [height, player.global_position.y])
		_check(hurts.size() == int(case[1]), "%.0f м: ранений %d" % [height, hurts.size()])
		var lethal: bool = case[2]
		_check(mission.is_finished() == lethal, "%.0f м: миссия %s" % [height, "провалена" if lethal else "идёт"])
		if lethal:
			_check(fail_keys == [&"HUD_MISSION_FAILED_FALL"], "%.0f м: причина — падение: %s" % [height, fail_keys])
		await _teardown()
	return true


## Вопрос сессии уровня: окно-вход со стеной 0,5 м, проём 1,3 × 0,9 м, комната ниже подоконника на 0,6
## и 1,5 м. Игрок забирается в нишу (в приседе), затем шагает в комнату и встаёт, не застревая.
func test_window_niche_climb_in_and_step_down() -> bool:
	var main := await _boot()
	var player := main.context.player
	_build_move_rig(main)
	# Подоконник выше пола площадки, чтобы комната ниже на 1,5 м оставалась над её полом.
	var sill := 1.6
	var drops := [0.6, 1.5]
	for i in drops.size():
		var drop: float = drops[i]
		var feet := MOVE_RIG_ORIGIN + Vector3(-12.0 + 8.0 * i, 0.0, -2.0)
		_build_window_niche(main, feet, sill, WINDOW_NICHE_DEPTH, drop)
		await _settle_at(main, feet)
		var ledge := main.context.traversal.find_mantle(player, feet, Vector3.FORWARD, 0.0, player.exclusions())
		_check(ledge != null and ledge.crouch_only, "комната ниже на %.1f м: в нишу — в приседе" % drop)
		if ledge == null:
			continue
		var presses: Array[int] = [0]
		_drive(main, func(input: PlayerInput) -> void:
			input.jump_pressed = presses[0] == 0
			presses[0] += 1
		)
		await _frames(ceili(ledge.duration * Engine.physics_ticks_per_second) + 10)
		_check(player.motor.is_crouching(), "%.1f м: в нише присел" % drop)
		# Шаг вперёд с подоконника в комнату, присед не зажат.
		_drive(main, func(input: PlayerInput) -> void: input.move = Vector2(0.0, -1.0))
		var room_y := sill - drop
		var landed := await _wait_for(
			func() -> bool: return player.is_on_floor() and absf(player.global_position.y - room_y) < 0.05, 120
		)
		await _frames(30)
		_drive(main, Callable())
		_check(landed, "%.1f м: спустился в комнату (высота %.2f)" % [drop, player.global_position.y])
		_check(not player.motor.is_crouching(), "%.1f м: в комнате встал" % drop)
		_check(not main.get_node("%Mission").is_finished(), "%.1f м: без урона и провала" % drop)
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
	var lock_frames := ceili((_tuning(main, TAKEDOWN_SNAP_TIME_PATH) + _tuning(main, TAKEDOWN_DURATION_PATH)) * 60.0) + 2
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
		var ledge := traversal.find_mantle(player, steps[i], Vector3.FORWARD, 0.0, skip)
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
# Общие помощники — в tests/support/scene_helpers.gd (SceneHelpers); здесь тонкие обёртки под прежними
# именами. Помощники, нужные только этому раннеру, остаются ниже.

func _boot() -> Main:
	return await SceneHelpers.boot(self, MAIN_SCENE, SETTLE_FRAMES)


func _teardown() -> void:
	await SceneHelpers.teardown(self)


func _guard(main: Main, guard_name: String) -> Guard:
	return SceneHelpers.guard(main, guard_name)


func _place_player(main: Main, feet: Vector3) -> void:
	SceneHelpers.place_player(main, feet)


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


func _horizontal_speed(player: Player) -> float:
	return Vector2(player.velocity.x, player.velocity.z).length()


## Ровный пол площадки перемещения.
func _build_move_rig(main: Main) -> void:
	_add_block(main, MOVE_RIG_ORIGIN + Vector3(0.0, -1.0, 0.0), Vector3(MOVE_RIG_SIZE, 1.0, MOVE_RIG_SIZE))


## Толстая стена с проёмом перед ступнями `feet` (по −Z): подоконник `sill`, проём `height` × `width`,
## за проёмом — пол на высоте подоконника.
func _build_low_opening(main: Main, feet: Vector3, sill: float, height: float, width: float) -> void:
	var face := feet.z - 0.6
	var depth := 1.4
	var wall_center := Vector3(feet.x, 0.0, face - depth * 0.5)
	_add_block(main, Vector3(feet.x, 0.0, face - 3.0), Vector3(6.0, sill, 6.0))
	_add_block(main, wall_center + Vector3(0.0, sill + height, 0.0), Vector3(6.0, 1.0, depth))
	var jamb := (6.0 - width) * 0.5
	for side: float in [-1.0, 1.0]:
		var x := side * (width * 0.5 + jamb * 0.5)
		_add_block(main, wall_center + Vector3(x, sill, 0.0), Vector3(jamb, height, depth))


## Окно-вход перед ступнями `feet` (по −Z): стена толщиной `depth` с проёмом `WINDOW_OPENING` над
## подоконником `sill`, за стеной — комната с полом на `drop` ниже подоконника.
func _build_window_niche(main: Main, feet: Vector3, sill: float, depth: float, drop: float) -> void:
	var face := feet.z - 0.6
	var wall := Vector3(feet.x, 0.0, face - depth * 0.5)
	var width := WINDOW_OPENING.x
	var height := WINDOW_OPENING.y
	# Пол комнаты: верх на sill − drop, комната 6 × 6 м за стеной.
	_add_block(main, Vector3(feet.x, sill - drop - 1.0, face - depth - 3.0), Vector3(6.0, 1.0, 6.0))
	_add_block(main, wall, Vector3(6.0, sill, depth))
	_add_block(main, wall + Vector3(0.0, sill + height, 0.0), Vector3(6.0, 1.0, depth))
	var jamb := (6.0 - width) * 0.5
	for side: float in [-1.0, 1.0]:
		_add_block(main, wall + Vector3(side * (width * 0.5 + jamb * 0.5), sill, 0.0), Vector3(jamb, height, depth))


func _flat_distance(a: Vector3, b: Vector3) -> float:
	return Vector2(a.x - b.x, a.z - b.z).length()


## Число из настроек по пути (`*_PATH` вверху файла).
func _tuning(main: Main, path: String) -> float:
	return main.context.config.value(path)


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
	var eye := feet + Vector3(0.0, _tuning(main, STAND_EYE_HEIGHT_PATH), 0.0)
	return main.context.traversal.plan_blink(player, feet, eye, (aim_at - eye).normalized(), player.exclusions())


func _frames(count: int) -> void:
	await SceneHelpers.frames(self, count)


func _wait_for(condition: Callable, max_frames: int) -> bool:
	return await SceneHelpers.wait_for(self, condition, max_frames)


func _check(condition: bool, message: String) -> void:
	if condition:
		return
	_test_failed = true
	_failures.append("%s: %s" % [_test_name, message])
