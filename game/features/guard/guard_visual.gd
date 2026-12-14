class_name GuardVisual
extends Node3D
## Внешний вид охранника: костюм Quaternius, голова из базового тела того же скелета и анимации из
## Universal Animation Library, которые AnimationTree смешивает по скорости и тревоге.
##
## Логики здесь нет: визуал только читает скорость тела и состояние датчика своего охранника.
## Пороги смешивания лежат в сцене (точки BlendSpace1D у AnimationTree), а не в коде.

## Источник анимаций. Скелет у библиотеки, костюмов и базовых тел один (65 костей UE-манекена),
## поэтому клипы играют на костюме без ретаргетинга.
const ANIMATION_SOURCE := "res://assets/third_party/quaternius/universal_animation_library/UAL1_Standard.glb"
## Источник головы: из полного тела оставляем только голову и шею, иначе тело пробивает одежду.
const HEAD_SOURCE := "res://assets/third_party/quaternius/universal_base_characters/base_characters/Superhero_Male_FullBody.gltf"
const HEAD_BONES: Array[StringName] = [&"Head", &"neck_01"]
## Вершина остаётся в голове, если на кости головы и шеи приходится не меньше этой доли веса.
const HEAD_WEIGHT_THRESHOLD := 0.5

const PARAM_STATE := &"parameters/state/transition_request"
const PARAM_CALM := &"parameters/calm/blend_position"
const PARAM_SEARCH := &"parameters/search/blend_position"

## Скелет костюма: к нему крепятся голова и причёска.
@export var skeleton: Skeleton3D
@export var animation_tree: AnimationTree
## Капюшон костюма. Без капюшона показывается причёска.
@export var hood: MeshInstance3D
@export var show_hood: bool = true
@export var hair_scene: PackedScene
## Цвет, на который умножается текстура костюма (тёмная холодная форма охраны).
@export var outfit_tint: Color = Color(1, 1, 1, 1)
## Насколько цвет «мундира» (`Guard.coat`) осветляется перед умножением на текстуру костюма.
@export_range(0.0, 1.0) var coat_lighten: float = 0.35
## Сглаживание скорости для смешивания, 1/с.
@export_range(0.1, 40.0, 0.1, "suffix:1/s") var speed_smoothing: float = 10.0
## Точка тела для восприятия (StealthTarget): следует за костью, чтобы лежащее тело было на земле.
@export var torso_point: Node3D
@export var torso_bone: StringName = &"spine_02"
## Подъём точки тела над костью, м: луч к лежащему телу не должен цепляться за пол.
@export_range(0.0, 1.0, 0.01, "suffix:m") var torso_lift: float = 0.2

static var _shared_library: AnimationLibrary
static var _shared_head: Array[Dictionary] = []

var _guard: Guard
var _speed: float = 0.0
var _dead: bool = false
var _torso_bone_index: int = -1


func _ready() -> void:
	_guard = get_parent() as Guard
	_attach_head()
	if not show_hood:
		_swap_hood_for_hair()
	_apply_tint(outfit_tint)
	_torso_bone_index = skeleton.find_bone(torso_bone)
	animation_tree.add_animation_library(&"", _animation_library())
	animation_tree.active = true


func _process(delta: float) -> void:
	if _guard == null:
		return
	var horizontal := Vector3(_guard.velocity.x, 0.0, _guard.velocity.z).length()
	_speed = lerpf(_speed, 0.0 if _dead else horizontal, 1.0 - exp(-speed_smoothing * delta))
	animation_tree.set(PARAM_CALM, _speed)
	animation_tree.set(PARAM_SEARCH, _speed)
	if not _dead:
		animation_tree.set(PARAM_STATE, _state_input())
	_follow_torso()


## Перекрашивает костюм под цвет «мундира» (материал `Guard.coat`): отличает архетипы на глаз.
func apply_coat(coat: Material) -> void:
	if coat is BaseMaterial3D:
		var color := (coat as BaseMaterial3D).albedo_color.lerp(Color.WHITE, coat_lighten)
		_apply_tint(outfit_tint * color)


## Устранение: анимация падения вместо живого смешивания.
func play_death() -> void:
	_dead = true
	animation_tree.set(PARAM_STATE, &"dead")


func _state_input() -> StringName:
	var state := _guard.sensor.state()
	if state == StealthSensor.STATE_SEARCHING:
		return &"search"
	return &"calm"


func _follow_torso() -> void:
	if torso_point == null or _torso_bone_index < 0:
		return
	var bone := skeleton.global_transform * skeleton.get_bone_global_pose(_torso_bone_index)
	torso_point.global_position = bone.origin + Vector3.UP * torso_lift


func _apply_tint(tint: Color) -> void:
	for mesh_instance in _outfit_meshes():
		for surface in mesh_instance.mesh.get_surface_count():
			var source := mesh_instance.mesh.surface_get_material(surface) as BaseMaterial3D
			if source == null:
				continue
			var tinted := source.duplicate() as BaseMaterial3D
			tinted.albedo_color = source.albedo_color * tint
			mesh_instance.set_surface_override_material(surface, tinted)


