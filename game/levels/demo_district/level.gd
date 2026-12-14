class_name Level
extends Node3D
## Уровень: геометрия, навигация, персонажи, точка появления игрока и зона эвакуации.
##
## Уровень ничего не знает о сервисах игры: их раздаёт персонажам композиционный корень (Main).

@export var player_spawn: Marker3D
@export var extraction_zone: ExtractionZone

@onready var _navigation: NavigationRegion3D = %Navigation
@onready var _actors: Node3D = %Actors


## Запекает навигационную сетку по коллизиям геометрии уровня (синхронно).
func bake_navigation() -> void:
	_navigation.bake_navigation_mesh(false)


func guards() -> Array[Guard]:
	var result: Array[Guard] = []
	for node in _actors.find_children("*", "", true, false):
		if node is Guard:
			result.append(node as Guard)
	return result
