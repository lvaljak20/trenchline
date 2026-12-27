"""The Sten Mk II: Britain's cheap submachine gun, a steel tube with its magazine out to the left and
a bent rod for a butt."""

from .parts import *

LOOP = [(0, -0.10, 8.1), (0, -0.55, 9.6), (0, -0.75, 16.6), (0, -1.0, 17.2), (0, -3.3, 17.6), (0, -3.6, 17.2), (0, -2.3, 10.0), (0, -1.9, 8.8)]
PARTS = {
    "body": lathe("blued", [(-2.6, 0.58), (-2.5, 0.64), (7.7, 0.64), (7.8, 0.70), (8.4, 0.70), (8.5, 0.56)], sides=8)
    # The jacket round the barrel, with holes
    + lathe("blued", [(-6.3, 0.46), (-6.2, 0.54), (-2.6, 0.54)], sides=8)
    + dots(-5.7, -3.0, 0.95, 0.42, 0.565)
    + [f for z in np.arange(-5.7, -3.0, 0.95) for f in mid("bore", 0.16, 0.555, 0.58, z, z + 0.42)]
    + hollow("steel", 0.27, 0.12, -7.8, -6.2)
    # The housing of the magazine turns on the tube
    + lathe("steel", [(-2.2, 0.70), (-2.1, 0.78), (0.1, 0.78), (0.2, 0.70)], sides=8)
    + block("steel", (-1.75, -0.42, -1.85), (-0.6, 0.42, -0.15))
    + block("bore", (0.60, -0.10, -1.7), (0.80, 0.45, -0.2))
    + block("bore", (0.52, 0.12, 0.8), (0.660, 0.36, 6.2))
    # The box of the trigger
    + plate("blued", [(2.6, -0.5), (7.0, -0.5), (6.8, -1.45), (3.0, -1.45)], 0.40)
    + across("steel", 0.20, -0.56, 0.56, -0.95, 5.9)
    + guard(3.6, 6.4, -1.4, -2.6)
    + sweep("steel", LOOP, 0.20, flat=1.3)
    + plate("steel", [(8.2, -0.4), (9.0, -0.6), (9.4, -2.0), (8.5, -1.9)], 0.24)
    + blade(-5.7, base=0.45)
    + aperture(7.4, 0.55, material="steel"),
    "bolt": sweep("steel", [(0.45, 0.24, 1.2), (1.0, 0.24, 1.2), (1.5, 0.24, 1.2)], 0.17),
    "magazine": block("blued", (-6.6, -0.30, -1.70), (-1.3, 0.30, -0.30))
    + block("steel", (-6.75, -0.36, -1.78), (-6.55, 0.36, -0.22))
    + [f for y in (-0.33, 0.30) for z in (-1.3, -0.85) for f in block("blued", (-6.4, y, z), (-1.9, y + 0.03, z + 0.14))],
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -7.8),
    "knob": (1.45, 0.24, 1.2),
    "grip": (0.15, -1.9, 8.9),
    "fore": (-0.1, -0.85, -4.2),
    "travel": 3.4,
    "lift": 0.0,
    "feed": "magazine",
    "load_at": (-5.4, -0.6, -1.0),
    "load_dir": (-1.0, -0.2, 0.0),
    "rail": (0.62, 3.6),
    "port": (0.6, 0.2, -0.9),
}
DISPLAY = LONG
