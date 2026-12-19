class_name Player
extends CharacterBody3D
## Игрок: собирает тело, камеру, модель передвижения (Rust), состояния и способности.
##
## Числа берутся из настроек через GameContext; в сцене — только структура и размеры-заглушки,
## которые перезаписываются настройками при bind_context().

## Подсказка интерфейса сменилась (ключ локализации; пустой — скрыть). `dimmed` — подсказка-пояснение
## без действия (например, почему тихое убийство сейчас невозможно).
signal prompt_changed(key: StringName, dimmed: bool)
## Несмертельное падение (с `fall_damage.min_height`): `severity` в (0, 1). Здоровья пока нет (K44) —
## сигнал ждёт его.
signal fall_hurt(severity: float)
## Смертельное падение (с `fall_damage.lethal_height`). Пока это провал миссии; по правилу — откат к
## последнему сохранению, когда появятся сохранения.
signal fell_to_death

## Пути настроек, которые читает игрок (ADR-0006; проверяет test_config_paths.gd).
const BODY_RADIUS_PATH := "player.body.radius"
const STAND_HEIGHT_PATH := "player.body.stand_height"
const CROUCH_HEIGHT_PATH := "player.body.crouch_height"
const STAND_EYE_HEIGHT_PATH := "player.body.stand_eye_height"
const CROUCH_EYE_HEIGHT_PATH := "player.body.crouch_eye_height"
const LEAN_DISTANCE_PATH := "player.camera.lean_distance"
const SNAP_DOWN_PATH := "player.steps.snap_down"
const FLOOR_MIN_NORMAL_Y_PATH := "abilities.ledge.floor_min_normal_y"
const BLINK_FOV_KICK_PATH := "abilities.blink.fov_kick_deg"
const BLINK_TRAVEL_TIME_PATH := "abilities.blink.travel_time"
const TAKEDOWN_SNAP_TIME_PATH := "abilities.takedown.snap_time"
const TAKEDOWN_DURATION_PATH := "abilities.takedown.duration"

@onready var camera: FirstPersonCamera = %Head
@onready var stealth_target: StealthTarget = %Target
@onready var blink: BlinkAbility = %Blink
@onready var takedown: TakedownAbility = %Takedown
@onready var _collision: CollisionShape3D = %Collision
@onready var _sample_head: Node3D = $Target/Head
@onready var _sample_chest: Node3D = $Target/Chest
@onready var _sample_feet: Node3D = $Target/Feet

var context: GameContext
var motor: PlayerMotor
## Ощущения камеры (Rust): покачивание, проседание, поле зрения, крен, высота глаз.
var view_feel: ViewFeel
var ground_state: PlayerGroundState
var hang_state: PlayerHangState
var traverse_state: PlayerTraverseState
var locked_state: PlayerLockedState

## Источник ввода: по умолчанию живой ввод, в тестах и повторах — подменённый.
var input_source: Callable = PlayerInput.sample

var _state: PlayerState
## Тело — цилиндр: плоское дно стоит на кромке ступени как на полу (капсула скатывается с кромок).
var _shape: CylinderShape3D
## Размеры тела и выглядывание из настроек, закэшированные до следующего reload.
var _body_radius: float = 0.0
var _stand_height: float = 0.0
var _crouch_height: float = 0.0
var _stand_eye_height: float = 0.0
var _crouch_eye_height: float = 0.0
var _lean_distance: float = 0.0
var _crouched: bool = false
var _controls_enabled: bool = true
var _prompt: StringName = &""
var _prompt_dimmed: bool = false
var _lean_query: PhysicsRayQueryParameters3D = PhysicsRayQueryParameters3D.new()
## Плавный поворот тела (к уступу, к жертве): откуда, куда, сколько прошло и сколько длится.
var _turn_from: float = 0.0
var _turn_to: float = 0.0
var _turn_elapsed: float = 0.0
var _turn_duration: float = 0.0
## На сколько поворот сдвинул рысканье в последнем физическом кадре (для сглаживания камерой).
var _turn_step: float = 0.0
## Что состояния сообщили слою ощущений за этот физический кадр.
var _motor_stepped: bool = false
var _vertical_snap: float = 0.0
var _feel_event: int = ViewFeel.EVENT_NONE
var _feel_event_value: float = 0.0


