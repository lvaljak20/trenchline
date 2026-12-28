"""The Beretta M1918: half of a Villar Perosa set in a carbine's stock, with its magazine on top."""

from .parts import *

TOP, SIDE = 1.7, -0.8
aside = lambda faces: moved(faces, (SIDE, 0, 0))
PARTS = {
    "body": stock("wood_red", -5.4, slim=0.92) + barrel(-9.8, back=-0.9, r0=0.27, r1=0.42)
    + lathe("blued", [(-1.2, 0.46), (-1.0, 0.56), (6.2, 0.56), (6.4, 0.44)], sides=8) + block("bore", (0.36, 0.1, 1.6), (0.565, 0.34, 5.6))
    + mid("blued", 0.44, 0.4, 1.05, 0.0, 1.8) + trigger(6.4)
    + band(-5.6, y0=-1.15, y1=0.48, half=0.74, length=0.7) + band(-2.6, y0=-1.18, y1=0.50, half=0.78, length=0.4)
    # The bayonet folds back under the barrel
    + plate("steel", [(-8.9, -0.62), (-8.4, -0.78), (-1.0, -1.32), (-0.8, -1.44), (-1.4, -1.46), (-8.6, -1.0)], 0.08) + mid("blued", 0.24, -0.9, 0.3, -9.2, -8.5)
    # The empty cases fall through a chute
    + block("blued", (-0.40, -2.1, 0.4), (0.40, -1.2, 2.2)) + block("bore", (-0.28, -2.12, 0.6), (0.28, -2.05, 2.0))
    + block("blued", (SIDE - 0.1, 0.16, -9.1), (0.1, 0.32, -8.6)) + aside(blade(-8.9, top=TOP, base=0.2)) + block("blued", (SIDE - 0.2, 0.26, 3.6), (-0.3, 0.46, 4.4))
    + aside(plate("blued", [(3.5, 0.4), (4.5, 0.4), (4.3, TOP - 0.3), (3.7, TOP - 0.3)], 0.12) + [f for s in (-1, 1) for f in block("black", (s * 0.10, TOP - 0.35, 3.9), (s * 0.32, TOP, 4.12))]),
    "bolt": sweep("steel", [(0.45, 0.22, 2.2), (0.85, 0.22, 2.2), (1.15, 0.22, 2.2)], 0.14) + ball("steel", 0.20, (1.2, 0.22, 2.2)),
    "magazine": curved("blued", 0.3, 1.5, 0.7, 5.6, 0.30, bend=0.5) + mid("steel", 0.34, 5.5, 5.66, 0.2, 1.6),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "side": SIDE, "muzzle": (0.0, 0.0, -9.8), "knob": (1.2, 0.22, 2.2), "fore": (-0.1, -1.3, -3.6), "travel": 2.8, "lift": 0.0, "feed": "magazine",
    "load_at": (-0.3, 4.4, 0.9), "load_dir": (-0.25, 1.0, 0.0), "rail": (0.54, 4.6), "lug": -0.6, "port": (0.0, -2.1, 1.3), "throws": (4.0, -46.0, 6.0),
}
DISPLAY = LONG
