class_name PatrolPoint
extends Marker3D
## Точка маршрута патруля.

## Сколько охранник стоит в этой точке, с.
@export_range(0.0, 60.0, 0.1, "suffix:s") var wait_seconds: float = 0.0
