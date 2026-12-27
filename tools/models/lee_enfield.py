"""The Lee-Enfield SMLE No. 1 Mk III, 1907: the British rifle of the First World War, wooden to its
muzzle, with a snub nose cap."""

from .parts import *

CLIP, ROUND = rounds(5)
NOSE = [(-15.75, -0.30, 0.62, 0.66), (-15.6, -0.30, 0.76, 0.86), (-14.5, -0.30, 0.80, 0.92), (-14.35, -0.30, 0.74, 0.86)]
PARTS = {
    "body": stock("wood", -14.6, plate_material="brass", socket=True)
    + across("brass", 0.42, 0.68, 0.80, -2.75, 15.0)
    + handguard("wood", -14.5, -2.7, half=0.66, y=0.10, h=0.66)
    + handguard("wood", -0.5, 0.55, half=0.66, y=0.10, h=0.62)
    + barrel(-15.0)
    + receiver("steel")
    + trigger(6.4)
    + plate("blued", [(1.7, -1.2), (5.05, -1.2), (4.95, -3.15), (4.6, -3.35), (2.0, -3.62), (1.75, -3.35)], 0.50)
    + [f for x in (-0.24, 0.24) for z in (2.7, 3.9) for f in block("steel", (x * 2.04, -3.1, z), (x * 2.14, -1.5, z + 0.12))]
    + band(-8.4, y0=-1.36, y1=0.86, half=0.86, length=0.5)
    + loop("blued", (0, -1.3, -8.15), 0.34, 0.28)
    # Nose cap, bayonet boss and muzzle
    + loft("blued", NOSE)
    + tube("blued", 0.27, -16.05, -14.7, y=-1.42)
    + hollow("steel", 0.31, 0.13, -16.1, -15.0)
    + irons(-15.0, -0.75, base=0.45, ears=True, leaf=2.4)
    + screw(-0.55, 6.2, 0.84),
    "bolt": bolt("bent"),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -16.1), "lug": -1.42}
DISPLAY = LONG
