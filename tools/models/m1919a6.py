"""The Browning M1919A6: a belt-fed machine gun made to be carried, with a stock, a handle and a bipod."""

from .parts import *

TOP = 2.0
BELT = [f for i in range(5) for f in cartridge(-0.80 - 0.30 * i, 0.44 - 0.07 * i * i, z=3.0)]
JACKET = [f for t in range(4) for z in np.arange(-15.6, -3.4, 1.35) for f in turned(block("bore", (0.60, -0.17, z + 0.6 * (t % 2)), (0.672, 0.17, z + 0.6 * (t % 2) + 0.42)), "z", 90 * t + 45)]
PARTS = {
    "body": lathe("blued", [(-16.6, 0.50), (-16.4, 0.66), (-2.6, 0.66), (-2.4, 0.74), (-1.6, 0.74)], sides=8) + JACKET
    + hollow("steel", 0.42, 0.20, -18.4, -16.5) 
    # The long square box with the feed on top
    + loft("blued", [(-1.7, -0.25, 0.70, 1.02), (9.0, -0.25, 0.70, 1.02)]) + [f for z in (-0.6, 3.8, 8.2) for y in (-0.9, 0.4) for f in across("steel", 0.09, -0.74, 0.74, y, z)]
    + loft("blued", [(-0.4, 0.86, 0.62, 0.20), (0.0, 0.90, 0.70, 0.28), (6.4, 0.90, 0.70, 0.26), (8.6, 0.82, 0.60, 0.12)])
    + block("steel", (-1.35, 0.20, 1.2), (-0.65, 0.34, 3.2)) + block("bore", (0.62, -0.35, 1.4), (0.715, 0.05, 5.6))
    + sweep("blued", [(0.66, 0.4, -2.2), (1.25, 1.0, -2.2)], 0.12) + sweep("wood_dark", [(1.25, 1.0, -3.8), (1.25, 1.0, -0.4)], 0.24)
    + handle("grip", 8.4, -1.0, -3.9, half=0.40, lean=0.9, wide=1.2) + guard(6.0, 8.6, -1.2, -2.4)
    + plate("blued", [(8.9, 0.3), (12.4, 0.1), (16.6, 0.0), (16.8, -0.4), (16.8, -3.4), (16.2, -3.5), (13.0, -1.5), (8.9, -0.9)], 0.36) + mid("black", 0.44, -3.5, 0.05, 16.7, 17.1)
    + bipod(-15.8, -0.85, 8.0) + blade(-15.8, top=TOP, base=0.6, ears=True) + aperture(6.8, 1.0, top=TOP),
    "bolt": sweep("steel", [(0.62, -0.15, 2.4), (1.10, -0.15, 2.4), (1.5, -0.15, 2.4)], 0.17) + ball("steel", 0.24, (1.55, -0.15, 2.4)),
    "magazine": block("olive_steel", (-3.0, -2.9, 0.7), (-0.85, -0.55, 3.5)) + block("steel", (-3.05, -0.62, 0.65), (-0.80, -0.48, 3.55)) + sweep("steel", [(-3.02, -1.0, 1.4), (-3.3, -1.0, 1.4), (-3.3, -1.0, 2.8), (-3.02, -1.0, 2.8)], 0.07),
    "belt": BELT,
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "muzzle": (0.0, 0.0, -18.4), "knob": (1.55, -0.15, 2.4), "grip": (0.12, -2.3, 9.4), "fore": (-0.1, -1.25, -0.6), "travel": 3.0, "lift": 0.0, "hip": (0.22, -0.24, -0.42),
    "feed": "magazine", "load_at": (-2.6, -2.6, 2.1), "load_dir": (-0.7, -0.8, 0.0), "rail": (1.14, 4.2), "port": (0.0, -1.2, 3.2), "throws": (4.0, -46.0, 6.0), "butt": (-1.7, 17.1),
}
DISPLAY = LONG
