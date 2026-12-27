"""The Bren: the British light machine gun, with a curved magazine on top. Its sights stand at the
left, to see past it."""

from .parts import *

TOP, SIDE = 1.9, -0.95
aside = lambda faces: moved(faces, (SIDE, 0, 0))
PARTS = {
    "body": stock("wood_red", 9.0, from_z=(9.0, -0.72, 0.60, 0.80), plate_material="blued")
    + barrel(-15.8, back=-0.9, r0=0.33, r1=0.46)
    + lathe("steel", [(-17.6, 0.50), (-17.5, 0.55), (-16.0, 0.34), (-15.6, 0.34)], cap=(False, True), sides=8)
    + [(m, q, -n) for m, q, n in lathe("bore", [(-17.6, 0.48), (-16.6, 0.30)], cap=(False, True), sides=8)]
    + tube("blued", 0.28, -13.2, -0.8, y=-0.95)
    + mid("blued", 0.36, -1.24, 0.40, -13.2, -12.2)
    + loft("blued", [(-1.2, -0.28, 0.52, 0.92), (-1.0, -0.28, 0.60, 1.02), (8.6, -0.32, 0.60, 0.98), (9.2, -0.60, 0.50, 0.66)])
    + mid("blued", 0.52, 0.6, 1.0, 0.0, 3.0)
    + block("bore", (0.52, -0.5, 1.0), (0.612, -0.1, 6.4))
    # The handle to carry it and to change the barrel by
    + sweep("blued", [(0.30, 0.30, -1.8), (0.95, 0.85, -1.9), (1.15, 1.05, -2.2)], 0.13)
    + sweep("wood_dark", [(1.15, 1.05, -2.2), (1.15, 1.05, -4.6)], 0.24)
    + handle("wood_red", 6.9, -1.2, -4.2, half=0.42, lean=1.2, wide=1.3)
    + guard(4.0, 7.2, -1.25, -2.5)
    + bipod(-12.6, -1.15, 7.8)
    # The sights stand on arms
    + block("blued", (SIDE - 0.1, 0.18, -12.9), (0.1, 0.40, -12.3))
    + aside(blade(-12.6, top=TOP, base=0.2, ears=True))
    + block("blued", (SIDE - 0.2, 0.10, 6.6), (0.0, 0.50, 7.4))
    + aside(aperture(7.0, 0.4, top=TOP))
    + block("blued", (SIDE - 0.16, 0.30, 3.6), (-0.5, 0.62, 5.6))
    + across("steel", 0.42, SIDE - 0.62, SIDE - 0.30, 0.75, 7.0),
    "bolt": sweep("steel", [(0.55, -0.30, 3.2), (1.05, -0.30, 3.2), (1.5, -0.24, 3.15)], 0.15) + ball("steel", 0.22, (1.5, -0.24, 3.15)),
    "magazine": curved("blued", 0.4, 2.7, 0.8, 6.0, 0.36, bend=-1.5, parts=7)
    + ribs("blued", 0.4, 2.7, 1.4, 5.8, 0.36, bend=-1.4)
    + mid("steel", 0.41, 5.98, 6.14, -1.2, 1.3),
}
GEOMETRY = RIFLE | {
    "sight_line": TOP,
    "side": SIDE,
    "muzzle": (0.0, 0.0, -17.6),
    "knob": (1.5, -0.24, 3.15),
    "grip": (0.12, -2.4, 8.2),
    "fore": (-0.1, -1.45, -1.9),
    "travel": 3.2,
    "lift": 0.0,
    "hip": (0.21, -0.22, -0.42),
    "feed": "magazine",
    "load_at": (-0.4, 4.6, 1.2),
    "load_dir": (-0.25, 1.0, -0.2),
    "rail": (0.60, 4.6),
    "port": (0.0, -1.4, 3.0),
    "throws": (4.0, -46.0, 6.0),
}
DISPLAY = LONG
