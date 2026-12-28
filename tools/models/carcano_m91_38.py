"""The Carcano M91/38: the short rifle, with its handle bent down and a sight that cannot be set."""

from .parts import *

CLIP, _ = rounds(6)
PARTS = {
    "body": stock("wood_light", -10.8, grip=True, slim=0.92) + handguard("wood_light", -6.8, 0.4, half=0.55, h=0.48) + barrel(-15.2, r0=0.27, r1=0.43)
    + receiver("blued", clip=False) + trigger(7.1, top=-1.62) + plate("blued", [(1.8, -1.2), (6.3, -1.3), (6.2, -1.75), (5.4, -2.45), (4.6, -2.72), (2.3, -2.72), (1.9, -2.3)], 0.36)
    + band(-5.4, y0=-1.26, y1=0.66, half=0.79, length=0.45) + band(-11.0, y0=-1.14, y1=0.46, half=0.74, length=0.8)
    + block("blued", (-0.94, -0.9, -5.35), (-0.76, -0.4, -5.05)) + plate("blued", [(-12.0, -0.92), (-10.6, -0.92), (-10.6, -0.55), (-11.9, -0.58)], 0.16)
    + blade(-14.4) + plate("blued", [(-1.4, 0.4), (0.2, 0.4), (0.1, 1.05), (-0.9, 1.05)], 0.20) + [f for s in (-1, 1) for f in block("black", (s * 0.11, 1.0, -0.5), (s * 0.34, SIGHT_LINE, -0.25))] + screw(-0.62, 2.2, 0.77),
    "bolt": bolt("bent", "steel"),
    "clip": CLIP,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -15.2), "lug": -0.7}
DISPLAY = LONG
