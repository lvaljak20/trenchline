"""The Bergmann MP 18: the first real submachine gun, with the Luger's snail drum on its left."""

from .parts import *


def holes():
    out = []
    for i, z in enumerate(np.arange(-8.5, -2.9, 0.62)):
        for t in range(0, 360, 90):
            dot = moved(turned(tube("bore", 0.17, -0.01, 0.01), "x", -90), (0, 0.505, 0))
            out += moved(turned(dot, "z", t), (0, 0, z))
    return out


# The drum lies flat: its axis is upright
DRUM = moved(turned(lathe("blued", [(-0.62, 1.05), (-0.56, 1.28), (-0.46, 1.40), (0.46, 1.40), (0.56, 1.28), (0.62, 1.05)]), "x", 90), (-4.1, 0, -0.9))
PARTS = {
    "body": stock("wood_red", -3.4, grip=True)
    + trigger(6.8)
    + lathe("blued", [(-9.2, 0.42), (-9.05, 0.54), (-8.9, 0.56), (-2.7, 0.56), (-2.6, 0.64), (-2.4, 0.66), (7.9, 0.66), (8.0, 0.60), (8.3, 0.58), (8.4, 0.44)])
    + holes()
    + hollow("steel", 0.25, 0.12, -9.6, -9.0)
    # The magazine housing, the bolt's slot and the ejection port
    + plate("blued", [(-1.95, -0.46), (0.15, -0.46), (0.15, 0.46), (-1.95, 0.46)], 0.34, x=-0.86)
    + block("bore", (0.52, 0.12, 1.2), (0.655, 0.34, 6.6))
    + block("bore", (0.44, -0.15, -1.7), (0.665, 0.42, -0.2))
    + irons(-8.4, -0.9, base=0.48, leaf=1.2),
    "bolt": sweep("steel", [(0.50, 0.22, 1.6), (1.0, 0.22, 1.6), (1.45, 0.22, 1.6)], 0.13) + ball("steel", 0.24, (1.6, 0.22, 1.6)),
    "magazine": block("steel", (-3.4, -0.28, -1.65), (-0.95, 0.28, -0.15))
    + DRUM
    + upright("steel", 0.95, 0.60, 0.68, -4.1, -0.9)
    + upright("blued", 0.30, 0.66, 0.84, -4.1, -0.9)
    + sweep("steel", [(-4.1, 0.80, -0.9), (-4.6, 0.82, -0.5), (-4.95, 0.82, -0.2)], 0.08)
    + ball("steel", 0.14, (-4.95, 0.84, -0.2)),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -9.6),
    "knob": (1.6, 0.2, 1.6),
    "fore": (-0.1, -1.45, 0.9),
    "travel": 3.2,
    "lift": 0.0,
    "feed": "magazine",
    "load_at": (-3.9, -0.7, -0.9),
    "load_dir": (-1.0, -0.35, 0.0),
    "rail": (0.64, 3.0),
    "port": (0.6, 0.2, -0.4),
}
DISPLAY = LONG