## `p_input_source` — функция без аргументов, возвращающая PlayerInput; пустая — живой ввод.
func bind_context(ctx: GameContext, p_input_source: Callable = Callable()) -> void:
	context = ctx
	if p_input_source.is_valid():
		input_source = p_input_source
	motor = PlayerMotor.create(ctx.config)
	view_feel = ViewFeel.create(ctx.config)
	ground_state = PlayerGroundState.new(self)
	hang_state = PlayerHangState.new(self)
	traverse_state = PlayerTraverseState.new(self)
	locked_state = PlayerLockedState.new(self)

	_shape = _collision.shape as CylinderShape3D
	ctx.config.reloaded.connect(_apply_tuning)
	_apply_tuning()

	blink.bind(self)
	takedown.bind(self)
	ctx.stealth.register_target(stealth_target)
	_lean_query.exclude = exclusions()
	change_state(ground_state)
	camera.snap_to_body()
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _apply_tuning() -> void:
	var config := context.config
	_body_radius = config.value(BODY_RADIUS_PATH)
	_stand_height = config.value(STAND_HEIGHT_PATH)
	_crouch_height = config.value(CROUCH_HEIGHT_PATH)
	_stand_eye_height = config.value(STAND_EYE_HEIGHT_PATH)
	_crouch_eye_height = config.value(CROUCH_EYE_HEIGHT_PATH)
	_lean_distance = config.value(LEAN_DISTANCE_PATH)
	for state: PlayerState in [ground_state, hang_state, traverse_state, locked_state]:
		state.apply_tuning(config)
	camera.configure(config, self, view_feel)
	blink.configure(config)
	_shape.radius = _body_radius
	# Одна правда о том, что такое пол, — для движка и для ядра. Прилипание к полу держит тело на
	# ступенях при спуске.
	var floor_min_normal_y: float = config.value(FLOOR_MIN_NORMAL_Y_PATH)
	floor_max_angle = acos(floor_min_normal_y)
	floor_snap_length = config.value(SNAP_DOWN_PATH)
	floor_constant_speed = true
	apply_stance(_crouched, true)


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED and _controls_enabled:
		camera.apply_look((event as InputEventMouseMotion).screen_relative, self)
	elif event is InputEventMouseButton and (event as InputEventMouseButton).pressed:
		Input.mouse_mode = Input.MOUSE_MODE_CAPTURED
	elif event.is_action_pressed(InputActions.RELEASE_MOUSE):
		Input.mouse_mode = Input.MOUSE_MODE_VISIBLE


func _physics_process(delta: float) -> void:
	if _state == null:
		return
	var input: PlayerInput = input_source.call() if _controls_enabled else PlayerInput.idle()
	_advance_turn(delta)
	_state.physics_update(delta, input)

	blink.physics_update(delta, input, _state.allows_blink())
	# Состояние перечитывается: рывок мог начаться на этом же кадре.
	if _state.allows_takedown():
		takedown.physics_update(input, delta)
	else:
		takedown.clear()

	_update_view(delta, input)
	stealth_target.exposure = _state.exposure()
	_update_prompt()


func change_state(next: PlayerState) -> void:
	if _state != null:
		_state.exit()
	_state = next
	_state.enter()


func is_in_state(state: PlayerState) -> bool:
	return _state == state


## Переносит игрока в точку без интерполяции (спавн, тесты, отладка).
func place_at(feet: Vector3) -> void:
	global_position = feet
	velocity = Vector3.ZERO
	motor.reset_motion(true)
	reset_physics_interpolation()
	camera.snap_to_body()


## Направление движения в мире по вводу (без вертикали, длина ≤ 1).
func wish_direction(move: Vector2) -> Vector3:
	var direction := global_basis * Vector3(move.x, 0.0, move.y)
	direction.y = 0.0
	return direction.limit_length(1.0)


func exclusions() -> Array[RID]:
	return [get_rid()]


func can_stand() -> bool:
	return context.traversal.body_fits(self, global_position, false, exclusions())


## Уступ для нарочного забирания перед взглядом; в падении — с учётом скорости падения.
func find_mantle() -> LedgeView:
	var fall_speed := 0.0 if is_on_floor() else maxf(0.0, -velocity.y)
	return context.traversal.find_mantle(self, global_position, -global_basis.z, fall_speed, exclusions())


## Перемахивание на бегу: низкий уступ по ходу движения (без нажатия).
func find_vault() -> LedgeView:
	return context.traversal.find_vault(self, global_position, velocity, exclusions())


