"""The Huot: a Canadian answer to the Lewis, a Ross rifle turned into an automatic with a drum below."""

from .parts import *

DRUM = moved(lathe("blued", [(-1.05, 1.35), (-0.98, 1.60), (0.98, 1.60), (1.05, 1.35)], sides=12), (0, -2.55, 3.0))
PARTS = {
    "body": stock("wood_dark", 7.8, from_z=(7.8, -0.90, 0.60, 0.70)) + lathe("steel", [(-14.6, 0.78), (-14.4, 0.98), (-3.2, 0.98), (-3.0, 0.80)]) + [f for z in (-14.0, -8.8, -3.7) for f in lathe("blued", [(z, 0.98), (z + 0.05, 1.05), (z + 0.45, 1.05), (z + 0.5, 0.98)])]
    + barrel(-16.8, back=-14.4, r0=0.30) + tube("blued", 0.24, -13.0, -2.8, y=-1.12) + [(m, q, -n) for m, q, n in lathe("bore", [(-14.62, 0.76), (-13.6, 0.74)], cap=(False, True))]
    + loft("wood_dark", [(-3.1, -0.42, 0.56, 0.66), (-2.8, -0.42, 0.70, 0.84), (0.6, -0.44, 0.74, 0.86), (1.0, -0.44, 0.70, 0.80)]) + loft("blued", [(0.8, 0.0, 0.64, 0.64), (1.0, 0.0, 0.70, 0.70), (7.6, 0.0, 0.70, 0.70), (8.6, -0.4, 0.48, 0.42)])
    # The sleeve that carries the piston runs along its left side
    + tube("blued", 0.30, -3.0, 7.0, y=-0.05, x=-0.80) + block("bore", (0.60, 0.05, 1.8), (0.712, 0.42, 4.6)) + plate("blued", [(0.9, -0.6), (6.6, -0.6), (6.4, -1.5), (1.0, -1.5)], 0.52) + trigger(6.8, top=-1.45)
    + irons(-13.6, 2.6, base=0.9, leaf=1.8) + mid("blued", 0.30, 0.6, 1.02, 0.9, 3.0) + across("steel", 0.18, -0.64, 0.64, -1.0, 5.8),
    "bolt": lathe("steel", [(5.0, 0.30), (5.1, 0.36), (8.4, 0.36), (8.8, 0.26)], y=0.24) + sweep("steel", [(-0.95, 0.1, 6.2), (-1.35, 0.15, 6.2), (-1.60, 0.2, 6.1)], 0.14) + ball("steel", 0.22, (-1.65, 0.2, 6.1)),
    "magazine": DRUM + block("blued", (-0.75, -1.8, 2.0), (0.75, -1.2, 4.0)) + moved(lathe("steel", [(-1.18, 0.42), (-1.04, 0.5)], sides=8), (0, -2.55, 3.0)) + moved(lathe("steel", [(1.04, 0.5), (1.18, 0.42)], sides=8), (0, -2.55, 3.0)),
}
GEOMETRY = RIFLE | {
    "muzzle": (0.0, 0.0, -16.8), "knob": (-1.65, 0.2, 6.1), "fore": (-0.1, -1.4, -1.2), "travel": 2.8, "lift": 0.0, "hip": (0.21, -0.22, -0.42), "feed": "magazine", "rack_left": True, "load_at": (-0.3, -4.1, 3.0), "load_dir": (0.0, -1.0, 0.0),
    "rail": (0.70, 5.4), "port": (0.65, 0.25, 3.0), "under": (-1.36, -7.0),
}
DISPLAY = LONG
