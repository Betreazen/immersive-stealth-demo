class_name PlayerGroundState
extends PlayerState
## Обычное передвижение: ходьба, бег, присед, прыжок, забирание на уступы.


func physics_update(delta: float, input: PlayerInput) -> void:
	if _try_mantle(input):
		return

	var crouching := player.motor.is_crouching()
	var can_stand := not crouching or player.can_stand()
	player.velocity = player.motor.step(
		player.wish_direction(input.move),
		input.run,
		input.crouch,
		input.jump_pressed,
		player.velocity,
		player.is_on_floor(),
		can_stand,
		player.get_gravity(),
		delta,
	)
	player.move_and_slide()
	player.apply_stance(player.motor.is_crouching())
	_report_noise()


func allows_blink() -> bool:
	return true


func allows_takedown() -> bool:
	return true


func exposure() -> float:
	return player.motor.exposure()


func _try_mantle(input: PlayerInput) -> bool:
	var airborne_grab := not player.is_on_floor() and input.jump_held
	if not (input.jump_pressed or airborne_grab):
		return false
	var ledge := player.find_mantle()
	if ledge == null:
		return false
	player.start_mantle(ledge, player.mantle_tuning.duration)
	return true


func _report_noise() -> void:
	var footstep := player.motor.footstep_radius()
	if footstep > 0.0:
		player.emit_noise(footstep, &"footstep")
	var landing := player.motor.landing_radius()
	if landing > 0.0:
		player.emit_noise(landing, &"landing")
