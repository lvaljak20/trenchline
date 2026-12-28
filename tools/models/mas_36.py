"""The MAS-36: short and tough, its bolt handle bent forward and its receiver bare between two woods."""

from .parts import *

CLIP, ROUND = rounds(5)
PARTS = {
    "body": stock("wood_light", 7.4, from_z=(7.4, -0.98, 0.66, 0.76), plate_material="blued") + loft("wood_light", [(-11.2, -0.24, 0.56, 0.60), (-10.8, -0.26, 0.68, 0.78), (0.2, -0.34, 0.78, 0.90), (0.5, -0.34, 0.74, 0.84)])
    + barrel(-13.8, r0=0.30) + plate("blued", [(0.4, 0.52), (2.2, 0.52), (2.4, 0.25), (5.6, 0.25), (5.8, 0.60), (7.3, 0.45), (7.7, -0.3), (7.5, -1.55), (0.6, -1.65), (0.4, -1.2)], 0.66)
    + trigger(6.7, top=-1.5) + band(-4.4, y0=-1.18, y1=0.66, half=0.82, length=0.45) + band(-11.6, y0=-0.98, y1=0.56, half=0.72, length=0.9)
    # The spike of its bayonet is kept backwards in the wood below the barrel
    + tube("steel", 0.20, -12.2, -11.3, y=-0.62) + across("blued", 0.20, 0.6, 0.95, -0.3, -3.4)
    + blade(-12.9, ears=True) + aperture(6.7, 0.5),
    "bolt": lathe("steel", [(2.4, 0.38), (6.9, 0.38), (7.0, 0.44), (7.7, 0.44), (7.8, 0.3)], y=0.12) + sweep("steel", [(0.3, 0.2, 6.9), (1.0, 0.15, 6.8), (1.35, -0.25, 6.2), (1.40, -0.55, 5.7)], [0.22, 0.18, 0.15, 0.15]) + ball("steel", 0.32, (1.42, -0.62, 5.6)),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -13.8), "knob": (1.42, -0.62, 5.6), "lug": -0.62, "fore": (-0.1, -1.3, -4.6)}
DISPLAY = LONG
