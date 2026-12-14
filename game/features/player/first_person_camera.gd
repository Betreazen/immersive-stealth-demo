class_name FirstPersonCamera
extends Node3D
## Голова игрока: наклон камеры по вертикали, высота глаз, выглядывание из-за угла и «рывок» поля зрения.
##
## Поворот по горизонтали делает само тело игрока, голова — только по вертикали.

@onready var _lean: Node3D = %Lean
@onready var _camera: Camera3D = %Camera

var _camera_tuning: CameraTuningView
var _body_tuning: BodyTuningView
var _pitch: float = 0.0
var _lean_amount: float = 0.0
var _fov_kick_deg: float = 0.0
var _fov_tween: Tween


func configure(camera_tuning: CameraTuningView, body_tuning: BodyTuningView) -> void:
	var first_time := _camera_tuning == null
	_camera_tuning = camera_tuning
	_body_tuning = body_tuning
	_camera.fov = _camera_tuning.fov_deg
	# При перечитывании настроек высоту глаз плавно подводит update_view, иначе камера дёрнется.
	if first_time:
		position.y = _body_tuning.stand_eye_height


## Поворот взгляда мышью: рысканье — телу `body`, тангаж — голове.
func apply_look(relative: Vector2, body: Node3D) -> void:
	if _camera_tuning == null:
		return
	var sensitivity := _camera_tuning.mouse_sensitivity
	body.rotate_y(-relative.x * sensitivity)
	var limit := deg_to_rad(_camera_tuning.pitch_limit_deg)
	_pitch = clampf(_pitch - relative.y * sensitivity, -limit, limit)
	rotation.x = _pitch


## Плавно подстраивает высоту глаз и выглядывание. `lean_limits` — сколько места слева и справа (м).
func update_view(delta: float, crouching: bool, lean_input: float, lean_limits: Vector2) -> void:
	if _camera_tuning == null:
		return
	var target_eye := _body_tuning.crouch_eye_height if crouching else _body_tuning.stand_eye_height
	var eye_span := _body_tuning.stand_eye_height - _body_tuning.crouch_eye_height
	position.y = move_toward(position.y, target_eye, eye_span / _body_tuning.stance_transition_time * delta)

	var weight := 1.0 - exp(-_camera_tuning.lean_speed * delta)
	_lean_amount = lerpf(_lean_amount, clampf(lean_input, -1.0, 1.0), weight)
	var offset := _lean_amount * _camera_tuning.lean_distance
	_lean.position.x = clampf(offset, -lean_limits.x, lean_limits.y)
	_lean.rotation.z = -_lean_amount * deg_to_rad(_camera_tuning.lean_roll_deg)
	_camera.fov = _camera_tuning.fov_deg + _fov_kick_deg


## Кратко расширяет поле зрения (ощущение скорости при телепорте).
func kick_fov(degrees: float, duration: float) -> void:
	if _fov_tween != null:
		_fov_tween.kill()
	_fov_kick_deg = degrees
	_fov_tween = create_tween()
	_fov_tween.tween_property(self, ^"_fov_kick_deg", 0.0, duration).set_ease(Tween.EASE_OUT)


## Сбрасывает выглядывание (вис, забирание, тихое убийство).
func reset_lean() -> void:
	_lean_amount = 0.0
	_lean.position.x = 0.0
	_lean.rotation.z = 0.0


func eye_position() -> Vector3:
	return _camera.global_position


func aim_direction() -> Vector3:
	return -_camera.global_basis.z
