class_name StealthProbe
extends RefCounted
## Помощники эталонных тестов стелса (М1): стенд `stealth_stand_main.tscn`, игрок в точке
## относительно охранника, стены, тела, шумы и замер времени до смены состояния датчика.
##
## Время меряется в физических кадрах и переводится в секунды по `physics_ticks_per_second`:
## шаг физики фиксирован, поэтому замер не зависит от скорости машины.

const STAND_SCENE := "res://tests/support/stealth_stand_main.tscn"
const SETTLE_FRAMES := 10
## Стоянка игрока: вне зрения и слуха обоих охранников стенда.
const PARK := Vector3(-25.0, 0.0, 25.0)
## Откуда игрок идёт при замере шагов: дальше дальности шагов и зрения от обоих охранников.
const STEP_TRACK_START := Vector3(-25.0, 0.0, -25.0)
## Сколько идти при замере шагов, с: скорость успевает выйти на постоянную.
const STEP_TRACK_SECONDS := 2.5
## Крик принадлежит охраннику, если прозвучал не дальше этого от его датчика, м.
const SHOUT_MATCH_DISTANCE := 0.5

var tree: SceneTree
var main: Main
## Физических кадров с загрузки стенда.
var frame: int = 0
## Все шумы директора: {frame, position, radius, kind}.
var noises: Array[Dictionary] = []

var _hz: float = 60.0
## Удерживаемые охранники: Guard → Transform3D.
var _held: Dictionary = {}


## Загружает стенд и ждёт, пока он устоится. Игрок стоит на стоянке без ввода.
static func boot(p_tree: SceneTree) -> StealthProbe:
	var probe := StealthProbe.new()
	probe.tree = p_tree
	probe._hz = float(Engine.physics_ticks_per_second)
	p_tree.physics_frame.connect(probe._on_physics_frame)
	probe.main = await SceneHelpers.boot(p_tree, STAND_SCENE, SETTLE_FRAMES)
	probe.main.context.stealth.noise_emitted.connect(probe._on_noise)
	probe.idle()
	return probe


## Отключается от дерева и убирает стенд.
func shutdown() -> void:
	if tree.physics_frame.is_connected(_on_physics_frame):
		tree.physics_frame.disconnect(_on_physics_frame)
	_held.clear()
	await SceneHelpers.teardown(tree)


func watcher() -> Guard:
	return SceneHelpers.guard(main, "Watcher")


func buddy() -> Guard:
	return SceneHelpers.guard(main, "Buddy")


func player() -> Player:
	return main.context.player


func seconds_since(start_frame: int) -> float:
	return float(frame - start_frame) / _hz


func wait_seconds(seconds: float) -> void:
	await SceneHelpers.frames(tree, roundi(seconds * _hz))


# --- Игрок -----------------------------------------------------------------------------------------

## Без ввода: стоит.
func idle() -> void:
	player().input_source = PlayerInput.idle


## Зажатый присед без движения.
func crouch() -> void:
	player().input_source = func() -> PlayerInput:
		var input := PlayerInput.new()
		input.crouch = true
		return input


## Подменяет ввод: `modifier(input, frame)` заполняет пустой ввод кадра.
func drive(modifier: Callable) -> void:
	player().input_source = func() -> PlayerInput:
		var input := PlayerInput.new()
		modifier.call(input, frame)
		return input


## Точка на полу в `distance` м от ступней охранника по горизонтали, под углом `angle_deg` от его
## взгляда (положительный — влево, 180 — за спиной).
func point_from(guard: Guard, distance: float, angle_deg: float) -> Vector3:
	var forward := -guard.global_basis.z
	forward.y = 0.0
	var direction := forward.normalized().rotated(Vector3.UP, deg_to_rad(angle_deg))
	var point := guard.global_position + direction * distance
	point.y = 0.0
	return point


## Ставит игрока в точку `point_from(...)` лицом к охраннику.
func place_near(guard: Guard, distance: float, angle_deg: float) -> void:
	var feet := point_from(guard, distance, angle_deg)
	place(feet, guard.global_position)


## Ставит игрока ступнями в `feet` лицом к `look_at`.
func place(feet: Vector3, look_at: Vector3) -> void:
	var p := player()
	p.place_at(feet)
	var to := look_at - feet
	if Vector2(to.x, to.z).length_squared() > 0.0:
		p.rotation.y = atan2(-to.x, -to.z)


func park() -> void:
	place(PARK, PARK + Vector3.FORWARD)


## Шаги игрока: проходит `STEP_TRACK_SECONDS` вдоль +X ходом или рывком и возвращает радиус шума
## шага и промежуток между шагами на установившейся скорости: {radius, interval}.
## После замера игрок стоит на стоянке без ввода.
func measure_footsteps(run: bool) -> Dictionary:
	idle()
	place(STEP_TRACK_START, STEP_TRACK_START + Vector3.RIGHT)
	await SceneHelpers.frames(tree, 2)
	var first := noises.size()
	drive(func(input: PlayerInput, _frame: int) -> void:
		input.move = Vector2(0.0, -1.0)
		input.run = run
	)
	await wait_seconds(STEP_TRACK_SECONDS)
	idle()
	var steps := noises.slice(first).filter(
		func(n: Dictionary) -> bool: return n["kind"] == &"footstep"
	)
	park()
	await SceneHelpers.frames(tree, 2)
	if steps.size() < 2:
		return {radius = 0.0, interval = 0.0}
	var last: Dictionary = steps[-1]
	var previous: Dictionary = steps[-2]
	return {
		radius = float(last["radius"]),
		interval = float(int(last["frame"]) - int(previous["frame"])) / _hz,
	}


