"""The PIAT: a strong spring in a tube throws its bomb from an open trough."""

from .parts import *

LEFT = -2.3
TOP = 1.9
a = np.linspace(np.pi, 2 * np.pi, 7)
half = lambda r, z: np.stack([r * np.cos(a), r * np.sin(a), np.full(len(a), z)], -1)
trough = rings("gun_khaki", [half(1.35, -15.5), half(1.35, -6.0)], closed=False, cap=(False, False)) + [(m, q, -n) for m, q, n in rings("black", [half(1.2, -15.5), half(1.2, -6.0)], closed=False, cap=(False, False))]
trough += [f for s in (-1, 1) for f in block("gun_khaki", (min(s * 1.18, s * 1.38), -0.05, -15.5), (max(s * 1.18, s * 1.38), 0.12, -6.0))] + lathe("steel", [(-9.2, 0.16), (-6.0, 0.26)])
PARTS = {
    "body": trough + lathe("gun_khaki", [(-6.1, 1.4), (-5.6, 1.4), (-5.5, 1.12), (12.4, 1.12)], cap=(True, True))
    + [f for z in (-5.9, 2.2, 8.4) for f in lathe("black", [(z, 1.2 if z > 0 else 1.45), (z + 0.4, 1.2 if z > 0 else 1.45)])]
    # The pad for the shoulder, a wide trigger for two fingers, and one leg in front
    + block("canvas", (-1.2, -2.8, 12.2), (1.2, 1.15, 13.4)) + block("webbing", (-1.25, -0.7, 12.1), (1.25, 0.0, 13.5))
    + plate("blued", [(3.2, -1.0), (7.4, -1.0), (7.0, -1.7), (3.5, -1.7)], 0.45) + block("wood_dark", (-0.4, -4.0, 5.6), (0.4, -1.6, 6.8))
    + sweep("blued", [(0, -1.5, 2.6), (0, -3.6, 2.7), (0, -3.8, 5.8)], 0.14)
    + sweep("steel", [(0, -1.2, -4.8), (0, -5.4, -5.4)], 0.2) + block("steel", (-1.0, -5.7, -5.7), (1.0, -5.3, -5.1))
    + block("blued", (LEFT - 0.08, 0.3, -5.2), (LEFT + 0.08, TOP, -4.95)) + block("blued", (LEFT - 0.2, 0.1, -5.3), (-1.0, 0.35, -4.9))
    + block("blued", (LEFT - 0.2, 0.1, 3.4), (-0.9, 0.35, 3.8)) + [f for q in (-0.42, 0.24) for f in block("blued", (LEFT + q, 0.3, 3.4), (LEFT + q + 0.18, TOP + 0.05, 3.6))],
    "bolt": block("steel", (-0.14, -3.3, 3.5), (0.14, -1.7, 3.9)),
    "round": lathe("olive_steel", [(-16.6, 0.25), (-16.0, 0.95), (-13.6, 1.05), (-11.6, 0.4), (-9.0, 0.3)]) + lathe("steel", [(-9.6, 0.95), (-8.0, 0.95)]) + lathe("ochre", [(-14.6, 1.09), (-14.1, 1.09)]),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -15.5),
    "sight_line": TOP,
    "side": LEFT,
    "grip": (0.15, -2.8, 6.2),
    "fore": (-0.1, -1.5, -2.6),
    "travel": 0.8,
    "lift": 0.0,
    "feed": "gate",
    "load_at": (-0.2, 0.6, -11.0),
    "load_dir": (-0.15, 1.0, 0.1),
    "hip": (0.24, -0.20, -0.50),
}
DISPLAY = LONG
