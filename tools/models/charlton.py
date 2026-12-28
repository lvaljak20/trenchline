"""The Charlton: an old rifle that a New Zealand farmer's friend made into a machine gun, when there were
no others to be had."""

from .parts import *

FINS = sorted((z + d, r) for z in np.arange(-8.4, -3.2, 0.42) for d, r in ((0.02, 0.36), (0.04, 0.54), (0.22, 0.54), (0.24, 0.36)))
PARTS = {
    "body": stock("wood_red", 6.6, from_z=(6.6, -0.95, 0.62, 0.72), plate_material="brass") + barrel(-15.8, r0=0.30) + lathe("steel", [(-17.0, 0.34), (-16.9, 0.42), (-15.4, 0.42), (-15.3, 0.32)], sides=8) + tube("bore", 0.14, -17.02, -16.9) + lathe("blued", [*FINS, (-3.0, 0.36)])
    + tube("steel", 0.22, -12.8, 5.6, y=-0.35, x=0.80) + mid("blued", 0.36, -0.36, 0.36, -13.2, -12.4) + block("blued", (0.2, -0.6, -13.2), (1.0, 0.0, -12.4))
    + loft("blued", [(-1.2, -0.1, 0.62, 0.58), (-1.0, -0.1, 0.70, 0.70), (5.4, -0.1, 0.70, 0.70), (7.6, -0.4, 0.60, 0.60)]) + plate("blued", [(-1.0, -0.6), (6.6, -0.6), (6.4, -1.5), (-0.8, -1.4)], 0.50) + block("bore", (0.5, 0.12, 1.2), (0.712, 0.44, 4.6))
    + handle("wood_red", -3.6, -0.5, -3.6, half=0.40, lean=0.5, wide=1.15) + loft("wood_red", [(-3.4, -0.42, 0.52, 0.40), (-3.2, -0.46, 0.64, 0.56), (-1.2, -0.46, 0.66, 0.60)]) + trigger(6.4, top=-1.5) + bipod(-11.4, -0.45, 6.8) + irons(-14.8, 0.6, base=0.5, leaf=1.8),
    "bolt": lathe("steel", [(2.0, 0.30), (2.1, 0.36), (7.0, 0.36), (7.4, 0.26)], y=0.24) + block("steel", (0.40, 0.05, 4.6), (1.04, 0.35, 5.4)) + sweep("steel", [(0.95, 0.1, 5.0), (1.5, 0.05, 5.0)], 0.16) + ball("steel", 0.24, (1.6, 0.05, 5.0)),
    "magazine": curved("blued", 0.8, 3.2, -1.3, -6.0, 0.36, bend=-1.3) + ribs("blued", 0.8, 3.2, -2.0, -5.6, 0.36, bend=-1.3),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -17.0), "knob": (1.6, 0.05, 5.0), "fore": (-0.1, -2.2, -2.9), "travel": 2.6, "lift": 0.0, "hip": (0.21, -0.22, -0.42), "feed": "magazine", "load_at": (-0.2, -4.6, 1.6), "load_dir": (0.0, -1.0, 0.0),
    "rail": (0.62, 5.0), "port": (0.6, 0.35, 2.8), "well": (-1.5, 0.8), "under": (-0.55, -6.0),
}
DISPLAY = LONG