func chest_position() -> Vector3:
	return _sample_chest.global_position


## Плавно поворачивает тело по горизонтали к направлению `direction` за `duration` секунд.
## Поворот идёт в физическом кадре; камера сглаживает его между кадрами по `_turn_step`.
func turn_towards(direction: Vector3, duration: float) -> void:
	var flat := Vector3(direction.x, 0.0, direction.z)
	if flat.length_squared() <= 0.0:
		return
	var target_yaw := atan2(-flat.x, -flat.z)
	_turn_from = rotation.y
	_turn_to = rotation.y + wrapf(target_yaw - rotation.y, -PI, PI)
	_turn_elapsed = 0.0
	_turn_duration = duration


func _advance_turn(delta: float) -> void:
	_turn_step = 0.0
	if _turn_duration <= 0.0:
		return
	_turn_elapsed = minf(_turn_elapsed + delta, _turn_duration)
	var yaw := lerpf(_turn_from, _turn_to, smoothstep(0.0, _turn_duration, _turn_elapsed))
	_turn_step = yaw - rotation.y
	rotation.y = yaw
	if _turn_elapsed >= _turn_duration:
		_turn_duration = 0.0


## Меняет форму тела и точки видимости под стойку. `force` — применить даже без смены стойки.
func apply_stance(crouched: bool, force: bool = false) -> void:
	if crouched == _crouched and not force:
		return
	_crouched = crouched
	var height := _crouch_height if crouched else _stand_height
	_shape.height = height
	_collision.position.y = height * 0.5
	_sample_head.position.y = _crouch_eye_height if crouched else _stand_eye_height
	_sample_chest.position.y = height * 0.5
	_sample_feet.position.y = _body_radius


func emit_noise(radius: float, kind: StringName) -> void:
	context.stealth.emit_noise(chest_position(), radius, kind)


## Состояние «на земле» сдвинуло тело моделью передвижения. `vertical_snap` — скачок по высоте от
## ступени или прилипания к полу (камера сглаживает его).
func report_ground_step(vertical_snap: float) -> void:
	_motor_stepped = true
	_vertical_snap = vertical_snap


## Последствия приземления по решению ядра (`PlayerMotor.FALL_*`). Высота падения считается от
## вершины свободного падения: телепорт, подъём и вис её обнуляют, поэтому рывок вниз — не падение.
func report_landing(fall_damage: int, severity: float) -> void:
	if fall_damage == PlayerMotor.FALL_HURT:
		fall_hurt.emit(severity)
	elif fall_damage == PlayerMotor.FALL_LETHAL:
		# Отложенно: обработчик (провал миссии) меняет состояние игрока, а сейчас идёт его кадр.
		fell_to_death.emit.call_deferred()


## Разовое событие для слоя ощущений камеры (`ViewFeel.EVENT_*`).
func report_feel_event(event: int, value: float = 0.0) -> void:
	_feel_event = event
	_feel_event_value = value


## Подъём на уступ. Тип, длительность и «только в приседе» решило ядро (`ledge.kind`, `ledge.duration`,
## `ledge.crouch_only`). В низкий проём тело приседает сразу и встаёт потом по обычным правилам.
func start_mantle(ledge: LedgeView) -> void:
	var start := global_position
	var top := ledge.top_feet
	var entry_speed := motor.wish_speed()
	var traversal := context.traversal
	if ledge.crouch_only:
		motor.enter_crouch()
		apply_stance(true)
	var path := func(progress: float) -> Vector3: return traversal.mantle_point(start, top, progress)
	var finish := _finish_mantle.bind(start, top, entry_speed, ledge.kind)
	traverse_state.setup(path, ledge.duration, finish, ViewFeel.EVENT_MANTLE)
	change_state(traverse_state)


## Подъём из виса: длительность у уступа виса уже «из виса» (`ledge.duration`).
func start_mantle_from_hang(ledge: LedgeView) -> void:
	start_mantle(ledge)


func start_blink(plan: BlinkPlanView) -> void:
	var travel_time: float = context.config.value(BLINK_TRAVEL_TIME_PATH)
	var fov_kick: float = context.config.value(BLINK_FOV_KICK_PATH)
	camera.kick_fov(fov_kick, travel_time)
	var from := global_position
	var to := plan.feet
	var traversal := context.traversal
	var path := func(progress: float) -> Vector3: return traversal.blink_point(from, to, progress)
	traverse_state.setup(path, travel_time, _finish_blink.bind(plan))
	change_state(traverse_state)


