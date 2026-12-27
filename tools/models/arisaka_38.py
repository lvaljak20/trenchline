"""The Arisaka Type 38: the long, light-kicking Japanese rifle, with a sliding cover over its bolt
and a butt joined from two pieces of wood."""

from .parts import *

CLIP, ROUND = rounds(5)
COVER = [(-0.76, 0.30), (-0.62, 0.62), (-0.30, 0.80), (0.30, 0.80), (0.62, 0.62), (0.76, 0.30)]
PARTS = {
    "body": stock("wood_light", -15.6, grip=True, slim=0.95, plate_material="steel")
    # The joint between the two pieces of the butt
    + [f for s in (-1, 1) for f in plate("wood_dark", [(11.2, -2.62), (17.4, -3.62), (17.4, -3.72), (11.2, -2.72)], 0.01, x=s * 0.80)]
    + handguard("wood_light", -12.8, -1.9, half=0.57)
    + barrel(-20.9, r0=0.28)
    + receiver("blued")
    + trigger(6.5)
    + plate("blued", [(1.5, -1.35), (5.4, -1.40), (5.2, -1.72), (1.9, -1.68)], 0.42)
    + band(-8.2, y1=0.76, length=0.5)
    + loop("blued", (0, -1.2, -7.95), 0.34, 0.28)
    + band(-15.8, y0=-1.18, y1=0.48, half=0.76, length=1.0)
    + plate("blued", [(-17.6, -0.92), (-15.4, -0.92), (-15.4, -0.52), (-17.4, -0.56)], 0.16)
    + tube("steel", 0.10, -19.6, -15.6, y=-0.42)
    + irons(-20.1, -0.4, ears=True, leaf=2.0),
    "bolt": bolt("straight")
    + rings("steel", [[(x, y, z) for x, y in COVER] for z in (2.2, 6.2)], closed=False, cap=(False, False)),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -20.9), "knob": STRAIGHT_KNOB, "lift": 85.0, "lug": -0.74}
DISPLAY = LONG
