class_name Player
extends CharacterBody3D
## Игрок: собирает тело, камеру, модель передвижения (Rust), состояния и способности.
##
## Числа берутся из настроек через GameContext; в сцене — только структура и размеры-заглушки,
## которые перезаписываются настройками при bind_context().

## Подсказка интерфейса сменилась (ключ локализации; пустой — скрыть).
signal prompt_changed(key: StringName)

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
var ground_state: PlayerGroundState
var hang_state: PlayerHangState
var traverse_state: PlayerTraverseState
var locked_state: PlayerLockedState

## Разделы настроек, закэшированные до следующего reload.
var camera_tuning: CameraTuningView
var exposure_tuning: ExposureTuningView
var blink_tuning: BlinkTuningView
var mantle_tuning: MantleTuningView
var takedown_tuning: TakedownTuningView

## Источник ввода: по умолчанию живой ввод, в тестах и повторах — подменённый.
var input_source: Callable = PlayerInput.sample

var _state: PlayerState
var _capsule: CapsuleShape3D
var _body: BodyTuningView
var _crouched: bool = false
var _controls_enabled: bool = true
var _prompt: StringName = &""
var _lean_query: PhysicsRayQueryParameters3D = PhysicsRayQueryParameters3D.new()


## `p_input_source` — функция без аргументов, возвращающая PlayerInput; пустая — живой ввод.
func bind_context(ctx: GameContext, p_input_source: Callable = Callable()) -> void:
	context = ctx
	if p_input_source.is_valid():
		input_source = p_input_source
	motor = PlayerMotor.create(ctx.config)
	ground_state = PlayerGroundState.new(self)
	hang_state = PlayerHangState.new(self)
	traverse_state = PlayerTraverseState.new(self)
	locked_state = PlayerLockedState.new(self)

	_capsule = _collision.shape as CapsuleShape3D
	ctx.config.reloaded.connect(_apply_tuning)
	_apply_tuning()

	blink.bind(self)
	takedown.bind(self)
	ctx.stealth.register_target(stealth_target)
	_lean_query.exclude = exclusions()
	change_state(ground_state)
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED


func _apply_tuning() -> void:
	_body = context.config.body()
	camera_tuning = context.config.camera()
	exposure_tuning = context.config.exposure()
	blink_tuning = context.config.blink()
	mantle_tuning = context.config.mantle()
	takedown_tuning = context.config.takedown()
	camera.configure(camera_tuning, _body)
	blink.configure(blink_tuning)
	_capsule.radius = _body.radius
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
	_state.physics_update(delta, input)

	blink.physics_update(delta, input, _state.allows_blink())
	# Состояние перечитывается: рывок мог начаться на этом же кадре.
	if _state.allows_takedown():
		takedown.physics_update(input)
	else:
		takedown.clear()

	var lean := input.lean if _state == ground_state else 0.0
	camera.update_view(delta, _crouched, lean, _lean_limits())
	stealth_target.exposure = _state.exposure()
	_update_prompt()


func change_state(next: PlayerState) -> void:
	if _state != null:
		_state.exit()
	_state = next
	_state.enter()


func is_in_state(state: PlayerState) -> bool:
	return _state == state


## Направление движения в мире по вводу (без вертикали, длина ≤ 1).
func wish_direction(move: Vector2) -> Vector3:
	var direction := global_basis * Vector3(move.x, 0.0, move.y)
	direction.y = 0.0
	return direction.limit_length(1.0)


func exclusions() -> Array[RID]:
	return [get_rid()]


func can_stand() -> bool:
	return context.traversal.body_fits(self, global_position, false, exclusions())


func find_mantle() -> LedgeView:
	return context.traversal.find_mantle(self, global_position, -global_basis.z, exclusions())


func chest_position() -> Vector3:
	return _sample_chest.global_position


func face_direction(direction: Vector3) -> void:
	var flat := Vector3(direction.x, 0.0, direction.z)
	if flat.length_squared() > 0.0:
		look_at(global_position + flat, Vector3.UP)


## Меняет капсулу и точки видимости под стойку. `force` — применить даже без смены стойки.
func apply_stance(crouched: bool, force: bool = false) -> void:
	if crouched == _crouched and not force:
		return
	_crouched = crouched
	var height := _body.crouch_height if crouched else _body.stand_height
	_capsule.height = height
	_collision.position.y = height * 0.5
	_sample_head.position.y = _body.crouch_eye_height if crouched else _body.stand_eye_height
	_sample_chest.position.y = height * 0.5
	_sample_feet.position.y = _body.radius


func emit_noise(radius: float, kind: StringName) -> void:
	context.stealth.emit_noise(chest_position(), radius, kind)


func start_mantle(ledge: LedgeView, duration: float) -> void:
	var start := global_position
	var lift := Vector3(start.x, ledge.top_feet.y, start.z)
	traverse_state.setup(PackedVector3Array([start, lift, ledge.top_feet]), duration, _land)
	change_state(traverse_state)


func start_mantle_from_hang(ledge: LedgeView) -> void:
	start_mantle(ledge, mantle_tuning.from_hang_duration)


func start_blink(plan: BlinkPlanView) -> void:
	camera.kick_fov(blink_tuning.fov_kick_deg, blink_tuning.travel_time)
	var path := PackedVector3Array([global_position, plan.feet])
	traverse_state.setup(path, blink_tuning.travel_time, _finish_blink.bind(plan))
	change_state(traverse_state)


func start_takedown(guard: Guard) -> void:
	face_direction(guard.global_position - global_position)
	locked_state.setup(takedown_tuning.duration, ground_state)
	change_state(locked_state)
	guard.receive_takedown()
	context.stealth.emit_event(&"takedown", guard.global_position)


## Отключает управление насовсем (миссия окончена).
func disable_controls() -> void:
	_controls_enabled = false
	locked_state.setup(-1.0, null)
	change_state(locked_state)


func _finish_blink(plan: BlinkPlanView) -> void:
	context.stealth.emit_event(&"blink_arrival", chest_position())
	if plan.outcome == TraversalSolver.OUTCOME_HANG and plan.ledge != null:
		hang_state.setup(plan.ledge)
		change_state(hang_state)
	else:
		_land()


func _land() -> void:
	velocity = Vector3.ZERO
	motor.reset_motion(false)
	change_state(ground_state)


## Сколько места для выглядывания влево (x) и вправо (y), чтобы камера не ушла в стену.
func _lean_limits() -> Vector2:
	var space := get_world_3d().direct_space_state
	var origin := camera.global_position
	var reach := camera_tuning.lean_distance + _body.radius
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
	return maxf(0.0, origin.distance_to(hit["position"] as Vector3) - _body.radius)


func _update_prompt() -> void:
	var key := _state.prompt_key()
	if takedown.candidate != null:
		key = &"HUD_PROMPT_TAKEDOWN"
	if key != _prompt:
		_prompt = key
		prompt_changed.emit(key)
