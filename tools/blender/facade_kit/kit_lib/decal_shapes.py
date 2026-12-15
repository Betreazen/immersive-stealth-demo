"""Процедурные формы декалей фасада (Ф4, план §1.3): копоть, потёк, трещина, отбитая штукатурка,
сырость, мох. Никаких фото и чужих изображений (П16).

Каждая форма — функция (h, w, K, ppm, seed) → (alpha, height, rim): массивы [h, w] внутренней части
прямоугольника декали (без рамки), строки сверху вниз. alpha 0..1 — форма до alpha_max; height —
рельеф для нормалей; rim 0..1 — доля второго цвета (кромка отбитой штукатурки). Цвет, края и рамку
накладывает wear.decal_atlas. K — параметры вида из kit2_params.json → wear.decals.kinds.
"""
import numpy as np

from kit_lib import noise, wear


def noise_rect(h: int, w: int, ppm: float, band_m, seed: int) -> np.ndarray:
    """Шум полосы [band_m] метров на прямоугольнике h × w (кадр из квадрата). СКО ≈ 1."""
    n = max(h, w)
    return noise.band_noise(n, ppm, band_m[0], band_m[1], seed)[:h, :w]


def _uv(h: int, w: int) -> tuple:
    return np.linspace(0.0, 1.0, h)[:, None], np.linspace(0.0, 1.0, w)[None, :]


def soot(h, w, K, ppm, seed):
    """Копоть над окном или трубой: сильнее внизу (у источника), шире и слабее кверху, вертикальные струи."""
    v, u = _uv(h, w)
    lo, hi = K["width"]
    width = lo + (hi - lo) * (1.0 - v)
    n = max(h, w)
    streak = wear.aniso_noise(n, ppm, K["streak_x_m"], K["streak_y_m"], seed)[:h, :w]
    plume = np.exp(-((u - 0.5) / width) ** 2) * v ** K["rise_gamma"] * (0.7 + 0.3 * np.clip(streak / 2, -1, 1))
    alpha = np.clip(K["gain"] * plume, 0.0, 1.0)
    return alpha, np.zeros((h, w)), np.zeros((h, w))


def drip(h, w, K, ppm, seed):
    """Потёки ржавчины сверху вниз: столбцы с дрожанием, сужаются книзу, на конце — капля."""
    rng = np.random.default_rng(seed)
    v, _ = _uv(h, w)
    x = np.arange(w)[None, :]
    alpha = np.zeros((h, w))
    for i in range(K["streaks"]):
        main = i == 0
        x0 = rng.uniform(0.4, 0.6) if main else rng.uniform(0.15, 0.85)
        wid = (K["width_m"][1] if main else rng.uniform(*K["width_m"])) * ppm
        length = K["length"][1] if main else rng.uniform(*K["length"])
        wobble = K["wobble_m"] * ppm * noise_rect(h, h, ppm, K["wobble_band_m"], seed + 10 + i)[:, :1]
        cx = x0 * w + wobble
        drop = np.exp(-((v - length) * h / (1.5 * wid)) ** 2)
        half = 0.5 * wid * (1.0 - 0.5 * np.clip(v / length, 0, 1)) * (1.0 + 0.8 * drop)
        body = wear.smoothstep(half + 1.0, half - 1.0, np.abs(x - cx))
        alpha = np.maximum(alpha, body * (v <= length + 0.02) * (1.0 - 0.4 * v / length))
    return alpha, alpha.copy(), np.zeros((h, w))


