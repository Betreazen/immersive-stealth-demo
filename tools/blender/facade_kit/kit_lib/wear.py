"""Слой износа набора фасадов v2 (Ф4, план §1.3 и §4): карта крупной вариации, грязь, атлас декалей.

Всё процедурно, без источников и чужих изображений (П16). Параметры — kit2_params.json → wear;
в коде только имена полей. Массивы — строки сверху вниз (как читает tools/art/art_check.py),
значения 0..1 (цвет — sRGB). Запись файлов — build(), запуск — run_locked.sh textures2.
"""
import json
import math
import os

import numpy as np

from kit_lib import noise

KIT2_PARAMS = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "kit2_params.json"))

_M = np.array([[0.4124564, 0.3575761, 0.1804375],
               [0.2126729, 0.7151522, 0.0721750],
               [0.0193339, 0.1191920, 0.9503041]])  # sRGB → XYZ, как в tools/art/art_metrics.py
_WHITE = np.array([0.95047, 1.0, 1.08883])


class Params:
    """Словарь параметров только для чтения: нет поля — KeyError с путём до поля."""

    def __init__(self, data: dict, path: str):
        self._d, self._path = data, path

    def __getitem__(self, key: str):
        if key not in self._d:
            raise KeyError("нет поля %s.%s в kit2_params.json" % (self._path, key))
        v = self._d[key]
        return Params(v, "%s.%s" % (self._path, key)) if isinstance(v, dict) else v

    def items(self):
        return [(k, self[k]) for k in self._d if not k.startswith("_")]


def load_wear_params(path: str = KIT2_PARAMS) -> Params:
    with open(path, encoding="utf-8") as f:
        return Params(json.load(f), "")["wear"]


# --- общие функции -----------------------------------------------------------------------------

