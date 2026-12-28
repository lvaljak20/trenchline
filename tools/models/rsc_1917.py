"""The RSC M1917: a long French rifle that loads itself, with a deep box for its clip of five."""

from .parts import *

PARTS = {
    "body": stock("wood_red", -13.6, slim=0.97, plate_material="steel") + handguard("wood_red", -13.2, 0.3, half=0.58, y=0.12, h=0.52) + barrel(-20.4, r0=0.29)
    + loft("steel", [(0.3, 0.04, 0.68, 0.60), (2.0, 0.04, 0.72, 0.64), (2.1, -0.30, 0.74, 0.40), (5.8, -0.30, 0.74, 0.40), (5.9, 0.02, 0.70, 0.62), (7.7, -0.12, 0.60, 0.54), (8.5, -0.5, 0.44, 0.38)])
    + trigger(6.9, top=-1.6)
    # The magazine's cover swings down on its hinge
    + plate("steel", [(1.2, -1.2), (5.6, -1.3), (5.5, -2.3), (4.6, -3.1), (2.4, -3.0), (1.3, -2.1)], 0.42) + across("blued", 0.16, -0.50, 0.50, -1.65, 1.6) + block("blued", (-0.46, -2.7, 4.6), (0.46, -2.3, 4.9))
    # The gas tube under the barrel, and the rod along the right side
    + band(-7.2, y0=-1.24, y1=0.70, half=0.82, material="steel", length=0.5) + loop("steel", (0, -1.14, -7.0), 0.34, 0.28) + band(-13.9, y0=-1.14, y1=0.70, half=0.76, material="steel", length=0.9)
    + lathe("steel", [(-15.2, 0.22), (-15.1, 0.30), (-13.7, 0.30)], y=-0.66) + irons(-19.5, -1.0, material="steel"),
    "bolt": lathe("steel", [(2.2, 0.34), (2.3, 0.38), (5.7, 0.38)], y=0.18) + block("steel", (0.66, 0.0, 0.2), (0.84, 0.30, 4.0)) + sweep("steel", [(0.8, 0.15, 3.7), (1.2, 0.2, 3.7), (1.45, 0.25, 3.6)], 0.15) + ball("steel", 0.22, (1.5, 0.25, 3.6)),
    "clip": [f for i in range(5) for f in cartridge(0.12 if i % 2 else -0.12, 0.34 * i + 0.17)] + plate("steel", [(4.0, -0.05), (4.95, -0.05), (4.95, 1.7), (4.0, 1.5)], 0.32),
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -20.4), "knob": (1.5, 0.25, 3.6), "travel": 3.0, "lift": 0.0, "lug": -0.95, "well": (-1.4, 1.4)}
DISPLAY = LONG
