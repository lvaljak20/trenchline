"""The Karabiner 98k: the shorter Mauser of the Second World War, its bolt handle bent down into a
hollow in the wood and its sling on the left side."""

from .parts import *

CLIP, ROUND = rounds(5)
PARTS = {
    "body": stock("wood_red", -11.2, grip=True, plate_material="blued")
    # The washers for taking the bolt apart, and the slot of the sling
    + across("steel", 0.34, 0.70, 0.79, -2.7, 14.4)
    + block("bore", (-0.80, -3.0, 13.2), (-0.72, -1.9, 13.6))
    + handguard("wood_red", -7.2, -1.9, half=0.60)
    + barrel(-15.7)
    + receiver("blued")
    + trigger(6.4)
    + plate("blued", [(1.5, -1.35), (5.4, -1.40), (5.2, -1.72), (1.9, -1.68)], 0.42)
    + band(-7.4, y1=0.76, length=0.6)
    + block("blued", (-1.02, -0.9, -7.35), (-0.84, -0.1, -6.9))
    + band(-11.4, y0=-1.18, y1=0.50, half=0.78, length=0.7)
    + plate("blued", [(-12.9, -0.95), (-11.0, -0.95), (-11.0, -0.50), (-12.7, -0.55)], 0.16)
    + tube("steel", 0.09, -13.6, -11.2, y=-0.42)
    + irons(-14.9, -0.2, leaf=2.0)
    # The hood over the front sight
    + [f for s in (-1, 1) for f in plate("blued", [(-15.4, 0.3), (-14.2, 0.3), (-14.2, 1.72), (-15.4, 1.72)], 0.04, x=s * 0.34)]
    + mid("blued", 0.38, 1.70, 1.78, -15.4, -14.2)
    + screw(-0.60, 4.6, 0.84),
    "bolt": bolt("bent"),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -15.7), "lift": 85.0, "lug": -0.75}
DISPLAY = LONG
