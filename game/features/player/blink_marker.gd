class_name BlinkMarker
extends MeshInstance3D
## Метка места прибытия телепорта. Цвет показывает исход: встать, повиснуть или упасть.

@export var stand_color: Color = Color.WHITE
@export var hang_color: Color = Color.WHITE
@export var fall_color: Color = Color.WHITE

var _material: StandardMaterial3D


func _ready() -> void:
	top_level = true
	visible = false
	_material = material_override as StandardMaterial3D


func show_plan(plan: BlinkPlanView) -> void:
	if plan == null:
		visible = false
		return
	visible = true
	global_position = plan.marker
	_material.albedo_color = _color_for(plan.outcome)


func hide_marker() -> void:
	visible = false


func _color_for(outcome: int) -> Color:
	match outcome:
		TraversalSolver.OUTCOME_HANG:
			return hang_color
		TraversalSolver.OUTCOME_FALL:
			return fall_color
		_:
			return stand_color
