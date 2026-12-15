"""Вершинный цвет износа деталей фасада (план §1.3, ADR-0022 п. 3).

R — грязь, G — потёки, B — сырость, A — запас (0). Правила — kit2_params.json -> vcolor.rules.
Координаты правил — в кадре модуля: frame = {"bottom", "top", "x0", "x1"} (линии проёма; None — нет линии).
"""
import math

CHANNELS = {"R": 0, "G": 1, "B": 2}
_EPS = 1e-6


def _clamp01(v: float) -> float:
    return max(0.0, min(1.0, v))


def _below(co, rule: dict, frame: dict) -> float:
    ref = frame[rule["ref"]]
    if ref is None:
        return 0.0
    if rule["in_opening"] and frame["x0"] is not None and not (frame["x0"] - _EPS <= co.x <= frame["x1"] + _EPS):
        return 0.0
    d = ref - co.z
    if d < -_EPS:
        return 0.0
    return rule["value"] * _clamp01(1.0 - max(d, 0.0) / rule["fade_m"])


def _corner(co, rule: dict, frame: dict) -> float:
    if frame["bottom"] is None or frame["x0"] is None or co.y >= -_EPS:
        return 0.0
    d = min(math.hypot(co.x - x, co.z - frame["bottom"]) for x in (frame["x0"], frame["x1"]))
    return rule["value"] * _clamp01(1.0 - d / rule["radius_m"])


KINDS = {"below": _below, "corner": _corner}


def vertex_rgba(co, rules: list, frame: dict) -> list:
    rgba = [0.0, 0.0, 0.0, 0.0]
    for rule in rules:
        ch = CHANNELS[rule["channel"]]
        rgba[ch] = max(rgba[ch], KINDS[rule["kind"]](co, rule, frame))
    return rgba


def paint(mesh, rules: list, frame: dict, name: str) -> None:
    """Пишет атрибут name (BYTE_COLOR, CORNER) и делает его активным и цветом для рендера/экспорта."""
    attr = mesh.color_attributes.new(name, "BYTE_COLOR", "CORNER")
    per_vertex = [vertex_rgba(v.co, rules, frame) for v in mesh.vertices]
    flat = []
    for loop in mesh.loops:
        flat.extend(per_vertex[loop.vertex_index])
    attr.data.foreach_set("color", flat)
    mesh.color_attributes.active_color = attr
    mesh.color_attributes.render_color_index = mesh.color_attributes.active_color_index
