"""The ZK-383: a Czech submachine gun with a machine gun's manners: a bipod and a barrel to change."""

from .parts import *

HOLES = [f for t in range(4) for f in turned(dots(-9.6, -2.6, 1.0, 0.5, 0.612, 0.0, 0.17), "z", 90 * t + 45)]
PARTS = {
    "body": stock("wood_red", -1.8, grip=True, plate_material="blued") + lathe("blued", [(-10.4, 0.46), (-10.2, 0.61), (-1.6, 0.61), (-1.4, 0.68), (7.4, 0.68), (7.6, 0.52), (8.2, 0.52)], sides=8) + HOLES + barrel(-12.2, back=-10.2, r0=0.30)
    + block("blued", (-1.45, -0.42, -0.4), (-0.5, 0.42, 1.6)) + block("bore", (0.40, 0.0, -0.3), (0.692, 0.38, 1.5)) + trigger(6.7, top=-1.5) + block("bore", (-0.692, 0.14, 2.2), (-0.4, 0.30, 6.2)) + bipod(-8.8, -0.55, 6.2)
    + irons(-10.9, 2.6, base=0.55, ears=True, leaf=2.0),
    "bolt": sweep("steel", [(-0.5, 0.22, 2.6), (-0.95, 0.22, 2.6), (-1.3, 0.22, 2.55)], 0.15) + ball("steel", 0.20, (-1.35, 0.22, 2.55)),
    "magazine": block("blued", (-6.3, -0.30, -0.2), (-1.2, 0.30, 1.3)) + block("steel", (-6.45, -0.35, -0.28), (-6.25, 0.35, 1.38)) + [f for z in (0.25, 0.75) for f in block("blued", (-6.0, 0.30, z), (-1.7, 0.33, z + 0.14))],
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -12.2), "knob": (-1.35, 0.22, 2.55), "fore": (-0.1, -1.35, -0.9), "travel": 3.0, "lift": 0.0, "feed": "magazine", "rack_left": True, "load_at": (-4.9, -0.4, 0.5), "load_dir": (-1.0, -0.2, 0.0),
    "rail": (0.66, 4.8), "lug": -0.65, "port": (0.6, 0.2, 0.6), "under": (-0.62, -5.0),
}
DISPLAY = LONG