## Тихое убийство: игрок подтягивается в позу `pose` и поворачивается к `face`, затем блокируется.
func start_takedown(guard: Guard, pose: Vector3, face: Vector3) -> void:
	guard.receive_takedown()
	context.stealth.emit_event(&"takedown", guard.global_position)
	var snap_time: float = context.config.value(TAKEDOWN_SNAP_TIME_PATH)
	turn_towards(face, snap_time)
	var from := global_position
	var path := func(progress: float) -> Vector3:
		return takedown.approach_point(from, pose, progress)
	traverse_state.setup(path, snap_time, _lock_for_takedown)
	change_state(traverse_state)


## Отключает управление насовсем (миссия окончена).
func disable_controls() -> void:
	_controls_enabled = false
	locked_state.setup(-1.0, null)
	change_state(locked_state)


func _finish_blink(plan: BlinkPlanView) -> void:
	context.stealth.emit_event(&"blink_arrival", chest_position())
	report_feel_event(ViewFeel.EVENT_BLINK_ARRIVE)
	if plan.crouched:
		# Точка прибытия вмещает только присевшее тело (Р52).
		motor.enter_crouch()
		apply_stance(true)
	if plan.outcome == TraversalSolver.OUTCOME_HANG and plan.ledge != null:
		hang_state.setup(plan.ledge)
		change_state(hang_state)
	else:
		_land(plan.exit_velocity)


func _finish_mantle(start: Vector3, top: Vector3, entry_speed: float, kind: int) -> void:
	_land(context.traversal.mantle_exit_velocity(start, top, entry_speed, kind))


func _lock_for_takedown() -> void:
	velocity = Vector3.ZERO
	var duration: float = context.config.value(TAKEDOWN_DURATION_PATH)
	locked_state.setup(duration, ground_state)
	change_state(locked_state)


## Возвращает игрока на землю после перемещения со скоростью `exit_velocity`.
func _land(exit_velocity: Vector3) -> void:
	velocity = exit_velocity
	motor.reset_motion(false)
	change_state(ground_state)


func _update_view(delta: float, input: PlayerInput) -> void:
	# Ощущения от скорости — только когда тело двигала модель передвижения (не рывок и не подъём).
	var local_velocity := global_basis.inverse() * velocity if _motor_stepped else Vector3.ZERO
	view_feel.step(
		motor, _motor_stepped, is_on_floor(), local_velocity, _vertical_snap, _feel_event, _feel_event_value, delta
	)
	var lean := input.lean if _state == ground_state else 0.0
	camera.update_view(delta, lean, _lean_limits(), view_feel, _turn_step)
	_motor_stepped = false
	_vertical_snap = 0.0
	_feel_event = ViewFeel.EVENT_NONE
	_feel_event_value = 0.0


## Сколько места для выглядывания влево (x) и вправо (y), чтобы камера не ушла в стену.
func _lean_limits() -> Vector2:
	var space := get_world_3d().direct_space_state
	var origin := camera.global_position
	var reach := _lean_distance + _body_radius
	_lean_query.collision_mask = context.traversal.geometry_mask
	return Vector2(
		_free_distance(space, origin, -global_basis.x, reach),
		_free_distance(space, origin, global_basis.x, reach),
	)


func _free_distance(space: PhysicsDirectSpaceState3D, origin: Vector3, direction: Vector3, reach: float) -> float:
	_lean_query.from = origin
	_lean_query.to = origin + direction * reach
	var hit := space.intersect_ray(_lean_query)
	if hit.is_empty():
		return reach
	return maxf(0.0, origin.distance_to(hit["position"] as Vector3) - _body_radius)


func _update_prompt() -> void:
	var key := _state.prompt_key()
	var dimmed := false
	if takedown.candidate != null:
		key = &"HUD_PROMPT_TAKEDOWN"
	elif not takedown.blocked_prompt.is_empty() and key.is_empty():
		key = takedown.blocked_prompt
		dimmed = true
	if key != _prompt or dimmed != _prompt_dimmed:
		_prompt = key
		_prompt_dimmed = dimmed
		prompt_changed.emit(key, dimmed)
