"""The Lebel M1886/93: the French rifle, with eight rounds in a tube under the barrel."""

from .parts import *

_, ROUND = rounds(1)
PARTS = {
    "body": stock("wood_red", 7.3, from_z=(7.3, -0.98, 0.70, 0.80))
    + loft("wood_red", [(-12.9, -0.62, 0.52, 0.52), (-12.5, -0.66, 0.66, 0.66), (-5.0, -0.70, 0.78, 0.76), (1.5, -0.76, 0.84, 0.84), (1.7, -0.76, 0.80, 0.80)])
    + barrel(-21.2, r0=0.28, material="steel")
    # The tall steel receiver between the two pieces of wood
    + plate("steel", [(1.6, 0.30), (1.6, -1.62), (5.0, -1.85), (7.5, -1.80), (7.6, -0.45), (6.9, -0.05), (6.9, 0.30)], 0.74)
    + lathe("steel", [(0.6, 0.50), (0.85, 0.72), (2.3, 0.74), (2.4, 0.66)], y=0.05)
    + lathe("steel", [(5.4, 0.64), (5.5, 0.71), (6.5, 0.71), (6.6, 0.64)], y=0.05)
    + block("steel", (-0.74, 0.0, 2.2), (-0.50, 0.46, 6.9))
    + trigger(6.3, top=-1.75, material="steel")
    + tube("steel", 0.17, -14.6, -12.7, y=-0.78)
    + band(-5.2, y0=-1.56, y1=0.46, half=0.88, material="steel", length=0.45)
    + loop("steel", (0, -1.45, -5.0), 0.34, 0.28)
    + band(-13.0, y0=-1.44, y1=0.46, half=0.78, material="steel", length=0.8)
    + irons(-20.4, -2.3, material="steel")
    + screw(-0.9, 2.6, 0.74)
    + screw(-1.2, 6.6, 0.74),
    "bolt": bolt("straight"),
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -21.2), "knob": STRAIGHT_KNOB, "lift": 85.0, "lug": -0.85, "fore": (-0.1, -1.45, -3.6)}
DISPLAY = LONG
