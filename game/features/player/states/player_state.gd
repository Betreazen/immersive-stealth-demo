@abstract
class_name PlayerState
extends RefCounted
## Состояние игрока. Игрок держит по одному экземпляру каждого состояния и переключает их.
##
## Параметры состояния (уступ, путь, длительность) задаются его методом setup() до переключения:
## так параметры типизированы, а не передаются словарём.

var player: Player


func _init(p_player: Player) -> void:
	player = p_player


func enter() -> void:
	pass


func exit() -> void:
	pass


@abstract func physics_update(delta: float, input: PlayerInput) -> void


## Можно ли в этом состоянии целиться и телепортироваться.
func allows_blink() -> bool:
	return false


## Можно ли в этом состоянии выполнить тихое убийство.
func allows_takedown() -> bool:
	return false


## Насколько игрока сейчас видно. Каждое состояние отвечает за своё значение.
@abstract func exposure() -> float


## Ключ подсказки интерфейса для этого состояния; пустая строка — подсказки нет.
func prompt_key() -> StringName:
	return &""
