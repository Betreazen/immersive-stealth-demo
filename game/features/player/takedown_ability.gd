class_name TakedownAbility
extends Node
## Тихое убийство: ищет охранника, которого можно устранить со спины, и выполняет по нажатию.

## Текущая подходящая жертва или null.
var candidate: Guard = null

var _player: Player


func bind(player: Player) -> void:
	_player = player


func physics_update(input: PlayerInput) -> void:
	candidate = _find_candidate()
	if candidate != null and input.interact_pressed:
		var victim := candidate
		candidate = null
		_player.start_takedown(victim)


func clear() -> void:
	candidate = null


func _find_candidate() -> Guard:
	var best: Guard = null
	var best_distance := INF
	var origin := _player.global_position
	for guard in _player.context.guards:
		if not guard.can_be_taken_down_from(origin):
			continue
		var distance := origin.distance_squared_to(guard.global_position)
		if distance < best_distance:
			best = guard
			best_distance = distance
	return best
