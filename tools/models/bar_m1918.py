"""The M1918 BAR: a heavy automatic rifle with twenty rounds, to be fired while walking."""

from .parts import *

PARTS = {
    "body": stock("wood", 8.4, from_z=(8.4, -0.80, 0.56, 0.74), plate_material="blued")
    + plate("blued", [(-1.4, 0.62), (6.6, 0.62), (8.0, 0.25), (8.6, -0.30), (8.4, -1.45), (-1.2, -1.45), (-1.4, -0.9)], 0.56)
    + block("bore", (0.50, -0.10, 0.6), (0.572, 0.40, 3.0))
    + block("steel", (-0.60, -0.25, 1.0), (-0.55, -0.05, 6.4))
    # The wood in front, with the gas tube through it
    + loft("wood", [(-8.6, -0.62, 0.50, 0.52), (-8.3, -0.64, 0.68, 0.72), (-1.8, -0.64, 0.74, 0.80), (-1.5, -0.64, 0.68, 0.72)])
    + [f for s in (-1, 1) for z in np.arange(-7.6, -2.4, 0.7) for f in block("wood_dark", (s * 0.70, -1.02, z), (s * 0.755, -0.30, z + 0.32))]
    + tube("blued", 0.30, -12.0, -8.3, y=-0.95) + mid("blued", 0.36, -1.24, 0.38, -12.3, -11.5)
    + barrel(-18.6, back=-1.2, r0=0.31, r1=0.44)
    + lathe("steel", [(-19.6, 0.30), (-19.5, 0.40), (-18.4, 0.40), (-18.3, 0.32)]) + tube("bore", 0.13, -19.62, -19.5)
    + trigger(6.8, top=-1.45)
    + blade(-17.4, ears=True) + irons(-17.4, 5.9, base=0.6, leaf=2.2)[len(blade(-17.4, base=0.6)):],
    "bolt": sweep("steel", [(-0.55, -0.15, 1.6), (-1.0, -0.15, 1.6), (-1.35, -0.15, 1.5)], 0.14) + ball("steel", 0.20, (-1.4, -0.15, 1.5)),
    "magazine": plate("blued", [(0.7, -1.2), (3.2, -1.2), (3.2, -5.0), (0.7, -5.0)], 0.38) + ribs("blued", 0.7, 3.2, -2.0, -4.8, 0.38) + mid("steel", 0.42, -5.14, -4.98, 0.62, 3.28),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -19.6), "knob": (-1.4, -0.15, 1.5), "grip": (0.15, -1.6, 9.2), "fore": (-0.1, -1.5, -5.0), "travel": 3.2, "lift": 0.0, "hip": (0.20, -0.21, -0.43), "feed": "magazine",
    "load_at": (-0.1, -4.0, 1.9), "load_dir": (0.0, -1.0, 0.0), "rack_left": True, "rail": (0.62, 3.0), "well": (-1.45, 0.7), "port": (0.55, 0.2, 1.8), "under": (-1.46, -5.0),
}
DISPLAY = LONG
