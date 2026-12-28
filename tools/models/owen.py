"""The Owen: the Australian submachine gun that a young man built in his shed, with its magazine on top."""

from .parts import *

TOP, SIDE = 1.75, -0.75
aside = lambda faces: moved(faces, (SIDE, 0, 0))
PARTS = {
    "body": lathe("gun_khaki", [(-1.8, 0.50), (-1.6, 0.60), (8.6, 0.60), (8.8, 0.48)], sides=8) + barrel(-8.0, back=-1.6, r0=0.26, r1=0.34) + [f for z in np.arange(-3.6, -1.8, 0.42) for f in lathe("blued", [(z, 0.34), (z + 0.02, 0.50), (z + 0.2, 0.50), (z + 0.22, 0.34)], sides=8)]
    + lathe("steel", [(-8.8, 0.32), (-8.7, 0.40), (-7.4, 0.40), (-7.3, 0.30)], sides=8) + [f for z in (-8.4, -7.95) for f in mid("bore", 0.22, 0.30, 0.41, z, z + 0.22)] + tube("bore", 0.13, -8.82, -8.7)
    + mid("gun_khaki", 0.42, 0.4, 1.2, -0.3, 1.5) + plate("gun_khaki", [(1.6, -0.4), (7.0, -0.4), (6.8, -1.15), (2.0, -1.15)], 0.42) + handle("grip", 5.0, -1.05, -4.0, half=0.42, lean=1.0, wide=1.35) + handle("grip", -1.4, -0.45, -3.6, half=0.40, lean=0.7, wide=1.25)
    + guard(2.4, 5.2, -1.1, -2.5) + block("bore", (-0.30, -0.62, 0.0), (0.30, -0.54, 1.4))
    # A frame of steel for a stock
    + sweep("steel", [(0, -0.2, 8.6), (0, -0.6, 10.2), (0, -0.9, 15.6), (0, -1.6, 16.0), (0, -3.8, 16.0), (0, -4.0, 15.5), (0, -2.0, 9.6), (0, -0.9, 7.0)], 0.18, flat=1.4)
    + block("blued", (SIDE - 0.1, 0.1, -3.0), (0.0, 0.30, -2.5)) + aside(blade(-2.75, top=TOP, base=0.2)) + block("blued", (SIDE - 0.2, 0.2, 6.4), (-0.3, 0.42, 7.2)) + aside(aperture(6.8, 0.35, top=TOP)),
    "bolt": sweep("steel", [(0.4, 0.1, 5.4), (0.9, 0.1, 5.4), (1.25, 0.1, 5.35)], 0.15) + ball("steel", 0.20, (1.3, 0.1, 5.35)),
    "magazine": plate("blued", [(-0.1, 0.9), (1.3, 0.9), (1.3, 6.4), (-0.1, 6.4)], 0.30) + ribs("blued", -0.1, 1.3, 1.6, 6.2, 0.30) + mid("steel", 0.35, 6.36, 6.52, -0.18, 1.38),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "side": SIDE, "muzzle": (0.0, 0.0, -8.8), "knob": (1.3, 0.1, 5.35), "grip": (0.12, -2.3, 6.1), "fore": (-0.1, -2.0, -0.5), "travel": 2.6, "lift": 0.0, "feed": "magazine", "load_at": (-0.3, 5.0, 0.6), "load_dir": (-0.2, 1.0, 0.0),
    "rail": (0.58, 4.4), "port": (0.0, -0.6, 0.8), "throws": (4.0, -46.0, 6.0), "under": (-0.45, -4.2), "butt": (-2.4, 16.1),
}
DISPLAY = LONG
