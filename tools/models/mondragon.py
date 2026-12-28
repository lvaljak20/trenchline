"""The Mondragón M1908: a Mexican rifle that loads itself, older than any other in an army's hands."""

from .parts import *

PARTS = {
    "body": stock("wood_red", -13.2, slim=0.92) + handguard("wood_red", -13.0, 0.0, half=0.55, y=0.10, h=0.48) + barrel(-20.2, r0=0.26)
    + loft("blued", [(0.0, 0.04, 0.58, 0.54), (0.3, 0.06, 0.64, 0.60), (7.4, 0.06, 0.64, 0.60), (8.2, -0.10, 0.50, 0.44)]) + block("bore", (0.45, 0.10, 2.2), (0.652, 0.42, 5.0)) + block("bore", (0.45, -0.12, 5.0), (0.648, 0.04, 7.2))
    + plate("blued", [(1.4, -1.2), (4.8, -1.3), (4.7, -2.8), (4.3, -3.0), (1.9, -2.8), (1.5, -2.4)], 0.38) + trigger(6.8, top=-1.5)
    + band(-6.4, y0=-1.18, y1=0.60, half=0.76, length=0.4) + band(-13.4, y0=-1.08, y1=0.58, half=0.70, length=0.7) + tube("blued", 0.20, -16.4, -13.2, y=-0.62) + mid("blued", 0.30, -0.86, 0.32, -16.6, -15.8)
    + irons(-19.4, -0.6),
    # The flat grip on its handle locks the action when a man wants to work it by hand
    "bolt": block("steel", (0.40, 0.14, 2.3), (0.66, 0.38, 5.4)) + sweep("steel", [(0.55, -0.04, 5.2), (1.10, -0.04, 5.2)], 0.14) + block("steel", (1.05, -0.30, 4.9), (1.25, 0.22, 5.5)),
    "clip": [f for i in range(5) for f in cartridge(0.10 if i % 2 else -0.10, 0.34 * i + 0.17)] + plate("steel", [(4.45, -0.05), (4.75, -0.05), (4.75, 1.75), (4.45, 1.75)], 0.16),
    "round": cartridge(0, 0.17),
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -20.2), "knob": (1.2, -0.04, 5.2), "travel": 2.4, "lift": 0.0, "lug": -0.85, "port": (0.6, 0.3, 3.2)}
DISPLAY = LONG
