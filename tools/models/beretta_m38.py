"""The Beretta Model 38: the best Italian gun of the war, with a jacket full of holes and two triggers."""

from .parts import *

HOLES = [f for t in range(4) for f in turned(dots(-8.6, -2.4, 0.95, 0.60, 0.572, 0.0, 0.15), "z", 90 * t + 45)]
PARTS = {
    "body": stock("wood_red", -1.6, grip=True, slim=0.97, plate_material="blued") + lathe("blued", [(-9.6, 0.42), (-9.4, 0.57), (-1.6, 0.57), (-1.4, 0.66), (7.0, 0.66), (7.2, 0.56), (8.0, 0.56), (8.1, 0.44)], sides=8) + HOLES
    + barrel(-11.4, back=-9.2, r0=0.30, r1=0.32) + [f for z in (-11.1, -10.7, -10.3, -9.9) for f in mid("bore", 0.20, 0.24, 0.306, z, z + 0.2)]
    + plate("blued", [(0.0, -0.9), (2.2, -0.9), (2.2, -1.9), (0.1, -1.9)], 0.44) + block("bore", (-0.665, 0.2, 0.6), (-0.4, 0.5, 2.6)) + block("bore", (0.4, 0.10, 2.4), (0.668, 0.28, 6.4))
    + guard(4.0, 7.8, -1.35, -2.4) + [f for z in (5.0, 6.4) for f in sweep("steel", [(0, -1.4, z), (0, -1.8, z + 0.15), (0, -2.15, z - 0.08)], [0.11, 0.10, 0.07], flat=1.6)]
    + loop("blued", (-0.4, -1.0, -1.2), 0.3, 0.3) + mid("blued", 0.16, 0.2, 0.7, -11.1, -10.1) + irons(-10.6, 1.6, base=0.55, leaf=1.8),
    "bolt": sweep("steel", [(0.55, 0.19, 2.8), (0.95, 0.19, 2.8), (1.3, 0.19, 2.75)], 0.15) + ball("steel", 0.20, (1.35, 0.19, 2.75)),
    "magazine": plate("blued", [(0.4, -1.4), (1.8, -1.4), (1.7, -6.4), (0.3, -6.4)], 0.31) + ribs("blued", 0.4, 1.7, -2.2, -6.2, 0.31) + mid("steel", 0.36, -6.52, -6.36, 0.22, 1.8),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -11.4), "knob": (1.35, 0.19, 2.75), "fore": (-0.1, -1.6, -0.6), "travel": 3.0, "lift": 0.0, "feed": "magazine", "load_at": (-0.2, -4.8, 1.0), "load_dir": (0.0, -1.0, 0.0),
    "rail": (0.64, 4.2), "lug": -0.62, "well": (-1.5, 0.4), "port": (-0.55, 0.45, 1.4), "throws": (-46.0, 52.0, 14.0), "under": (-0.55, -5.0),
}
DISPLAY = LONG
