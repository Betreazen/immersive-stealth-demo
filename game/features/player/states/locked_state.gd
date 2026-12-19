class_name PlayerLockedState
extends PlayerState
## Управление временно отключено: тихое убийство идёт заданное время, конец миссии — бессрочно.

## Пути настроек (ADR-0006; проверяет test_config_paths.gd).
const EXPOSURE_PATH := "player.exposure.locked"
const GRAVITY_PATH := "player.locomotion.gravity"
const MAX_FALL_SPEED_PATH := "player.locomotion.max_fall_speed"

var _time_left: float = 0.0
var _then: PlayerState
var _exposure: float = 0.0
## Своя гравитация игрока (`player.toml` → `locomotion`), как у модели передвижения.
var _gravity: float = 0.0
var _max_fall_speed: float = 0.0


func apply_tuning(config: GameConfig) -> void:
	_exposure = config.value(EXPOSURE_PATH)
	_gravity = config.value(GRAVITY_PATH)
	_max_fall_speed = config.value(MAX_FALL_SPEED_PATH)


## `duration` < 0 — заблокировано до явной смены состояния. `then` — куда перейти по окончании.
func setup(duration: float, then: PlayerState) -> void:
	_time_left = duration
	_then = then


func exposure() -> float:
	return _exposure


func enter() -> void:
	player.camera.reset_lean()


func physics_update(delta: float, _input: PlayerInput) -> void:
	player.velocity.x = 0.0
	player.velocity.z = 0.0
	if not player.is_on_floor():
		player.velocity.y = maxf(player.velocity.y - _gravity * delta, -_max_fall_speed)
	player.move_and_slide()
	if _time_left < 0.0:
		return
	_time_left -= delta
	if _time_left <= 0.0 and _then != null:
		player.change_state(_then)
