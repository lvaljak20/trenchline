"""The Carcano M1891: the Italian rifle, slim, loaded with six rounds in a clip that stays in."""

from .parts import *

CLIP, _ = rounds(6)
PARTS = {
    "body": stock("wood_light", -14.4, grip=True, slim=0.92)
    + handguard("wood_light", -5.6, -3.2, half=0.55, h=0.48)
    + barrel(-21.0, r0=0.27, r1=0.43)
    + receiver("steel", clip=False)
    + trigger(7.1, top=-1.62)
    # The clip's box runs into the trigger guard in one curve
    + plate("blued", [(1.8, -1.2), (6.3, -1.3), (6.2, -1.75), (5.4, -2.45), (4.6, -2.72), (2.3, -2.72), (1.9, -2.3)], 0.36)
    + band(-6.7, y0=-1.28, y1=0.54, half=0.79, length=0.45)
    + loop("blued", (0, -1.12, -6.5), 0.32, 0.28)
    + band(-14.4, y0=-1.16, y1=0.46, half=0.74, length=0.8)
    + tube("steel", 0.08, -17.4, -14.3, y=-0.44)
    + irons(-20.2, -1.4)
    + screw(-0.62, 2.2, 0.77),
    "bolt": bolt("straight"),
    "clip": CLIP,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -21.0), "knob": STRAIGHT_KNOB, "lift": 85.0, "lug": -0.7}
DISPLAY = LONG
