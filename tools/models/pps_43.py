"""The PPS-43: pressed from steel sheet inside besieged Leningrad, with a stock that folds over it."""

from .parts import *

TOP = 1.75
PARTS = {
    "body": loft("blued", [(-9.6, 0.14, 0.40, 0.50), (-9.4, 0.14, 0.50, 0.62), (-1.0, 0.14, 0.50, 0.62), (-0.9, 0.05, 0.54, 0.72), (7.6, 0.05, 0.54, 0.72), (7.8, 0.05, 0.46, 0.60)])
    + [f for s in (-1, 1) for z in np.arange(-8.6, -1.6, 1.15) for f in block("bore", (s * 0.44, 0.0, z), (s * 0.505, 0.36, z + 0.72))] + [f for z in np.arange(-8.6, -1.6, 1.15) for f in block("bore", (-0.24, 0.70, z), (0.24, 0.765, z + 0.72))]
    + barrel(-10.2, back=-9.4, r0=0.24, r1=0.24) + plate("blued", [(-11.4, -0.42), (-9.6, -0.42), (-9.6, 0.72), (-10.0, 0.76), (-11.2, 0.5)], 0.42) + block("bore", (-0.43, 0.0, -10.8), (0.43, 0.42, -10.1)) + tube("bore", 0.16, -11.42, -11.3)
    + plate("blued", [(-0.8, -0.5), (6.6, -0.5), (6.4, -1.15), (2.1, -1.2), (2.0, -2.2), (-0.1, -2.2), (-0.3, -1.2)], 0.42) + block("bore", (0.40, 0.16, 1.4), (0.548, 0.40, 6.0))
    + handle("grip", 4.9, -1.1, -4.0, half=0.42, lean=1.0, wide=1.3) + guard(2.4, 5.1, -1.15, -2.35)
    # Two flat arms and a plate for the shoulder
    + [f for s in (-1, 1) for f in plate("steel", [(6.6, 0.30), (14.2, -0.30), (14.2, -0.62), (6.6, -0.06)], 0.07, x=s * 0.64)] + loft("steel", [(14.0, -1.3, 0.72, 1.35), (14.4, -1.3, 0.72, 1.35)])
    + blade(-8.8, top=TOP, base=0.7, ears=True) + plate("blued", [(3.4, 0.7), (4.7, 0.7), (4.4, TOP - 0.3), (3.7, TOP - 0.3)], 0.2) + [f for s in (-1, 1) for f in block("black", (s * 0.11, TOP - 0.35, 3.95), (s * 0.34, TOP, 4.2))],
    "bolt": sweep("steel", [(0.45, 0.28, 1.8), (0.85, 0.28, 1.8), (1.2, 0.28, 1.75)], 0.15) + ball("steel", 0.20, (1.25, 0.28, 1.75)),
    "magazine": curved("blued", 0.1, 1.7, -1.6, -7.0, 0.32, bend=-0.8) + ribs("blued", 0.1, 1.7, -2.4, -6.6, 0.32, bend=-0.8),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "muzzle": (0.0, 0.1, -11.4), "knob": (1.25, 0.28, 1.75), "grip": (0.12, -2.3, 6.0), "fore": (-0.1, -2.0, 0.8), "travel": 3.2, "lift": 0.0, "feed": "magazine", "load_at": (-0.2, -5.2, 0.6), "load_dir": (0.0, -1.0, 0.0),
    "well": (-1.6, 0.1), "rail": (0.76, 2.0), "port": (0.3, 0.7, 0.8), "under": (-0.50, -5.0), "butt": (-1.3, 14.4),
}
DISPLAY = LONG
