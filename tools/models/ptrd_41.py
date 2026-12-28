"""The PTRD-41: a very long Soviet barrel that a man alone can feed, one great round after another."""

from .parts import *

TOP, SIDE = 1.9, -0.75
aside = lambda faces: moved(faces, (SIDE, 0, 0))
PARTS = {
    "body": barrel(-28.6, back=0.4, r0=0.33, r1=0.54) + block("blued", (-0.72, -0.46, -30.4), (0.72, 0.46, -28.4)) + [f for z in (-30.0, -29.3) for f in block("bore", (-0.74, -0.24, z), (0.74, 0.24, z + 0.35))] + tube("bore", 0.20, -30.42, -30.3)
    + lathe("blued", [(0.2, 0.56), (0.4, 0.68), (8.0, 0.68), (8.2, 0.56), (11.6, 0.52), (11.7, 0.42)], sides=8) + block("bore", (0.0, 0.25, 1.6), (0.66, 0.70, 4.8)) + plate("blued", [(3.4, -0.5), (8.6, -0.5), (8.4, -1.3), (3.8, -1.3)], 0.40)
    + handle("wood", 6.6, -1.2, -4.2, half=0.42, lean=0.9, wide=1.3) + guard(4.4, 6.9, -1.25, -2.4)
    + lathe("wood_dark", [(-6.4, 0.62), (-6.3, 0.72), (-2.4, 0.72), (-2.3, 0.62)]) + sweep("blued", [(0.4, 0.4, -8.4), (1.0, 1.3, -8.4)], 0.14) + sweep("wood", [(1.0, 1.35, -10.0), (1.0, 1.35, -6.8)], 0.26)
    # The butt gives, against a spring, and has a wooden rest for the left hand and the cheek
    + tube("steel", 0.34, 11.4, 15.0, y=-0.1) + loft("blued", [(14.8, -0.5, 0.70, 1.6), (15.2, -0.5, 0.80, 1.8)]) + loft("leather", [(15.2, -0.5, 0.80, 1.8), (16.0, -0.5, 0.72, 1.7)]) + block("wood", (-0.40, 0.44, 9.4), (0.40, 1.0, 12.4))
    + bipod(-12.6, -0.6, 8.0, spread=0.9)
    + block("blued", (SIDE - 0.1, 0.2, -25.0), (0.0, 0.42, -24.3)) + aside(blade(-24.6, top=TOP, base=0.25)) + block("blued", (SIDE - 0.2, 0.3, -0.6), (-0.3, 0.55, 0.6)) + aside(plate("blued", [(-0.4, 0.4), (0.4, 0.4), (0.3, TOP - 0.3), (-0.3, TOP - 0.3)], 0.12) + [f for s in (-1, 1) for f in block("black", (s * 0.11, TOP - 0.35, -0.12), (s * 0.34, TOP, 0.12))]),
    "bolt": lathe("steel", [(1.4, 0.36), (1.5, 0.42), (7.0, 0.42), (7.4, 0.30)], y=0.10) + sweep("steel", [(0.4, 0.2, 6.2), (1.2, 0.2, 6.2), (1.6, 0.1, 6.2)], 0.19) + ball("steel", 0.32, (1.75, 0.1, 6.2)),
    "round": cartridge(0, 0.30, z=5.4, r=0.27, long=3.2, bullet=1.2, tip="black"),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "side": SIDE, "muzzle": (0.0, 0.0, -30.4), "knob": (1.75, 0.1, 6.2), "grip": (0.12, -2.5, 7.7), "fore": (-0.1, -0.9, -4.2), "travel": 3.8, "lift": 0.0, "hip": (0.22, -0.24, -0.40),
    "load_at": (0.0, 0.0, 3.6), "rail": (0.66, 2.6), "port": (0.4, 0.5, 3.2), "butt": (-0.5, 16.0),
}
DISPLAY = LONG
