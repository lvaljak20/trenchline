"""The Ottoman Mauser M1903: the rifle of the men at Gallipoli and Kut, with a hump over its bridge."""

from .parts import *

CLIP, ROUND = rounds(5)
PARTS = {
    "body": stock("wood_dark", -14.6, slim=0.96) + handguard("wood_dark", -14.0, 0.4, half=0.58, h=0.52) + barrel(-20.6, r0=0.28) + receiver("steel") + mid("steel", 0.44, 0.5, 0.92, 5.6, 6.5) + trigger(6.5) + plate("blued", [(1.6, -1.35), (5.5, -1.40), (5.3, -1.72), (2.0, -1.68)], 0.42)
    + band(-6.4, y0=-1.28, y1=0.74, length=0.45) + loop("blued", (0, -1.18, -6.2), 0.34, 0.28) + band(-14.8, y0=-1.16, y1=0.70, half=0.76, length=0.9) + plate("blued", [(-16.6, -0.90), (-14.6, -0.90), (-14.6, -0.55), (-16.4, -0.58)], 0.16) + tube("steel", 0.09, -18.2, -14.8, y=-0.42)
    # The mark on the stock, a small star and crescent of brass, is only a round plate at this size
    + [f for s in (-1, 1) for f in block("brass", (s * 0.70, -2.3, 13.4), (s * 0.84, -1.7, 14.0))] + irons(-19.8, -0.8, leaf=2.8) + screw(-0.62, 3.4, 0.82),
    "bolt": bolt("straight"),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -20.6), "knob": STRAIGHT_KNOB, "lift": 85.0, "lug": -0.74}
DISPLAY = LONG
