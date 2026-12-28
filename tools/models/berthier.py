"""The Berthier M1907/15: the Lebel's long and slender follower, loaded with clips of three."""

from .parts import *

CLIP, _ = rounds(3)
PARTS = {
    "body": stock("wood_red", -14.6, slim=0.95) + barrel(-21.0, r0=0.27, material="steel", r1=0.44) + handguard("wood_red", -5.4, 0.4, half=0.56, h=0.50)
    + receiver("steel", clip=False) + trigger(6.8, material="steel") + plate("steel", [(1.9, -1.25), (5.4, -1.35), (5.2, -1.72), (2.2, -1.66)], 0.42)
    + band(-6.2, y0=-1.24, y1=0.60, half=0.82, material="steel", length=0.45) + loop("steel", (0, -1.12, -6.0), 0.34, 0.28) + band(-14.8, y0=-1.14, y1=0.46, half=0.74, material="steel", length=0.8)
    + tube("steel", 0.09, -18.6, -14.6, y=-0.55) + irons(-20.2, -1.0, material="steel") + screw(-0.62, 2.6, 0.82),
    "bolt": bolt("straight"),
    "clip": CLIP,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -21.0), "knob": STRAIGHT_KNOB, "lift": 85.0, "lug": -0.75}
DISPLAY = LONG
