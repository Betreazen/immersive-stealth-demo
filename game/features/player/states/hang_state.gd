class_name PlayerHangState
extends PlayerState
## Вис на краю уступа. Вперёд или прыжок — подтянуться, присед — отпустить.

var _ledge: LedgeView


func setup(ledge: LedgeView) -> void:
	_ledge = ledge


func enter() -> void:
	player.velocity = Vector3.ZERO
	player.face_direction(-_ledge.wall_normal)
	player.camera.reset_lean()
	player.motor.reset_motion(false)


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
	return player.exposure_tuning.hanging


func prompt_key() -> StringName:
	return &"HUD_PROMPT_CLIMB"
