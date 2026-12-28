"""The ZB vz. 26: the Czech machine gun that the Bren was made from, with its fins and straight magazine."""

from .parts import *

TOP, SIDE = 1.9, -0.95
aside = lambda faces: moved(faces, (SIDE, 0, 0))
FINS = sorted((z + d, r) for z in np.arange(-13.6, -1.6, 0.48) for d, r in ((0.02, 0.36), (0.04, 0.50), (0.24, 0.50), (0.26, 0.36)))
PARTS = {
    "body": stock("wood_red", 8.8, from_z=(8.8, -0.66, 0.58, 0.76), plate_material="blued") + barrel(-17.0, back=-13.4, r0=0.31) + lathe("blued", [*FINS, (-1.0, 0.36)]) + lathe("steel", [(-18.8, 0.48), (-18.7, 0.54), (-17.2, 0.34), (-16.8, 0.34)], cap=(False, True), sides=8)
    + [(m, q, -n) for m, q, n in lathe("bore", [(-18.8, 0.46), (-17.7, 0.28)], cap=(False, True), sides=8)] + tube("blued", 0.26, -14.4, -0.8, y=-0.90) + mid("blued", 0.34, -1.18, 0.40, -14.6, -13.7)
    + loft("blued", [(-1.2, -0.28, 0.52, 0.90), (-1.0, -0.28, 0.60, 0.98), (8.3, -0.32, 0.60, 0.96), (8.9, -0.56, 0.50, 0.64)]) + mid("blued", 0.50, 0.6, 1.0, 0.4, 3.0) + block("bore", (0.52, -0.5, 1.0), (0.612, -0.1, 6.4))
    + sweep("blued", [(0.30, 0.30, -1.8), (0.95, 0.95, -1.8)], 0.13) + sweep("wood_red", [(1.05, 1.05, -0.8), (1.05, 1.05, -3.6)], 0.25)
    + handle("wood_red", 6.8, -1.2, -4.2, half=0.42, lean=1.2, wide=1.3) + guard(4.0, 7.1, -1.25, -2.5) + bipod(-13.9, -1.15, 7.6)
    + block("blued", (SIDE - 0.1, 0.18, -14.5), (0.1, 0.40, -13.8)) + aside(blade(-14.2, top=TOP, base=0.2, ears=True)) + block("blued", (SIDE - 0.2, 0.10, 6.4), (0.0, 0.50, 7.2)) + aside(aperture(6.8, 0.4, top=TOP)) + across("steel", 0.42, SIDE - 0.62, SIDE - 0.30, 0.75, 6.8),
    "bolt": sweep("steel", [(0.55, -0.30, 3.0), (1.05, -0.30, 3.0), (1.5, -0.24, 2.95)], 0.15) + ball("steel", 0.22, (1.5, -0.24, 2.95)),
    "magazine": plate("blued", [(0.6, 0.8), (2.9, 0.8), (2.9, 4.8), (0.6, 4.8)], 0.36) + ribs("blued", 0.6, 2.9, 1.4, 4.6, 0.36) + mid("steel", 0.41, 4.78, 4.94, 0.52, 2.98),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP, "side": SIDE, "muzzle": (0.0, 0.0, -18.8), "knob": (1.5, -0.24, 2.95), "grip": (0.12, -2.4, 8.1), "fore": (-0.1, -1.4, -2.2), "travel": 3.2, "lift": 0.0, "hip": (0.21, -0.22, -0.42), "feed": "magazine",
    "load_at": (-0.4, 3.8, 1.7), "load_dir": (-0.25, 1.0, 0.0), "rail": (0.60, 4.6), "port": (0.0, -1.4, 3.0), "throws": (4.0, -46.0, 6.0), "under": (-1.16, -5.6),
}
DISPLAY = LONG
