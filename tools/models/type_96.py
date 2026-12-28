"""The Type 96: the Japanese light machine gun, with a curved magazine on top and a handle to carry it by."""

from .parts import *

TOP, SIDE = 1.9, -0.95
aside = lambda faces: moved(faces, (SIDE, 0, 0))
FINS = [(-1.2, 0.36)] + [(z + d, r) for z in np.arange(-10.8, -1.4, 0.55)[::-1] for d, r in ((0.40, 0.36), (0.38, 0.54), (0.12, 0.54), (0.10, 0.36))]
PARTS = {
    "body": barrel(-17.6, back=-10.6, r0=0.28, r1=0.36) + lathe("blued", sorted(FINS)) + lathe("steel", [(-18.8, 0.40), (-18.7, 0.44), (-17.4, 0.32)], cap=(False, True), sides=8) + [(m, q, -n) for m, q, n in lathe("bore", [(-18.8, 0.38), (-17.9, 0.26)], cap=(False, True), sides=8)]
    + loft("blued", [(-1.3, -0.26, 0.54, 0.86), (-1.1, -0.26, 0.62, 0.92), (7.4, -0.30, 0.62, 0.90), (8.0, -0.42, 0.50, 0.68)]) + mid("blued", 0.50, 0.6, 1.0, 0.3, 3.0) + block("bore", (0.55, -0.36, 1.0), (0.632, -0.08, 6.0))
    + tube("blued", 0.27, -13.4, -1.2, y=-0.92) + mid("blued", 0.34, -1.2, 0.36, -13.6, -12.8)
    # Its butt and grip are one piece of wood
    + plate("wood", [(7.8, 0.2), (10.4, -0.1), (16.6, -0.4), (16.8, -0.8), (16.8, -3.5), (16.2, -3.6), (11.8, -2.6), (10.0, -1.7), (7.8, -1.2)], 0.50) + mid("blued", 0.54, -3.6, -0.4, 16.7, 17.0)
    + handle("wood", 6.6, -1.1, -4.2, half=0.42, lean=1.2, wide=1.3) + guard(4.2, 6.9, -1.2, -2.4)
    + sweep("blued", [(0.5, 0.4, -1.8), (1.1, 1.3, -1.8)], 0.13) + sweep("wood", [(1.1, 1.35, -3.6), (1.1, 1.35, -0.6)], 0.24)
    + bipod(-13.2, -1.1, 7.2)
    + block("blued", (SIDE - 0.1, 0.18, -13.6), (0.1, 0.38, -13.0)) + aside(blade(-13.3, top=TOP, base=0.2, ears=True)) + block("blued", (SIDE - 0.2, 0.10, 5.8), (0.0, 0.50, 6.6)) + aside(aperture(6.2, 0.4, top=TOP)),
    "bolt": sweep("steel", [(-0.55, -0.22, 2.8), (-1.0, -0.22, 2.8), (-1.4, -0.18, 2.75)], 0.15) + ball("steel", 0.22, (-1.45, -0.18, 2.75)),
    "magazine": curved("blued", 0.6, 2.8, 0.9, 5.4, 0.36, bend=-1.2) + ribs("blued", 0.6, 2.8, 1.4, 5.0, 0.36, bend=-1.2),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "side": SIDE, "muzzle": (0.0, 0.0, -18.8), "knob": (-1.45, -0.18, 2.75), "grip": (0.12, -2.4, 7.8), "fore": (-0.1, -1.4, -2.4), "travel": 3.2, "lift": 0.0, "hip": (0.21, -0.22, -0.42), "feed": "magazine", "rack_left": True,
    "load_at": (-0.4, 4.2, 1.2), "load_dir": (-0.25, 1.0, 0.0), "rail": (0.62, 4.6), "lug": -1.2, "port": (0.6, -0.1, 2.0), "butt": (-2.1, 17.0), "under": (-1.2, -5.6),
}
DISPLAY = LONG
