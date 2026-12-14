class_name MissionDirector
extends Node
## Ход миссии: задачи по порядку, победа и поражение.

signal objective_changed(title_key: StringName)
signal completed(message_key: StringName)
signal failed(message_key: StringName)

@export var definition: MissionDefinition

var _context: GameContext
var _level: Level
var _index: int = -1
var _finished: bool = false


func start(ctx: GameContext, level: Level) -> void:
	_context = ctx
	_level = level
	for guard in ctx.guards:
		guard.caught_intruder.connect(_on_caught)
		guard.incapacitated.connect(_on_guard_incapacitated)
	level.extraction_zone.player_entered.connect(_on_extraction_reached)
	ctx.player.fell_to_death.connect(_on_fell_to_death)
	_advance()


func current_objective() -> ObjectiveDefinition:
	if _index < 0 or _index >= definition.objectives.size():
		return null
	return definition.objectives[_index]


func is_finished() -> bool:
	return _finished


func _advance() -> void:
	_index += 1
	var objective := current_objective()
	if objective == null:
		_finish_success()
		return
	_level.extraction_zone.set_active(objective.kind == ObjectiveDefinition.Kind.REACH_EXTRACTION)
	objective_changed.emit(objective.title_key)
	if _is_satisfied(objective):
		_advance()


func _is_satisfied(objective: ObjectiveDefinition) -> bool:
	match objective.kind:
		ObjectiveDefinition.Kind.ELIMINATE_TARGETS:
			return _context.guards.all(
				func(g: Guard) -> bool: return not g.is_mission_target or g.is_incapacitated()
			)
		_:
			return false


func _on_guard_incapacitated(_guard: Guard) -> void:
	var objective := current_objective()
	if not _finished and objective != null and _is_satisfied(objective):
		_advance()


func _on_extraction_reached() -> void:
	var objective := current_objective()
	if not _finished and objective != null and objective.kind == ObjectiveDefinition.Kind.REACH_EXTRACTION:
		_advance()


func _on_caught(_guard: Guard) -> void:
	_fail(definition.caught_key)


## Смертельное падение. По правилу — откат к последнему сохранению; пока сохранений нет, это провал
## миссии (заново — F9).
func _on_fell_to_death() -> void:
	_fail(definition.fall_key)


func _fail(message_key: StringName) -> void:
	if _finished:
		return
	_finished = true
	_level.extraction_zone.set_active(false)
	_context.player.disable_controls()
	failed.emit(message_key)


func _finish_success() -> void:
	_finished = true
	_level.extraction_zone.set_active(false)
	_context.player.disable_controls()
	completed.emit(definition.completed_key)
