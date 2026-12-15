extends GutTest
## Эталонные тесты стелса до миграции (М1): зрение, слух, тревога, тела и правила директора на
## своём стенде (`tests/support/stealth_stand.tscn`). Ожидаемые числа — фактические значения
## нынешнего кода, снятые калибровочным прогоном, а не «как должно быть».
##
## Калибровка: переменная окружения STEALTH_BASELINE_CALIBRATE=1 печатает все замеры строками
## `CALIBRATE <имя> <значение>`.

## Допуск по времени, с: не меньше 2 / sensor_update_hz (12 Гц → 0,167 с) и не больше 0,25 с.
const TIME_TOLERANCE := 0.2
## Сколько ждать «ничего не происходит», с.
const QUIET_SECONDS := 5.0
## Предел ожидания события, с.
const MAX_WAIT := 10.0

## Заметность неподвижного игрока (`player.toml` → `[exposure]`).
const EXPOSURE_STANDING := 1.0
const EXPOSURE_CROUCHED := 0.5
const NEAR_DISTANCE := 3.0
const PERIPHERY_DISTANCE := 6.0
const PERIPHERY_ANGLE_DEG := 40.0
const BEHIND_DISTANCE := 4.0
const WALL_DISTANCE := 5.0
const WALL_SIZE := Vector3(4.0, 3.0, 0.5)
## Насколько за пределом дальнего конуса стоит игрок, м.
const BEYOND_FAR := 1.0
## Доли радиуса шага: внутри и снаружи.
const INSIDE_RADIUS := 0.8
const OUTSIDE_RADIUS := 1.2
## Высота шума шага — грудь стоящего игрока (`player.gd` шумит из груди), м.
const STEP_NOISE_HEIGHT := 0.9
## Присед за спиной: дальше периферийного зрения (1 м), туда-сюда поперёк.
const CROUCH_BEHIND_DISTANCE := 2.5
const CROUCH_SWEEP_SECONDS := 1.0
## Шум за стеной: радиус, м (шум на высоте уха).
const MUFFLED_RADIUS := 10.0
## Шум неизвестного вида: вплотную за спиной, раз в четверть секунды.
const LOUD_RADIUS := 10.0
const LOUD_DISTANCE := 1.5
const LOUD_INTERVAL := 0.25
const UNKNOWN_KIND := &"m1_unknown_kind"
## Сколько держать игрока в погоне перед устранением, с: больше паузы между криками (6 с).
const CHASE_BEFORE_BODY := 6.5
const CHASE_DISTANCE := 6.0
## Сколько смотреть на тело после первого крика, с: больше паузы между криками.
const BODY_WATCH_SECONDS := 8.0

