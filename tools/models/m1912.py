"""The Winchester M1912: a smooth pump shotgun with its hammer inside, long and plain."""

from .parts import *

TOP = 1.05
PUMP = [(-8.6, 0.46)] + [(z + d, r) for z in np.arange(-8.4, -4.6, 0.50) for d, r in ((0, 0.60), (0.36, 0.60), (0.42, 0.53))] + [(-4.5, 0.46)]
PARTS = {
    "body": stock("wood_dark", 7.0, grip=True, plate_material="black", from_z=(7.0, -0.62, 0.54, 0.62))
    + trigger(6.3, top=-1.25)
    + plate("blued", [(1.2, 0.58), (5.0, 0.62), (6.6, 0.50), (7.6, -0.10), (7.6, -1.10), (5.2, -1.38), (1.5, -1.30), (1.2, -1.0)], 0.60)
    + block("bore", (0.55, -0.20, 2.3), (0.612, 0.40, 4.9))
    + screw(-0.9, 6.6, 0.60) + screw(-0.95, 1.9, 0.60)
    + hollow("blued", 0.37, 0.25, -17.0, 1.3, depth=1.6)
    + tube("blued", 0.36, -11.4, 1.3, y=-0.92) + tube("steel", 0.39, -11.8, -11.2, y=-0.92)
    + band(-10.9, y0=-1.34, y1=0.48, half=0.50, length=0.4)
    + ball("brass", 0.10, (0, TOP - 0.08, -16.6)) + plate("blued", [(-16.9, 0.3), (-16.3, 0.3), (-16.5, TOP - 0.1), (-16.7, TOP - 0.1)], 0.07)
    + [f for s in (-1, 1) for f in block("black", (s * 0.12, 0.55, 1.7), (s * 0.34, TOP, 1.95))],
    "bolt": lathe("wood_dark", PUMP, y=-0.92) + block("steel", (-0.50, -1.15, -4.6), (-0.42, -0.85, 1.3)) + block("steel", (0.40, -0.16, 2.4), (0.606, 0.36, 4.8)),
    "round": lathe("red", [(2.5, 0.27), (2.6, 0.30), (3.9, 0.30)]) + lathe("brass", [(3.85, 0.31), (4.35, 0.31), (4.36, 0.35), (4.45, 0.35)]),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -17.0), "sight_line": TOP, "fore": (-0.1, -1.52, -6.5), "lift": 0.0, "feed": "gate", "load_at": (0.0, -1.1, 3.6), "load_dir": (-0.1, -1.0, 0.0),
    "rail": (0.60, 3.4), "lug": -1.20, "port": (0.55, 0.1, 2.4),
}
DISPLAY = LONG
