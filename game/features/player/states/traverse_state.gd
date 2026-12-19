class_name PlayerTraverseState
extends PlayerState
## Перемещение по заранее рассчитанному пути: рывок телепорта, подъём на уступ, подход к жертве.
##
## Путь уже проверен решателем перемещений (TraversalSolver), поэтому тело переносится напрямую,
## без скольжения по коллизиям. Форму пути (кривые с замедлением) задаёт ядро: состояние только
## спрашивает точку по прогрессу.

## Путь настройки заметности (ADR-0006; проверяет test_config_paths.gd).
const EXPOSURE_PATH := "player.exposure.traversing"

## Функция «прогресс 0..1 → позиция ступней».
var _path: Callable
var _duration: float = 0.0
var _elapsed: float = 0.0
var _on_finished: Callable
var _feel_event: int = ViewFeel.EVENT_NONE
var _exposure: float = 0.0


func apply_tuning(config: GameConfig) -> void:
	_exposure = config.value(EXPOSURE_PATH)


## `path` — функция прогресса, `duration` — длительность, `on_finished` — что сделать по прибытии,
## `feel_event` — событие ощущений камеры, которое получает прогресс каждый кадр (кивок при подъёме).
func setup(path: Callable, duration: float, on_finished: Callable, feel_event: int = ViewFeel.EVENT_NONE) -> void:
	_path = path
	_duration = duration
	_on_finished = on_finished
	_feel_event = feel_event


func exposure() -> float:
	return _exposure


func enter() -> void:
	_elapsed = 0.0
	player.velocity = Vector3.ZERO
	player.camera.reset_lean()


func physics_update(delta: float, _input: PlayerInput) -> void:
	_elapsed += delta
	var progress := clampf(_elapsed / _duration, 0.0, 1.0) if _duration > 0.0 else 1.0
	player.global_position = _path.call(progress) as Vector3
	if _feel_event != ViewFeel.EVENT_NONE:
		player.report_feel_event(_feel_event, progress)
	if progress >= 1.0:
		_on_finished.call()