# Ожидаемые времена, с: фактические значения на коммите c25fdf3, допуск ±TIME_TOLERANCE.
# Калибровка (5 + 10 прогонов) дала одинаковые числа до кадра: время считается в физических
# кадрах, а датчики обновляются по кругу детерминированно.
## 3 м прямо, стоя: заметность 1,0 × ближний конус 1,1/с.
const NEAR_STANDING_SUSPICIOUS := 0.233
const NEAR_STANDING_ALERTED := 0.9
## То же присев: заметность 0,5.
const NEAR_CROUCHED_SUSPICIOUS := 0.4
const NEAR_CROUCHED_ALERTED := 1.9
## 15,5 м прямо (середина дальнего конуса). Тревога раньше 1 / 0,275 с: настороже охранник
## идёт проверять и входит в ближний конус.
const FAR_STANDING_SUSPICIOUS := 0.733
const FAR_STANDING_ALERTED := 3.067
## 6 м под 40° (внутри ближнего конуса 50°, вне дальнего 24°): как прямо.
const PERIPHERY_SUSPICIOUS := 0.233
const PERIPHERY_ALERTED := 0.9
## Шаги игрока, снятые с его ходьбы: радиус (м, `noise.toml` walk_radius / run_radius) и шаг (с).
const WALK_STEP_RADIUS := 3.5
const WALK_STEP_INTERVAL := 0.367
## Шаги на 0,8 радиуса за спиной: 0,05 подозрения за шаг, «настороже» с четвёртого шага.
const WALK_INSIDE_SUSPICIOUS := 1.5
const RUN_STEP_RADIUS := 9.0
const RUN_STEP_INTERVAL := 0.317
const RUN_INSIDE_SUSPICIOUS := 1.0
## Крик Watcher → Buddy в 20 м обыскивает: от кадра крика.
const SHOUT_BUDDY_REACTS := 0.05
## Тело в поле зрения Buddy (20 м, дальний конус) → обыск: от устранения.
const BODY_FOUND := 0.033
## Погоня: игрок исчез → через lose_target_time (2,5 с) обыск, и только тогда тело → крик.
const CHASE_BODY_FOUND_AFTER_LOSS := 2.667
const BODY_ONCE_FIRST_SHOUT := 0.033
## Громкий шум за спиной (радиус 10 м, 1,5 м до уха, раз в 0,25 с) → обыск: неизвестный вид и
## мажорный «takedown» одинаково.
const LOUD_TO_SEARCH := 1.067
## Кричавший сам себя не слышит, Buddy — слышит.
const OWN_SHOUT_BUDDY_REACTS := 0.017

var probe: StealthProbe
var _calibrate: bool = OS.get_environment("STEALTH_BASELINE_CALIBRATE") == "1"


func before_each() -> void:
	probe = await StealthProbe.boot(get_tree())


func after_each() -> void:
	await probe.shutdown()


# --- Стенд -----------------------------------------------------------------------------------------

func test_stand_boots_calm() -> void:
	assert_eq(probe.main.context.guards.size(), 2, "на стенде два охранника")
	assert_eq(probe.main.context.stealth.sensor_count(), 2, "оба датчика зарегистрированы")
	var watcher_calm := await probe.watch_calm(probe.watcher(), 3.0)
	assert_true(watcher_calm["calm"] and watcher_calm["peak"] == 0.0, "Watcher спокоен, игрок далеко за спиной")
	assert_eq(probe.buddy().sensor.state(), StealthSensor.STATE_UNAWARE, "Buddy спокоен")
	assert_eq(probe.buddy().sensor.suspicion(), 0.0, "у Buddy нет подозрения")


# --- Зрение ----------------------------------------------------------------------------------------

func test_near_zone_standing() -> void:
	var times := await _sight_times(NEAR_DISTANCE, 0.0, false)
	_check_time("near_standing_suspicious", times[0], NEAR_STANDING_SUSPICIOUS)
	_check_time("near_standing_alerted", times[1], NEAR_STANDING_ALERTED)


func test_near_zone_crouched() -> void:
	var times := await _sight_times(NEAR_DISTANCE, 0.0, true)
	_check_time("near_crouched_suspicious", times[0], NEAR_CROUCHED_SUSPICIOUS)
	_check_time("near_crouched_alerted", times[1], NEAR_CROUCHED_ALERTED)


func test_far_cone_standing() -> void:
	var vision := probe.main.context.config.vision_of(&"guard")
	var middle := (vision.near_range + vision.far_range) * 0.5
	_record("far_middle_distance", middle)
	var times := await _sight_times(middle, 0.0, false)
	_check_time("far_standing_suspicious", times[0], FAR_STANDING_SUSPICIOUS)
	_check_time("far_standing_alerted", times[1], FAR_STANDING_ALERTED)


func test_far_cone_edge_not_seen() -> void:
	var vision := probe.main.context.config.vision_of(&"guard")
	probe.place_near(probe.watcher(), vision.far_range + BEYOND_FAR, 0.0)
	await _assert_stays_calm(probe.watcher(), "за пределом дальнего конуса")


