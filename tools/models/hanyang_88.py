"""The Hanyang 88: the Chinese copy of Germany's rifle of 1888, made for fifty years."""

from .parts import *

CLIP, _ = rounds(5)
PARTS = {
    "body": stock("wood_dark", -14.2, slim=0.95) + lathe("steel", [(-19.4, 0.34), (-19.3, 0.42), (-0.8, 0.44), (0.6, 0.50)], cap=(True, True), sides=8) + hollow("steel", 0.26, 0.12, -20.0, -19.2) + receiver("steel", clip=False) + trigger(6.9, top=-1.55, material="steel")
    + plate("steel", [(1.7, -1.2), (5.7, -1.3), (5.6, -2.35), (4.6, -2.75), (2.5, -2.75), (1.8, -2.2)], 0.36) + band(-6.4, y0=-1.26, y1=0.50, half=0.82, material="steel", length=0.45) + loop("steel", (0, -1.14, -6.2), 0.34, 0.28) + band(-14.4, y0=-1.16, y1=0.50, half=0.76, material="steel", length=0.8)
    + tube("steel", 0.09, -17.8, -14.2, y=-0.62) + irons(-18.8, -0.8, base=0.4, material="steel") + screw(-0.62, 2.4, 0.80),
    "bolt": bolt("straight"),
    "clip": CLIP,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -20.0), "knob": STRAIGHT_KNOB, "lift": 85.0, "lug": -0.75}
DISPLAY = LONG
