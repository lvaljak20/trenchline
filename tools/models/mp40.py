"""The MP 40: the German submachine gun of steel and dark plastic, with its folding butt open."""

from .parts import *

LOWER = [(-2.9, -0.35), (7.6, -0.35), (8.0, -0.75), (7.7, -1.30), (3.0, -1.35), (-2.2, -1.25), (-2.9, -0.95)]
PARTS = {
    "body": lathe("blued", [(-3.6, 0.40), (-3.4, 0.60), (7.6, 0.60), (7.7, 0.66), (8.3, 0.66), (8.5, 0.46)], sides=8)
    + plate("black", LOWER, 0.52)
    + barrel(-9.8, back=-3.0, r0=0.27, r1=0.36)
    # The hook and bar for firing over the edge of a hatch
    + plate("blued", [(-9.0, -0.25), (-3.4, -0.25), (-3.4, -0.62), (-8.6, -0.62), (-8.8, -1.0), (-9.2, -1.0)], 0.14)
    + lathe("blued", [(-9.7, 0.36), (-9.6, 0.42), (-8.8, 0.42), (-8.7, 0.34)])
    + plate("blued", [(-2.8, -1.0), (-0.7, -1.0), (-0.8, -2.55), (-2.7, -2.55)], 0.44)
    + block("bore", (0.45, -0.05, -2.3), (0.615, 0.42, -0.6))
    + block("bore", (-0.615, 0.10, -0.2), (-0.50, 0.34, 6.2))
    + handle("black", 6.5, -1.2, -4.1, half=0.40, lean=1.2, wide=1.25)
    + guard(3.6, 6.8, -1.3, -2.5)
    # The butt: two struts and a plate that folds
    + across("steel", 0.42, -0.72, 0.72, -0.95, 8.0)
    + [f for s in (-1, 1) for f in sweep("steel", [(s * 0.60, -0.95, 8.0), (s * 0.60, -1.35, 12.5), (s * 0.56, -1.75, 17.0)], 0.17)]
    + plate("blued", [(16.7, -1.2), (17.2, -1.1), (17.8, -4.0), (17.4, -4.2)], 0.62)
    + blade(-9.2, base=0.3, ears=True)
    + irons(-9.2, 0.6, base=0.5, leaf=0.8)[len(blade(-9.2, base=0.5)):],
    "bolt": sweep("steel", [(-0.45, 0.22, 1.0), (-0.95, 0.22, 1.0), (-1.45, 0.30, 0.95)], 0.15) + ball("steel", 0.22, (-1.5, 0.32, 0.95)),
    "magazine": plate("blued", [(-2.45, -1.6), (-1.05, -1.6), (-1.05, -7.4), (-2.45, -7.4)], 0.32)
    + ribs("blued", -2.45, -1.05, -2.8, -7.2, 0.32)
    + mid("steel", 0.38, -7.55, -7.35, -2.55, -0.95),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -9.8),
    "knob": (-1.5, 0.3, 0.95),
    "grip": (0.12, -2.4, 7.9),
    "fore": (-0.1, -2.0, -0.3),
    "travel": 3.4,
    "lift": 0.0,
    "feed": "magazine",
    "load_at": (-0.2, -5.6, -1.7),
    "load_dir": (0.0, -1.0, 0.0),
    "rack_left": True,
    "rail": (0.58, 3.4),
    "port": (0.6, 0.2, -1.5),
}
DISPLAY = LONG
