"""The MG 42: the fastest machine gun of its war, with a square slotted jacket and its belt in a drum."""

from .parts import *

TOP = 2.2
BELT = [f for i in range(5) for f in cartridge(-0.75 - 0.30 * i, 0.42 - 0.07 * i * i, z=3.0)]
PARTS = {
    "body": loft("blued", [(-16.6, 0.10, 0.54, 0.64), (-16.4, 0.10, 0.62, 0.74), (-1.4, 0.10, 0.62, 0.74)])
    + [f for z in np.arange(-15.8, -2.6, 1.9) for f in block("bore", (-0.632, 0.02, z), (0.632, 0.46, z + 1.3))]
    + [f for z in np.arange(-15.4, -2.6, 1.9) for f in mid("bore", 0.26, 0.80, 0.852, z, z + 1.0)]
    # The muzzle's cone, open in front
    + lathe("blued", [(-19.2, 0.60), (-19.1, 0.66), (-17.4, 0.44), (-16.5, 0.44)], cap=(False, True), sides=8)
    + [(m, q, -n) for m, q, n in lathe("bore", [(-19.2, 0.58), (-18.0, 0.36)], cap=(False, True), sides=8)]
    + loft("blued", [(-1.5, 0.0, 0.70, 0.86), (8.8, -0.02, 0.70, 0.84), (9.6, -0.10, 0.56, 0.66)])
    # The feed's cover, with its hinge and the tray at the left
    + loft("blued", [(0.6, 0.98, 0.56, 0.22), (0.9, 1.02, 0.66, 0.30), (5.8, 1.02, 0.66, 0.28), (7.4, 0.90, 0.52, 0.16)])
    + block("steel", (-1.25, 0.20, 0.8), (-0.6, 0.34, 3.2))
    + block("bore", (0.60, 0.05, 1.0), (0.712, 0.40, 6.0))
    + handle("grip", 6.6, -0.8, -3.9, half=0.40, lean=1.25, wide=1.3)
    + guard(3.9, 6.9, -0.85, -2.2)
    # The butt, like a fish's tail
    + loft("wood_dark", [(9.4, -0.10, 0.50, 0.56), (10.6, -0.20, 0.48, 0.52), (13.4, -0.55, 0.56, 0.90), (17.3, -0.95, 0.66, 1.70), (17.8, -1.0, 0.64, 1.66)])
    + bipod(-15.4, -0.75, 8.6)
    + blade(-15.2, top=TOP, base=0.8, ears=True)
    + irons(-15.2, -0.4, top=TOP, base=0.8, leaf=1.6)[len(blade(-15.2, top=TOP, base=0.8)):],
    "bolt": sweep("steel", [(0.60, 0.22, 1.8), (1.10, 0.10, 1.8), (1.55, -0.10, 1.8)], 0.17) + ball("steel", 0.24, (1.6, -0.12, 1.8)),
    "magazine": moved(lathe("blued", [(-1.25, 1.10), (-1.18, 1.38), (-1.05, 1.46), (1.05, 1.46), (1.18, 1.38), (1.25, 1.10)], sides=12), (-2.05, -1.45, 2.1))
    + moved(lathe("steel", [(-1.32, 0.35), (-1.22, 0.42)], sides=4), (-2.05, -1.45, 2.1))
    + block("blued", (-1.55, -0.6, 0.9), (-0.75, 0.10, 3.2)),
    "belt": BELT,
}
GEOMETRY = RIFLE | {
    "sight_line": TOP,
    "muzzle": (0.0, 0.0, -19.2),
    "knob": (1.6, -0.1, 1.8),
    "grip": (0.12, -2.1, 7.9),
    "fore": (-0.1, -0.95, -2.6),
    "travel": 3.4,
    "lift": 0.0,
    "hip": (0.21, -0.22, -0.42),
    "feed": "magazine",
    "load_at": (-2.4, -2.8, 2.1),
    "load_dir": (-0.7, -0.8, 0.0),
    "rail": (1.28, 3.8),
    "port": (0.0, -0.9, 3.0),
    "throws": (4.0, -46.0, 6.0),
}
DISPLAY = LONG
