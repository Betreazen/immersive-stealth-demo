class_name PlayerHangState
extends PlayerState
## Вис на краю уступа. Вперёд или прыжок — подтянуться, присед — отпустить.

## Пути настроек (ADR-0006; проверяет test_config_paths.gd).
const SNAP_TURN_TIME_PATH := "player.camera.snap_turn_time"
const EXPOSURE_PATH := "player.exposure.hanging"

var _ledge: LedgeView
var _snap_turn_time: float = 0.0
var _exposure: float = 0.0


func apply_tuning(config: GameConfig) -> void:
	_snap_turn_time = config.value(SNAP_TURN_TIME_PATH)
	_exposure = config.value(EXPOSURE_PATH)


func setup(ledge: LedgeView) -> void:
	_ledge = ledge


func enter() -> void:
	player.velocity = Vector3.ZERO
	player.turn_towards(-_ledge.wall_normal, _snap_turn_time)
	player.camera.reset_lean()
	player.motor.reset_motion(false)
	player.report_feel_event(ViewFeel.EVENT_HANG_CATCH)


func physics_update(_delta: float, input: PlayerInput) -> void:
	player.velocity = Vector3.ZERO
	if input.jump_pressed or input.forward_pressed:
		player.start_mantle_from_hang(_ledge)
	elif input.crouch:
		player.change_state(player.ground_state)


## С уступа можно телепортироваться, но не убивать: руки заняты.
func allows_blink() -> bool:
	return true


func exposure() -> float:
	return _exposure


func prompt_key() -> StringName:
	return &"HUD_PROMPT_CLIMB"
