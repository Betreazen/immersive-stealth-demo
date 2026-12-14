class_name PlayerGroundState
extends PlayerState
## Обычное передвижение: ходьба, бег, присед, подкат, прыжок, ступени, забирание на уступы.
## Подкат считает ядро (PlayerMotor): здесь он — обычный шаг модели в стойке приседа.


func physics_update(delta: float, input: PlayerInput) -> void:
	if _try_mantle(input):
		return

	var crouching := player.motor.is_crouching()
	var can_stand := not crouching or player.can_stand()
	var was_on_floor := player.is_on_floor()
	player.velocity = player.motor.step(
		player.wish_direction(input.move),
		input.run,
		input.crouch,
		input.jump_pressed,
		player.velocity,
		was_on_floor,
		can_stand,
		player.get_gravity(),
		delta,
	)
	var start_y := player.global_position.y
	if was_on_floor and player.velocity.y <= 0.0:
		_step_up(delta)
	player.move_and_slide()
	if was_on_floor and not player.is_on_floor() and player.velocity.y <= 0.0:
		_step_down(delta)
	player.apply_stance(player.motor.is_crouching())

	# Скачок по высоте, которого нет в скорости: ступень вверх или спуск со ступени вниз.
	var vertical_snap := 0.0
	if was_on_floor and player.is_on_floor():
		vertical_snap = (player.global_position.y - start_y) - player.velocity.y * delta
	player.report_ground_step(vertical_snap)
	_report_noise()


func allows_blink() -> bool:
	return true


func allows_takedown() -> bool:
	return true


func exposure() -> float:
	return player.motor.exposure()


## Ступень впереди по ходу движения: ядро решает, на сколько поднять тело перед move_and_slide().
func _step_up(delta: float) -> void:
	var motion := Vector3(player.velocity.x, 0.0, player.velocity.z) * delta
	if motion.is_zero_approx():
		return
	var lift := player.context.traversal.plan_step_up(
		player, player.global_position, motion, player.motor.is_crouching(), player.exclusions()
	)
	if lift > 0.0:
		player.global_position.y += lift


## Тело сошло с кромки ступени: ядро решает, ступень ли это (опуститься) или обрыв (падать).
func _step_down(delta: float) -> void:
	var motion := Vector3(player.velocity.x, 0.0, player.velocity.z) * delta
	var drop := player.context.traversal.plan_step_down(
		player, player.global_position, motion, player.motor.is_crouching(), player.exclusions()
	)
	if drop <= 0.0:
		return
	player.global_position.y -= drop
	player.velocity.y = 0.0
	player.apply_floor_snap()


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
	var slide := player.motor.slide_noise_radius()
	if slide > 0.0:
		player.emit_noise(slide, &"slide")
	var landing := player.motor.landing_radius()
	if landing > 0.0:
		player.emit_noise(landing, &"landing")
