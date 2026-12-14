class_name TakedownAbility
extends Node
## Тихое убийство. Выбор жертвы, буфер нажатия, грейс и гистерезис — в ядре (TakedownSolver на Rust);
## здесь — снимки живых охранников и исполнение плана. В подкате дальность выбора больше
## (`slide_engage_distance`): подкат в спину охраннику открывает убийство раньше.

## Текущая подходящая жертва или null.
var candidate: Guard = null
## Ключ подсказки, почему ближайшая жертва в поле зрения недоступна; пусто — подсказки нет.
var blocked_prompt: StringName = &""

var _player: Player
var _solver: TakedownSolver
var _guards: Array[Guard] = []
var _ids := PackedInt64Array()
var _feet := PackedVector3Array()
var _chests := PackedVector3Array()
var _forwards := PackedVector3Array()
var _states := PackedInt32Array()


func bind(player: Player) -> void:
	_player = player
	var traversal := player.context.traversal
	_solver = TakedownSolver.create(player.context.config, traversal.geometry_mask, traversal.body_mask)


func physics_update(input: PlayerInput, delta: float) -> void:
	_snapshot_guards()
	_solver.step(
		_player,
		_player.global_position,
		_player.chest_position(),
		_player.camera.aim_direction(),
		_ids,
		_feet,
		_chests,
		_forwards,
		_states,
		input.interact_pressed,
		_player.motor.is_sliding(),
		delta,
		_player.exclusions(),
	)
	candidate = null
	blocked_prompt = &""
	match _solver.hint_kind():
		TakedownSolver.HINT_READY:
			candidate = _guards[_solver.hint_index()]
		TakedownSolver.HINT_BLOCKED:
			blocked_prompt = _prompt_for_block(_solver.hint_block())
	if _solver.has_plan():
		var victim := _guards[_solver.plan_index()]
		candidate = null
		_player.start_takedown(victim, _solver.plan_pose(), _solver.plan_face())


func clear() -> void:
	candidate = null
	blocked_prompt = &""
	if _solver != null:
		_solver.reset()


func _snapshot_guards() -> void:
	_guards.clear()
	_ids.clear()
	_feet.clear()
	_chests.clear()
	_forwards.clear()
	_states.clear()
	for guard in _player.context.guards:
		if guard.is_incapacitated():
			continue
		_guards.append(guard)
		_ids.append(guard.get_instance_id())
		_feet.append(guard.global_position)
		_chests.append(guard.chest_position())
		_forwards.append(-guard.global_basis.z)
		_states.append(guard.awareness_code())


static func _prompt_for_block(block: int) -> StringName:
	match block:
		TakedownSolver.BLOCK_NOT_BEHIND:
			return &"HUD_PROMPT_TAKEDOWN_NOT_BEHIND"
		TakedownSolver.BLOCK_VICTIM_ALERTED:
			return &"HUD_PROMPT_TAKEDOWN_ALERTED"
		_:
			return &""


## Точка пути подтягивания в позу убийства (кривая — в ядре).
func approach_point(from: Vector3, pose: Vector3, progress: float) -> Vector3:
	return _solver.approach_point(from, pose, progress)
