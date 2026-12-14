class_name GameContext
extends RefCounted
## Сервисы уровня, которые композиционный корень (Main) раздаёт персонажам.
##
## Персонажи не ищут сервисы сами (через автозагрузки или пути в дереве), а получают их сверху
## в bind_context(). Так любую сцену можно запустить в тесте с подменёнными сервисами.

var config: GameConfig
var stealth: StealthDirector
var traversal: TraversalSolver
var player: Player
var guards: Array[Guard] = []


func _init(
	p_config: GameConfig,
	p_stealth: StealthDirector,
	p_traversal: TraversalSolver,
) -> void:
	config = p_config
	stealth = p_stealth
	traversal = p_traversal
