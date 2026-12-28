"""The Błyskawica, 'Lightning': the submachine gun that Poland's Home Army built in secret, in hidden
workshops, held together with screws."""

from .parts import *

PARTS = {
    "body": lathe("steel", [(-1.6, 0.58), (-1.4, 0.68), (8.4, 0.68), (8.5, 0.74), (9.2, 0.74), (9.3, 0.60)], sides=8) + lathe("blued", [(-5.4, 0.42), (-5.2, 0.52), (-1.5, 0.52)], sides=8) + dots(-4.8, -2.2, 0.95, 0.42, 0.53) + barrel(-7.4, back=-5.2, r0=0.28)
    + block("bore", (0.45, 0.08, -0.6), (0.692, 0.44, 1.2)) + block("bore", (0.45, 0.16, 1.4), (0.692, 0.32, 6.4)) + plate("steel", [(-1.0, -0.5), (6.6, -0.5), (6.4, -1.35), (1.6, -1.35), (1.4, -2.4), (-0.8, -2.4)], 0.44)
    + [f for z, y in ((-0.4, -0.95), (1.0, -1.9), (2.6, -0.95), (5.8, -0.95)) for f in across("brass", 0.12, -0.49, 0.49, y, z)] + handle("grip", 5.0, -1.3, -4.2, half=0.42, lean=1.0, wide=1.3) + guard(2.2, 5.3, -1.35, -2.5)
    # The stock folds under it, and ends in a plate
    + [f for s in (-1, 1) for f in sweep("steel", [(s * 0.62, -0.75, 7.6), (s * 0.62, -1.0, 14.6)], 0.14)] + loft("steel", [(14.5, -1.4, 0.76, 1.40), (14.8, -1.4, 0.76, 1.40)]) + across("steel", 0.18, -0.74, 0.74, -0.75, 7.6)
    + blade(-4.7, base=0.45) + aperture(7.6, 0.6, material="steel"),
    "bolt": sweep("steel", [(0.5, 0.24, 1.8), (1.0, 0.24, 1.8), (1.4, 0.24, 1.75)], 0.16),
    "magazine": plate("blued", [(-0.4, -1.8), (1.0, -1.8), (1.0, -7.4), (-0.4, -7.4)], 0.31) + ribs("blued", -0.4, 1.0, -2.7, -7.2, 0.31) + mid("steel", 0.36, -7.52, -7.36, -0.48, 1.08),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -7.4), "knob": (1.4, 0.24, 1.75), "grip": (0.12, -2.5, 6.1), "fore": (-0.1, -2.1, 0.3), "travel": 3.4, "lift": 0.0, "feed": "magazine", "load_at": (-0.2, -5.4, 0.3), "load_dir": (0.0, -1.0, 0.0), "rail": (0.66, 4.4),
    "well": (-1.6, -0.4), "port": (0.6, 0.3, 0.2), "under": (-0.52, -3.6), "butt": (-1.4, 14.8),
}
DISPLAY = LONG
