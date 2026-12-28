"""The Artillery Luger: the P08 with a long barrel and a sight that folds up from it, for gunners."""

from .luger_p08 import GEOMETRY as SHORTER
from .luger_p08 import PARTS as LUGER
from .parts import *

# The short barrel and its sight, the first and last shapes of the Luger's body, make way
short = lambda f: f[1][:, 2].max() < -1.25
PARTS = LUGER | {
    "body": [f for f in LUGER["body"] if not short(f)]
    + hollow("blued", 0.25, 0.11, -9.2, -8.7) + lathe("blued", [(-8.7, 0.23), (-2.4, 0.29), (-1.3, 0.38)], cap=(False, True))
    + plate("blued", [(-9.1, 0.18), (-8.3, 0.18), (-8.6, 0.70), (-8.95, 0.70)], 0.13) + plate("black", [(-8.9, 0.66), (-8.6, 0.66), (-8.70, 0.92), (-8.86, 0.92)], 0.06)
    + plate("blued", [(-4.2, 0.20), (-1.7, 0.24), (-1.7, 0.52), (-3.9, 0.44)], 0.24) + plate("steel", [(-4.0, 0.44), (-1.8, 0.52), (-1.8, 0.62), (-4.0, 0.54)], 0.17) + mid("blued", 0.28, 0.44, 0.66, -3.0, -2.6),
}
GEOMETRY = SHORTER | {"muzzle": (0.0, 0.0, -9.2)}
DISPLAY = SHORT
