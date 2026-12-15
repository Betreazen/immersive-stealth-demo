class_name PlayerLockedState
extends PlayerState
## Управление временно отключено: тихое убийство идёт заданное время, конец миссии — бессрочно.

## Пути настроек (ADR-0006; проверяет test_config_paths.gd).
const EXPOSURE_PATH := "player.exposure.locked"
const GRAVITY_PATH := "player.locomotion.gravity"
const MAX_FALL_SPEED_PATH := "player.locomotion.max_fall_speed"

var _time_left: float = 0.0
var _then: PlayerState


## `duration` < 0 — заблокировано до явной смены состояния. `then` — куда перейти по окончании.
func setup(duration: float, then: PlayerState) -> void:
	_time_left = duration
	_then = then


func exposure() -> float:
	return player.context.config.get(EXPOSURE_PATH)


func enter() -> void:
	player.camera.reset_lean()


func physics_update(delta: float, _input: PlayerInput) -> void:
	player.velocity.x = 0.0
	player.velocity.z = 0.0
	if not player.is_on_floor():
		# Своя гравитация игрока (`player.toml` → `locomotion.gravity`), как у модели передвижения.
		var gravity: float = player.context.config.get(GRAVITY_PATH)
		var max_fall_speed: float = player.context.config.get(MAX_FALL_SPEED_PATH)
		player.velocity.y = maxf(player.velocity.y - gravity * delta, -max_fall_speed)
	player.move_and_slide()
	if _time_left < 0.0:
		return
	_time_left -= delta
	if _time_left <= 0.0 and _then != null:
		player.change_state(_then)