func test_periphery() -> void:
	var times := await _sight_times(PERIPHERY_DISTANCE, PERIPHERY_ANGLE_DEG, false)
	_check_time("periphery_suspicious", times[0], PERIPHERY_SUSPICIOUS)
	_check_time("periphery_alerted", times[1], PERIPHERY_ALERTED)


func test_behind_not_seen() -> void:
	probe.place_near(probe.watcher(), BEHIND_DISTANCE, 180.0)
	await _assert_stays_calm(probe.watcher(), "игрок за спиной")


func test_wall_blocks_sight() -> void:
	var watcher := probe.watcher()
	await probe.add_wall(probe.point_from(watcher, WALL_DISTANCE * 0.5, 0.0), WALL_SIZE)
	probe.place_near(watcher, WALL_DISTANCE, 0.0)
	await _assert_stays_calm(watcher, "игрок за стеной")


# --- Слух ------------------------------------------------------------------------------------------

func test_footsteps_walk_inside_and_outside_radius() -> void:
	await _footsteps_case("walk", false, WALK_STEP_RADIUS, WALK_STEP_INTERVAL, WALK_INSIDE_SUSPICIOUS)


func test_footsteps_run_inside_and_outside_radius() -> void:
	await _footsteps_case("run", true, RUN_STEP_RADIUS, RUN_STEP_INTERVAL, RUN_INSIDE_SUSPICIOUS)


func test_crouch_is_silent() -> void:
	var watcher := probe.watcher()
	probe.crouch()
	await probe.wait_seconds(1.0)
	assert_true(probe.player().motor.is_crouching(), "игрок присел")
	probe.place(probe.point_from(watcher, CROUCH_BEHIND_DISTANCE, 180.0), watcher.global_position)
	var first := probe.noises.size()
	var sweep_frames := float(roundi(CROUCH_SWEEP_SECONDS * Engine.physics_ticks_per_second))
	var sweep_start := probe.frame
	var player := probe.player()
	# Пройденный путь: [длина, прошлая точка] (массив — чтобы лямбда меняла его).
	var path: Array = [0.0, player.global_position]
	probe.drive(func(input: PlayerInput, frame: int) -> void:
		path[0] = float(path[0]) + player.global_position.distance_to(path[1])
		path[1] = player.global_position
		input.crouch = true
		# Туда-сюда поперёк спины охранника: первая половина пути вправо, дальше по целому отрезку.
		var leg := floori((frame - sweep_start) / sweep_frames + 0.5)
		input.move = Vector2(1.0 if leg % 2 == 0 else -1.0, 0.0)
	)
	var calm := await probe.watch_calm(watcher, QUIET_SECONDS)
	var moved: float = path[0]
	var steps := probe.noises.slice(first).filter(
		func(n: Dictionary) -> bool: return n["kind"] == &"footstep"
	).size()
	_record("crouch_moved_m", moved)
	_record("crouch_footsteps", steps)
	_record("crouch_peak_suspicion", calm["peak"])
	assert_gt(moved, 1.0, "игрок двигался в приседе")
	assert_true(probe.player().motor.is_crouching(), "всё время в приседе")
	assert_eq(steps, 0, "присед не шумит шагами")
	assert_true(calm["calm"] and calm["peak"] == 0.0, "охранник не слышит присед за спиной")


