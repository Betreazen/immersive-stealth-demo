class_name InputActions
extends RefCounted
## Имена действий ввода. Сами клавиши назначаются в настройках проекта (InputMap) и могут переназначаться.

const MOVE_FORWARD := &"move_forward"
const MOVE_BACK := &"move_back"
const MOVE_LEFT := &"move_left"
const MOVE_RIGHT := &"move_right"
const JUMP := &"jump"
const RUN := &"run"
## Медленный шаг (зажать): 2 м/с вместо обычного хода 4 м/с.
const SLOW_WALK := &"slow_walk"
const CROUCH := &"crouch"
const LEAN_LEFT := &"lean_left"
const LEAN_RIGHT := &"lean_right"
const BLINK := &"blink"
const INTERACT := &"interact"
const TOGGLE_DEBUG := &"toggle_debug"
const RELOAD_TUNING := &"reload_tuning"
const RESTART_MISSION := &"restart_mission"
const RELEASE_MOUSE := &"ui_cancel"
