"""The FG 42: the paratroopers' rifle, light and wild, with its magazine at the left side."""

from .parts import *

TOP = 2.2
PARTS = {
    "body": lathe("blued", [(-2.0, 0.60), (-1.8, 0.70), (8.4, 0.70), (8.6, 0.6)], sides=8) + plate("blued", [(-1.8, -0.4), (8.2, -0.4), (8.0, -1.25), (3.4, -1.30), (-1.6, -1.05)], 0.46)
    + block("bore", (0.52, 0.12, 0.6), (0.72, 0.42, 6.4)) + block("bore", (0.40, -0.30, 0.6), (0.71, 0.06, 2.6))
    # The magazine's housing at the left
    + block("blued", (-1.35, -0.36, -0.3), (-0.5, 0.40, 2.9))
    + loft("wood", [(-8.2, -0.45, 0.46, 0.44), (-7.9, -0.48, 0.60, 0.60), (-2.3, -0.48, 0.66, 0.66), (-2.0, -0.45, 0.60, 0.58)]) + [f for z in np.arange(-7.4, -2.8, 0.75) for f in block("wood_dark", (-0.665, -0.95, z), (0.665, -0.80, z + 0.4))]
    + barrel(-14.0, back=-1.8, r0=0.27, r1=0.38) + tube("blued", 0.20, -10.6, -8.0, y=-0.75) + mid("blued", 0.32, -0.98, 0.34, -10.8, -10.1)
    # The brake, like a stack of rings
    + lathe("steel", [(-16.4, 0.28), (-16.3, 0.42), (-14.0, 0.42), (-13.9, 0.3)]) + [f for z in np.arange(-15.9, -14.2, 0.42) for f in mid("bore", 0.435, -0.30, 0.30, z, z + 0.16)] + tube("bore", 0.14, -16.42, -16.3)
    + handle("grip", 6.0, -1.15, -4.2, half=0.40, lean=1.7, wide=1.25) + guard(3.6, 6.3, -1.2, -2.4)
    + loft("wood", [(8.5, -0.2, 0.52, 0.62), (10.4, -0.3, 0.56, 0.72), (15.0, -0.9, 0.72, 1.45), (15.4, -0.9, 0.68, 1.4)])
    + bipod(-9.9, -0.9, 6.6, spread=0.6)
    + blade(-12.6, top=TOP, base=0.25) + plate("blued", [(6.2, 0.6), (7.6, 0.6), (7.3, TOP - 0.35), (6.6, TOP - 0.35)], 0.22) + mid("black", 0.36, TOP - 0.45, TOP - 0.18, 6.8, 7.0) + [f for s in (-1, 1) for f in block("black", (s * 0.12, TOP - 0.2, 6.8), (s * 0.36, TOP, 7.0))],
    "bolt": sweep("steel", [(0.55, 0.26, 2.0), (1.05, 0.26, 2.0), (1.45, 0.30, 1.9)], 0.15) + ball("steel", 0.20, (1.5, 0.30, 1.9)),
    "magazine": block("blued", (-5.6, -0.28, 0.0), (-1.1, 0.32, 2.6)) + [f for z in (0.7, 1.75) for f in block("steel", (-5.4, 0.32, z), (-1.5, 0.36, z + 0.18))] + block("steel", (-5.75, -0.33, -0.06), (-5.55, 0.37, 2.66)),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "muzzle": (0.0, 0.0, -16.4), "knob": (1.5, 0.3, 1.9), "grip": (0.12, -2.4, 7.5), "fore": (-0.1, -1.15, -5.0), "travel": 3.2, "lift": 0.0, "hip": (0.20, -0.21, -0.44), "feed": "magazine",
    "load_at": (-4.6, -0.2, 1.3), "load_dir": (-1.0, -0.2, 0.0), "rail": (0.72, 4.4), "lug": -0.6, "port": (0.6, 0.0, 1.6), "under": (-1.12, -5.0), "butt": (-0.9, 15.4), "well": (-1.25, 0.6),
}
DISPLAY = LONG
