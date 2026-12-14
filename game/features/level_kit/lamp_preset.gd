class_name LampPreset
extends Resource
## Один тип светильника: уличный фонарь, настенный фонарь, свет террасы и т. п. Читает PropFixture.
## Числа света уровня живут в таких ресурсах (по одному на тип), а не в сцене и не в коде.

@export var color := Color(1.0, 0.62, 0.32)
@export_range(0.0, 64.0) var energy := 4.0
@export_range(0.0, 4.0) var indirect_energy := 1.0
## Блик на мокрой мостовой и воде.
@export_range(0.0, 4.0) var specular := 1.0
## Сколько света фонарь отдаёт объёмному туману (ореол вокруг лампы).
@export_range(0.0, 16.0) var fog_energy := 1.0
@export_range(0.1, 64.0) var reach := 10.0
@export_range(0.0, 4.0) var attenuation := 1.0
## Где лампа относительно опоры пропа (в его осях): внутри стекла фонаря.
@export var offset := Vector3.ZERO
## С какого расстояния от камеры свет плавно гаснет; 0 — не гаснет (ориентиры вроде террасы).
@export_range(0.0, 400.0) var fade_begin := 0.0
@export_range(0.0, 100.0) var fade_length := 10.0
## С какого расстояния гаснет тень (если светильник её отбрасывает). Меньше `fade_begin`.
@export_range(0.0, 400.0) var shadow_fade_begin := 30.0