func test_noise_behind_wall_is_muffled() -> void:
	var watcher := probe.watcher()
	var buddy := probe.buddy()
	var distance := MUFFLED_RADIUS * INSIDE_RADIUS
	# Без стены (Buddy): тот же шум на том же расстоянии слышен.
	var open_noise := probe.point_at_ear_distance(buddy, distance, probe.ear(buddy).y, 180.0)
	# За стеной (Watcher): стена 3 м посередине между ухом и шумом.
	var walled_noise := probe.point_at_ear_distance(watcher, distance, probe.ear(watcher).y, 180.0)
	await probe.add_wall(probe.point_from(watcher, distance * 0.5, 180.0), WALL_SIZE)
	probe.emit_noise(open_noise, MUFFLED_RADIUS, &"landing")
	probe.emit_noise(walled_noise, MUFFLED_RADIUS, &"landing")
	var walled := await probe.watch_calm(watcher, 1.0)
	_record("muffled_open_suspicion", buddy.sensor.suspicion())
	_record("muffled_walled_peak", walled["peak"])
	assert_gt(buddy.sensor.suspicion(), 0.0, "без стены шум на 0,8 радиуса слышен")
	assert_true(buddy.sensor.has_focus(), "без стены внимание на шуме")
	# Фактически: стена сокращает радиус (occlusion_factor 0,45) — шум на 0,8 R не слышен.
	assert_eq(walled["peak"], 0.0, "за стеной шум на 0,8 радиуса не слышен")
	assert_false(watcher.sensor.has_focus(), "за стеной внимание не переключилось")


# --- Союзники и тела -------------------------------------------------------------------------------

func test_shout_alerts_buddy() -> void:
	var watcher := probe.watcher()
	var buddy := probe.buddy()
	probe.place_near(watcher, NEAR_DISTANCE, 0.0)
	var alerted := await probe.time_to_state(watcher, StealthSensor.STATE_ALERTED, MAX_WAIT)
	assert_gt(alerted, 0.0, "Watcher поднял тревогу")
	var shout_wait := await probe.wait_until(func() -> bool: return probe.shouts_from(watcher) > 0, 1.0)
	assert_true(shout_wait >= 0.0, "Watcher крикнул")
	var shout_frame: int = probe.shout_frames(watcher)[0] if shout_wait >= 0.0 else probe.frame
	var reacts := await probe.time_to_aware(buddy, MAX_WAIT, shout_frame)
	_record("shout_after_alert", shout_wait)
	_check_time("shout_buddy_reacts", reacts, SHOUT_BUDDY_REACTS)
	assert_eq(buddy.sensor.state(), StealthSensor.STATE_SEARCHING, "Buddy обыскивает место")


func test_body_found() -> void:
	var watcher := probe.watcher()
	var buddy := probe.buddy()
	probe.face(buddy, watcher.global_position)
	await probe.wait_seconds(0.5)
	assert_eq(buddy.sensor.state(), StealthSensor.STATE_UNAWARE, "Buddy спокоен до устранения")
	var start := probe.frame
	probe.take_down(watcher)
	var found := await probe.time_to_aware(buddy, MAX_WAIT, start)
	_check_time("body_found", found, BODY_FOUND)
	_record("body_found_state", buddy.sensor.state())
	assert_eq(buddy.sensor.state(), StealthSensor.STATE_SEARCHING, "нашёл тело — обыск")


# --- Правила директора -----------------------------------------------------------------------------

func test_body_ignored_in_chase() -> void:
	var watcher := probe.watcher()
	var buddy := probe.buddy()
	probe.face(buddy, watcher.global_position)
	probe.hold(buddy)
	probe.hold(watcher)
	probe.place_near(buddy, CHASE_DISTANCE, 0.0)
	var alerted := await probe.time_to_state(buddy, StealthSensor.STATE_ALERTED, MAX_WAIT)
	assert_gt(alerted, 0.0, "Buddy видит игрока и поднял тревогу")
	await probe.wait_seconds(CHASE_BEFORE_BODY)
	assert_eq(probe.shouts_from(buddy), 1, "один крик при тревоге")

	var body_frame := probe.frame
	probe.take_down(watcher)
	await probe.wait_seconds(2.0)
	assert_eq(buddy.sensor.state(), StealthSensor.STATE_ALERTED, "Buddy всё ещё в погоне")
	assert_eq(probe.shouts_from(buddy, body_frame), 0, "в погоне тело в поле зрения не замечено")

	# Игрок исчез: тревога → обыск, и только теперь тело замечено (крик).
	var lost_frame := probe.frame
	probe.park()
	var found := await probe.wait_until(
		func() -> bool: return probe.shouts_from(buddy, lost_frame) > 0, MAX_WAIT, lost_frame
	)
	_check_time("chase_body_found_after_loss", found, CHASE_BODY_FOUND_AFTER_LOSS)
	assert_eq(buddy.sensor.state(), StealthSensor.STATE_SEARCHING, "после погони — обыск")