def smoothstep(e0: float, e1: float, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def lab_to_srgb(L: np.ndarray, a: np.ndarray, b: np.ndarray) -> np.ndarray:
    """CIE Lab (D65) → sRGB 0..1, обратное к art_metrics.srgb_to_lab; вне охвата — обрезка."""
    fy = (np.asarray(L) + 16.0) / 116.0
    f = np.stack([fy + np.asarray(a) / 500.0, fy, fy - np.asarray(b) / 200.0], axis=-1)
    d = 6.0 / 29.0
    xyz = np.where(f > d, f ** 3, 3 * d * d * (f - 4.0 / 29.0)) * _WHITE
    lin = np.clip(xyz @ np.linalg.inv(_M).T, 0.0, 1.0)
    return np.where(lin <= 0.0031308, lin * 12.92, 1.055 * lin ** (1 / 2.4) - 0.055)


def lab_color(L: np.ndarray, chroma: float, hue_deg: float) -> np.ndarray:
    """Поле светлоты L* постоянного цвета (насыщенность, оттенок) → sRGB."""
    h = math.radians(hue_deg)
    return lab_to_srgb(L, np.full_like(L, chroma * math.cos(h)), np.full_like(L, chroma * math.sin(h)))


def aniso_noise(n: int, px_per_m: float, x_m, y_m, seed: int) -> np.ndarray:
    """Бесшовный шум, вытянутый по осям: длины волн по X в [x_m], по Y — в [y_m] метров. СКО 1."""
    rng = np.random.default_rng(seed)
    f = np.fft.fftfreq(n)
    wl = np.where(f != 0, 1.0 / np.maximum(np.abs(f), 1e-12), np.inf) / px_per_m
    in_x = (wl >= x_m[0]) & (wl <= x_m[1])
    in_y = (wl >= y_m[0]) & (wl <= y_m[1])
    amp = (in_y[:, None] & in_x[None, :]).astype(float)
    img = np.real(np.fft.ifft2(amp * np.exp(2j * np.pi * rng.random((n, n)))))
    return (img - img.mean()) / (img.std() + 1e-12)


def normal_from_height(h: np.ndarray, strength: float, wrap: bool) -> np.ndarray:
    """Карта нормалей (OpenGL, +Y вверх по картинке) из высоты; wrap — бесшовно по краям."""
    if wrap:
        dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * 0.5
        dy = (np.roll(h, 1, 0) - np.roll(h, -1, 0)) * 0.5  # строка выше — «вверх»
    else:
        gy, dx = np.gradient(h)
        dy = -gy
    n = np.stack([-strength * dx, -strength * dy, np.ones_like(h)], axis=-1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return n * 0.5 + 0.5


def blur(img: np.ndarray, sigma: float) -> np.ndarray:
    """Гауссово размытие через FFT, с заворотом краёв (у декалей формы до краёв не доходят)."""
    fy = np.fft.fftfreq(img.shape[0])[:, None]
    fx = np.fft.fftfreq(img.shape[1])[None, :]
    g = np.exp(-2.0 * (np.pi * sigma) ** 2 * (fx * fx + fy * fy))
    return np.real(np.fft.ifft2(np.fft.fft2(img) * g))


def upsample_wrap(img: np.ndarray, k: int) -> np.ndarray:
    """Билинейное увеличение в k раз с заворотом краёв (так фильтрует повторяющуюся текстуру)."""
    for axis in (0, 1):
        n = img.shape[axis]
        x = (np.arange(n * k) + 0.5) / k - 0.5
        i0 = np.floor(x).astype(int)
        t = (x - i0).reshape([-1 if a == axis else 1 for a in range(img.ndim)])
        img = np.take(img, i0 % n, axis=axis) * (1 - t) + np.take(img, (i0 + 1) % n, axis=axis) * t
    return img


# --- карта крупной вариации --------------------------------------------------------------------

def macro_map(M: Params) -> np.ndarray:
    """RGBA [px, px, 4] 0..1 по §4 п. 2: R — пятна, G — различие зданий, B — потёки, A — маска износа."""
    n = M["px"]
    ppm = n / M["tile_m"]
    R, G, B, A = M["r"], M["g"], M["b"], M["a"]
    r = noise.band_noise(n, ppm, R["lo_m"], R["hi_m"], R["seed"])
    g = noise.band_noise(n, ppm, G["lo_m"], G["hi_m"], G["seed"])
    b = aniso_noise(n, ppm, B["x_m"], B["y_m"], B["seed"])
    fine = noise.band_noise(n, ppm, A["fine_lo_m"], A["fine_hi_m"], A["seed"])
    w = A["fine_weight"]
    a = (r + w * fine) / math.sqrt(1.0 + w * w)
    out = np.stack([0.5 + R["scale"] * r, 0.5 + G["scale"] * g,
                    smoothstep(*B["edges"], b), smoothstep(*A["edges"], a)], axis=-1)
    return np.clip(out, 0.0, 1.0)


# --- грязь --------------------------------------------------------------------------------------

def grime(G: Params) -> tuple:
    """(RGBA цвета [px, px, 4], нормали [px, px, 3]): тёмно-охристая грязь, альфа — разрыв пятен."""
    n = G["px"]
    ppm = n / G["tile_m"]
    S = G["spectrum"]
    field = noise.band_noise(n, ppm, S["lo_m"], S["hi_m"], S["seed"], S["slope"])
    rgb = lab_color(G["L"] + G["L_std"] * field, G["chroma"], G["hue_deg"])
    A = G["alpha"]
    breakup = noise.band_noise(n, ppm, A["lo_m"], A["hi_m"], A["seed"])
    alpha = smoothstep(*A["edges"], breakup - A["dark_weight"] * field)  # темнее — плотнее
    nrm = normal_from_height(blur(field, G["normal_blur_px"]), G["normal_strength"], wrap=True)
    return np.concatenate([rgb, alpha[..., None]], axis=-1), nrm


# --- атлас декалей ------------------------------------------------------------------------------

def _res_path(rel: str) -> str:
    if not rel.startswith("game/"):
        raise ValueError("файл текстуры вне game/: %s" % rel)
    return "res://" + rel[len("game/"):]


def _rects(D: Params) -> list:
    """[(имя, [x, y, w, h], параметры декали)]: размер — round(size_m × px_per_m) от at_px.
    Падает, если прямоугольник вне атласа или пересекает другой."""
    ppm, size = D["px_per_m"], D["atlas_px"]
    out = []
    for name, it in D["items"].items():
        w, h = (int(round(s * ppm)) for s in it["size_m"])
        x, y = it["at_px"]
        if x < 0 or y < 0 or x + w > size or y + h > size:
            raise ValueError("декаль %s вне атласа: %s" % (name, [x, y, w, h]))
        for other, (ox, oy, ow, oh), _ in out:
            if not (x >= ox + ow or ox >= x + w or y >= oy + oh or oy >= y + h):
                raise ValueError("декали %s и %s пересекаются" % (name, other))
        out.append((name, [x, y, w, h], it))
    return out


def decal_layout(W: Params) -> dict:
    """Содержимое game/data/art/decals.json (описание атласа для одевальщика, Ф8)."""
    D = W["decals"]
    return {"_doc": "Атлас декалей фасадов. Генерирует tools/blender/facade_kit/kit_lib/wear.py (run_locked.sh "
                    "textures2), руками не править. rect_px — [x, y, w, h] в px атласа цвета и нормалей, "
                    "строки сверху; ORM — тот же атлас в orm_px. Рамка pad_px внутри прямоугольника пустая.",
            "atlas_px": D["atlas_px"], "orm_px": D["orm_px"], "px_per_m": D["px_per_m"], "pad_px": D["pad_px"],
            "textures": {ch: _res_path("%s/%s" % (W["out_dir"], D[ch + "_file"])) for ch in ("albedo", "normal", "orm")},
            "decals": {name: {"kind": it["kind"], "rect_px": rect, "size_m": list(it["size_m"])}
                       for name, rect, it in _rects(D)}}


def _edge_window(h: int, w: int, px: float) -> np.ndarray:
    """1 внутри, плавно к 0 у краёв за px пикселей: форма не обрывается рамкой."""
    def ramp(n):
        i = np.arange(n)
        return smoothstep(0.0, px, np.minimum(i, n - 1 - i).astype(float))
    return ramp(h)[:, None] * ramp(w)[None, :]


def _decal_cell(h: int, w: int, it: Params, K: Params, D: Params) -> tuple:
    """(RGBA, нормали, ORM) одной декали [h, w] с пустой рамкой pad_px."""
    from kit_lib import decal_shapes  # decal_shapes сама берёт отсюда общие функции
    pad, ppm, seed = D["pad_px"], D["px_per_m"], it["seed"]
    ih, iw = h - 2 * pad, w - 2 * pad
    shape, height, rim = decal_shapes.SHAPES[it["kind"]](ih, iw, K, ppm, seed)
    win = _edge_window(ih, iw, D["edge_px"])
    alpha = np.clip(shape, 0.0, 1.0) * win * K["alpha_max"]
    C = K["color"]
    rgb = lab_color(C["L"] + C["L_std"] * decal_shapes.noise_rect(ih, iw, ppm, K["mottle_m"], seed + 7),
                    C["chroma"], C["hue_deg"])
    if rim.max() > 0.0:
        R = K["rim_color"]
        rim_rgb = lab_color(R["L"] + R["L_std"] * decal_shapes.noise_rect(ih, iw, ppm, K["mottle_m"], seed + 8),
                            R["chroma"], R["hue_deg"])
        rgb = rgb + (rim_rgb - rgb) * rim[..., None]
    nrm = normal_from_height(height * win, K["normal_strength"], wrap=False)
    orm = np.stack([1.0 - (1.0 - K["ao"]) * np.clip(shape, 0, 1) * win,
                    np.full((ih, iw), K["roughness"]), np.zeros((ih, iw))], axis=-1)
    edge = ((pad, pad), (pad, pad), (0, 0))
    rgba = np.concatenate([np.pad(rgb, edge, mode="edge"), np.pad(alpha, pad)[..., None]], axis=-1)
    return rgba, np.pad(nrm, edge, mode="edge"), np.pad(orm, edge, mode="edge")


def decal_atlas(D: Params) -> tuple:
    """(цвет RGBA [atlas, atlas, 4], нормали [atlas, atlas, 3], ORM [orm, orm, 3]). Альфа прямая;
    RGB заполнен и под прозрачной частью декали (нет тёмной каймы в мипах)."""
    size = D["atlas_px"]
    k = size // D["orm_px"]
    if k * D["orm_px"] != size:
        raise ValueError("orm_px должно делить atlas_px нацело")
    albedo = np.zeros((size, size, 4))
    albedo[..., :3] = 0.5
    nrm = np.zeros((size, size, 3)) + (0.5, 0.5, 1.0)
    orm = np.zeros((size, size, 3)) + (1.0, 1.0, 0.0)
    for _, (x, y, w, h), it in _rects(D):
        cell = _decal_cell(h, w, it, D["kinds"][it["kind"]], D)
        for dst, src in zip((albedo, nrm, orm), cell):
            dst[y:y + h, x:x + w] = src
    orm = orm.reshape(size // k, k, size // k, k, 3).mean(axis=(1, 3))
    return albedo, nrm, orm


# --- запись файлов ------------------------------------------------------------------------------

def save_image(arr: np.ndarray, path: str, fmt: str, quality: int = 0) -> None:
    """Картинка [h, w, 3|4] 0..1 (строки сверху) → PNG/JPEG через Blender, без преобразования цвета
    и без домножения на альфу (CHANNEL_PACKED: RGB под прозрачной альфой сохраняется)."""
    import bpy  # только в Blender; функции выше от него не зависят
    h, w, c = arr.shape
    img = bpy.data.images.new(os.path.basename(path), w, h, alpha=(c == 4))
    try:
        img.alpha_mode = "CHANNEL_PACKED"
        img.colorspace_settings.name = "Non-Color"
        rgba = np.ones((h, w, 4), np.float32)
        rgba[..., :c] = arr
        img.pixels.foreach_set(rgba[::-1].ravel())
        img.filepath_raw = path
        img.file_format = fmt
        if quality:
            img.save(filepath=path, quality=quality)
        else:
            img.save(filepath=path)
    finally:
        bpy.data.images.remove(img)


def _check_copy(arr: np.ndarray, root: str, check_dir: str, cls: str, name: str, ppm: float, source: str) -> None:
    """Копия цвета для tools/art/art_check.sh: <check_dir>/<класс>/<имя>.png + .json."""
    d = os.path.join(root, check_dir, cls)
    os.makedirs(d, exist_ok=True)
    save_image(arr, os.path.join(d, name + ".png"), "PNG")
    with open(os.path.join(d, name + ".json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump({"px_per_m": ppm, "source": source}, f, ensure_ascii=False)
        f.write("\n")


def build(W: Params, root: str) -> list:
    """Строит и пишет все карты износа, копии для проверки и decals.json. Возвращает пути от корня."""
    out, check = W["out_dir"], W["check_dir"]
    os.makedirs(os.path.join(root, out), exist_ok=True)
    written = []

    def put(arr, name, fmt, quality=0):
        rel = "%s/%s" % (out, name)
        save_image(arr, os.path.join(root, rel), fmt, quality)
        written.append(rel)
        return rel

    M = W["macro"]
    put(macro_map(M), M["file"], "PNG")

    G = W["grime"]
    rgba, nrm = grime(G)
    src = put(rgba, G["albedo_file"], "PNG")
    put(nrm, G["normal_file"], "JPEG", G["jpeg_quality"])
    _check_copy(rgba, root, check, "wear", os.path.splitext(G["albedo_file"])[0], G["px"] / G["tile_m"], src)

    D = W["decals"]
    albedo, nrm, orm = decal_atlas(D)
    src = put(albedo, D["albedo_file"], "PNG")
    put(nrm, D["normal_file"], "PNG")
    put(orm, D["orm_file"], "PNG")
    for name, (x, y, w, h), _ in _rects(D):  # по декали на картинку: цвет каждой — в цели класса
        crop = albedo[y:y + h, x:x + w]
        _check_copy(crop, root, check, "decal", "KF_Decals_" + name, D["px_per_m"], src)

    rel = D["json"]
    os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
    with open(os.path.join(root, rel), "w", encoding="utf-8", newline="\n") as f:
        json.dump(decal_layout(W), f, ensure_ascii=False, indent=1)
        f.write("\n")
    written.append(rel)
    return written