def _walk(rng, start, angle, steps, K, pts, branches_left):
    """Случайное блуждание трещины; изредка отводит ветку вдвое короче."""
    p = np.array(start, float)
    for s in range(steps):
        angle += rng.normal(0.0, K["turn_rad"])
        p = p + K["step_px"] * np.array([np.cos(angle), np.sin(angle)])
        pts.append(p.copy())
        if branches_left[0] > 0 and s > steps // 4 and rng.random() < 2.0 / steps:
            branches_left[0] -= 1
            side = rng.choice((-1.0, 1.0)) * rng.uniform(0.5, 1.1)
            _walk(rng, p, angle + side, steps // 2, K, pts, branches_left)


def crack(h, w, K, ppm, seed):
    """Трещина: ломаная с ветками, тонкая тёмная линия с мягким грязным ореолом, рельеф — бороздка."""
    rng = np.random.default_rng(seed)
    pts = []
    start = (w * rng.uniform(0.4, 0.6), h * rng.uniform(0.4, 0.6))
    a0 = rng.uniform(0, 2 * np.pi)
    steps = int(K["length_m"] * ppm / K["step_px"] / 2)
    left = [K["branches"]]
    _walk(rng, start, a0, steps, K, pts, left)
    _walk(rng, start, a0 + np.pi, steps, K, pts, left)
    acc = np.zeros((h, w))
    xy = np.rint(np.array(pts)).astype(int)
    ok = (xy[:, 0] >= 0) & (xy[:, 0] < w) & (xy[:, 1] >= 0) & (xy[:, 1] < h)
    np.add.at(acc, (xy[ok, 1], xy[ok, 0]), 1.0)

    def line(sigma):  # прямая с плотностью 1/step после размытия даёт ≈ 1 на оси
        return np.clip(wear.blur(acc, sigma) * K["step_px"] * np.sqrt(2 * np.pi) * sigma, 0.0, 1.0)

    core = np.clip(line(K["width_px"] / 2.0) * 1.5, 0.0, 1.0)
    halo = line(K["halo_px"]) * K["halo_alpha"]
    return np.maximum(core, halo), -core, np.zeros((h, w))


def spall(h, w, K, ppm, seed):
    """Отбитая штукатурка: рваное пятно, внутри — нижний слой (цвет color), по кромке — светлый
    скол (rim_color), внутри углублено."""
    rng = np.random.default_rng(seed)
    v, u = _uv(h, w)
    cx, cy = rng.uniform(0.45, 0.55, 2)
    r = np.hypot((u - cx) * 2.0, (v - cy) * 2.0)
    bound = K["radius"] * (1.0 + K["jag"] * np.clip(noise_rect(h, w, ppm, K["jag_m"], seed) / 2, -1, 1))
    s = (bound - r) * 0.5 * min(h, w)  # примерно px до кромки, > 0 внутри
    alpha = wear.smoothstep(-1.0, 1.0, s)
    rim = wear.smoothstep(K["rim_px"] + 1.0, K["rim_px"] - 1.0, s) * alpha
    return alpha, -wear.smoothstep(0.0, K["rim_px"] * 2.0, s), rim


def damp(h, w, K, ppm, seed):
    """Сырость у цоколя: полоса снизу с неровной верхней кромкой."""
    v, _ = _uv(h, w)
    edge = K["edge_height"] + K["edge_amp"] * np.clip(noise_rect(w, w, ppm, K["edge_m"], seed)[:1, :] / 2, -1, 1)
    alpha = wear.smoothstep(-K["soft_px"], K["soft_px"], (edge - (1.0 - v)) * h)
    return alpha, np.zeros((h, w)), np.zeros((h, w))


def moss(h, w, K, ppm, seed):
    """Мох у цоколя: пятна, гуще книзу, бугристый рельеф."""
    v, _ = _uv(h, w)
    patch = noise_rect(h, w, ppm, K["patch_m"], seed)
    alpha = wear.smoothstep(*K["edges"], patch / 2 + K["bias"] * (v - 0.6))
    bumps = 0.5 + 0.5 * np.clip(noise_rect(h, w, ppm, (0.005, 0.02), seed + 1) / 2, -1, 1)
    return alpha, alpha * bumps, np.zeros((h, w))


SHAPES = {"soot": soot, "drip": drip, "crack": crack, "spall": spall, "damp": damp, "moss": moss}
