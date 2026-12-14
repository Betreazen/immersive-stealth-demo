class_name PlayerLockedState
extends PlayerState
## Управление временно отключено: тихое убийство идёт заданное время, конец миссии — бессрочно.

var _time_left: float = 0.0
var _then: PlayerState


## `duration` < 0 — заблокировано до явной смены состояния. `then` — куда перейти по окончании.
func setup(duration: float, then: PlayerState) -> void:
	_time_left = duration
	_then = then


func exposure() -> float:
	return player.exposure_tuning.locked


func enter() -> void:
	player.camera.reset_lean()


func physics_update(delta: float, _input: PlayerInput) -> void:
	player.velocity.x = 0.0
	player.velocity.z = 0.0
	if not player.is_on_floor():
		# Своя гравитация игрока (`player.toml` → `locomotion.gravity`), как у модели передвижения.
		var tuning := player.locomotion_tuning
		player.velocity.y = maxf(player.velocity.y - tuning.gravity * delta, -tuning.max_fall_speed)
	player.move_and_slide()
	if _time_left < 0.0:
		return
	_time_left -= delta
	if _time_left <= 0.0 and _then != null:
		player.change_state(_then)
