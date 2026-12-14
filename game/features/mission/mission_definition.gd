class_name MissionDefinition
extends Resource
## Описание миссии: задачи по порядку и тексты исходов.

@export var objectives: Array[ObjectiveDefinition] = []
## Ключ локализации: миссия выполнена.
@export var completed_key: StringName = &""
## Ключ локализации: игрока схватили.
@export var caught_key: StringName = &""
