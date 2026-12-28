"""The Karabiner 98a: the short Mauser of the storm troops, with a thin barrel and a stacking rod."""

from .parts import *

CLIP, ROUND = rounds(5)
PARTS = {
    "body": stock("wood_red", -11.6, grip=True, slim=0.94)
    + handguard("wood_red", -11.4, 0.5, half=0.56, y=0.10, h=0.52)
    + barrel(-13.6, r0=0.27, r1=0.42) + receiver("blued") + trigger(6.5)
    + plate("blued", [(1.6, -1.35), (5.5, -1.40), (5.3, -1.72), (2.0, -1.68)], 0.42)
    + [f for s in (-1, 1) for f in block("wood_dark", (s * 0.72, -0.66, -5.0), (s * 0.765, -0.50, 0.4))]
    + band(-4.6, y0=-1.22, y1=0.68, half=0.80, length=0.45) + band(-11.9, y0=-1.08, y1=0.70, half=0.72, length=1.1)
    + sweep("blued", [(0, -0.95, -11.8), (0, -1.15, -13.2), (0, -0.85, -14.0)], 0.10) + block("blued", (-0.95, -0.9, -4.45), (-0.76, -0.35, -4.15))
    # Its butt takes the sling through a slot
    + block("steel", (-0.80, -3.2, 13.2), (0.80, -2.5, 13.5)) + block("bore", (-0.81, -3.1, 13.5), (0.81, -2.6, 14.4))
    + irons(-12.8, -0.4, ears=True, leaf=2.0) + screw(-0.60, 4.8, 0.82),
    "bolt": bolt("bent"),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -13.6), "lug": -0.75}
DISPLAY = LONG
