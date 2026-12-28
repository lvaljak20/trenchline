"""The Welrod: a tube that hardly makes a sound, made for agents. Its grip is its magazine."""

from .parts import *

PARTS = {
    "body": lathe("black", [(-7.4, 0.50), (-7.3, 0.56), (2.4, 0.56), (2.5, 0.50)], sides=8) + tube("bore", 0.15, -7.42, -7.3) + [f for z in (-1.2, 2.0) for f in lathe("blued", [(z, 0.56), (z + 0.04, 0.60), (z + 0.26, 0.60), (z + 0.3, 0.56)], sides=8)] + block("bore", (0.30, 0.16, -0.7), (0.565, 0.46, 0.5))
    + plate("black", [(-0.8, -0.45), (2.2, -0.45), (2.2, -0.80), (-0.4, -0.80)], 0.30) + sweep("blued", [(0, -0.72, -0.9), (0, -1.40, -0.85), (0, -1.75, -0.35), (0, -1.70, 0.35), (0, -1.40, 0.75)], 0.08, flat=1.8) + sweep("steel", [(0, -0.75, -0.05), (0, -1.10, 0.12), (0, -1.45, -0.05)], [0.10, 0.08, 0.06], flat=1.6)
    + plate("black", [(-6.9, 0.45), (-6.3, 0.45), (-6.5, 0.94), (-6.7, 0.94)], 0.06) + mid("black", 0.30, 0.45, 0.72, 1.5, 1.8) + [f for s in (-1, 1) for f in block("black", (s * 0.10, 0.68, 1.5), (s * 0.29, 0.95, 1.8))],
    # A round knob at the back: turn it, pull it, push it
    "bolt": lathe("steel", [(2.5, 0.20), (2.9, 0.20)]) + lathe("steel", [(2.85, 0.40), (2.95, 0.50), (3.5, 0.50), (3.6, 0.40)], sides=8) + [f for t in range(4) for f in turned(block("black", (0.44, -0.06, 2.98), (0.52, 0.06, 3.48)), "z", 90 * t)],
    "magazine": plate("grip", [(0.95, -0.80), (2.10, -0.80), (2.35, -3.9), (1.15, -3.9)], 0.42) + plate("steel", [(1.08, -3.88), (2.44, -3.88), (2.46, -4.08), (1.10, -4.08)], 0.44),
}
GEOMETRY = PISTOL | {"muzzle": (0.0, 0.0, -7.4), "knob": (0.35, 0.0, 3.2), "grip": (0.12, -2.2, 1.7), "fore": (-0.30, -0.8, -3.0), "travel": 1.3, "lift": 90.0, "rack_left": False, "load_at": (-0.1, -4.3, 1.8), "load_dir": (0.0, -1.0, 0.1), "port": (0.4, 0.4, -0.1), "well": (-0.8, 0.95)}
DISPLAY = SHORT