# --- Мир -------------------------------------------------------------------------------------------

## Стена-блок с центром нижней грани в `bottom_center`. Ждёт кадр, чтобы физика её увидела.
func add_wall(bottom_center: Vector3, size: Vector3) -> Block:
	var block := Block.new()
	block.size = size
	main.level.add_child(block)
	block.global_position = bottom_center
	await SceneHelpers.frames(tree, 2)
	return block


## Устраняет охранника нынешним путём игры (`Guard.receive_takedown`): тело падает и становится
## целью восприятия, звучит `body_fall`.
func take_down(guard: Guard) -> void:
	release(guard)
	guard.receive_takedown()


## Поворачивает охранника лицом к точке (по горизонтали).
func face(guard: Guard, point: Vector3) -> void:
	var to := point - guard.global_position
	guard.global_rotation.y = atan2(-to.x, -to.z)


## Держит охранника на месте и с тем же поворотом: каждый физический кадр до обработки узлов
## возвращает его позу. Нужен, чтобы погоня и обыск не уводили взгляд от тела.
func hold(guard: Guard) -> void:
	_held[guard] = guard.global_transform


func release(guard: Guard) -> void:
	_held.erase(guard)


# --- Шумы и датчики --------------------------------------------------------------------------------

## Ухо охранника (позиция датчика).
func ear(guard: Guard) -> Vector3:
	return guard.sensor.global_position


## Точка на высоте `height` за спиной охранника (или под углом `angle_deg` от взгляда), до уха
## которой по прямой ровно `distance` м.
func point_at_ear_distance(guard: Guard, distance: float, height: float, angle_deg: float) -> Vector3:
	var dy := ear(guard).y - height
	var flat := sqrt(maxf(distance * distance - dy * dy, 0.0))
	var point := point_from(guard, flat, angle_deg)
	point.y = height
	return point


func emit_noise(position: Vector3, radius: float, kind: StringName) -> void:
	main.context.stealth.emit_noise(position, radius, kind)


## Испускает шум каждые `interval` с (первый — сразу), пока `condition` не станет истинным, но не
## дольше `max_seconds`. Возвращает время до условия, с, или −1, если не дождался.
func emit_until(position: Vector3, radius: float, kind: StringName, interval: float,
		condition: Callable, max_seconds: float) -> float:
	var start := frame
	var next_emit := 0.0
	while seconds_since(start) <= max_seconds:
		if condition.call():
			return seconds_since(start)
		if seconds_since(start) >= next_emit - 0.0001:
			emit_noise(position, radius, kind)
			next_emit += interval
		await tree.physics_frame
	return -1.0


## Ждёт, пока `condition` не станет истинным, не дольше `max_seconds`. Время от `start_frame`, с,
## или −1, если не дождался.
func wait_until(condition: Callable, max_seconds: float, start_frame: int = -1) -> float:
	var start := frame if start_frame < 0 else start_frame
	var limit := frame + ceili(max_seconds * _hz)
	while not condition.call():
		if frame >= limit:
			return -1.0
		await tree.physics_frame
	return seconds_since(start)


## Время до состояния `state` у датчика охранника, с, или −1.
func time_to_state(guard: Guard, state: int, max_seconds: float, start_frame: int = -1) -> float:
	return await wait_until(func() -> bool: return guard.sensor.state() == state, max_seconds, start_frame)


## Время до выхода из спокойствия, с, или −1.
func time_to_aware(guard: Guard, max_seconds: float, start_frame: int = -1) -> float:
	return await wait_until(
		func() -> bool: return guard.sensor.state() != StealthSensor.STATE_UNAWARE, max_seconds, start_frame
	)


## Наблюдает охранника `seconds` с: наибольшее подозрение и было ли состояние кроме «спокоен».
func watch_calm(guard: Guard, seconds: float) -> Dictionary:
	var peak := 0.0
	var stayed_calm := true
	var limit := frame + roundi(seconds * _hz)
	while frame < limit:
		peak = maxf(peak, guard.sensor.suspicion())
		stayed_calm = stayed_calm and guard.sensor.state() == StealthSensor.STATE_UNAWARE
		await tree.physics_frame
	return {peak = peak, calm = stayed_calm}


## Кадры криков тревоги охранника с кадра `since_frame`.
func shout_frames(guard: Guard, since_frame: int = 0) -> Array[int]:
	var at := ear(guard)
	var result: Array[int] = []
	for n in noises:
		if n["kind"] == &"shout" and int(n["frame"]) >= since_frame \
				and (n["position"] as Vector3).distance_to(at) <= SHOUT_MATCH_DISTANCE:
			result.append(int(n["frame"]))
	return result


func shouts_from(guard: Guard, since_frame: int = 0) -> int:
	return shout_frames(guard, since_frame).size()


func _on_physics_frame() -> void:
	frame += 1
	for key: Variant in _held:
		if not is_instance_valid(key):
			continue
		var guard := key as Guard
		guard.global_transform = _held[key]
		guard.velocity = Vector3.ZERO


func _on_noise(position: Vector3, radius: float, kind: StringName) -> void:
	noises.append({frame = frame, position = position, radius = radius, kind = kind})
