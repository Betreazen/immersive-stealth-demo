"""Метрики цвета и фактуры наших текстур. Определения — docs/superpowers/plans/2026-12-15-facade-kit-v2.md §1.2.

Чистые функции на numpy, без bpy: их гоняют тесты и art_check.py.
"""
import numpy as np

BANDS_PX = ((2, 8), (8, 32), (32, 128), (128, 512))  # длины волн в текселях, полосы [lo; hi)
_M = np.array([[0.4124564, 0.3575761, 0.1804375],
               [0.2126729, 0.7151522, 0.0721750],
               [0.0193339, 0.1191920, 0.9503041]])
_WHITE = np.array([0.95047, 1.0, 1.08883])  # D65


def srgb_to_lab(rgb: np.ndarray) -> tuple:
    """sRGB 0..1 [..., 3] → (L*, a*, b*), белая точка D65."""
    rgb = np.asarray(rgb, np.float64)
    lin = np.where(rgb <= 0.04045, rgb / 12.92, ((rgb + 0.055) / 1.055) ** 2.4)
    xyz = lin @ _M.T / _WHITE
    d = 6.0 / 29.0
    f = np.where(xyz > d ** 3, np.cbrt(xyz), xyz / (3 * d * d) + 4.0 / 29.0)
    return 116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])


def color_stats(rgb: np.ndarray, alpha: np.ndarray | None = None) -> dict:
    """Светлота, её СКО, насыщенность (средняя длина (a, b)), оттенок (угол среднего (a, b), °),
    контраст (95-й минус 5-й перцентиль L*). С alpha — только пиксели с alpha > 0,5."""
    L, a, b = srgb_to_lab(rgb)
    if alpha is not None:
        keep = alpha > 0.5
        if not keep.any():
            raise ValueError("нет непрозрачных пикселей (alpha > 0,5)")
        L, a, b = L[keep], a[keep], b[keep]
    return {"L": float(L.mean()), "L_std": float(L.std()), "chroma": float(np.hypot(a, b).mean()),
            "hue": float(np.degrees(np.arctan2(b.mean(), a.mean())) % 360.0),
            "contrast": float(np.percentile(L, 95) - np.percentile(L, 5))}


def radial_spectrum(L: np.ndarray) -> np.ndarray:
    """Радиальный спектр мощности квадрата n × n: средняя мощность кольца k периодов на кадр (k = 0..)."""
    n = min(L.shape)
    L = np.asarray(L[:n, :n], np.float64)
    P = np.abs(np.fft.fft2(L - L.mean())) ** 2
    k = np.rint(np.hypot(np.fft.fftfreq(n)[:, None], np.fft.fftfreq(n)[None, :]) * n).astype(int).ravel()
    return np.bincount(k, P.ravel()) / np.maximum(np.bincount(k), 1)


def spectrum_stats(L: np.ndarray) -> dict:
    """Наклон и доли полос радиального спектра мощности (берётся левый верхний квадрат n × n).

    Кольцо k (k = rint(|f| · n)) имеет длину волны n / k текселей. Доля полосы — сумма средних
    мощностей её колец [lo; hi), делённая на ту же сумму по длинам волн [2; 512]. Средняя по
    кольцу, а не сумма: так доли согласованы с целями наклона (шум с наклоном −2,0…−2,5 на тайле
    4 м даёт крупный мазок ≈ 0,57–0,59 и мелкий шум ≤ 0,011, как в целях §1.2), а калибровка
    на наборе F даёт его известные числа.
    Наклон — прямая в лог-лог по кольцам 2..n/4."""
    radial = radial_spectrum(L)
    n = min(L.shape)
    ks = np.arange(radial.size)
    wl = np.where(ks > 0, n / np.maximum(ks, 1), np.inf)
    lo_all, hi_all = BANDS_PX[0][0], BANDS_PX[-1][1]
    total = radial[(wl >= lo_all) & (wl <= hi_all)].sum()
    if total <= 0:
        raise ValueError("нет энергии на длинах волн 2–512: плоская картинка")
    bands = {}
    for lo, hi in BANDS_PX:
        bands["%d-%d" % (lo, hi)] = float(radial[(wl >= lo) & (wl < hi)].sum() / total)
    ok = (ks >= 2) & (ks <= n // 4)
    slope = float(np.polyfit(np.log(ks[ok]), np.log(radial[ok] + 1e-12), 1)[0])
    return {"slope": slope, "bands": bands}


def _fft_resize_axis(a: np.ndarray, m: int, axis: int) -> np.ndarray:
    """Спектральный ресэмплинг одной оси до m отсчётов (тайл считается периодическим)."""
    n = a.shape[axis]
    if m == n:
        return a
    F = np.fft.fft(a, axis=axis)
    keep = min(n, m)
    lo, hi = (keep + 1) // 2, keep // 2  # положительные (вместе с нулевой) и отрицательные частоты
    shape = list(a.shape)
    shape[axis] = m
    out = np.zeros(shape, np.complex128)
    src_pos = [slice(None)] * a.ndim
    dst_pos = [slice(None)] * a.ndim
    src_pos[axis] = dst_pos[axis] = slice(0, lo)
    out[tuple(dst_pos)] = F[tuple(src_pos)]
    if hi:
        src_pos[axis] = slice(n - hi, n)
        dst_pos[axis] = slice(m - hi, m)
        out[tuple(dst_pos)] = F[tuple(src_pos)]
    return np.real(np.fft.ifft(out, axis=axis)) * (m / n)


def resample_to_density(rgb: np.ndarray, px_per_m_src: float, px_per_m_dst: float = 512) -> np.ndarray:
    """Привести тайл [h, w, c] к плотности px_per_m_dst спектрально: полосы ниже новой частоты
    Найквиста сохраняются без ослабления, выше — отбрасываются (без наложения частот). Работает
    в обе стороны. Новый размер должен быть целым, иначе ValueError. Результат обрезан в 0..1."""
    if px_per_m_src == px_per_m_dst:
        return rgb
    h, w = rgb.shape[:2]
    mh, mw = h * px_per_m_dst / px_per_m_src, w * px_per_m_dst / px_per_m_src
    if abs(mh - round(mh)) > 1e-6 or abs(mw - round(mw)) > 1e-6:
        raise ValueError("нецелый размер после ресэмплинга %.2f × %.2f: подготовьте текстуру с кратной плотностью"
                         % (mw, mh))
    out = _fft_resize_axis(np.asarray(rgb, np.float64), int(round(mh)), 0)
    out = _fft_resize_axis(out, int(round(mw)), 1)
    return np.clip(out, 0.0, 1.0).astype(np.float32)
