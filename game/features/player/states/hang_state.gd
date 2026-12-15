class_name PlayerHangState
extends PlayerState
## Вис на краю уступа. Вперёд или прыжок — подтянуться, присед — отпустить.

## Пути настроек (ADR-0006; проверяет test_config_paths.gd).
const SNAP_TURN_TIME_PATH := "player.camera.snap_turn_time"
const EXPOSURE_PATH := "player.exposure.hanging"

var _ledge: LedgeView


func setup(ledge: LedgeView) -> void:
	_ledge = ledge


func enter() -> void:
	player.velocity = Vector3.ZERO
	player.turn_towards(-_ledge.wall_normal, player.context.config.get(SNAP_TURN_TIME_PATH))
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
	return player.context.config.get(EXPOSURE_PATH)


func prompt_key() -> StringName:
	return &"HUD_PROMPT_CLIMB"
