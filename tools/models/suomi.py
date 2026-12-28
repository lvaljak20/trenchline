"""The Suomi KP/-31: the Finnish submachine gun of the Winter War, heavy, exact, with 71 rounds."""

from .parts import *

DRUM = moved(lathe("blued", [(-0.95, 1.40), (-0.86, 1.90), (-0.70, 2.02), (0.70, 2.02), (0.86, 1.90), (0.95, 1.40)], sides=12), (0, -2.85, 0.9))
HOLES = [f for t in range(4) for f in turned(dots(-9.4, -2.4, 1.15, 0.7, 0.582, 0.0, 0.17), "z", 90 * t + 45)]
PARTS = {
    "body": stock("wood_light", -0.6, plate_material="blued") + lathe("blued", [(-10.2, 0.44), (-10.0, 0.58), (-1.6, 0.58), (-1.4, 0.66), (7.6, 0.66), (7.7, 0.74), (8.5, 0.74), (8.6, 0.6)], sides=8) + HOLES + barrel(-11.4, back=-10.0, r0=0.29)
    + block("blued", (-0.52, -1.35, -0.2), (0.52, -0.4, 2.0)) + block("bore", (0.40, 0.10, 0.2), (0.672, 0.44, 1.9)) + trigger(6.6, top=-1.45) + irons(-10.6, 2.6, base=0.5, leaf=2.0),
    # Its handle stands apart, behind, and stays still when it fires
    "bolt": tube("steel", 0.16, 6.0, 9.0, y=-0.15, x=0.62) + sweep("steel", [(0.62, -0.15, 8.9), (1.0, -0.40, 8.9), (1.25, -0.65, 8.8)], 0.14) + ball("steel", 0.21, (1.3, -0.70, 8.8)),
    "magazine": DRUM + plate("blued", [(0.1, -0.6), (1.8, -0.6), (1.8, -1.6), (0.1, -1.6)], 0.40) + moved(lathe("steel", [(-1.06, 0.50), (-0.94, 0.55)], sides=8), (0, -2.85, 0.9)) + moved(lathe("steel", [(0.94, 0.80), (1.05, 0.72)], sides=8), (0, -2.85, 0.9)),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -11.4), "knob": (1.3, -0.70, 8.8), "fore": (-0.4, -4.1, 0.7), "travel": 2.8, "lift": 0.0, "feed": "magazine", "load_at": (-0.5, -4.6, 0.9), "load_dir": (0.0, -1.0, -0.2), "rail": (0.64, 5.0), "lug": -0.6, "port": (0.55, 0.3, 1.0), "under": (-0.60, -5.0),
}
DISPLAY = LONG
