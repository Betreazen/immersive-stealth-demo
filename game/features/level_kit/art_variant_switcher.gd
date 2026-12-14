class_name ArtVariantSwitcher
extends Node3D
## Переключатель вариантов оформления уровня: держит загруженным ровно один ArtVariant.
##
## Варианты — отдельные сцены (только визуал). Коробки уровня из `replaceable_group` скрываются,
## если вариант заменяет их своими оболочками: видимость не влияет ни на коллизии, ни на навмешь.
## В отладочной сборке действие `cycle_action` листает варианты по кругу.

signal variant_changed(index: int, display_name: String)

@export var variants: Array[PackedScene] = []
@export var default_index: int = 0
@export var replaceable_group: StringName = &"art_replaceable"
@export var cycle_action: StringName = &"cycle_art_variant"
## Сколько секунд показывать имя варианта после переключения.
@export_range(0.0, 10.0, 0.1, "suffix:s") var announce_seconds: float = 2.5

var _index: int = -1
var _current: ArtVariant
var _label: Label
var _label_layer: CanvasLayer
var _label_timer: Timer


func _ready() -> void:
	if not variants.is_empty():
		select(clampi(default_index, 0, variants.size() - 1))


func _unhandled_input(event: InputEvent) -> void:
	if OS.is_debug_build() and InputMap.has_action(cycle_action) and event.is_action_pressed(cycle_action):
		select((_index + 1) % variants.size())
		_announce()


func variant_count() -> int:
	return variants.size()


func current_index() -> int:
	return _index


func current_name() -> String:
	return _current.display_name if _current != null else ""


## Загружает вариант `index` и освобождает прежний.
func select(index: int) -> void:
	if index < 0 or index >= variants.size():
		push_error("Вариант оформления %d вне диапазона 0..%d" % [index, variants.size() - 1])
		return
	if _current != null:
		remove_child(_current)
		_current.queue_free()
	_current = variants[index].instantiate() as ArtVariant
	_index = index
	add_child(_current)
	for block in get_tree().get_nodes_in_group(replaceable_group):
		if owner == null or owner.is_ancestor_of(block):
			(block as Node3D).visible = not _current.hides_replaceable_blocks
	print("Оформление: %s (%d/%d)" % [_current.display_name, index + 1, variants.size()])
	variant_changed.emit(index, _current.display_name)


func _announce() -> void:
	if announce_seconds <= 0.0:
		return
	if _label == null:
		_label_layer = CanvasLayer.new()
		_label = Label.new()
		_label.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
		_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		_label_layer.add_child(_label)
		add_child(_label_layer)
		_label_timer = Timer.new()
		_label_timer.one_shot = true
		_label_timer.timeout.connect(_label.hide)
		add_child(_label_timer)
	_label.text = current_name()
	_label.visible = true
	_label_timer.start(announce_seconds)
