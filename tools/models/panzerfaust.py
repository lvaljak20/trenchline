"""The Panzerfaust: a thin tube with a big charge in front, fired once and thrown away."""

from .parts import *

TOP = 2.9
PARTS = {
    "body": hollow("gun_khaki", 0.68, 0.5, -7.0, 14.5, depth=1.5) + lathe("sand_dark", [(-18.4, 0.7), (-17.6, 0.9), (-15.0, 2.3), (-12.0, 2.45), (-9.4, 1.3), (-7.0, 0.75)], cap=(True, True))
    + lathe("black", [(-12.9, 2.48), (-12.5, 2.48)]) + lathe("steel", [(-18.8, 0.45), (-18.3, 0.7)], cap=(True, False))
    # A warning in red at the open end, the leaf to aim with, and the trigger under it
    + lathe("red", [(11.4, 0.73), (13.4, 0.73)]) + lathe("black", [(14.0, 0.8), (14.5, 0.8)])
    + block("steel", (-0.3, 0.6, -1.4), (0.3, 1.0, 1.6)) + block("steel", (-0.5, 0.9, -0.6), (-0.3, TOP + 0.2, -0.45)) + block("steel", (0.3, 0.9, -0.6), (0.5, TOP + 0.2, -0.45)) + block("steel", (-0.5, 1.5, -0.6), (0.5, 1.7, -0.45)) + block("steel", (-0.5, TOP + 0.2, -0.6), (0.5, TOP + 0.4, -0.45))
    + block("black", (-0.06, 2.3, -12.6), (0.06, TOP, -12.4)),
    "bolt": block("steel", (-0.18, 1.0, 0.4), (0.18, 1.3, 1.9)),
    "round": lathe("steel", [(13.6, 0.4), (14.4, 0.4)]),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -18.8),
    "sight_line": TOP,
    "grip": (0.15, -0.9, 3.4),
    "fore": (-0.1, -0.9, -4.0),
    "travel": 0.4,
    "lift": 0.0,
    "feed": "gate",
    "load_at": (0.0, 0.0, 12.0),
    "load_dir": (0.0, 0.0, 1.0),
    "hip": (0.24, -0.20, -0.50),
}
DISPLAY = LONG