func test_body_counted_once() -> void:
	var watcher := probe.watcher()
	var buddy := probe.buddy()
	probe.face(buddy, watcher.global_position)
	probe.hold(buddy)
	await probe.wait_seconds(0.5)
	var start := probe.frame
	probe.take_down(watcher)
	var first := await probe.wait_until(func() -> bool: return probe.shouts_from(buddy, start) > 0, MAX_WAIT, start)
	_check_time("body_once_first_shout", first, BODY_ONCE_FIRST_SHOUT)
	await probe.wait_seconds(BODY_WATCH_SECONDS)
	_record("body_once_shouts", probe.shouts_from(buddy, start))
	assert_eq(probe.shouts_from(buddy, start), 1, "тело подняло тревогу один раз")
	assert_eq(buddy.sensor.state(), StealthSensor.STATE_SEARCHING, "всё ещё обыск (тело в поле зрения)")


func test_unknown_noise_kind_is_major() -> void:
	# Неизвестный вид (Watcher) и минорный «footstep» (Buddy): одинаковые шумы вплотную за спиной.
	var unknown := await _loud_noise_to_search(probe.watcher(), UNKNOWN_KIND)
	assert_engine_error("без класса угрозы", "неизвестный вид шума — ошибка в лог")
	var minor := await _loud_noise_to_search(probe.buddy(), &"footstep")
	_record("loud_unknown_to_search", unknown)
	_record("loud_minor_to_search", minor)
	_record("loud_minor_suspicion", probe.buddy().sensor.suspicion())
	assert_eq(minor, -1.0, "минорный шум до обыска не доводит")
	assert_eq(probe.buddy().sensor.state(), StealthSensor.STATE_SUSPICIOUS, "минорный — только настороже")
	# Мажорный «takedown» на свежем стенде — то же время, что у неизвестного.
	await probe.shutdown()
	probe = await StealthProbe.boot(get_tree())
	var major := await _loud_noise_to_search(probe.watcher(), &"takedown")
	_record("loud_major_to_search", major)
	_check_time("loud_unknown_to_search", unknown, LOUD_TO_SEARCH)
	_check_time("loud_major_to_search", major, LOUD_TO_SEARCH)


func test_source_does_not_hear_itself() -> void:
	var watcher := probe.watcher()
	var buddy := probe.buddy()
	var start := probe.frame
	probe.main.context.stealth.emit_alarm(watcher.sensor, probe.point_from(watcher, 5.0, 0.0))
	var reacts := await probe.time_to_aware(buddy, MAX_WAIT, start)
	_check_time("own_shout_buddy_reacts", reacts, OWN_SHOUT_BUDDY_REACTS)
	var calm := await probe.watch_calm(watcher, 2.0)
	assert_true(calm["calm"] and calm["peak"] == 0.0, "кричавший свой крик не слышит")
	assert_false(watcher.sensor.has_focus(), "у кричавшего нет фокуса")


# --- Сценарии ---------------------------------------------------------------------------------------

## Игрок неподвижно стоит (или сидит) в `distance` м от Watcher под углом `angle_deg` от взгляда.
## Возвращает [время до «настороже», время до «тревоги»], с (−1 — не дождался).
func _sight_times(distance: float, angle_deg: float, crouched: bool) -> Array[float]:
	var watcher := probe.watcher()
	if crouched:
		probe.crouch()
		await probe.wait_seconds(1.0)
		assert_true(probe.player().motor.is_crouching(), "игрок присел")
	var start := probe.frame
	probe.place_near(watcher, distance, angle_deg)
	var exposure := probe.player().stealth_target.exposure
	_record("exposure_crouched" if crouched else "exposure_standing", exposure)
	assert_almost_eq(exposure, EXPOSURE_CROUCHED if crouched else EXPOSURE_STANDING, 0.001, "заметность игрока")
	var suspicious := await probe.time_to_aware(watcher, MAX_WAIT, start)
	var alerted := await probe.time_to_state(watcher, StealthSensor.STATE_ALERTED, MAX_WAIT, start)
	return [suspicious, alerted]


