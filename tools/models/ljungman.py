"""The Ljungman Ag m/42: the Swedish rifle whose gas blows straight onto the bolt, quick and exact."""

from .parts import *

CLIP = [f for i in range(5) for f in cartridge(0, 0.36 * i + 0.18)] + plate("steel", [(4.5, -0.05), (4.75, -0.05), (4.75, 1.8), (4.5, 1.8)], 0.16)
PARTS = {
    "body": stock("wood_light", -13.0) + handguard("wood_light", -12.6, 0.4, half=0.60, y=0.14, h=0.54) + barrel(-17.6, r0=0.28) + lathe("steel", [(-18.8, 0.32), (-18.7, 0.40), (-17.3, 0.40), (-17.2, 0.30)], sides=8) + [f for z in (-18.4, -17.95) for f in mid("bore", 0.24, 0.30, 0.41, z, z + 0.22)] + tube("bore", 0.13, -18.82, -18.7)
    + loft("blued", [(0.4, 0.02, 0.64, 0.58), (0.7, 0.02, 0.70, 0.62), (2.2, 0.02, 0.70, 0.62), (2.3, -0.30, 0.72, 0.38), (7.6, -0.30, 0.72, 0.38), (8.4, -0.5, 0.50, 0.32)])
    + plate("blued", [(1.4, -1.2), (4.9, -1.3), (4.9, -2.9), (4.6, -3.1), (1.7, -2.8), (1.4, -2.5)], 0.40) + trigger(6.7) + band(-6.8, y0=-1.24, y1=0.74, length=0.45) + loop("blued", (0, -1.16, -6.6), 0.34, 0.28) + band(-13.2, y0=-1.14, y1=0.72, half=0.76, length=0.8) + irons(-16.6, -0.6, ears=True),
    # The whole cover slides, with two ribs to hold it by
    "bolt": loft("steel", [(2.4, 0.32, 0.50, 0.28), (2.6, 0.34, 0.58, 0.36), (7.2, 0.34, 0.58, 0.36), (7.6, 0.28, 0.46, 0.26)]) + [f for s in (-1, 1) for f in block("steel", (s * 0.55, 0.20, 3.0), (s * 0.92, 0.55, 3.5))],
    "clip": CLIP,
    "round": cartridge(0, 0.17),
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -18.8), "knob": (0.95, 0.38, 3.2), "travel": 2.8, "lift": 0.0, "lug": -0.76, "port": (0.3, 0.7, 3.0), "throws": (30.0, 76.0, 10.0), "rail": (0.66, 1.2)}
DISPLAY = LONG