func _outfit_meshes() -> Array[MeshInstance3D]:
	var result: Array[MeshInstance3D] = []
	for child in skeleton.get_children():
		if child is MeshInstance3D and not child.has_meta(&"head_part"):
			result.append(child as MeshInstance3D)
	return result


func _attach_head() -> void:
	for part in _head_parts():
		var mesh_instance := MeshInstance3D.new()
		mesh_instance.name = part[&"name"]
		mesh_instance.mesh = part[&"mesh"]
		mesh_instance.skin = part[&"skin"]
		mesh_instance.set_meta(&"head_part", true)
		skeleton.add_child(mesh_instance)
		mesh_instance.skeleton = NodePath("..")


func _swap_hood_for_hair() -> void:
	if hood != null:
		hood.visible = false
	if hair_scene == null:
		return
	var hair_root := hair_scene.instantiate()
	for node in hair_root.find_children("*", "MeshInstance3D", true, false):
		var source := node as MeshInstance3D
		var mesh_instance := MeshInstance3D.new()
		mesh_instance.name = source.name
		mesh_instance.mesh = source.mesh
		mesh_instance.skin = source.skin
		mesh_instance.set_meta(&"head_part", true)
		skeleton.add_child(mesh_instance)
		mesh_instance.skeleton = NodePath("..")
	hair_root.free()


## Библиотека клипов UAL, общая для всех охранников (грузится один раз).
static func _animation_library() -> AnimationLibrary:
	if _shared_library == null:
		var source := (load(ANIMATION_SOURCE) as PackedScene).instantiate()
		var player := source.get_node(^"AnimationPlayer") as AnimationPlayer
		_shared_library = player.get_animation_library(&"")
		source.free()
	return _shared_library


## Части головы (меш, кожа, имя), общие для всех охранников: глаза, брови и голова с шеей,
## вырезанная из полного тела по весам костей.
static func _head_parts() -> Array[Dictionary]:
	if not _shared_head.is_empty():
		return _shared_head
	var source := (load(HEAD_SOURCE) as PackedScene).instantiate()
	var source_skeleton := source.find_children("*", "Skeleton3D", true, false)[0] as Skeleton3D
	for child in source_skeleton.get_children():
		var mesh_instance := child as MeshInstance3D
		if mesh_instance == null:
			continue
		var mesh := mesh_instance.mesh
		if mesh_instance.name.begins_with("SuperHero"):
			mesh = _head_only(mesh_instance.mesh as ArrayMesh, mesh_instance.skin, source_skeleton)
		_shared_head.append({&"name": mesh_instance.name, &"mesh": mesh, &"skin": mesh_instance.skin})
	source.free()
	return _shared_head


## Оставляет треугольники, у которых все вершины привязаны к голове и шее.
static func _head_only(source: ArrayMesh, skin: Skin, source_skeleton: Skeleton3D) -> ArrayMesh:
	var head_binds := {}
	for bind in skin.get_bind_count():
		var bone_name := skin.get_bind_name(bind)
		if bone_name == &"":
			bone_name = source_skeleton.get_bone_name(skin.get_bind_bone(bind))
		if HEAD_BONES.has(bone_name):
			head_binds[bind] = true
	var result := ArrayMesh.new()
	for surface in source.get_surface_count():
		var arrays := source.surface_get_arrays(surface)
		var bones: PackedInt32Array = arrays[Mesh.ARRAY_BONES]
		var weights: PackedFloat32Array = arrays[Mesh.ARRAY_WEIGHTS]
		var vertex_count := (arrays[Mesh.ARRAY_VERTEX] as PackedVector3Array).size()
		@warning_ignore("integer_division")
		var stride := bones.size() / vertex_count
		var keep := PackedByteArray()
		keep.resize(vertex_count)
		for vertex in vertex_count:
			var head_weight := 0.0
			for influence in stride:
				var slot := vertex * stride + influence
				if head_binds.has(bones[slot]):
					head_weight += weights[slot]
			keep[vertex] = 1 if head_weight >= HEAD_WEIGHT_THRESHOLD else 0
		var indices: PackedInt32Array = arrays[Mesh.ARRAY_INDEX]
		var kept := PackedInt32Array()
		for triangle in range(0, indices.size(), 3):
			if keep[indices[triangle]] and keep[indices[triangle + 1]] and keep[indices[triangle + 2]]:
				kept.append_array([indices[triangle], indices[triangle + 1], indices[triangle + 2]])
		if kept.is_empty():
			continue
		arrays[Mesh.ARRAY_INDEX] = kept
		var flags := source.surface_get_format(surface) & Mesh.ARRAY_FLAG_USE_8_BONE_WEIGHTS
		result.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays, [], {}, flags)
		result.surface_set_material(result.get_surface_count() - 1, source.surface_get_material(surface))
	return result
