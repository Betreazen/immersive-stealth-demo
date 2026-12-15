class_name StealthDebugView
extends MeshInstance3D
## Отладочная отрисовка стелса: конусы зрения охранников (цвет — состояние) и кольца шумов.
## Включается действием toggle_debug. В релизной сборке не нужна, но и не мешает: по умолчанию скрыта.

## Пути настроек (ADR-0006; проверяет test_config_paths.gd): архетип → профиль восприятия → зрение.
const ARCHETYPES_PATH := "guards.archetypes"
const PERCEPTION_PROFILES_PATH := "perception.profiles"

@export var calm_color: Color = Color.WHITE
@export var suspicious_color: Color = Color.WHITE
@export var alerted_color: Color = Color.WHITE
@export var searching_color: Color = Color.WHITE
@export var noise_color: Color = Color.WHITE
## Прозрачность дальнего конуса и периферии относительно ближнего конуса.
@export_range(0.0, 1.0) var secondary_alpha: float = 1.0
## Сколько секунд кольцо шума остаётся на экране.
@export var noise_lifetime: float = 1.0
## Сегментов на окружность и дугу конуса.
@export var segments: int = 32

var _context: GameContext
var _mesh: ImmediateMesh = ImmediateMesh.new()
var _noises: Array[Dictionary] = []


func _ready() -> void:
	mesh = _mesh
	top_level = true
	visible = false


func bind(ctx: GameContext) -> void:
	_context = ctx
	ctx.stealth.noise_emitted.connect(_on_noise_emitted)


func toggle() -> void:
	visible = not visible


func _process(delta: float) -> void:
	_age_noises(delta)
	_mesh.clear_surfaces()
	if not visible or _context == null:
		return
	_mesh.surface_begin(Mesh.PRIMITIVE_LINES)
	for guard in _context.guards:
		if not guard.is_incapacitated():
			_draw_vision(guard)
	for noise in _noises:
		var fade := 1.0 - float(noise["age"]) / noise_lifetime
		_draw_circle(noise["position"] as Vector3, float(noise["radius"]), Color(noise_color, fade))
	_mesh.surface_end()


func _on_noise_emitted(position: Vector3, radius: float, _kind: StringName) -> void:
	if radius > 0.0:
		_noises.append({"position": position, "radius": radius, "age": 0.0})


func _age_noises(delta: float) -> void:
	for noise in _noises:
		noise["age"] = float(noise["age"]) + delta
	_noises = _noises.filter(func(n: Dictionary) -> bool: return float(n["age"]) < noise_lifetime)


func _draw_vision(guard: Guard) -> void:
	var config := _context.config
	if not config.has_archetype(guard.archetype):
		return
	var profile: String = config.get("%s.%s.perception" % [ARCHETYPES_PATH, guard.archetype])
	var vision := config.section("%s.%s.vision" % [PERCEPTION_PROFILES_PATH, profile])
	var eye := guard.sensor.global_position
	var forward := -guard.sensor.global_basis.z
	var color := _color_for(guard.sensor.state())
	var secondary := Color(color, color.a * secondary_alpha)
	_draw_cone(eye, forward, vision["near_range"], vision["near_half_angle_deg"], color)
	_draw_cone(eye, forward, vision["far_range"], vision["far_half_angle_deg"], secondary)
	_draw_circle(eye, vision["peripheral_range"], secondary)


func _draw_cone(origin: Vector3, forward: Vector3, reach: float, half_angle_deg: float, color: Color) -> void:
	var half := deg_to_rad(half_angle_deg)
	var previous := origin + forward.rotated(Vector3.UP, -half) * reach
	_line(origin, previous, color)
	for i in range(1, segments + 1):
		var angle := lerpf(-half, half, float(i) / segments)
		var point := origin + forward.rotated(Vector3.UP, angle) * reach
		_line(previous, point, color)
		previous = point
	_line(previous, origin, color)


func _draw_circle(center: Vector3, radius: float, color: Color) -> void:
	var previous := center + Vector3(radius, 0.0, 0.0)
	for i in range(1, segments + 1):
		var angle := TAU * float(i) / segments
		var point := center + Vector3(cos(angle), 0.0, sin(angle)) * radius
		_line(previous, point, color)
		previous = point


func _line(a: Vector3, b: Vector3, color: Color) -> void:
	_mesh.surface_set_color(color)
	_mesh.surface_add_vertex(a)
	_mesh.surface_set_color(color)
	_mesh.surface_add_vertex(b)


func _color_for(state: int) -> Color:
	match state:
		StealthSensor.STATE_SUSPICIOUS:
			return suspicious_color
		StealthSensor.STATE_ALERTED:
			return alerted_color
		StealthSensor.STATE_SEARCHING:
			return searching_color
		_:
			return calm_color
