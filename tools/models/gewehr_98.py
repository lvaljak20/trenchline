"""The Mauser Gewehr 98: the German rifle of the war, long, with a straight bolt handle."""

from .parts import *

CLIP, ROUND = rounds(5)
PARTS = {
    "body": stock("wood_red", -13.4, grip=True)
    + across("steel", 0.34, 0.70, 0.79, -2.7, 14.4)
    + handguard("wood_red", -7.6, -2.9, half=0.60)
    + barrel(-20.0)
    + receiver("steel")
    + trigger(6.4)
    + plate("blued", [(1.5, -1.35), (5.4, -1.40), (5.2, -1.72), (1.9, -1.68)], 0.42)
    + band(-8.1, y1=0.76)
    + loop("blued", (0, -1.2, -7.85), 0.34, 0.28)
    # The nose cap carries the long bayonet bar
    + band(-13.7, y0=-1.20, y1=0.50, half=0.78, length=0.9)
    + plate("blued", [(-15.7, -0.95), (-13.3, -0.95), (-13.3, -0.50), (-15.5, -0.55)], 0.16)
    + tube("steel", 0.09, -16.6, -13.4, y=-0.42)
    # The curved bed of the Lange Visier
    + [f for s in (-1, 1) for f in plate("blued", [(-2.7, 0.35), (0.2, 0.35), (0.1, 1.25), (-0.7, 1.32), (-1.7, 1.02)], 0.08, x=s * 0.42)]
    + irons(-19.2, -0.5)
    + screw(-0.60, 4.6, 0.84),
    "bolt": bolt("straight"),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -20.0), "knob": STRAIGHT_KNOB, "lift": 85.0, "lug": -0.75}
DISPLAY = LONG
