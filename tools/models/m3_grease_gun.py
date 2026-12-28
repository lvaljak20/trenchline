"""The M3 'Grease Gun': a round tube of pressed steel, cheap and slow, with a wire stock."""

from .parts import *

TOP = 1.45
PARTS = {
    "body": lathe("blued", [(-1.6, 0.60), (-1.4, 0.92), (6.9, 0.92), (7.1, 0.80), (7.2, 0.45)], sides=10)
    + lathe("steel", [(-2.2, 0.50), (-2.1, 0.60), (-1.5, 0.60)], sides=8) + barrel(-9.0, back=-2.0, r0=0.27, r1=0.31)
    # The cover over the port, open, on its hinge
    + block("bore", (0.55, 0.30, 0.6), (0.935, 0.66, 3.4)) + block("blued", (0.62, 0.86, 0.5), (1.45, 0.96, 3.5))
    + plate("blued", [(-0.4, -0.7), (6.0, -0.7), (5.9, -1.35), (1.7, -1.35), (1.6, -2.3), (-0.3, -2.3)], 0.42)
    + handle("grip", 4.9, -1.25, -4.3, half=0.42, lean=0.9, wide=1.3) + guard(2.1, 5.1, -1.3, -2.6)
    # The crank that cocks it, at the right
    + across("steel", 0.22, 0.5, 1.02, -0.9, 2.9) + sweep("steel", [(1.0, -0.9, 2.9), (1.1, -0.5, 2.3), (1.15, -0.2, 1.9)], 0.11)
    # The wire stock, pulled out
    + [f for s in (-1, 1) for f in sweep("steel", [(s * 0.72, -0.35, 3.0), (s * 0.72, -0.35, 12.8), (s * 0.72, -0.9, 14.2)], 0.13)]
    + sweep("steel", [(-0.72, -0.9, 14.2), (-0.72, -3.6, 14.4), (0.72, -3.6, 14.4), (0.72, -0.9, 14.2)], 0.13)
    + blade(-1.0, top=TOP, base=0.8) + aperture(5.9, 0.85, top=TOP),
    "bolt": lathe("steel", [(0.7, 0.4), (0.8, 0.58), (3.3, 0.58)], x=0.10, y=0.1),
    "magazine": plate("blued", [(-0.1, -1.6), (1.4, -1.6), (1.4, -7.4), (-0.1, -7.4)], 0.32) + ribs("blued", -0.1, 1.4, -2.6, -7.2, 0.32) + mid("steel", 0.37, -7.52, -7.36, -0.18, 1.48),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "muzzle": (0.0, 0.0, -9.0), "knob": (1.1, -0.2, 1.9), "grip": (0.12, -2.5, 6.0), "fore": (-0.1, -2.0, 0.7), "travel": 2.6, "lift": 0.0, "feed": "magazine",
    "load_at": (-0.2, -5.4, 0.6), "load_dir": (0.0, -1.0, 0.0), "well": (-1.6, -0.1), "rail": (0.90, 3.4), "port": (0.9, 0.5, 1.4), "under": (-0.4, -5.0), "butt": (-2.3, 14.5),
}
DISPLAY = LONG
