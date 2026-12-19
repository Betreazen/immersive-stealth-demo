class_name BlinkAbility
extends Node
## Телепорт: пока кнопка зажата — прицел и метка места прибытия, при отпускании — рывок.
##
## Куда именно попадёт игрок (встанет, повиснет, упадёт), решает ядро на Rust через TraversalSolver.

## Перезарядка: 1 — только что использован, 0 — готов.
signal cooldown_changed(ratio: float)

## Путь настройки перезарядки (ADR-0006; проверяет test_config_paths.gd).
const COOLDOWN_PATH := "abilities.blink.cooldown"

@export var marker: BlinkMarker

var _player: Player
## Перезарядка из настроек, с; обновляется в `configure` после reload.
var _cooldown: float = 0.0
var _cooldown_left: float = 0.0
var _plan: BlinkPlanView
var _aiming: bool = false


func bind(player: Player) -> void:
	_player = player


func configure(config: GameConfig) -> void:
	_cooldown = config.value(COOLDOWN_PATH)


## Вызывается игроком каждый физический кадр. `allowed` — разрешены ли способности в текущем состоянии.
func physics_update(delta: float, input: PlayerInput, allowed: bool) -> void:
	_tick_cooldown(delta)
	if not allowed:
		cancel()
		return
	if input.blink_held:
		_aiming = true
		_plan = _solve() if _cooldown_left <= 0.0 else null
		marker.show_plan(_plan)
		return
	if not _aiming:
		return
	_aiming = false
	marker.hide_marker()
	if _plan != null:
		var plan := _plan
		_plan = null
		_cooldown_left = _cooldown
		_player.start_blink(plan)


func cancel() -> void:
	_aiming = false
	_plan = null
	marker.hide_marker()


func _solve() -> BlinkPlanView:
	return _player.context.traversal.plan_blink(
		_player,
		_player.global_position,
		_player.camera.eye_position(),
		_player.camera.aim_direction(),
		_player.exclusions(),
	)


func _tick_cooldown(delta: float) -> void:
	if _cooldown_left <= 0.0:
		return
	_cooldown_left = maxf(0.0, _cooldown_left - delta)
	cooldown_changed.emit(_cooldown_left / _cooldown if _cooldown > 0.0 else 0.0)
