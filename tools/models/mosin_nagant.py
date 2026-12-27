"""The Mosin-Nagant M1891: the Russian rifle, with its box magazine ahead of the trigger."""

from .parts import *

CLIP, ROUND = rounds(5)
PARTS = {
    "body": stock("wood_light", -14.8, slim=0.96)
    + handguard("wood_light", -9.8, -3.6, half=0.58)
    + barrel(-20.4, r0=0.28)
    + receiver("blued")
    + trigger(6.7, top=-1.55)
    # The single-stack box, slanted along its bottom
    + plate("blued", [(1.9, -1.3), (5.3, -1.3), (5.35, -2.35), (4.9, -3.05), (2.5, -3.15), (2.0, -2.7)], 0.32)
    + band(-5.6, y1=0.76, length=0.45)
    + band(-13.9, y0=-1.24, y1=0.46, half=0.80, length=0.45)
    + tube("steel", 0.10, -18.9, -14.6, y=-0.55)
    + tube("steel", 0.14, -19.1, -18.7, y=-0.55)
    # Sling slots with their steel eyes
    + across("steel", 0.22, -0.80, 0.80, -0.62, -7.0)
    + across("bore", 0.13, -0.81, 0.81, -0.62, -7.0)
    + irons(-19.6, -1.3)
    + screw(-0.62, 3.6, 0.82),
    "bolt": bolt("straight"),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -20.4), "knob": STRAIGHT_KNOB, "lift": 85.0, "lug": -0.55}
DISPLAY = LONG
