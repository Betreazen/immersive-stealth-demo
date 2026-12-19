class_name Hud
extends CanvasLayer
## Интерфейс поверх игры: задача, подсказки, перезарядка телепорта, итог миссии, справка по управлению.
## Тексты — ключи локализации (localization/strings.csv), переводятся автоматически.

## Подсказка-пояснение без действия (почему тихое убийство невозможно) показывается тусклее.
@export var dimmed_prompt_modulate: Color = Color.WHITE

@onready var _objective: Label = %Objective
@onready var _prompt: Label = %Prompt
@onready var _blink_cooldown: ProgressBar = %BlinkCooldown
@onready var _banner: Label = %Banner
@onready var _banner_hint: Label = %BannerHint
@onready var _debug_info: Label = %DebugInfo
@onready var _help: Label = $Root/Help


func _ready() -> void:
	_prompt.visible = false
	_banner.visible = false
	_banner_hint.visible = false
	_blink_cooldown.value = 0.0
	_debug_info.visible = false
	# Отладочные клавиши (F6 — перечитать настройки) работают только в отладочной сборке: там и
	# справка о них.
	if OS.is_debug_build():
		_help.text = "%s · %s" % [tr(_help.text), tr(&"HUD_HELP_DEBUG")]


func bind(ctx: GameContext, mission: MissionDirector) -> void:
	ctx.player.prompt_changed.connect(_on_prompt_changed)
	ctx.player.blink.cooldown_changed.connect(_on_blink_cooldown)
	mission.objective_changed.connect(_on_objective_changed)
	mission.completed.connect(_show_banner)
	mission.failed.connect(_show_banner)


## Фатальная ошибка запуска (например, не загрузились настройки).
func show_fatal(message_key: StringName) -> void:
	_show_banner(message_key)


func set_debug_visible(debug_visible: bool) -> void:
	_debug_info.visible = debug_visible


func _process(_delta: float) -> void:
	if _debug_info.visible:
		_debug_info.text = "FPS %d" % Engine.get_frames_per_second()


func _on_objective_changed(title_key: StringName) -> void:
	_objective.text = title_key


func _on_prompt_changed(key: StringName, dimmed: bool) -> void:
	_prompt.visible = not key.is_empty()
	_prompt.text = key
	_prompt.modulate = dimmed_prompt_modulate if dimmed else Color.WHITE


func _on_blink_cooldown(ratio: float) -> void:
	_blink_cooldown.value = ratio


func _show_banner(message_key: StringName) -> void:
	_banner.text = message_key
	_banner.visible = true
	_banner_hint.visible = true
	_prompt.visible = false
