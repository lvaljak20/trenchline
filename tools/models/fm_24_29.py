"""The FM 24/29: the French light machine gun, with its magazine on top and two triggers."""

from .parts import *

TOP, SIDE = 1.9, -0.95
aside = lambda faces: moved(faces, (SIDE, 0, 0))
PARTS = {
    "body": stock("wood_red", 9.0, from_z=(9.0, -0.60, 0.58, 0.74), plate_material="blued") + barrel(-16.8, back=-0.9, r0=0.31, r1=0.46)
    + lathe("steel", [(-18.8, 0.46), (-18.7, 0.52), (-17.0, 0.32), (-16.6, 0.32)], cap=(False, True), sides=8) + [(m, q, -n) for m, q, n in lathe("bore", [(-18.8, 0.44), (-17.6, 0.28)], cap=(False, True), sides=8)]
    + tube("blued", 0.26, -13.0, -7.0, y=-0.85) + mid("blued", 0.34, -1.12, 0.38, -13.2, -12.4)
    + loft("wood_red", [(-7.4, -0.48, 0.50, 0.56), (-7.1, -0.50, 0.68, 0.76), (-1.5, -0.50, 0.74, 0.82), (-1.2, -0.50, 0.68, 0.74)])
    + loft("blued", [(-1.3, -0.26, 0.54, 0.86), (-1.1, -0.26, 0.60, 0.94), (8.5, -0.30, 0.60, 0.92), (9.1, -0.52, 0.48, 0.62)]) + mid("blued", 0.50, 0.6, 1.05, 0.2, 3.2) + block("bore", (0.52, -0.5, 1.0), (0.612, -0.12, 6.2))
    + handle("wood_red", 7.0, -1.15, -4.1, half=0.42, lean=1.1, wide=1.3) + guard(3.6, 7.3, -1.2, -2.4) + sweep("steel", [(0, -1.2, 4.6), (0, -1.6, 4.75), (0, -2.0, 4.5)], [0.10, 0.09, 0.06], flat=1.6)
    + bipod(-12.8, -1.0, 7.4)
    + block("blued", (SIDE - 0.1, 0.18, -13.1), (0.1, 0.38, -12.5)) + aside(blade(-12.8, top=TOP, base=0.2, ears=True)) + block("blued", (SIDE - 0.2, 0.10, 6.4), (0.0, 0.50, 7.2)) + aside(aperture(6.8, 0.4, top=TOP)),
    "bolt": sweep("steel", [(0.55, -0.30, 3.0), (1.05, -0.30, 3.0), (1.45, -0.26, 2.95)], 0.15) + ball("steel", 0.22, (1.5, -0.26, 2.95)),
    "magazine": plate("blued", [(0.5, 0.9), (2.9, 0.9), (2.7, 5.4), (0.3, 5.4)], 0.38) + ribs("blued", 0.5, 2.8, 1.5, 5.2, 0.38) + mid("steel", 0.42, 5.38, 5.54, 0.24, 2.76),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "side": SIDE, "muzzle": (0.0, 0.0, -18.8), "knob": (1.5, -0.26, 2.95), "grip": (0.12, -2.4, 8.2), "fore": (-0.1, -1.45, -4.2), "travel": 3.2, "lift": 0.0, "hip": (0.21, -0.22, -0.42), "feed": "magazine",
    "load_at": (-0.4, 4.2, 1.5), "load_dir": (-0.25, 1.0, 0.0), "rail": (0.64, 4.8), "port": (0.0, -1.3, 3.0), "throws": (4.0, -46.0, 6.0),
}
DISPLAY = LONG
