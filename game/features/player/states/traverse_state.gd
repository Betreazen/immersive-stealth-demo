class_name PlayerTraverseState
extends PlayerState
## Перемещение по заранее рассчитанному пути: рывок телепорта или подъём на уступ.
##
## Путь уже проверен решателем перемещений (TraversalSolver), поэтому тело переносится напрямую,
## без скольжения по коллизиям.

var _path: PackedVector3Array = PackedVector3Array()
var _segment_lengths: PackedFloat32Array = PackedFloat32Array()
var _total_length: float = 0.0
var _duration: float = 0.0
var _elapsed: float = 0.0
var _on_finished: Callable


## Путь из точек ступней, длительность и что сделать по прибытии.
func setup(path: PackedVector3Array, duration: float, on_finished: Callable) -> void:
	_path = path
	_duration = duration
	_on_finished = on_finished
	_segment_lengths.clear()
	_total_length = 0.0
	for i in range(1, _path.size()):
		var length := _path[i - 1].distance_to(_path[i])
		_segment_lengths.append(length)
		_total_length += length


func exposure() -> float:
	return player.exposure_tuning.traversing


func enter() -> void:
	_elapsed = 0.0
	player.velocity = Vector3.ZERO
	player.camera.reset_lean()


func physics_update(delta: float, _input: PlayerInput) -> void:
	_elapsed += delta
	var progress := clampf(_elapsed / _duration, 0.0, 1.0) if _duration > 0.0 else 1.0
	player.global_position = _point_at(progress * _total_length)
	if progress >= 1.0:
		_on_finished.call()


func _point_at(distance: float) -> Vector3:
	var left := distance
	for i in _segment_lengths.size():
		var length := _segment_lengths[i]
		if left <= length and length > 0.0:
			return _path[i].lerp(_path[i + 1], left / length)
		left -= length
	return _path[_path.size() - 1]
