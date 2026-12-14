class_name Guard
extends CharacterBody3D
## Охранник: исполняет намерения мозга (GuardBrain на Rust).
##
## Мозг решает, куда идти и куда смотреть, по состоянию датчика (StealthSensor). Здесь — только
## исполнение: путь по навигационной сетке, поворот, крик тревоги, падение тела после устранения.

## Охранник схватил нарушителя.
signal caught_intruder(guard: Guard)
## Охранник устранён.
signal incapacitated(guard: Guard)

## Архетип из guards.toml: профиль восприятия и поведения.
@export var archetype: StringName = &"guard"
@export var patrol_route: PatrolRoute
## Материал одежды: отличает архетипы на глаз.
@export var coat: Material
## Устранение этого персонажа — цель миссии.
@export var is_mission_target: bool = false

@onready var sensor: StealthSensor = %Eyes
@onready var _agent: NavigationAgent3D = %Agent
@onready var _body_target: StealthTarget = %BodyTarget
@onready var _visual: Node3D = %Visual
@onready var _collision: CollisionShape3D = %Collision
@onready var _indicator: AwarenessIndicator = %Indicator
@onready var _coat_mesh: MeshInstance3D = %Coat

var _context: GameContext
var _brain: GuardBrain
var _behaviour: BehaviourTuningView
var _incapacitated: bool = false
var _has_nav_target: bool = false
var _nav_target: Vector3 = Vector3.ZERO


func _ready() -> void:
	sensor.archetype = archetype
	_body_target.active = false
	if coat != null:
		_coat_mesh.material_override = coat


func bind_context(ctx: GameContext) -> void:
	_context = ctx
	_refresh_tuning()
	ctx.config.reloaded.connect(_refresh_tuning)

	var points := PackedVector3Array()
	var waits := PackedFloat32Array()
	if patrol_route != null:
		for point in patrol_route.points():
			points.append(point.global_position)
			waits.append(point.wait_seconds)
	_brain = GuardBrain.create(ctx.config, archetype, points, waits, global_position, get_instance_id())
	if _brain == null:
		push_error("Охранник %s: мозг не создан, проверьте архетип «%s»" % [get_path(), archetype])
		set_physics_process(false)
		return
	ctx.stealth.register_sensor(sensor)


func _physics_process(delta: float) -> void:
	if _brain == null or _incapacitated:
		return
	var reached := _has_nav_target and _agent.is_navigation_finished()
	_brain.think(sensor, global_position, reached, delta)

	if _brain.wants_shout():
		var intruder_at := sensor.focus() if sensor.has_focus() else global_position
		_context.stealth.emit_alarm(sensor, intruder_at)
	if _brain.caught_intruder():
		caught_intruder.emit(self)

	var direction := _steer()
	velocity.x = direction.x * _brain.speed()
	velocity.z = direction.z * _brain.speed()
	if not is_on_floor():
		velocity += get_gravity() * delta
	move_and_slide()
	_turn(delta, direction)
	_indicator.show_awareness(sensor.state(), sensor.suspicion())


## Можно ли устранить этого охранника из точки `attacker` (правила — в ядре на Rust).
func can_be_taken_down_from(attacker: Vector3) -> bool:
	if _incapacitated or _context == null:
		return false
	var verdict := StealthRules.takedown_block(
		_context.config, attacker, global_position, -global_basis.z, sensor.state()
	)
	return verdict == StealthRules.TAKEDOWN_ALLOWED


func is_incapacitated() -> bool:
	return _incapacitated


## Грудь охранника: от неё игрок проверяет, что между ними нет стены.
func chest_position() -> Vector3:
	return _collision.global_position


## Состояние тревоги (`StealthSensor.STATE_*`).
func awareness_code() -> int:
	return sensor.state()


func receive_takedown() -> void:
	if _incapacitated:
		return
	_incapacitated = true
	sensor.active = false
	_context.stealth.unregister_sensor(sensor)
	velocity = Vector3.ZERO
	_collision.set_deferred(&"disabled", true)
	_indicator.hide()
	_collapse()
	_body_target.active = true
	_context.stealth.register_target(_body_target)
	_context.stealth.emit_event(&"body_fall", global_position)
	incapacitated.emit(self)


func _refresh_tuning() -> void:
	_behaviour = _context.config.behaviour_of(archetype)


## Направление шага по навигационной сетке к цели мозга (без вертикали) или ноль.
func _steer() -> Vector3:
	if not _brain.has_move_target():
		_has_nav_target = false
		return Vector3.ZERO
	var target := _brain.move_target()
	if not _has_nav_target or _nav_target.distance_to(target) > _behaviour.arrive_distance:
		_nav_target = target
		_agent.target_position = target
		_has_nav_target = true
	if _agent.is_navigation_finished():
		return Vector3.ZERO
	var offset := _agent.get_next_path_position() - global_position
	offset.y = 0.0
	return offset.normalized() if offset.length_squared() > 0.0 else Vector3.ZERO


func _turn(delta: float, move_direction: Vector3) -> void:
	var look := move_direction
	if _brain.has_look_target():
		look = _brain.look_target() - global_position
	look.y = 0.0
	if look.length_squared() <= 0.0:
		return
	var target_yaw := atan2(-look.x, -look.z)
	# Угол считается в мировых координатах, поэтому и поворот — в мировых (родитель может быть повёрнут).
	global_rotation.y = rotate_toward(global_rotation.y, target_yaw, deg_to_rad(_brain.turn_speed()) * delta)


## Тело ложится на спину: визуал поворачивается вокруг ступней, точки тела едут вместе с ним.
func _collapse() -> void:
	var radius := (_collision.shape as CapsuleShape3D).radius
	var duration := _context.config.takedown().duration
	var tween := create_tween().set_parallel().set_process_mode(Tween.TWEEN_PROCESS_PHYSICS)
	tween.tween_property(_visual, ^"rotation:x", PI * 0.5, duration)
	tween.tween_property(_visual, ^"position:y", radius, duration)
	set_physics_process(false)
