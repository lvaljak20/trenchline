"""The Pattern 1914 Enfield: heavy and precise, aimed through a hole between two tall ears over the
receiver. The American M1917 is nearly the same rifle."""

from .parts import *

CLIP, ROUND = rounds(5)


def rifle(wood):
    ears = [f for s in (-1, 1) for f in plate("blued", [(5.4, 0.3), (7.9, 0.3), (7.7, 1.5), (7.2, 2.0), (6.7, 2.0), (6.2, 1.2)], 0.09, x=s * 0.56)]
    return {
        "body": stock(wood, -13.0, slim=1.02)
        + handguard(wood, -12.8, -4.3, half=0.62, y=0.12, h=0.60)
        + handguard(wood, -4.1, 0.55, half=0.66, y=0.12, h=0.62)
        + barrel(-17.2, r0=0.31)
        + receiver("blued", back=7.4)
        + trigger(6.7)
        # The magazine swells out below the wood, ahead of the guard
        + plate("blued", [(1.3, -1.3), (5.6, -1.4), (5.3, -2.05), (4.4, -2.35), (2.2, -2.25), (1.5, -1.8)], 0.42)
        + band(-6.9, y0=-1.30, y1=0.82, half=0.86, length=0.5)
        + loop("blued", (0, -1.22, -6.7), 0.34, 0.28)
        + band(-13.3, y0=-1.16, y1=0.80, half=0.80, length=0.9)
        + plate("blued", [(-14.2, -1.10), (-12.8, -1.10), (-12.8, -0.7), (-14.2, -0.72)], 0.18)
        + blade(-15.9, ears=True)
        + ears
        + aperture(6.9, 0.45)
        + screw(-0.6, 5.0, 0.86),
        # Its handle bends back like a dog's leg
        "bolt": bolt("bent", "blued")[:-6] + sweep("blued", [(1.0, 0.1, 6.5), (1.3, -0.35, 6.9), (1.36, -0.75, 7.3)], 0.15) + ball("blued", 0.32, (1.38, -0.85, 7.4)),
        "clip": CLIP,
        "round": ROUND,
    }


PARTS = rifle("wood_red")
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -17.2), "lug": -0.75, "knob": (1.38, -0.85, 7.4), "grip": (0.15, -1.5, 8.9)}
DISPLAY = LONG
