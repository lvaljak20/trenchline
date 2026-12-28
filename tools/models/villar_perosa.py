"""The Villar Perosa: two barrels, two magazines and no stock at all, made for aeroplanes and mountains."""

from .parts import *

X, TOP = 0.78, 2.1


def half(x):
    out = lathe("blued", [(-1.8, 0.42), (-1.6, 0.54), (4.4, 0.54), (4.6, 0.44), (5.4, 0.44)], sides=8) + barrel(-8.4, back=-1.5, r0=0.26, r1=0.38) + lathe("steel", [(-8.8, 0.30), (-8.7, 0.36), (-7.6, 0.36)], sides=8)
    return moved(out + mid("blued", 0.40, 0.4, 0.95, -0.3, 1.4) + block("bore", (0.25, 0.14, 1.6), (0.55, 0.32, 4.0)), (x, 0, 0))


PARTS = {
    "body": half(-X) + half(X) + [f for z in (-1.4, 2.0, 4.2) for f in mid("steel", X + 0.62, -0.30, 0.30, z, z + 0.4)] + block("blued", (-1.35, -0.62, 4.6), (1.35, 0.5, 5.2))
    # Two upright grips with the triggers between them
    + [f for s in (-1, 1) for f in upright("wood_red", 0.32, -2.1, 0.9, s * 1.7, 7.0)] + [f for s in (-1, 1) for f in sweep("blued", [(s * 1.1, 0.4, 5.1), (s * 1.7, 1.0, 6.2), (s * 1.7, 1.0, 7.0)], 0.13)] + [f for s in (-1, 1) for f in sweep("blued", [(s * 1.1, -0.5, 5.1), (s * 1.7, -2.2, 6.4), (s * 1.7, -2.2, 7.0)], 0.13)]
    + [f for s in (-1, 1) for f in block("steel", (s * 0.35, -0.1, 5.15), (s * 0.85, 0.3, 5.7))]
    + bipod(-6.6, -0.35, 5.4, spread=0.9) + block("blued", (-X, -0.18, -6.9), (X, 0.10, -6.4))
    + plate("blued", [(-6.9, 0.1), (-6.4, 0.1), (-6.55, TOP - 0.3), (-6.75, TOP - 0.3)], 0.12) + plate("black", [(-6.75, TOP - 0.32), (-6.55, TOP - 0.32), (-6.6, TOP), (-6.7, TOP)], 0.06)
    + plate("blued", [(4.2, 0.3), (4.8, 0.3), (4.7, TOP - 0.35), (4.3, TOP - 0.35)], 0.22) + [f for s in (-1, 1) for f in block("black", (s * 0.12, TOP - 0.4, 4.35), (s * 0.36, TOP, 4.6))],
    "bolt": [f for s in (-1, 1) for f in sweep("steel", [(s * (X + 0.4), 0.22, 1.9), (s * (X + 1.0), 0.22, 1.9)], 0.15)] + [f for s in (-1, 1) for f in ball("steel", 0.20, (s * (X + 1.05), 0.22, 1.9))],
    "magazine": [f for s in (-1, 1) for f in moved(curved("blued", -0.1, 1.1, 0.7, 5.2, 0.28, bend=0.4) + mid("steel", 0.32, 5.1, 5.26, -0.2, 1.2), (s * X, 0, 0))],
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "muzzle": (X, 0.0, -8.8), "knob": (X + 1.05, 0.22, 1.9), "grip": (1.75, -0.7, 7.2), "fore": (-1.75, -0.7, 7.2), "travel": 2.4, "lift": 0.0, "hip": (0.12, -0.20, -0.50), "eye": -0.42, "feed": "magazine",
    "load_at": (-0.4, 4.2, 0.5), "load_dir": (0.0, 1.0, 0.0), "rail": (0.55, 3.2), "port": (0.6, -0.4, 1.2), "throws": (4.0, -46.0, 6.0), "butt": (-1.0, 7.6),
}
DISPLAY = LONG