## Шаги игрока (ход или рывок) за спиной Watcher: на INSIDE_RADIUS радиуса слышит, на OUTSIDE_RADIUS — нет.
func _footsteps_case(label: String, run: bool, expected_radius: float, expected_interval: float,
		expected_inside: float) -> void:
	var step := await probe.measure_footsteps(run)
	var radius: float = step["radius"]
	var interval: float = step["interval"]
	_record(label + "_step_radius", radius)
	_record(label + "_step_interval", interval)
	assert_almost_eq(radius, expected_radius, 0.001, "радиус шага (%s)" % label)
	assert_almost_eq(interval, expected_interval, TIME_TOLERANCE, "промежуток между шагами (%s)" % label)
	if radius <= 0.0 or interval <= 0.0:
		return

	var watcher := probe.watcher()
	var buddy := probe.buddy()
	var inside := probe.point_at_ear_distance(watcher, radius * INSIDE_RADIUS, STEP_NOISE_HEIGHT, 180.0)
	var heard := await probe.emit_until(inside, radius, &"footstep", interval,
		func() -> bool: return watcher.sensor.state() != StealthSensor.STATE_UNAWARE, MAX_WAIT)
	_check_time(label + "_inside_suspicious", heard, expected_inside)

	# Снаружи — у Buddy (свежий слушатель).
	var outside := probe.point_at_ear_distance(buddy, radius * OUTSIDE_RADIUS, STEP_NOISE_HEIGHT, 180.0)
	var missed := await probe.emit_until(outside, radius, &"footstep", interval,
		func() -> bool: return buddy.sensor.suspicion() > 0.0, QUIET_SECONDS)
	_record(label + "_outside_heard", missed)
	assert_eq(missed, -1.0, "на %.1f радиуса шагов не слышно (%s)" % [OUTSIDE_RADIUS, label])
	assert_eq(buddy.sensor.state(), StealthSensor.STATE_UNAWARE, "снаружи радиуса охранник спокоен (%s)" % label)


## Громкий шум `kind` вплотную за спиной охранника каждые LOUD_INTERVAL с: время до обыска, с, или −1.
func _loud_noise_to_search(guard: Guard, kind: StringName) -> float:
	var at := probe.point_at_ear_distance(guard, LOUD_DISTANCE, probe.ear(guard).y, 180.0)
	return await probe.emit_until(at, LOUD_RADIUS, kind, LOUD_INTERVAL,
		func() -> bool: return guard.sensor.state() == StealthSensor.STATE_SEARCHING, 4.0)


## Охранник остаётся спокойным без подозрения QUIET_SECONDS.
func _assert_stays_calm(guard: Guard, what: String) -> void:
	var calm := await probe.watch_calm(guard, QUIET_SECONDS)
	_record("calm_peak", calm["peak"])
	assert_true(calm["calm"], "%s: состояние не меняется %.0f с" % [what, QUIET_SECONDS])
	assert_eq(calm["peak"], 0.0, "%s: подозрения нет" % what)


func _check_time(name: String, measured: float, expected: float) -> void:
	_record(name, measured)
	assert_true(measured >= 0.0, "%s: событие случилось" % name)
	assert_almost_eq(measured, expected, TIME_TOLERANCE, "%s, с" % name)


func _record(name: String, value: Variant) -> void:
	if _calibrate:
		print("CALIBRATE ", name, " ", value)
