class_name Main
extends Node
## Композиционный корень игры: загружает настройки, создаёт сервисы, уровень и игрока и раздаёт им
## контекст. Глобальных синглтонов (автозагрузок) в проекте нет: всё, что нужно персонажам, приходит
## сверху через GameContext.

## Настройка проекта с каталогом TOML-настроек.
const TUNING_DIRECTORY_SETTING := "game/config/tuning_directory"

@export var level_scene: PackedScene
@export var player_scene: PackedScene
## Что считается геометрией для лучей телепорта и поиска уступов.
@export_flags_3d_physics var traversal_geometry_mask: int = 0
## Что мешает телу встать в точке прибытия (геометрия и персонажи).
@export_flags_3d_physics var traversal_body_mask: int = 0

@onready var _director: StealthDirector = %StealthDirector
@onready var _mission: MissionDirector = %Mission
@onready var _world: Node3D = %World
@onready var _hud: Hud = %Hud
@onready var _debug_view: StealthDebugView = %DebugView

var context: GameContext
var level: Level


func _ready() -> void:
	var directory := str(ProjectSettings.get_setting(TUNING_DIRECTORY_SETTING, ""))
	var config := GameConfig.load_from(directory)
	if config == null:
		_hud.show_fatal(&"HUD_FATAL_CONFIG")
		return

	_director.setup(config)
	var traversal := TraversalSolver.create(config, traversal_geometry_mask, traversal_body_mask)
	context = GameContext.new(config, _director, traversal)

	level = level_scene.instantiate() as Level
	_world.add_child(level)
	level.bake_navigation()

	var player := player_scene.instantiate() as Player
	_world.add_child(player)
	player.global_transform = level.player_spawn.global_transform
	# Интерполяция физики не должна «вести» игрока из начала координат в точку появления.
	player.reset_physics_interpolation()

	context.player = player
	context.guards = level.guards()
	player.bind_context(context)
	for guard in context.guards:
		guard.bind_context(context)

	_hud.bind(context, _mission)
	_debug_view.bind(context)
	_mission.start(context, level)


func _unhandled_input(event: InputEvent) -> void:
	if event.is_action_pressed(InputActions.RESTART_MISSION):
		get_tree().reload_current_scene()
	elif event.is_action_pressed(InputActions.TOGGLE_DEBUG):
		_debug_view.toggle()
		_hud.set_debug_visible(_debug_view.visible)
	elif event.is_action_pressed(InputActions.DEBUG_RELOAD_TUNING) and OS.is_debug_build() and context != null:
		# Перечитать TOML на лету: подбирать числа, не перезапуская игру.
		if context.config.reload():
			print("Настройки перечитаны")
