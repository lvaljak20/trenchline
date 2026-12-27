"""The Lee-Enfield No. 4: the British rifle of the Second World War. Its bare muzzle stands out of
the wood, and it is aimed through a hole at the back of the receiver."""

from .parts import *

CLIP, ROUND = rounds(5)
PARTS = {
    "body": stock("wood_red", -13.6, plate_material="brass", socket=True)
    + handguard("wood_red", -13.5, -2.7, half=0.62, y=0.10, h=0.62)
    + handguard("wood_red", -2.5, 0.55, half=0.64, y=0.10, h=0.64)
    + barrel(-16.4, r0=0.31)
    + receiver("blued", back=7.2)
    + trigger(6.4)
    + plate("blued", [(1.7, -1.2), (5.05, -1.2), (4.95, -3.15), (4.6, -3.35), (2.0, -3.62), (1.75, -3.35)], 0.50)
    + [f for x in (-0.24, 0.24) for z in (2.7, 3.9) for f in block("steel", (x * 2.04, -3.1, z), (x * 2.14, -1.5, z + 0.12))]
    + band(-8.4, y0=-1.36, y1=0.86, half=0.84, length=0.5)
    + band(-13.4, y0=-1.16, y1=0.80, half=0.78, length=0.5)
    + loop("blued", (0, -1.3, -8.15), 0.34, 0.28)
    # The lugs of the spike bayonet
    + [f for s in (-1, 1) for f in block("blued", (s * 0.25, -0.14, -15.4), (s * 0.44, 0.14, -14.9))]
    + blade(-14.6, base=0.25, ears=True)
    + aperture(6.9, 0.45)
    + screw(-0.55, 6.2, 0.84),
    "bolt": bolt("bent"),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -16.4), "lug": -0.75}
DISPLAY = LONG
