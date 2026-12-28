"""The Madsen: the first light machine gun of all, Danish, with a thin curved magazine on top."""

from .parts import *

TOP, SIDE = 1.9, -0.95
aside = lambda faces: moved(faces, (SIDE, 0, 0))
HOLES = [f for t in range(4) for f in turned(dots(-15.8, -3.0, 1.2, 0.62, 0.562, 0.0, 0.15), "z", 90 * t + 45)]
PARTS = {
    "body": stock("wood_dark", 8.6, from_z=(8.6, -0.55, 0.54, 0.62), plate_material="blued") + lathe("blued", [(-17.0, 0.42), (-16.8, 0.56), (-2.0, 0.56), (-1.8, 0.66), (-0.6, 0.66)], sides=8) + HOLES
    + barrel(-19.6, back=-16.8, r0=0.29) + lathe("steel", [(-20.6, 0.42), (-20.5, 0.46), (-19.3, 0.34)], cap=(False, True), sides=8) + [(m, q, -n) for m, q, n in lathe("bore", [(-20.6, 0.40), (-19.8, 0.26)], cap=(False, True), sides=8)]
    + plate("blued", [(-0.8, 0.62), (6.8, 0.62), (8.4, 0.10), (8.8, -0.35), (8.6, -1.20), (6.6, -1.50), (-0.6, -1.30)], 0.52) + block("steel", (0.50, -0.95, 0.2), (0.56, 0.10, 5.4)) + block("bore", (-0.30, -1.52, 1.0), (0.30, -1.36, 3.4))
    + mid("blued", 0.40, 0.5, 1.0, 0.0, 2.2) + trigger(7.0, top=-1.45) + bipod(-14.8, -0.55, 6.6)
    + block("blued", (SIDE - 0.1, 0.2, -16.3), (-0.3, 0.42, -15.7)) + aside(blade(-16.0, top=TOP, base=0.25)) + block("blued", (SIDE - 0.2, 0.3, 4.2), (-0.4, 0.55, 5.6)) + aside(irons(-16.0, 5.2, top=TOP, base=0.45, leaf=1.4)[len(blade(-16.0, top=TOP, base=0.45)):]),
    # A crank at the right cocks it
    "bolt": across("steel", 0.34, 0.50, 0.72, -0.2, 5.6) + sweep("steel", [(0.78, -0.2, 5.6), (0.85, -0.75, 5.0), (0.88, -1.05, 4.6)], 0.14) + sweep("steel", [(0.86, -1.05, 4.6), (1.45, -1.05, 4.6)], 0.17),
    "magazine": curved("blued", 0.3, 2.1, 0.8, 6.6, 0.30, bend=-2.2, parts=7) + ribs("blued", 0.3, 2.1, 1.4, 6.2, 0.30, bend=-2.1),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "side": SIDE, "muzzle": (0.0, 0.0, -20.6), "knob": (1.4, -1.05, 4.6), "fore": (-0.1, -1.4, 0.2), "travel": 1.6, "lift": 0.0, "hip": (0.21, -0.22, -0.42), "feed": "magazine",
    "load_at": (-0.4, 4.8, 0.4), "load_dir": (-0.25, 1.0, -0.2), "rail": (0.62, 4.4), "port": (0.0, -1.5, 2.2), "throws": (4.0, -46.0, 6.0), "under": (-0.60, -5.0),
}
DISPLAY = LONG
