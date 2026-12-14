@tool
class_name PropFixture
extends Node3D
## Проп с подменой материалов и, если задан `lamp`, со своим светом (фонарь).
##
## Модель и свет создаются при загрузке внутренними детьми: в файл сцены пишутся только ссылки на
## модель, материалы и LampPreset. Поэтому числа света лежат в пресетах, а не в каждой сцене.
## Модель светильника кладётся на отдельный слой отрисовки FIXTURE_LAYER, а свет фонарей этот слой
## не затеняет: иначе каркас фонаря отбросил бы на мостовую тень-звезду от собственной лампы.
## Камера и луна слой видят как обычно.

## Слой отрисовки 20: модели светильников.
const FIXTURE_LAYER := 1 << 19
const ALL_LAYERS := (1 << 20) - 1

## Модель (glTF/glb). Пусто — светильник без модели (свет из-под карниза, из окна и т. п.).
@export var model: PackedScene:
	set(value):
		model = value
		_refresh()
## Материал на все поверхности модели, кроме подменённых по имени. Пусто — свои материалы модели.
@export var body_material: Material:
	set(value):
		body_material = value
		_refresh()
## Подмена по имени материала поверхности: подстрока имени (без учёта регистра) → материал.
## Так стекло и лампа фонаря получают светящиеся материалы.
@export var surface_materials: Dictionary[String, Material] = {}:
	set(value):
		surface_materials = value
		_refresh()
## Свет светильника. Пусто — просто проп.
@export var lamp: LampPreset:
	set(value):
		lamp = value
		_refresh()
## Свет отбрасывает тени. Дорого: в уровне таких светильников немного (см. документ уровня).
@export var casts_shadows := false:
	set(value):
		casts_shadows = value
		_refresh()

var _light: OmniLight3D


## Свет светильника (null, если `lamp` не задан). Для будущей проверки «стоит ли игрок на свету».
func get_light() -> OmniLight3D:
	return _light


func _ready() -> void:
	_rebuild()


func _refresh() -> void:
	if is_node_ready():
		_rebuild()


func _rebuild() -> void:
	for child in get_children(true):
		if child.has_meta(&"fixture_built"):
			remove_child(child)
			child.queue_free()
	_light = null
	if model != null:
		var instance := model.instantiate() as Node3D
		instance.set_meta(&"fixture_built", true)
		add_child(instance, false, Node.INTERNAL_MODE_BACK)
		_dress(instance)
	if lamp != null:
		_light = _build_light()
		_light.set_meta(&"fixture_built", true)
		add_child(_light, false, Node.INTERNAL_MODE_BACK)


func _dress(instance: Node3D) -> void:
	for node in instance.find_children("*", "MeshInstance3D", true, false):
		var mesh_instance := node as MeshInstance3D
		if lamp != null:
			mesh_instance.layers = FIXTURE_LAYER
		if mesh_instance.mesh == null:
			continue
		for surface in mesh_instance.mesh.get_surface_count():
			var replacement := _material_for(mesh_instance.mesh.surface_get_material(surface))
			if replacement != null:
				mesh_instance.set_surface_override_material(surface, replacement)


func _material_for(original: Material) -> Material:
	var material_name := original.resource_name.to_lower() if original != null else ""
	for key: String in surface_materials:
		if material_name.contains(key.to_lower()):
			return surface_materials[key]
	return body_material


func _build_light() -> OmniLight3D:
	var light := OmniLight3D.new()
	light.name = "Light"
	light.position = lamp.offset
	light.light_color = lamp.color
	light.light_energy = lamp.energy
	light.light_indirect_energy = lamp.indirect_energy
	light.light_specular = lamp.specular
	light.light_volumetric_fog_energy = lamp.fog_energy
	light.omni_range = lamp.reach
	light.omni_attenuation = lamp.attenuation
	light.shadow_enabled = casts_shadows
	light.shadow_caster_mask = ALL_LAYERS & ~FIXTURE_LAYER
	light.distance_fade_enabled = lamp.fade_begin > 0.0
	light.distance_fade_begin = lamp.fade_begin
	light.distance_fade_length = lamp.fade_length
	light.distance_fade_shadow = lamp.shadow_fade_begin
	return light
