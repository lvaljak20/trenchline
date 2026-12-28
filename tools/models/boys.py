"""The Boys anti-tank rifle: heavy and hard, with a single leg in front and a padded butt."""

from .parts import *

TOP, SIDE = 2.0, -0.9
aside = lambda faces: moved(faces, (SIDE, 0, 0))
PARTS = {
    "body": barrel(-25.6, back=-0.8, r0=0.36, r1=0.54) + lathe("blued", [(-28.0, 0.50), (-27.9, 0.72), (-26.0, 0.72), (-25.9, 0.42)], sides=8) + [f for z in (-27.5, -26.8) for f in across("bore", 0.20, -0.74, 0.74, 0.0, z)] + tube("bore", 0.20, -28.02, -27.9)
    + loft("blued", [(-1.4, -0.10, 0.62, 0.70), (-1.0, -0.10, 0.74, 0.84), (3.0, -0.10, 0.74, 0.84), (3.1, -0.45, 0.76, 0.50), (7.6, -0.45, 0.76, 0.50), (7.7, -0.10, 0.72, 0.78), (9.6, -0.20, 0.62, 0.66)])
    + mid("blued", 0.54, 0.6, 1.3, 1.6, 4.4) + loft("blued", [(-7.4, -0.72, 0.46, 0.24), (-1.2, -0.72, 0.60, 0.36)])
    # The frame that the whole gun slides back in
    + handle("grip", 7.4, -0.9, -4.0, half=0.44, lean=1.0, wide=1.35) + handle("grip", 12.4, -0.6, -4.2, half=0.40, lean=-0.3, wide=1.1) + guard(4.8, 7.7, -0.95, -2.3)
    + tube("blued", 0.42, 9.4, 14.6, y=-0.55) + loft("leather", [(14.4, -0.9, 0.62, 1.0), (14.7, -1.2, 0.80, 1.6), (16.4, -1.3, 0.80, 1.7), (16.7, -1.3, 0.70, 1.5)]) + loft("leather", [(10.2, 0.25, 0.44, 0.30), (13.6, 0.25, 0.46, 0.34)])
    + sweep("blued", [(0, -0.3, -8.2), (0, -3.4, -8.8), (0, -4.6, -8.8)], 0.20) + [f for s in (-1, 1) for f in sweep("blued", [(0, -4.6, -8.8), (s * 0.9, -5.0, -8.8)], 0.18)] + lathe("blued", [(-9.0, 0.52), (-7.8, 0.52)], sides=8)
    + block("blued", (SIDE - 0.1, 0.2, -9.0), (0.0, 0.42, -8.3)) + aside(blade(-8.6, top=TOP, base=0.25)) + block("blued", (SIDE - 0.2, 0.3, 6.0), (-0.3, 0.55, 6.9)) + aside(aperture(6.5, 0.45, top=TOP)),
    "bolt": lathe("steel", [(3.2, 0.38), (3.3, 0.44), (9.0, 0.44), (9.4, 0.32)], y=0.12) + sweep("steel", [(0.4, 0.1, 8.0), (1.1, -0.05, 8.0), (1.6, -0.35, 8.1)], [0.22, 0.18, 0.18]) + ball("steel", 0.34, (1.7, -0.45, 8.1)),
    "magazine": plate("blued", [(1.7, 1.0), (4.2, 1.0), (4.2, 4.0), (1.7, 4.0)], 0.44) + ribs("blued", 1.7, 4.2, 1.6, 3.8, 0.44) + mid("steel", 0.50, 3.98, 4.14, 1.6, 4.3),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "side": SIDE, "muzzle": (0.0, 0.0, -28.0), "knob": (1.7, -0.45, 8.1), "grip": (0.12, -2.4, 8.5), "fore": (-0.1, -1.3, -3.0), "travel": 3.6, "lift": 70.0, "hip": (0.22, -0.24, -0.40), "feed": "magazine",
    "load_at": (-0.4, 3.4, 3.0), "load_dir": (-0.25, 1.0, 0.0), "rail": (0.70, 5.4), "port": (0.0, -1.2, 3.2), "throws": (4.0, -46.0, 6.0), "butt": (-1.3, 16.7),
}
DISPLAY = LONG
