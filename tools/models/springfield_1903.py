"""The M1903 Springfield: the American rifle, short, with a wooden handguard to its front band."""

from .parts import *

CLIP, ROUND = rounds(5)
PARTS = {
    "body": stock("wood_dark", -12.2)
    + handguard("wood_dark", -12.0, -2.6, half=0.60, h=0.58)
    + barrel(-15.7, r0=0.30)
    + receiver("blued")
    + trigger(6.4)
    + plate("blued", [(1.5, -1.35), (5.4, -1.40), (5.2, -1.70), (1.9, -1.66)], 0.42)
    # Finger grooves along the fore-end
    + [f for s in (-1, 1) for f in block("wood_red", (s * 0.775, -0.62, -4.6), (s * 0.81, -0.48, 0.6))]
    + band(-5.4, y1=0.84, length=0.45)
    + loop("blued", (0, -1.2, -5.2), 0.34, 0.28)
    + band(-12.6, y0=-1.14, y1=0.80, half=0.80, length=1.0)
    + plate("blued", [(-13.3, -1.15), (-11.8, -1.15), (-11.8, -0.7), (-13.3, -0.75)], 0.18)
    + irons(-14.9, 0.0, ears=True, leaf=2.2)
    + screw(-0.60, 4.8, 0.84),
    "bolt": bolt("bent", "blued"),
    "clip": CLIP,
    "round": ROUND,
}
GEOMETRY = RIFLE | {"muzzle": (0.0, 0.0, -15.7), "lug": -0.75}
DISPLAY = LONG
