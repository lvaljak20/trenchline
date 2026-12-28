"""The Arisaka Type 99: shorter and stronger than the Type 38, with a wire leg folded under it."""

from .parts import *
from .arisaka_38 import COVER

CLIP, ROUND = rounds(5)
PARTS = {
    "body": stock("wood", -13.4, grip=True, slim=0.97, plate_material="blued") + [f for s in (-1, 1) for f in plate("wood_dark", [(11.2, -2.62), (17.4, -3.62), (17.4, -3.72), (11.2, -2.72)], 0.01, x=s * 0.82)]
    + handguard("wood", -13.2, -1.7, half=0.60, h=0.56) + barrel(-17.0, r0=0.30) + receiver("blued") + trigger(6.5) + plate("blued", [(1.5, -1.35), (5.4, -1.40), (5.2, -1.72), (1.9, -1.68)], 0.42)
    + band(-6.8, y0=-1.26, y1=0.78, length=0.6) + band(-13.6, y0=-1.18, y1=0.72, half=0.78, length=1.0) + plate("blued", [(-15.2, -0.92), (-13.2, -0.92), (-13.2, -0.52), (-15.0, -0.56)], 0.16)
    + sweep("steel", [(-0.45, -1.42, -7.0), (-0.45, -1.42, -12.6), (0.45, -1.42, -12.6), (0.45, -1.42, -7.0)], 0.07)
    + blade(-16.2, ears=True) + aperture(0.4, 0.5) + [f for s in (-1, 1) for f in plate("blued", [(0.1, 0.9), (0.4, 0.9), (0.4, 1.1), (0.1, 1.1)], 0.45, x=s * 0.55)],
    "bolt": bolt("straight") + rings("blued", [[(x, y, z) for x, y in COVER] for z in (2.2, 6.2)], closed=False, cap=(False, False)),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -17.0), "knob": STRAIGHT_KNOB, "lift": 85.0, "lug": -0.74, "under": (-1.5, -4.2)}
DISPLAY = LONG
