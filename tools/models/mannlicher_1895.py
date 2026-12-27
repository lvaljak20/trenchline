"""The Mannlicher M1895: the Austro-Hungarian rifle. Its bolt is pulled straight back and pushed."""

from .parts import *

CLIP, _ = rounds(5)
PARTS = {
    "body": stock("wood", -14.0, slim=0.97)
    + handguard("wood", -8.8, -3.2, half=0.58)
    + barrel(-20.2)
    + receiver("blued", clip=False)
    + trigger(7.2, top=-1.60)
    # A deep magazine in one piece with the guard
    + plate("blued", [(1.6, -1.2), (6.4, -1.3), (6.3, -1.9), (5.6, -2.8), (4.8, -3.0), (2.6, -2.9), (1.7, -2.1)], 0.38)
    + band(-6.8, y1=0.76, length=0.45)
    + loop("blued", (0, -1.2, -6.6), 0.34, 0.28)
    + band(-14.2, y0=-1.20, y1=0.48, half=0.78, length=0.9)
    # The stacking hook beside the muzzle
    + sweep("blued", [(-0.68, -0.2, -13.8), (-0.72, -0.2, -14.8), (-0.72, -0.05, -15.5), (-0.70, 0.12, -15.7)], 0.07)
    + irons(-19.4, -1.2)
    + screw(-0.62, 3.0, 0.84),
    "bolt": bolt("straight", "blued"),
    "clip": CLIP,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -20.2), "knob": STRAIGHT_KNOB, "lift": 0.0, "lug": -0.75}
DISPLAY = LONG
