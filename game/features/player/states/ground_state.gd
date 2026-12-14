class_name PlayerGroundState
extends PlayerState
## Обычное передвижение: медленный шаг, ход, рывок, присед, подкат, прыжок, ступени, забирание на
## уступы и перемахивание на бегу. Правила считает ядро (PlayerMotor, TraversalSolver): здесь только
## исполнение — скорость в тело, подъём на ступень, шумы и последствия приземления.


func physics_update(delta: float, input: PlayerInput) -> void:
	if _try_mantle(input):
		return

	var crouching := player.motor.is_crouching()
	var can_stand := not crouching or player.can_stand()
	var was_on_floor := player.is_on_floor()
	player.velocity = player.motor.step(
		player.wish_direction(input.move),
		-player.global_basis.z,
		input.run,
		input.slow,
		input.crouch,
		input.jump_pressed,
		player.velocity,
		was_on_floor,
		can_stand,
		player.global_position.y,
		player.get_floor_normal() if was_on_floor else Vector3.UP,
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
	# Последним: смертельное падение меняет состояние игрока (провал миссии).
	player.report_landing(player.motor.fall_damage(), player.motor.fall_severity())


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


## Нарочное забирание (прыжок у края, удержание прыжка в полёте) или перемахивание на бегу.
func _try_mantle(input: PlayerInput) -> bool:
	var on_floor := player.is_on_floor()
	var ledge: LedgeView = null
	if input.jump_pressed or (not on_floor and input.jump_held):
		ledge = player.find_mantle()
	elif on_floor and not player.motor.is_crouching() and input.move != Vector2.ZERO:
		ledge = player.find_vault()
	if ledge == null:
		return false
	player.start_mantle(ledge)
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
